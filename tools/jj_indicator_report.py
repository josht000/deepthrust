"""Rank the JJ recovery grids and report historical diagnostics, not a fresh test."""

import argparse
from pathlib import Path
from statistics import NormalDist

import numpy as np
import pandas as pd

ROOT = Path(__file__).resolve().parents[1] / "results"
FIRMS = ["alpha_zero", "tpt_classic", "tradeday_quick"]
KEY = ["indicator", "body75", "stop", "target"]
COUNTS = ["starts", "passes", "by5", "breaches", "timeouts"]


def partition(signals, index, n_trials, periods):
    """Same point-equivalent decomposition as the archived momentum report."""
    q = NormalDist().inv_cdf
    haircut = .42278434 * q(1 - 1 / n_trials) + .57721566 * q(1 - 1 / (n_trials * np.e))
    rows = []
    for label, ds in periods:
        s = signals[signals.date.isin(ds)].assign(
            trend=lambda f: f.exit - f.entry,
            profit=lambda f: f.net.clip(lower=0),
            loss=lambda f: -f.net.clip(upper=0),
            win=lambda f: f.net.gt(0),
        )
        g = s.groupby(index)
        t = g[["trend", "net", "profit", "loss"]].sum()
        daily = s.pivot(index=index, columns="date", values="net").reindex(columns=ds).fillna(0) / 20
        daily = daily.reindex(t.index)
        vol = daily.std(axis=1)
        t["net_points"] = t.pop("net") / 20
        t["sharpe"] = daily.mean(axis=1) / vol.replace(0, np.nan) * np.sqrt(252)
        t["profit_factor"] = t.pop("profit") / t.pop("loss").replace(0, np.nan)
        t["trades"] = g.size()
        t["win_pct"] = 100 * g.win.mean()
        t["random_pick_points"] = -.2 * t.trades
        t["bias"] = vol * np.sqrt(len(ds)) * haircut if label == "dev" else 0.
        t["skill"] = t.net_points - t.trend - t.bias
        t["skill_pct"] = (100 * t.skill / t.net_points).where((t.skill >= 0) & (t.net_points > 0))
        minimum = 100 if label == "dev" else 30
        t["evidence"] = np.where(t.trades >= minimum, "trade_count_met", "insufficient evidence")
        t.loc[t.trades < minimum, ["skill", "skill_pct"]] = np.nan
        t["sample"] = label
        t["sample_start"], t["sample_end"] = ds[0], ds[-1]
        rows.append(t.reset_index())
    return pd.concat(rows, ignore_index=True)


def monthly(out, variants, expanded):
    attempts = pd.read_csv(out / "attempts.csv",
                           dtype={"start": "category", "end": "category", "outcome": "category",
                                  "id": "int32", "firm": "category", "days": "int8"})
    attempts["starts"] = 1
    attempts["passes"] = attempts.outcome.eq("Pass")
    attempts["by5"] = attempts.passes & attempts.days.le(5)
    attempts["breaches"] = attempts.outcome.eq("Breach")
    attempts["timeouts"] = attempts.outcome.eq("Unresolved")
    # Work on datetime arrays for comparisons; several attempts share each date.
    starts = attempts.start.astype("datetime64[ns]")
    ends = attempts.end.astype("datetime64[ns]")

    def score(start, end):
        contained = attempts[(starts >= start) & (ends < end)]
        return contained.groupby(["id", "firm"], observed=True)[COUNTS].sum().reset_index()

    mask = variants.indicator
    controls = mask.eq("control")
    pools = {"controls": controls, "all": mask.notna()}
    pools["controls_plus_cme_gap10"] = controls | mask.eq("CME_gap10" if expanded else "vwapCME_gap10")
    if expanded:
        pools.update({
            "distance": mask.str.fullmatch(r"\w+_gap\d+"),
            "bands": mask.str.fullmatch(r"\w+_(beyond|inside|fade)[\d.]+"),
            "slope": mask.str.fullmatch(r"\w+_(inward|outward|flat|gap10flat|gap10inward|band1slow)\d+"),
            "dynamic": variants.target.eq(0),
        })
    rows = []
    for month in pd.date_range("2026-04-01", "2026-12-01", freq="MS"):
        train_start = month - pd.DateOffset(months=3)
        end = month + pd.DateOffset(months=1)
        train = score(train_start, month).join(variants, on="id")
        train["plain"] = train.indicator.eq("control")
        train = train.sort_values(["passes", "by5", "plain", *KEY],
                                  ascending=[False, False, False, True, True, True, True])
        check = score(month, end)
        for name, allowed in pools.items():
            picked = train[train.id.isin(variants.index[allowed])].drop_duplicates("firm")
            result = picked[["id", "firm", *KEY, "starts", "passes"]].rename(
                columns={"starts": "training_starts", "passes": "training_passes"}
            ).merge(check, on=["id", "firm"], validate="one_to_one")
            rows.append(result.assign(pool=name, train_start=train_start.date(), month=month.date()))
    monthly = pd.concat(rows, ignore_index=True)
    monthly.to_csv(out / "monthly.csv", index=False)
    summary = monthly.groupby(["pool", "firm"], observed=True)[COUNTS].sum().reset_index()
    if not summary.starts.eq(110).all():
        raise ValueError("Expected 110 contained monthly replay windows per pool and firm")
    summary["pass_pct"] = 100 * summary.passes / summary.starts
    summary.round(4).to_csv(out / "walk_forward.csv", index=False)


