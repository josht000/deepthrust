"""Save publicly open-source TradingView Pine scripts with provenance."""

import argparse
import hashlib
import json
import re
import sys
import unicodedata
import urllib.error
import urllib.parse
import urllib.request
from datetime import datetime, timezone
from html.parser import HTMLParser
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_OUTPUT_DIR = ROOT / "scripts" / "pinescript"
USER_AGENT = "Mozilla/5.0 (compatible; DeepThrust public-source research)"
MAX_RESPONSE_BYTES = 8 * 1024 * 1024


class ScraperError(ValueError):
    """The publication or its response cannot be safely downloaded."""


class PublicationParser(HTMLParser):
    def __init__(self) -> None:
        super().__init__(convert_charrefs=False)
        self.blocks: list[str] = []
        self.current: list[str] | None = None

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        if tag == "script" and dict(attrs).get("type") == "application/prs.init-data+json":
            self.current = []

    def handle_data(self, data: str) -> None:
        if self.current is not None:
            self.current.append(data)

    def handle_endtag(self, tag: str) -> None:
        if tag == "script" and self.current is not None:
            self.blocks.append("".join(self.current))
            self.current = None


def publication_url(url: str) -> tuple[str, str]:
    parsed = urllib.parse.urlsplit(url)
    if (
        parsed.scheme != "https"
        or not parsed.hostname
        or not (
            parsed.hostname == "tradingview.com"
            or parsed.hostname.endswith(".tradingview.com")
        )
        or parsed.username is not None
        or parsed.password is not None
        or parsed.netloc != parsed.hostname
    ):
        raise ScraperError("Use an HTTPS TradingView script publication URL, without credentials or ports.")
    match = re.fullmatch(r"/script/([A-Za-z0-9]{8})(?:-[^/]+)?/?", parsed.path)
    if not match:
        raise ScraperError("Expected a /script/<publication-id>-<title>/ URL, not a chart or search page.")
    return f"https://www.tradingview.com{parsed.path}", match.group(1)


def download(url: str, timeout: float) -> str:
    request = urllib.request.Request(
        url,
        headers={"User-Agent": USER_AGENT, "Referer": "https://www.tradingview.com/"},
    )
    with urllib.request.urlopen(request, timeout=timeout) as response:
        final_host = urllib.parse.urlsplit(response.geturl()).hostname
        if final_host not in {"www.tradingview.com", "pine-facade.tradingview.com"}:
            raise ScraperError(f"Unexpected response host: {final_host}")
        payload = response.read(MAX_RESPONSE_BYTES + 1)
        if len(payload) > MAX_RESPONSE_BYTES:
            raise ScraperError("TradingView response exceeded the 8 MiB size limit.")
        return payload.decode("utf-8")


def publication_metadata(html: str, publication_id: str) -> dict:
    parser = PublicationParser()
    parser.feed(html)
    for block in parser.blocks:
        data = json.loads(block)
        if not isinstance(data, dict):
            continue
        for value in data.values():
            if not isinstance(value, dict):
                continue
            idea = value.get("ssrIdeaData")
            if isinstance(idea, dict) and idea.get("uuid") == publication_id:
                script = idea.get("script")
                if not idea.get("is_script") or not isinstance(script, dict):
                    raise ScraperError("The publication is not a Pine script.")
                if script.get("access") != 1:
                    raise ScraperError("Protected or invite-only script: public open-source access is required.")
                if script.get("script_type") not in {"study", "strategy"}:
                    raise ScraperError("Only indicator and strategy publications are supported.")
                pine_id = str(script.get("script_id_part", ""))
                if not re.fullmatch(r"PUB;(?:[A-Za-z0-9]{32}|[1-9]\d*)", pine_id):
                    raise ScraperError("Missing or invalid public Pine script identifier.")
                version = script.get("version_maj")
                legacy_version = version == -1 and re.fullmatch(r"PUB;[1-9]\d*", pine_id)
                if (
                    not isinstance(version, int)
                    or isinstance(version, bool)
                    or (version < 1 and not legacy_version)
                ):
                    raise ScraperError("Missing or invalid published script version.")
                return idea
    raise ScraperError("Public script metadata not found; TradingView may have changed its page format or blocked access.")


