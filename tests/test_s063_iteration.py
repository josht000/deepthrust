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


if __name__ == "__main__":
    unittest.main()