def plot(out, signals, dates, ids, index="id"):
    # NQ benchmark compounds each morning's open-to-close log return, flat overnight.
    benchmark = pd.read_csv(out / "benchmark.csv").set_index("date").reindex(dates)
    series = {"NQ morning (unlevered)": benchmark.log_return.cumsum().to_numpy()}
    for label, variant in ids.items():
        usd = signals[signals[index].eq(variant)].set_index("date").net.reindex(dates).fillna(0)
        series[label] = np.log1p(usd.cumsum().to_numpy() / 50_000)
    low = min(0., *(min(y) for y in series.values()))
    high = max(0., *(max(y) for y in series.values()))
    scale = max(high - low, .001)
    svg = ['<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 400">',
           '<rect width="960" height="400" fill="white"/>',
           '<text x="45" y="29">Cumulative log returns | NQ window vs $50K strategy equity</text>']
    for n in range(5):
        y = 65 + n * 66
        label = high - scale * n / 4
        svg.append(f'<path d="M60 {y} H925" stroke="#ddd"/><text x="5" y="{y}">{label:.1%}</text>')
    for n, ((name, vals), color) in enumerate(zip(series.items(), ["#555", "#087773", "#a45310"])):
        points = " ".join(f"{60 + 865*i/(len(vals)-1):.2f},{65 + 264*(high-y)/scale:.2f}"
                          for i, y in enumerate(vals))
        svg.append(f'<polyline points="{points}" fill="none" stroke="{color}" stroke-width="2"/>')
        svg.append(f'<text x="{60 + n*290}" y="382" fill="{color}">{name}</text>')
    svg.append(f'<text x="60" y="354">{dates[0]}</text><text x="830" y="354">{dates[-1]}</text></svg>')
    (out / "cumulative_log_returns.svg").write_text("\n".join(svg), encoding="utf-8")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--vwap", action="store_true")
    args = parser.parse_args()
    out = ROOT / ("jj_vwap" if args.vwap else "jj_indicators")
    variants = pd.read_csv(out / "variants.csv").set_index("id")
    firms = pd.read_csv(out / "firms.csv")
    signals = pd.read_csv(out / "signals.csv")
    dates = (out / "dates.txt").read_text().splitlines()
    if len(firms) != 3 * len(variants) or not firms.starts.eq(249).all():
        raise ValueError("Missing firm results or incorrect attempt counts")
    if signals.duplicated(["id", "date"]).any():
        raise ValueError("Expected at most one trade per day")
    momentum = pd.read_csv(ROOT / "jj_positive/scores.csv").query("sample == 'full'")
    control = firms.query("indicator == 'control'").copy()
    control["variant"] = (np.where(control.body75, "body_0.75", "control_0")
                          + "_" + control.stop.astype(str) + "_" + control.target.astype(str))
    ref = momentum.set_index(["variant", "firm"]).loc[control.set_index(["variant", "firm"]).index]
    pd.testing.assert_frame_equal(control.set_index(["variant", "firm"])[COUNTS], ref[COUNTS])
    if args.vwap:
        candidate = firms.query("indicator == 'rolling60_gap15' and body75 and stop == 90 and target == 270")
        observed = candidate.set_index("firm").loc[FIRMS, [*COUNTS, "median_days"]].to_numpy()
        np.testing.assert_array_equal(observed, [
            [249, 87, 33, 76, 86, 6],
            [249, 87, 33, 76, 86, 6],
            [249, 15, 2, 133, 101, 7],
        ])
        winning_trades = signals[signals.id.eq(candidate.id.iloc[0])]
        if len(winning_trades) != 197 or winning_trades.net.gt(0).sum() != 68:
            raise ValueError("Historical VWAP trade benchmark does not match")
    t = variants.join(firms.pivot(index="id", columns="firm", values="pct"))
    t["average"] = t[FIRMS].mean(axis=1)
    t["trades"] = signals.groupby("id").size().reindex(t.index, fill_value=0)
    t["win"] = 100 * signals.net.gt(0).groupby(signals.id).mean()
    t = t.sort_values(["average", *KEY], ascending=[False, True, True, True, True])
    for name in ("full.csv", "variants_comparison.csv"):
        t.round(4).to_csv(out / name)
    partition(signals, "id", len(variants), [
        ("dev", dates[:172]), ("historical_check", dates[172:]), ("full", dates)
    ]).round(4).to_csv(out / "partition.csv", index=False)
    monthly(out, variants, args.vwap)
    baseline = variants.query("indicator == 'control' and body75 and stop == 90 and target == 270").index.item()
    candidate = "rolling60_gap15" if args.vwap else "vwapCME_gap10"
    frozen = variants[variants.indicator.eq(candidate) & variants.body75
                      & variants.stop.eq(90) & variants.target.eq(270)].index.item()
    plot(out, signals, dates, {"BOS + body (90/270)": baseline, "Historical VWAP candidate": frozen})
    print(t.head(8).round(2).to_string())


if __name__ == "__main__":
    main()
