import hashlib
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from tools import tradingview_algo_scraper as scraper

URL = "https://www.tradingview.com/script/llhVjhA5-Volumatic-VIDYA/"
SOURCE = "// License notice\r\n//@version=6\r\nindicator('Example')\r\nplot(close)\r\n"


def page(access=1, kind="study", pine_id="PUB;" + "a" * 32, version=4):
    idea = {
        "uuid": "llhVjhA5",
        "is_script": True,
        "name": "Volumatic VIDYA [Example]",
        "script": {
            "access": access,
            "script_type": kind,
            "script_id_part": pine_id,
            "version_maj": version,
        },
    }
    return '<script type="application/prs.init-data+json">' + json.dumps(
        {"component": {"ssrIdeaData": idea}}
    ) + "</script>"


class TradingViewScraperTests(unittest.TestCase):
    def test_legacy_numeric_ids_and_versionless_pine_are_preserved(self):
        source = "// @author Example\r\nstudy(title='Legacy')\r\nplot(close)\r\n"
        with tempfile.TemporaryDirectory() as folder:
            with patch.object(scraper, "download", side_effect=[
                page(pine_id="PUB;128", version=-1),
                json.dumps({"scriptAccess": "open_no_auth", "source": source}),
            ]) as fetch:
                destination = scraper.scrape(URL, Path(folder))
            self.assertEqual(destination.read_bytes(), source.encode())
            self.assertIn("/PUB%3B128/-1?", fetch.call_args.args[0])

    def test_alphanumeric_ids_and_spaced_version_directive(self):
        source = SOURCE.replace("//@version=", "// @version=")
        idea = scraper.publication_metadata(
            page(pine_id="PUB;" + "XzG7" * 8), "llhVjhA5"
        )
        self.assertEqual(idea["script"]["script_id_part"], "PUB;" + "XzG7" * 8)
        self.assertEqual(
            scraper.validated_source({"scriptAccess": "open_no_auth", "source": source}),
            source,
        )

    def test_invalid_ids_and_versions_remain_rejected(self):
        for pine_id, version in (
            ("USER;" + "a" * 32, 4),
            ("PUB;../../private", 4),
            ("PUB;" + "a" * 32, -1),
            ("PUB;128", 0),
            ("PUB;128", True),
        ):
            with self.subTest(pine_id=pine_id, version=version):
                with self.assertRaises(scraper.ScraperError):
                    scraper.publication_metadata(
                        page(pine_id=pine_id, version=version), "llhVjhA5"
                    )

    def test_saves_exact_source_and_provenance_at_explicit_location(self):
        with tempfile.TemporaryDirectory() as folder:
            destination = Path(folder) / "nested" / "vidya.pine"
            payload = {"scriptAccess": "open_no_auth", "source": SOURCE, "version": "4.0"}
            with patch.object(scraper, "download", side_effect=[page(), json.dumps(payload)]) as fetch:
                self.assertEqual(scraper.scrape(URL, output_file=destination), destination)
            self.assertEqual(destination.read_bytes(), SOURCE.encode())
            metadata = json.loads(destination.with_suffix(".metadata.json").read_text())
            self.assertEqual(metadata["source_sha256"], hashlib.sha256(SOURCE.encode()).hexdigest())
            self.assertEqual(metadata["publication_url"], URL)
            self.assertIn("/PUB%3B" + "a" * 32 + "/4?", fetch.call_args.args[0])

    def test_strategy_supported_and_descriptive_default_filename(self):
        source = SOURCE.replace("indicator(", "strategy(")
        with tempfile.TemporaryDirectory() as folder:
            with patch.object(scraper, "download", side_effect=[
                page(kind="strategy"), json.dumps({"scriptAccess": "open_no_auth", "source": source})
            ]):
                destination = scraper.scrape(URL, Path(folder))
            self.assertEqual(destination.name, "volumatic_vidya_example__llhVjhA5.pine")

    def test_protected_and_invite_only_rejected_before_source_request(self):
        for access in (2, 3, None):
            with self.subTest(access=access):
                with patch.object(scraper, "download", return_value=page(access=access)) as fetch:
                    with self.assertRaisesRegex(scraper.ScraperError, "Protected or invite-only"):
                        scraper.scrape(URL)
                    self.assertEqual(fetch.call_count, 1)

    def test_missing_metadata_and_non_pine_response_fail_explicitly(self):
        with self.assertRaisesRegex(scraper.ScraperError, "metadata not found"):
            scraper.publication_metadata("<html>Blocked</html>", "llhVjhA5")
        for payload in (
            {"scriptAccess": "protected", "source": SOURCE},
            {"scriptAccess": "open_no_auth", "source": ""},
            {"scriptAccess": "open_no_auth", "source": "<html>Login</html>"},
        ):
            with self.subTest(payload=payload):
                with self.assertRaises(scraper.ScraperError):
                    scraper.validated_source(payload)

    def test_unrelated_hosts_and_non_publication_urls_rejected(self):
        for url in (
            "https://tradingview.com.evil.example/script/llhVjhA5/",
            "http://www.tradingview.com/script/llhVjhA5/",
            "https://user:secret@www.tradingview.com/script/llhVjhA5/",
            "https://www.tradingview.com:443/script/llhVjhA5/",
            "https://www.tradingview.com/chart/example/",
        ):
            with self.subTest(url=url):
                with self.assertRaises(scraper.ScraperError):
                    scraper.publication_url(url)

    def test_existing_source_or_provenance_is_not_overwritten(self):
        for suffix in (".pine", ".metadata.json"):
            with self.subTest(suffix=suffix), tempfile.TemporaryDirectory() as folder:
                destination = Path(folder) / "vidya.pine"
                existing = destination.with_suffix(suffix)
                existing.write_text("keep me")
                with patch.object(scraper, "download", side_effect=[
                    page(), json.dumps({"scriptAccess": "open_no_auth", "source": SOURCE})
                ]):
                    with self.assertRaises(FileExistsError):
                        scraper.scrape(URL, output_file=destination)
                self.assertEqual(existing.read_text(), "keep me")

    def test_failed_download_does_not_write_files(self):
        with tempfile.TemporaryDirectory() as folder:
            with patch.object(scraper, "download", side_effect=TimeoutError("timed out")):
                with self.assertRaises(TimeoutError):
                    scraper.scrape(URL, Path(folder))
            self.assertEqual(list(Path(folder).iterdir()), [])


if __name__ == "__main__":
    unittest.main()
