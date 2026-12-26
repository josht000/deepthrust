"""Render a portable, offline performance dashboard from a study-neutral JSON payload."""

import argparse
import html
import json
import math
import re
from datetime import date
from pathlib import Path
from typing import NotRequired, TypedDict
from urllib.parse import urlsplit


class Document(TypedDict):
    name: str
    text: str


class Series(TypedDict):
    log_returns: list[float]
    label: NotRequired[str]
    own_log_returns: NotRequired[list[float]]
    own_benchmark: NotRequired[str]
    trades: NotRequired[list[list[int | float | None]]]
    trade_document: NotRequired[Document]
    description_document: NotRequired[Document]
    svg_url: NotRequired[str]


class Dashboard(TypedDict):
    title: str
    dates: list[str]
    rows: list[dict[str, str | float | int | bool | None]]
    series: dict[str, Series]
    fields: NotRequired[list[str]]
    filters: NotRequired[list[str]]
    benchmarks: NotRequired[dict[str, list[float]]]
    default_benchmark: NotRequired[str]
    ranking_period: NotRequired[str]
    selected: NotRequired[list[str]]
    split: NotRequired[str | None]
    partition_labels: NotRequired[list[str]]
    periods_per_year: NotRequired[int]
    return_scale: NotRequired[int | float]
    status: NotRequired[str]
    subtitle: NotRequired[str]
    links: NotRequired[dict[str, str]]


def _date(value: str) -> date:
    if not isinstance(value, str) or not re.fullmatch(r"\d{4}-\d{2}-\d{2}", value):
        raise ValueError(f"Expected an ISO calendar date, got {value!r}")
    return date.fromisoformat(value)


def _returns(values: list[float], count: int, name: str) -> None:
    if not isinstance(values, list) or len(values) != count:
        raise ValueError(f"{name}: expected {count} aligned log returns")
    if any(isinstance(v, bool) or not isinstance(v, (int, float)) or not math.isfinite(v) for v in values):
        raise ValueError(f"{name}: log returns must be finite numbers; align missing data explicitly")


def _safe_url(target: str) -> bool:
    return (isinstance(target, str) and bool(target)
            and urlsplit(target).scheme.lower() in ("", "http", "https")
            and not any(c in target for c in "\r\n\t"))


