import sys
import unittest
from datetime import date, timedelta
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
from jj_firm_funding import Day
from jj_topstep_compound import simulate

EVAL = dict(fee=95, reset=95, activation=0, target=500)
RULE = dict(days=1, qualify=150, caps=[2000], minimum=125, fraction=.5, split=.9, first_lock=0)


def tape(pnls):
    return [Day(date(2026, 1, 2) + timedelta(days=i), bool(pnl), pnl, max(pnl, 0), min(pnl, 0))
            for i, pnl in enumerate(pnls)]


class CompoundTests(unittest.TestCase):
    def test_settlement_delay_and_reserve_use_only_received_cash(self):
        days = tape([600] * 6)
        result, _, events, _ = simulate(
            days, days, EVAL, RULE, 95, 2, 0,
            settlement=lambda d: d + timedelta(days=2), transfer_fee=30, reserve=100,
        )
        purchases = [r["date"] for r in events if r["event"] == "purchase"]
        self.assertEqual(purchases, [days[0].date, days[3].date])
        self.assertEqual(next(r["bankroll"] for r in events if r["event"] == "payout_requested"), 0)
        self.assertEqual(result["net"], round(result["payouts"] - result["fees"], 2))
        self.assertGreater(result["pocketed"], 0)

    def test_payout_finances_next_session_and_accounts_breach_together(self):
        days = tape([600, 600, 600, 600, 600, -2000])
        result, _, events, _ = simulate(days, days, EVAL, RULE, 95, 2, 0)
        self.assertEqual([r["date"] for r in events if r["event"] == "purchase"],
                         [days[0].date, days[2].date])
        self.assertEqual((result["first_target_date"], result["biggest_breach_day"]),
                         (days[2].date, 2))
        self.assertEqual((result["pocketed"], result["year_end_bankroll"]), (1653.75, 580))

    def test_open_evaluation_cannot_rebill_with_insufficient_funds(self):
        days = tape([0] * 35)
        result, _, events, _ = simulate(days, days, EVAL, RULE, 95, 2, 0)
        self.assertEqual((result["cancellations"], result["fees"], result["year_end_bankroll"]),
                         (1, 95, 0))
        self.assertTrue(all(r["bankroll"] >= 0 for r in events))
