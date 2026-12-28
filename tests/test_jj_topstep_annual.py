import sys
import unittest
from datetime import date, timedelta
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
from jj_firm_funding import Day
from jj_topstep_annual import simulate

EVAL = dict(fee=95, reset=95, activation=0, dd=1000, target=500)
FUNDED = dict(days=1, qualify=150, caps=[2000], minimum=125, fraction=.5, split=.9, first_lock=0)


def day(offset, pnl):
    return Day(date(2026, 1, 2) + timedelta(days=offset), bool(pnl), pnl, max(0, pnl), min(0, pnl))


class AnnualTests(unittest.TestCase):
    def test_repeat_payouts_and_repurchase_without_reusing_breach_day(self):
        tape = [day(i, pnl) for i, pnl in enumerate((600, 500, 500, -1000, 600, 500))]
        result, accounts, events = simulate(tape, tape, EVAL, FUNDED, 190, 0)
        self.assertEqual((result["first"], result["repeat"], result["fees"]), (2, 1, 190))
        self.assertEqual((result["repeat_cash"], result["net"]), (337.5, 597.5))
        self.assertEqual([a["withdrawals"] for a in accounts], [2, 1])
        self.assertEqual([e["date"] for e in events if e["event"] == "purchase"],
                         [tape[0].date, tape[4].date])

    def test_renewal_does_not_reset_live_evaluation_but_credit_applies_after_breach(self):
        tape = [day(i, pnl) for i, pnl in [(0, 300), (31, -1400), (32, 600), (33, 500)]]
        result, _, events = simulate(tape, tape, EVAL, FUNDED, 190, 0)
        self.assertEqual((result["renewals"], result["credit_resets"], result["paid_resets"]), (1, 1, 0))
        self.assertEqual(next(e["date"] for e in events if e["event"] == "renewal"),
                         tape[0].date + timedelta(days=30))
        blocked, _, _ = simulate(tape, tape, EVAL, FUNDED, 95, 0)
        self.assertEqual((blocked["stage"], blocked["fees"], blocked["eval_sessions"]),
                         ("budget_stop", 95, 1))