def generate_html(output: Path, dashboard: Dashboard) -> Path:
    """Validate and render an independent study dashboard without fetching data."""
    # A JSON round trip also rejects non-serializable values and non-finite metrics.
    data = json.loads(json.dumps(dashboard, allow_nan=False))
    if not isinstance(data.get("title"), str) or not data["title"].strip():
        raise ValueError("Dashboard title must be a non-empty string")
    dates = [_date(d) for d in data["dates"]]
    if not dates or any(a >= b for a, b in zip(dates, dates[1:])):
        raise ValueError("Dashboard dates must be non-empty, unique and increasing")
    count = len(dates)
    if not isinstance(data["rows"], list) or not isinstance(data["series"], dict):
        raise ValueError("Dashboard rows must be a list and series must be an ID-keyed object")
    for key, series in data["series"].items():
        if not key or not isinstance(series, dict):
            raise ValueError("Each series must have a non-empty ID and an object value")
        if not isinstance(series.get("label", key), str):
            raise ValueError(f"{key}: label must be a string")
        _returns(series["log_returns"], count, key)
        if "own_log_returns" in series:
            _returns(series["own_log_returns"], count, f"{key} asset benchmark")
        for field in ("trade_document", "description_document"):
            if field in series:
                document = series[field]
                if (not isinstance(document, dict) or not isinstance(document.get("name"), str)
                        or not isinstance(document.get("text"), str)):
                    raise ValueError(f"{key}: {field} must have string name and text")
        if "svg_url" in series and not _safe_url(series["svg_url"]):
            raise ValueError(f"{key}: unsupported SVG URL")
        for trade in series.get("trades", []):
            if not isinstance(trade, list) or len(trade) != 3:
                raise ValueError(f"{key}: trades require [entry index, exit index, closed return % or null]")
            entry, exit_, ret = trade
            if any(type(i) is not int for i in (entry, exit_)) or not 0 <= entry <= exit_ < count:
                raise ValueError(f"{key}: invalid trade date indices")
            if ret is not None and (isinstance(ret, bool) or not isinstance(ret, (int, float))):
                raise ValueError(f"{key}: trade return must be numeric or null")
    for row in data["rows"]:
        if not isinstance(row, dict) or any(isinstance(v, (dict, list)) for v in row.values()):
            raise ValueError("Table rows must contain scalar values")
        key = row.get("series_id")
        if key is not None and key not in data["series"]:
            raise ValueError(f"Row refers to unknown series_id: {key}")
    data.setdefault("fields", list(dict.fromkeys(k for row in data["rows"] for k in row if k != "series_id")))
    fields = data["fields"]
    if not isinstance(fields, list) or any(not isinstance(f, str) for f in fields) or len(set(fields)) != len(fields):
        raise ValueError("fields must be a list of unique column names")
    data.setdefault("filters", [f for f in ("variant", "symbol", "scope", "period", "fill") if f in fields])
    if not isinstance(data["filters"], list) or any(f not in fields for f in data["filters"]):
        raise ValueError("filters must refer to displayed fields")
    data.setdefault("benchmarks", {})
    if not isinstance(data["benchmarks"], dict):
        raise ValueError("benchmarks must map names to aligned return arrays")
    for name, values in data["benchmarks"].items():
        _returns(values, count, f"Benchmark {name}")
    if "default_benchmark" in data and (
        not isinstance(data["default_benchmark"], str)
        or data["default_benchmark"] not in data["benchmarks"]
    ):
        raise ValueError("default_benchmark must name an existing benchmark")
    if "ranking_period" in data and (
        not isinstance(data["ranking_period"], str) or not data["ranking_period"].strip()
    ):
        raise ValueError("ranking_period must be a non-empty string")
    for key, series in data["series"].items():
        if "own_benchmark" in series and series["own_benchmark"] not in data["benchmarks"]:
            raise ValueError(f"{key}: own_benchmark must refer to an existing benchmark")
    data.setdefault("selected", [])
    if not isinstance(data["selected"], list) or any(k not in data["series"] for k in data["selected"]):
        raise ValueError("selected must contain existing series IDs")
    data.setdefault("periods_per_year", 252)
    if type(data["periods_per_year"]) is not int or data["periods_per_year"] < 1:
        raise ValueError("periods_per_year must be a positive integer")
    data.setdefault("return_scale", 1)
    scale = data["return_scale"]
    if isinstance(scale, bool) or not isinstance(scale, (int, float)) or scale <= 0:
        raise ValueError("return_scale must be a positive finite number")
    data.setdefault("split", None)
    if data["split"] is not None:
        _date(data["split"])
    data.setdefault("partition_labels", ["DEV", "TEST"])
    if len(data["partition_labels"]) != 2 or any(not isinstance(s, str) for s in data["partition_labels"]):
        raise ValueError("partition_labels must contain two strings")
    links = []
    for label, target in data.get("links", {}).items():
        if not isinstance(label, str) or not isinstance(target, str):
            raise ValueError("links must map labels to URL strings")
        if not _safe_url(target):
            raise ValueError(f"Unsupported report link: {target!r}")
        links.append(f'<a href="{html.escape(target, quote=True)}">{html.escape(label)}</a>')
    status = data.get("status", "")
    replacements = {
        "__TITLE__": html.escape(data["title"]),
        "__STATUS__": f'<span class="badge">{html.escape(status)}</span>' if status else "",
        "__SUBTITLE__": html.escape(data.get("subtitle", "")),
        "__LINKS__": " · ".join(links),
        "__DATA__": json.dumps(data, separators=(",", ":"), allow_nan=False).replace("<", "\\u003c"),
    }
    template = Path(__file__).with_name("dashboard_template.html").read_text(encoding="utf-8")
    page = re.sub(r"__(?:TITLE|STATUS|SUBTITLE|LINKS|DATA)__", lambda m: replacements[m.group()], template)
    output = Path(output)
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(page, encoding="utf-8")
    return output


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--input", type=Path, required=True, help="Study-neutral dashboard JSON")
    parser.add_argument("--output", type=Path, required=True, help="HTML path within the study results directory")
    args = parser.parse_args()
    generate_html(args.output, json.loads(args.input.read_text(encoding="utf-8")))


if __name__ == "__main__":
    main()
