"""Calculate and resample the cost of acquiring the first modeled funded account."""

import csv
import random
from pathlib import Path
from statistics import mean

import yaml


def main():
    repo = Path(__file__).resolve().parents[1]
    out = repo / "results/jj_vwap"
    rules = yaml.safe_load((repo / "configs/jj_bos.yaml").read_text())["firms"]
    paths, summary = [], []
    with (out / "firms.csv").open(newline="") as f:
        chosen = {
            row["firm"]: row for row in csv.DictReader(f)
            if row["indicator"] == "rolling60_gap15"
            and row["body75"].lower() == "true"
            and (row["stop"], row["target"]) == ("90", "270")
        }
    for firm in ("alpha_zero", "tpt_classic"):
        purchase, reset, activation = (rules[firm][k] for k in ("fee", "retry_usd", "activation"))
        total, passed, breached, expired = (
            int(chosen[firm][k]) for k in ("starts", "passes", "breaches", "timeouts")
        )
        if total != passed + breached + expired or passed <= 0:
            raise ValueError(f"{firm}: inconsistent counts or no observed passes")
        exact = purchase + activation + (breached * reset + expired * purchase) / passed
        if abs(exact - float(chosen[firm]["expected_cost_usd"])) > 1e-8:
            raise ValueError(f"{firm}: funding calculation disagrees with evaluation runner")
        rng = random.Random(2026)
        costs = []
        for i in range(200):
            resets = timeouts = 0
            while (draw := rng.randrange(total)) >= passed:
                if draw < passed + breached:
                    resets += 1
                else:
                    timeouts += 1
            cost = purchase * (1 + timeouts) + reset * resets + activation
            costs.append(cost)
            paths.append((firm, i + 1, resets, timeouts, cost))
        summary.append((firm, total, passed, breached, expired, purchase, reset, activation,
                        len(costs), round(mean(costs), 3), round(exact, 6)))
        print(f"{firm}: analytic ${exact:.2f}, 200-path mean ${mean(costs):.3f}")
    for name, cols, rows in [
        ("funding_paths.csv", ["firm", "path", "resets", "timeouts", "cost_usd"], paths),
        ("funding_summary.csv", ["firm", "starts", "passes", "breaches", "timeouts", "purchase",
                                 "reset", "activation", "paths", "sample_mean", "expected"], summary),
    ]:
        with (out / name).open("w", newline="") as f:
            writer = csv.writer(f, lineterminator="\n")
            writer.writerow(cols)
            writer.writerows(rows)


if __name__ == "__main__":
    main()
