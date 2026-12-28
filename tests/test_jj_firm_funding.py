import unittest
from datetime import date, timedelta

from tools.jj_firm_funding import OUT, Day, read_path, replay, simulate


def day(index, net, *, peak=None, low=None):
    return Day(date(2026, 1, 5) + timedelta(days=index), True, net,
               max(0, net) if peak is None else peak, min(0, net) if low is None else low)


class FundingTests(unittest.TestCase):
    @unittest.skipUnless((OUT / "daily_path.csv").is_file(), "requires private DBN replay")
    def test_frozen_account_controls(self):
        days = read_path()
        cases = (
            (dict(fee=169, activation=0, reset=149, dll=1000), 87, 76, 466.22),
            (dict(fee=170, activation=130, reset=99, days=3, best=50), 87, 76, 554.53),
            (dict(fee=124, activation=0, days=5, best=30, mode="intraday"), 15, None, 2058.40),
        )
        for plan, passes, breaches, cost in cases:
            result = simulate(days, plan, 10)
            self.assertEqual((result["starts"], result["passes"], result["expected_cost_usd"]),
                             (249, passes, cost))
            if breaches is not None:
                self.assertEqual(result["reset_failures"], breaches)

    def test_intraday_and_close_only_are_distinct(self):
        path = [day(0, 500, peak=1500, low=-600)]
        self.assertEqual(replay(path, {"mode": "intraday"})[0], "breach")
        self.assertEqual(replay(path, {})[0], "timeout")
        path = [day(0, 500, low=-2100)]
        self.assertEqual(replay(path, {})[0], "breach")
        self.assertEqual(replay(path, {"close_only": True})[0], "timeout")

    def test_losses_consistency_and_qualifying_days(self):
        path = [day(0, 2000), day(1, 100), day(2, 1200), day(3, 900)]
        self.assertEqual(replay(path, {"best": 50, "days": 3, "qualify": 150})[:2], ("pass", 4))
        self.assertEqual(replay([path[0], *path[2:]], {"best_three": True})[0], "timeout")
        self.assertEqual(replay(path, {"best_three": True})[0], "pass")

    def test_soft_limit_and_second_strike(self):
        path = [day(0, 2000, low=-2300), day(1, 2000, low=-1200), day(2, 3000)]
        self.assertEqual(replay(path, {"dd": 2500, "dll": 1000, "dll_hard_after": 2}),
                         ("breach", 2, 2))
        self.assertEqual(replay(path, {"dd": 2500, "dll": 1000}), ("timeout", 3, 2))

    def test_transition_charged_on_success_and_failure(self):
        plan = dict(target=100, dd=100, fee=20, activation=3, transition_fee=10,
                    second={"target": 100, "dd": 100})
        result = simulate([day(0, 100), day(1, 100), day(2, -100)], plan, 2)
        self.assertEqual((result["passes"], result["transitions"], result["expected_cost_usd"]),
                         (1, 2, 63))

    def test_expiry_and_inactivity_are_calendar_rules(self):
        path = [day(0, 100), day(30, 3000)]
        self.assertEqual(replay(path, {"expiry": 30})[:2], ("expired", 1))
        self.assertEqual(replay(path, {"inactivity": 7})[0], "breach")


if __name__ == "__main__":
    unittest.main()
