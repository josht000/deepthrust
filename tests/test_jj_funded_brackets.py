import sys
import unittest
from datetime import date, timedelta
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
from jj_firm_funding import Day
from jj_funded_brackets import full_blocks, splice
from jj_funded_payout import cohorts


class FundedBracketTests(unittest.TestCase):
    def test_full_blocks_exclude_only_incomplete_tail(self):
        blocks = full_blocks(list(range(258)), 50)
        self.assertEqual([(b[0], b[-1]) for b in blocks],
                         [(0, 49), (50, 99), (100, 149), (150, 199), (200, 249)])

    def test_funded_bracket_does_not_change_acquisition_fee_or_pass_day(self):
        start = date(2026, 1, 5)
        days = [Day(start + timedelta(days=i), True, net, max(net, 0), min(net, 0))
                for i, net in enumerate([-600, 600] + [0] * 48)]
        alternatives = {d.date: Day(d.date, True, 1200, 1200, 0) for d in days}
        acquisition = list(cohorts(days, dict(fee=100, reset=80, activation=10,
                                             dd=500, target=500), 50))
        [(path, fee)] = splice(acquisition, alternatives)
        self.assertEqual((path[0].date, len(path), fee, path[0].net),
                         (days[2].date, 48, 190, 1200))
        self.assertEqual(splice([((), 180)], alternatives), [((), 180)])


if __name__ == "__main__":
    unittest.main()
