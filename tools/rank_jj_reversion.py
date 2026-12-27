"""Rank the saved JJ evaluation signals without firm filters or API access."""
from pathlib import Path

import pandas as pd


def win_rate(net):
    return 100 * net.gt(0).sum() / net.count()


def main():
    folder = Path(__file__).resolve().parents[1] / "results/jj_eval/databento"
    signals = pd.read_csv(folder / "signals.csv")
    signals["variant"] = signals.variant.replace("baseline", "bos_100_75")
    net = signals.pivot(index="date", columns="variant", values="net").sort_index()
    if net.shape != (258, 32):
        raise ValueError("Expected the archived 258-session, 32-variant screen")
    ranking = pd.DataFrame(dict(
        trades=net.count(), wins=net.gt(0).sum(), win_pct=win_rate(net),
        net=net.sum(), average=net.mean(),
        PF=-net.clip(lower=0).sum() / net.clip(upper=0).sum(),
    )).sort_values("win_pct", ascending=False)
    ranking[["mode", "stop", "target"]] = ranking.index.str.split("_", expand=True).to_frame(index=False).values
    ranking["first_half"] = win_rate(net.iloc[:129])
    ranking["second_half"] = win_rate(net.iloc[129:])
    # Exclude the two study dates flagged by Databento.
    ranking["quality"] = win_rate(net.drop(["2026-03-16", "2026-04-10"]))
    ranking.to_csv(folder / "reversion_ranking.csv", float_format="%.4f")


if __name__ == "__main__":
    main()