def validated_source(payload: dict) -> str:
    if payload.get("scriptAccess") != "open_no_auth":
        raise ScraperError("Source endpoint did not confirm public, unauthenticated open-source access.")
    source = payload.get("source")
    if not isinstance(source, str) or not source.strip():
        raise ScraperError("TradingView returned no source code.")
    declaration = re.search(r"(?m)^\s*(indicator|strategy|study)\s*\(", source)
    version = re.search(r"(?m)^\s*//\s*@version=\d+\s*$", source)
    # Pine v1 publications omit the version directive and declare study().
    if declaration is None or (version is None and declaration.group(1) != "study"):
        raise ScraperError("Response is not a complete indicator/strategy Pine source.")
    return source


def descriptive_filename(title: str, publication_id: str) -> str:
    ascii_title = unicodedata.normalize("NFKD", title).encode("ascii", "ignore").decode()
    slug = re.sub(r"[^a-z0-9]+", "_", ascii_title.lower()).strip("_")[:120].rstrip("_")
    return f"{slug or 'tradingview_script'}__{publication_id}.pine"


def scrape(
    url: str,
    output_dir: Path = DEFAULT_OUTPUT_DIR,
    output_file: Path | None = None,
    timeout: float = 30,
) -> Path:
    if timeout <= 0:
        raise ScraperError("Timeout must be greater than zero.")
    canonical_url, publication_id = publication_url(url)
    idea = publication_metadata(download(canonical_url, timeout), publication_id)
    script = idea["script"]
    pine_id = urllib.parse.quote(script["script_id_part"], safe="")
    endpoint = (
        f"https://pine-facade.tradingview.com/pine-facade/get/"
        f"{pine_id}/{script['version_maj']}?no_4xx=true"
    )
    payload = json.loads(download(endpoint, timeout))
    if not isinstance(payload, dict):
        raise ScraperError("Unexpected source endpoint response shape.")
    source = validated_source(payload)
    title = idea.get("name")
    if not isinstance(title, str) or not title.strip():
        raise ScraperError("Publication has no title for attribution.")
    destination = output_file if output_file is not None else output_dir / descriptive_filename(title, publication_id)
    if destination.suffix.lower() != ".pine":
        raise ScraperError("The output file must use the .pine extension.")
    metadata_path = destination.with_suffix(".metadata.json")
    if destination.exists() or metadata_path.exists():
        raise FileExistsError(f"Refusing to overwrite existing source or provenance: {destination}")
    encoded = source.encode("utf-8")
    metadata = {
        "publication_url": canonical_url,
        "publication_id": publication_id,
        "title": title,
        "pine_id": script["script_id_part"],
        "published_version": script["version_maj"],
        "source_version": payload.get("version"),
        "script_type": script["script_type"],
        "script_access": payload["scriptAccess"],
        "downloaded_utc": datetime.now(timezone.utc).isoformat(),
        "source_sha256": hashlib.sha256(encoded).hexdigest(),
        "source_bytes": len(encoded),
        "license_note": "Original source and license notices preserved unchanged. Open-source visibility does not waive author licensing or TradingView reuse rules.",
    }
    destination.parent.mkdir(parents=True, exist_ok=True)
    created: list[Path] = []
    try:
        with destination.open("xb") as out:
            created.append(destination)
            out.write(encoded)
        with metadata_path.open("x", encoding="utf-8", newline="\n") as out:
            created.append(metadata_path)
            json.dump(metadata, out, indent=2, ensure_ascii=False)
            out.write("\n")
    except OSError:
        for path in created:
            path.unlink()
        raise
    return destination


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("url", help="Public TradingView indicator/strategy publication URL")
    output = parser.add_mutually_exclusive_group()
    output.add_argument("--output-dir", type=Path, default=DEFAULT_OUTPUT_DIR)
    output.add_argument("--output-file", type=Path, help="Explicit .pine destination (never overwritten)")
    parser.add_argument("--timeout", type=float, default=30, help="Timeout per HTTP request, seconds")
    args = parser.parse_args()
    try:
        path = scrape(args.url, args.output_dir, args.output_file, args.timeout)
    except (ValueError, OSError, urllib.error.URLError) as exc:
        print(f"tradingview_algo_scraper: {exc}", file=sys.stderr)
        return 1
    print(f"Saved Pine source: {path}")
    print(f"Saved provenance: {path.with_suffix('.metadata.json')}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
