import json
import hashlib
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import numpy as np
import pandas as pd

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
import iterate_s063 as study
from prepare_s063_data import validate


class S063IterationTests(unittest.TestCase):
    def sample(self, future=False):
        dates = pd.bdate_range("2016-01-01", periods=900)
        if future:
            dates = dates.append(pd.DatetimeIndex(["2024-01-02"]))
        values = np.where(np.arange(len(dates)) % 3 == 0, -0.002, 0.003)
        daily = pd.DataFrame({
            "date": dates, "next_open_r_day": values,
            "b_day": values * 0.8, "next_open_positions": 1,
        })
        trades = pd.DataFrame(columns=["entry_date", "exit_date", "signal_date", "ret", "hold", "fill"])
        return daily, trades

    def test_dev_selection_uses_five_forward_blocks_and_records_no_test_use(self):
        daily, trades = self.sample()
        with tempfile.TemporaryDirectory() as folder:
            output = Path(folder)
            with patch.object(study, "aligned_inputs"), patch.object(
                study, "configuration", return_value={"variants": {}}
            ), patch.object(study, "run_engine", return_value=output), patch.object(
                study, "daily_and_trades", return_value=(daily, trades)
            ):
                study.dev_study(output)
            folds = pd.read_csv(output / "dev_folds.csv")
            self.assertEqual(len(folds), 5)
            self.assertTrue((pd.to_datetime(folds.train_end) < pd.to_datetime(folds.start)).all())
            decision = json.loads((output / "selection.json").read_text())
            self.assertFalse(decision["test_used_for_selection"])
            self.assertFalse(decision["held_out_coins_used_for_selection"])

    def test_dev_selection_rejects_future_prices(self):
        with tempfile.TemporaryDirectory() as folder:
            output = Path(folder)
            with patch.object(study, "aligned_inputs"), patch.object(
                study, "configuration", return_value={"variants": {}}
            ), patch.object(study, "run_engine", return_value=output), patch.object(
                study, "daily_and_trades", return_value=self.sample(future=True)
            ):
                with self.assertRaisesRegex(ValueError, "locked TEST"):
                    study.dev_study(output)
            self.assertFalse((output / "selection.json").exists())

    def test_drawdown_includes_initial_capital_and_fold_excludes_crossing_trades(self):
        dates = pd.to_datetime(["2020-01-01", "2020-01-02"])
        daily = pd.DataFrame({
            "date": dates, "next_open_r_day": np.log([0.9, 1.1]),
            "b_day": [0.01, -0.01], "next_open_positions": [1, 1],
        })
        trades = pd.DataFrame({
            "entry_date": pd.to_datetime(["2019-12-30", "2020-01-01"]),
            "exit_date": dates, "ret": [0.2, -0.1], "hold": [3, 1],
        })
        metrics = study.period_metrics(daily, trades, dates[0], pd.Timestamp("2020-01-03"))
        self.assertAlmostEqual(metrics["max_dd_pct"], -10)
        self.assertEqual(metrics["trades"], 1)

    def test_bad_ohlc_is_rejected_instead_of_clipped(self):
        frame = pd.DataFrame({"open": [100.0], "high": [99.0], "low": [98.0], "close": [100.0], "volume": [0.0]})
        with self.assertRaisesRegex(ValueError, "high below"):
            validate(frame, "EURUSD")

    def test_summary_trade_stats_do_not_include_test_pnl_from_crossing_trades(self):
        daily, _ = self.sample()
        trades = pd.DataFrame({
            "entry_date": pd.to_datetime(["2017-01-01", "2023-12-20"]),
            "exit_date": pd.to_datetime(["2017-01-04", "2024-01-03"]),
            "ret": [-0.1, 0.9], "hold": [3, 10], "fill": ["next_open", "next_open"],
            "symbol": ["SPY", "SPY"],
        })
        with tempfile.TemporaryDirectory() as folder:
            output = Path(folder)
            native = pd.DataFrame([{"fill": "next_open", "trades": 2, "pf": 9.0}])
            with patch.object(study, "daily_and_trades", return_value=(daily, trades)), patch.object(
                study, "svg_chart"
            ), patch.object(study, "read_csv", return_value=native):
                rows, _, _ = study.save_experiment(output, output, "baseline", "SPY", pd.Series(dtype=float))
        self.assertEqual(rows[0]["trades"], 1)
        self.assertEqual(rows[0]["pf"], 0)
        self.assertEqual(rows[0]["win_pct"], 0)

    def test_paper_whole_share_budget_and_dividend_on_exit_ex_date(self):
        dates = pd.to_datetime(["2020-01-01", "2020-01-02", "2020-01-03"])
        prices = pd.DataFrame({
            "open": [100., 100., 105.], "close_raw": [100., 100., 105.],
            "close_tr": [100., 100., 105.], "dividend": [0., 0., 1.],
            "split_factor": [1., 1., 1.],
        }, index=dates)
        trades = pd.DataFrame({
            "entry_date": [dates[1]], "exit_date": [dates[2]], "signal_date": [dates[0]],
            "exit_reason": ["rebalance"], "ret": [0.05], "hold": [1], "fill": ["next_open"],
        })
        daily, completed = study.paper_replay(prices, trades)
        self.assertEqual(daily.iloc[0]["nav"], 5000)
        self.assertEqual(completed.iloc[0]["quantity"], 9)
        self.assertEqual(completed.iloc[0]["dividend_cash"], 9)
        self.assertAlmostEqual(daily.iloc[-1]["nav"], 5053.8155)
        self.assertEqual(daily.iloc[-1]["shares"], 0)

    def test_modified_registered_input_rejected_before_test_execution(self):
        with tempfile.TemporaryDirectory() as folder:
            output = Path(folder)
            (output / "inputs").mkdir()
            (output / "inputs" / "SPY.parquet").write_bytes(b"changed")
            config = {"variants": {}}
            (output / "selection.json").write_text(json.dumps({"grid_sha256": study.grid_hash(config)}))
            (output / "data_manifest.json").write_text(json.dumps({
                "assets": [{"symbol": "SPY", "sha256": hashlib.sha256(b"original").hexdigest()}]
            }))
            with patch.object(study, "configuration", return_value=config), patch.object(study, "run_engine") as run:
                with self.assertRaisesRegex(ValueError, "snapshot changed"):
                    study.publish(output)
                run.assert_not_called()

    def test_dev_reselection_rejected_after_test_opened(self):
        with tempfile.TemporaryDirectory() as folder:
            output = Path(folder)
            (output / "locked_test_engine").mkdir()
            with self.assertRaisesRegex(ValueError, "reselection"):
                study.dev_study(output)

    def test_dashboard_adapter_keeps_fills_scopes_and_scaled_daily_returns(self):
        with tempfile.TemporaryDirectory() as folder:
            output = Path(folder)
            rows = []
            for label, scope in [("SPY_external", "fixed external control"), ("SPY", "primary")]:
                directory = output / "variants" / "baseline" / label
                directory.mkdir(parents=True)
                pd.DataFrame({
                    "date": ["2023-12-29", "2024-01-02"], "b_day": [0.01123456789, -0.02],
                    "next_open_r_day": [0.00123456789, 0.02], "close_r_day": [-0.01, 0.03],
                }).to_csv(directory / "daily_returns.csv", index=False)
                (directory / "report.md").write_text(f"Description for {label}", encoding="utf-8")
                (directory / "summary.svg").write_text("<svg/>", encoding="utf-8")
                for fill in ("next_open", "close"):
                    pd.DataFrame({
                        "entry_date": ["2023-12-29"], "exit_date": ["2024-01-02"],
                        "ret": [0.02], "fill": [fill],
                    }).to_csv(directory / f"trades_{fill}.csv", index=False)
                for fill, chart in [("next_open", "trades.svg"), ("close", "trades_close.svg")]:
                    rows.append({
                        "variant": "baseline", "symbol": "SPY", "scope": scope, "fill": fill,
                        "chart": str((directory / chart).relative_to(output)).replace("\\", "/"),
                    })
            summary = pd.DataFrame(rows)
            data = study.dashboard_series(output, summary, {"selected": "baseline"})
        self.assertEqual(data["selected"], ["variants/baseline/SPY/trades.svg"])
        self.assertEqual(data["benchmarks"]["SPY"], [1123, -2000])
        primary = data["series"]["variants/baseline/SPY/trades.svg"]
        self.assertEqual(primary["log_returns"], [123, 2000])
        self.assertEqual(data["return_scale"], 1e5)
        self.assertEqual(primary["own_benchmark"], "SPY")
        self.assertEqual(data["series"]["variants/baseline/SPY/trades_close.svg"]["log_returns"], [-1000, 3000])
        self.assertIn("next_open", primary["trade_document"]["text"])
        self.assertIn("trades_close.csv", data["series"]["variants/baseline/SPY/trades_close.svg"]["trade_document"]["name"])
        self.assertEqual(primary["description_document"]["text"], "Description for SPY")
        self.assertEqual(primary["svg_url"], "variants/baseline/SPY/summary.svg")
        self.assertIn("[ext]", data["series"]["variants/baseline/SPY_external/trades.svg"]["label"])

    def test_dashboard_paper_and_portfolio_use_own_trades_and_primary_description(self):
        with tempfile.TemporaryDirectory() as folder:
            output = Path(folder)
            rows = []
            for label, scope in [("SPY", "primary"), ("SPY_PAPER", "paper"), ("PORTFOLIO_EXTERNAL", "portfolio")]:
                directory = output / "variants" / "baseline" / label
                directory.mkdir(parents=True)
                pd.DataFrame({"date": ["2023-12-29", "2024-01-02"], "b_day": [0, 0],
                              "next_open_r_day": [0, 0]}).to_csv(directory / "daily_returns.csv", index=False)
                (directory / "trades.svg").write_text("<svg/>", encoding="utf-8")
                rows.append({"variant": "baseline", "symbol": label, "scope": scope, "fill": "next_open",
                             "chart": f"variants/baseline/{label}/trades.svg"})
            (output / "variants" / "baseline" / "SPY" / "report.md").write_text("primary description", encoding="utf-8")
            for label, filename in [("SPY_PAPER", "SPY__trades.csv"), ("PORTFOLIO_EXTERNAL", "trades.csv")]:
                (output / "variants" / "baseline" / label / filename).write_text(
                    "entry_date,exit_date,ret,fill\n2023-12-29,2024-01-02,0.1,next_open\n", encoding="utf-8")
            data = study.dashboard_series(output, pd.DataFrame(rows), {"selected": "baseline"})
        for label, filename in [("SPY_PAPER", "SPY__trades.csv"), ("PORTFOLIO_EXTERNAL", "trades.csv")]:
            series = data["series"][f"variants/baseline/{label}/trades.svg"]
            self.assertTrue(series["trade_document"]["name"].endswith(filename))
            self.assertEqual(series["description_document"]["text"], "primary description")
            self.assertEqual(series["description_document"]["name"], "variants/baseline/SPY/report.md")
            self.assertEqual(series["svg_url"], f"variants/baseline/{label}/trades.svg")


if __name__ == "__main__":
    unittest.main()
