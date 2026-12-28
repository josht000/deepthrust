import sys
import unittest
from datetime import date, timedelta
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
from jj_firm_funding import Day
from jj_funded_payout import Cycle, cohorts, funded, request_amount, scaled_pnl

POLICY = {"units": 10, "reserve": 0, "risk_fraction": 0}


def day(i, net, low=None):
    return Day(date(2026, 1, 5) + timedelta(days=i), True, net,
               max(net, 0), min(net, 0) if low is None else low, 10, 3)


class FundedPayoutTests(unittest.TestCase):
    def test_caps_buffer_and_request_consistency(self):
        rule = dict(caps=[2000, 2500, 2800], minimum=500, buffer=2100, request_best=.4)
        cycle = Cycle(profit=3500, best=950)
        self.assertEqual(request_amount(rule, POLICY, 5000, 0, cycle, 0), 0)
        self.assertEqual(request_amount(rule, POLICY, 5000, 0, cycle, 1), 2500)
        self.assertEqual(request_amount(rule, POLICY, 5000, 0, cycle, 2), 2800)

    def test_first_payout_raises_floor_and_cash_survives_failure(self):
        rule = dict(caps=[2000], minimum=125, fraction=.5, split=.9, first_lock=0)
        self.assertEqual(funded([day(0, 500), day(1, -300)], rule, POLICY),
                         (225, 1, 1, "drawdown"))

    def test_first_payout_day_exemption_and_later_cycle_reset(self):
        rule = dict(caps=[1250, 2000], minimum=125, split=.8, days=5, first_days=0,
                    qualify=150, buffer=2000)
        path = [day(0, 3250)] + [day(i, 500) for i in range(1, 6)]
        self.assertEqual(funded(path[:-1], rule, POLICY)[:3], (1000, 1, 1))
        self.assertEqual(funded(path, rule, POLICY)[:3], (2600, 2, 1))

    def test_request_day_does_not_advance_eligibility(self):
        rule = dict(caps=[2000], minimum=125, split=1, days=2, qualify=150,
                    no_request_day_credit=True)
        self.assertEqual(funded([day(0, 500), day(1, 500), day(2, 500)], rule, POLICY)[2], 3)

    def test_soft_pause_and_hard_breach(self):
        path = [day(0, 1346, low=-950), day(1, 1346)]
        rule = dict(caps=[2000], minimum=125, split=1, dll=900)
        self.assertEqual(funded(path, rule, POLICY)[:3], (441, 1, 2))
        self.assertEqual(funded(path, rule | {"hard_dll": True}, POLICY), (0, 0, None, "dll"))

    def test_acquisition_reset_and_no_reuse_of_pass_day(self):
        days = [day(0, -600), day(1, 600)] + [day(i, 0) for i in range(2, 13)]
        [(path, fee)] = cohorts(days, dict(fee=100, reset=80, activation=10, dd=500, target=500), 13)
        self.assertEqual((path[0].date, fee), (days[2].date, 190))

    def test_scaling_respects_fees(self):
        self.assertEqual(scaled_pnl(1346, 10, 0), 1346)
        self.assertEqual(scaled_pnl(1346, 5, 10), 662.5)


if __name__ == "__main__":
    unittest.main()
