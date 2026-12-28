import sys
import unittest
from datetime import date, timedelta
from pathlib import Path

import pandas as pd

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
from jj_firm_funding import Day
from jj_funded_payout import funded
from jj_topstep_survival import premarket_range


class SurvivalTests(unittest.TestCase):
    def test_reserve_applies_to_post_payout_floor_and_sizes_from_cushion(self):
        today = date(2026, 1, 5)
        path = [Day(today + timedelta(days=i), True, 500, 500, 0) for i in range(4)]
        rule = dict(days=3, qualify=150, caps=[2000], minimum=125, fraction=.5, split=.9, first_lock=0)
        policy = dict(units=10, reserve=900, risk_fraction=0, micro_below=1350, micro_units=5)
        trace = []
        self.assertEqual(funded(path, rule, policy, trace=trace)[:3], (540, 1, 3))
        self.assertEqual(trace[3]["cushion"], 900)
        self.assertEqual(trace[4]["units"], 5)
        self.assertEqual(trace[-1]["qualifying"], 1)

    def test_premarket_filter_is_causal_and_requires_complete_window(self):
        ts = pd.date_range("2026-07-01T12:00:00Z", periods=31, freq="min").astype(str)
        raw = pd.DataFrame(dict(ts_event=ts, high=[110] * 30 + [999], low=100))
        self.assertEqual(premarket_range(raw), {date(2026, 7, 1): 10})
        self.assertEqual(premarket_range(raw.iloc[1:]), {})
