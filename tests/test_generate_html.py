import copy
import json
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from tools.generate_html import generate_html


class GenerateHtmlTests(unittest.TestCase):
    def sample(self):
        return {
            "title": "Independent futures study",
            "dates": ["2025-01-02", "2025-01-03", "2025-01-06"],
            "rows": [
                {"model": "fast", "market": "DAX", "score": 2, "series_id": "fast"},
                {"model": "slow", "market": "DAX", "score": None, "series_id": "slow"},
            ],
            "series": {
                "fast": {"label": "Fast DAX", "log_returns": [0.01, -0.02, 0.03], "trades": [[0, 2, 2.0]]},
                "slow": {"log_returns": [0.005, 0, -0.01]},
            },
            "benchmarks": {"DAX": [0.02, -0.01, 0.01]},
            "filters": ["model", "market"],
            "periods_per_year": 365,
            "selected": ["fast", "slow"],
        }

    def payload(self, path):
        page = path.read_text(encoding="utf-8")
        encoded = re.search(r'<script id="dashboard-data" type="application/json">(.*?)</script>', page, re.S).group(1)
        return json.loads(encoded), page

    def test_independent_study_and_arbitrary_columns_need_no_s063_assets(self):
        original = self.sample()
        with tempfile.TemporaryDirectory() as folder:
            path = generate_html(Path(folder) / "nested" / "dashboard.html", original)
            data, page = self.payload(path)
        self.assertEqual(data["fields"], ["model", "market", "score"])
        self.assertEqual(data["series"], original["series"])
        self.assertEqual(data["benchmarks"], original["benchmarks"])
        self.assertIsNone(data["split"])
        self.assertNotIn("fields", original)
        self.assertNotIn("S063", page)
        self.assertNotIn("SPY", page)

    def test_escaping_is_safe_and_preserves_template_like_user_values(self):
        original = self.sample()
        original["title"] = "__DATA__ </script><script>alert(1)</script>"
        original["rows"][0]["model"] = "<img src=x onerror=alert(1)>"
        original["links"] = {'Workbook "A"': 'study.xlsx?label="A"'}
        with tempfile.TemporaryDirectory() as folder:
            data, page = self.payload(generate_html(Path(folder) / "dashboard.html", original))
        self.assertEqual(data["title"], original["title"])
        self.assertEqual(data["rows"][0]["model"], original["rows"][0]["model"])
        self.assertNotIn("<script>alert(1)</script>", page)
        self.assertIn('href="study.xlsx?label=&quot;A&quot;"', page)

    def test_rejects_invalid_data_before_creating_output(self):
        cases = [
            ("unaligned", lambda d: d["series"]["fast"].update(log_returns=[0.1])),
            ("nonfinite", lambda d: d["series"]["fast"].update(log_returns=[0.1, float("nan"), 0])),
            ("unknown series", lambda d: d["rows"][0].update(series_id="missing")),
            ("duplicate dates", lambda d: d.update(dates=["2025-01-02"] * 3)),
            ("trade indices", lambda d: d["series"]["fast"].update(trades=[[0, 4, None]])),
            ("invalid link", lambda d: d.update(links={"Run": "javascript:alert(1)"})),
            ("unknown default benchmark", lambda d: d.update(default_benchmark="missing")),
            ("invalid ranking period", lambda d: d.update(ranking_period="")),
            ("annualization", lambda d: d.update(periods_per_year=0)),
        ]
        for name, mutate in cases:
            with self.subTest(name=name), tempfile.TemporaryDirectory() as folder:
                data = copy.deepcopy(self.sample())
                mutate(data)
                output = Path(folder) / "dashboard.html"
                with self.assertRaises(ValueError):
                    generate_html(output, data)
                self.assertFalse(output.exists())

    def test_cli_and_python_api_produce_identical_dashboard(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            source = root / "input.json"
            source.write_text(json.dumps(self.sample()), encoding="utf-8")
            api = generate_html(root / "api.html", self.sample())
            tool = Path(__file__).resolve().parents[1] / "tools" / "generate_html.py"
            result = subprocess.run(
                [sys.executable, "-B", str(tool), "--input", str(source), "--output", str(root / "cli.html")],
                capture_output=True, text=True,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(api.read_bytes(), (root / "cli.html").read_bytes())

    def test_compact_adapter_can_reuse_benchmark_without_assuming_its_name(self):
        data = self.sample()
        data["default_benchmark"] = "DAX"
        data["ranking_period"] = "dev"
        data["return_scale"] = 100000
        data["series"]["fast"]["log_returns"] = [1000, -2000, 3000]
        data["benchmarks"]["DAX"] = [2000, -1000, 1000]
        data["series"]["fast"]["own_benchmark"] = "DAX"
        with tempfile.TemporaryDirectory() as folder:
            rendered, _ = self.payload(generate_html(Path(folder) / "dashboard.html", data))
        self.assertEqual(rendered["series"]["fast"]["own_benchmark"], "DAX")
        self.assertEqual(rendered["return_scale"], 100000)
        self.assertEqual(rendered["default_benchmark"], "DAX")
        self.assertEqual(rendered["ranking_period"], "dev")
        data["series"]["fast"]["own_benchmark"] = "missing"
        with tempfile.TemporaryDirectory() as folder:
            with self.assertRaisesRegex(ValueError, "own_benchmark"):
                generate_html(Path(folder) / "dashboard.html", data)

    def test_series_documents_are_embedded_as_text_and_svg_urls_are_validated(self):
        data = self.sample()
        data["series"]["fast"].update({
            "trade_document": {"name": "trades.csv", "text": "symbol,notes\nDAX,</script><script>alert(1)</script>"},
            "description_document": {"name": "description.md", "text": "# Variant details"},
            "svg_url": "variants/fast/summary.svg",
        })
        with tempfile.TemporaryDirectory() as folder:
            rendered, page = self.payload(generate_html(Path(folder) / "dashboard.html", data))
        self.assertEqual(rendered["series"]["fast"]["trade_document"], data["series"]["fast"]["trade_document"])
        self.assertEqual(rendered["series"]["fast"]["svg_url"], "variants/fast/summary.svg")
        self.assertNotIn("<script>alert(1)</script>", page)
        for value in ("javascript:alert(1)", "data:image/svg+xml,test", ""):
            data["series"]["fast"]["svg_url"] = value
            with self.subTest(value=value), tempfile.TemporaryDirectory() as folder:
                with self.assertRaisesRegex(ValueError, "SVG URL"):
                    generate_html(Path(folder) / "dashboard.html", data)
        data["series"]["fast"]["svg_url"] = "dashboard.svg"
        data["series"]["fast"]["description_document"] = {"name": "missing text"}
        with tempfile.TemporaryDirectory() as folder:
            with self.assertRaisesRegex(ValueError, "description_document"):
                generate_html(Path(folder) / "dashboard.html", data)


if __name__ == "__main__":
    unittest.main()
