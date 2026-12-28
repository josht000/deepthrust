"""Freeze DEV selection and report the first standalone JJ continuation experiment."""

import argparse
import json
from pathlib import Path
from statistics import NormalDist
from xml.sax.saxutils import escape

import numpy as np
import pandas as pd
from update_all_trade_metrics import HEADER

OUT = Path(__file__).resolve().parents[1] / "results/jj_nq_open_continuation"
CONTROL = "first_candle"
HORIZONS = (5, 10, 20)


def replay(df, horizon):
    net, adverse, risk = (df[k].to_numpy() for k in ("net", "mae_usd", "stopped_risk"))
    for start in range(len(net) - horizon + 1):
        balance = 0.
        trades = 0
        for elapsed, i in enumerate(range(start, start + horizon), 1):
            if risk[i] == 0 or balance + 2000 <= risk[i]:
                continue
            trades += 1
            if balance + adverse[i] <= -2000:
                yield df.date.iloc[start], "breach", elapsed, trades
                break
            balance += net[i]
            if balance >= 3000:
                yield df.date.iloc[start], "pass", elapsed, trades
                break
        else:
            yield df.date.iloc[start], "timeout", horizon, trades


def score(df):
    return pd.DataFrame(
        [(h, *row) for h in HORIZONS for row in replay(df, h)],
        columns=["horizon", "start", "outcome", "days", "attempt_trades"],
    )


def attempt_metrics(attempts):
    win = attempts[attempts.outcome.eq("pass")]
    n = len(attempts)
    return dict(starts=n, passes=len(win), breaches=int(attempts.outcome.eq("breach").sum()),
                timeouts=int(attempts.outcome.eq("timeout").sum()),
                pass_pct=100 * len(win) / n if n else np.nan,
                median_days=win.days.median(), mean_attempt_trades=attempts.attempt_trades.mean())


def block_ci(daily):
    rng = np.random.default_rng(2026)
    block = 10
    n = len(daily)
    starts = rng.integers(0, n, size=(2000, (n + block - 1) // block))
    idx = ((starts[..., None] + np.arange(block)) % n).reshape(2000, -1)[:, :n]
    return np.quantile(daily[idx].sum(axis=1), [.025, .975])


def partition(df, phase, trials):
    n = len(df)
    t = df[df.status.eq("trade")]
    net = df.net.to_numpy()
    trend = float(((t.exit - t.entry) * t["size"] * 20).sum())
    qp = NormalDist().inv_cdf
    mult = .42278434 * qp(1 - 1 / trials) + .57721566 * qp(1 - 1 / (trials * np.e))
    bias = net.std(ddof=1) * np.sqrt(n) * mult if phase == "dev" else 0.
    skill = net.sum() - trend - bias
    sufficient = len(t) >= (100 if phase == "dev" else 30)
    sd = net.std(ddof=1)
    losses = -t.net.clip(upper=0).sum()
    equity = df.capital.iloc[0] + np.r_[0., net.cumsum()]
    dd = 100 * np.max(1 - equity / np.maximum.accumulate(equity))
    low, high = block_ci(net)
    executed_losses = t.net.lt(0)
    streak = executed_losses.groupby((~executed_losses).cumsum()).sum().max() if len(t) else 0
    return dict(days=n, trades=len(t), win_pct=100 * t.net.gt(0).mean(),
                pf=t.net.clip(lower=0).sum() / losses if losses else np.nan,
                sharpe=net.mean() / sd * np.sqrt(252) if sd else np.nan,
                net_usd=net.sum(), net_r=t.net_r.sum(), max_dd_pct=dd,
                total_log=np.log(equity[-1] / equity[0]), benchmark_log=df.benchmark_log.sum(),
                trend_usd=trend, random_pick_usd=df.random_net.sum(), bias_usd=bias,
                skill_usd=skill if sufficient else np.nan,
                skill_pct=100 * skill / net.sum() if sufficient and min(net.sum(), skill) > 0 else np.nan,
                evidence="trade_count_met" if sufficient else "insufficient evidence",
                net_ci_low=low, net_ci_high=high, max_loss_streak=streak,
                mean_mae_usd=t.mae_usd.mean(), mean_mfe_usd=t.mfe_usd.mean(),
                mean_target_minutes=t.loc[t.exit_reason.eq("Target"), "hold_minutes"].mean())


def chart(daily):
    wide = daily.pivot(index="date", columns="variant", values="net")
    capital = daily.capital.iloc[0]
    series = {"NQ 09:30–11:00 benchmark": daily.drop_duplicates("date").set_index("date")
              .benchmark_log.cumsum().reindex(wide.index).to_numpy()}
    for name in wide:
        series[name] = np.log1p(wide[name].cumsum().to_numpy() / capital)
    low = min(0., *(min(v) for v in series.values()))
    high = max(.001, *(max(v) for v in series.values()))
    svg = ['<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 400">',
           '<rect width="960" height="400" fill="white"/>',
           f'<text x="55" y="30">Historical continuation: cumulative log returns, ${capital:,.0f} strategy capital</text>']
    for i in range(5):
        y = 60 + 65 * i
        svg.append(f'<path d="M60 {y}H925" stroke="#ddd"/><text x="5" y="{y}">{high-(high-low)*i/4:.1%}</text>')
    for i, ((name, values), color) in enumerate(zip(series.items(), ["#555", "#007b72", "#b65120", "#283c8a"])):
        coords = " ".join(f"{60+865*j/(len(values)-1):.2f},{60+260*(high-v)/(high-low):.2f}"
                          for j, v in enumerate(values))
        svg.append(f'<polyline points="{coords}" fill="none" stroke="{color}" stroke-width="2"/>')
        svg.append(f'<text x="{60+i*220}" y="385" fill="{color}">{escape(name)}</text>')
    svg.append(f'<text x="60" y="350">{wide.index[0]}</text><text x="825" y="350">{wide.index[-1]}</text></svg>')
    (OUT / "cumulative_log_returns.svg").write_text("\n".join(svg), encoding="utf-8")


def export_aggregate_rows(daily, metrics, phase):
    for row in metrics:
        name = row["variant"]
        trades = daily[daily.variant.eq(name) & daily.status.eq("trade")]
        capital = daily.capital.iloc[0]
        record = {key: None for key in HEADER[2:]}
        for key in record.keys() & row.keys():
            record[key] = row[key]
        record.update(fill="next_open", trend=row["trend_usd"] / capital,
                      bias=row["bias_usd"] / capital, skill=row["skill_usd"] / capital,
                      random_pick_pool=row["random_pick_usd"] / capital,
                      mean_ret_pct=100 * trades.net.mean() / capital,
                      avg_hold=trades.hold_minutes.mean())
        file = f"partition_{phase}.csv" if name == "baseline" else f"{name}__partition_{phase}.csv"
        pd.DataFrame([record]).round(8).to_csv(OUT / file, index=False)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("phase", choices=["dev", "test"])
    args = parser.parse_args()
    phase = args.phase
    manifest = json.loads((OUT / "dev_manifest.json").read_text())
    freeze_path = OUT / "selection.json"
    if phase == "dev" and freeze_path.exists():
        parser.error("selection already frozen")
    daily = pd.read_csv(OUT / f"{phase}_daily.csv")
    partitions, summaries, folds, ledgers, costs = [], [], [], [], []
    # Score complete, non-crossing attempts in each of five chronological DEV blocks.
    # There is no fitted model or cross-session position, so no training/embargo is needed.
    blocks = np.array_split(daily.date.drop_duplicates().to_numpy(), 5)
    for name, df in daily.groupby("variant", sort=True):
        df = df.sort_values("date").reset_index(drop=True)
        partitions.append(dict(variant=name, period=phase, **partition(df, phase, manifest["trials"])))
        attempts = score(df)
        ledgers.append(attempts.assign(variant=name))
        for h, group in attempts.groupby("horizon"):
            summaries.append(dict(variant=name, horizon=h, **attempt_metrics(group)))
        if phase == "dev":
            for i, block in enumerate(blocks, 1):
                part = df[df.date.isin(block)].reset_index(drop=True)
                ar = score(part)
                folds.append(dict(variant=name, fold=i, start=block[0], end=block[-1],
                                  trades=int(part.status.eq("trade").sum()), net_usd=part.net.sum(),
                                  **attempt_metrics(ar[ar.horizon.eq(20)])))
        for ticks in (1, 2, 4):
            # Cost-only stress, not a replay of moved bracket levels or gap fills.
            extra = (ticks - 1) * 5 * df["size"].fillna(0) * (1 + df.exit_reason.eq("Stop"))
            t = df[df.status.eq("trade")]
            costs.append(dict(variant=name, ticks=ticks, net_usd=(df.net - extra).sum(),
                              trades=len(t)))
    pd.DataFrame(partitions).round(6).to_csv(OUT / f"{phase}_partition.csv", index=False)
    export_aggregate_rows(daily, partitions, phase)
    summary = pd.DataFrame(summaries)
    summary.round(6).to_csv(OUT / f"{phase}_evaluation.csv", index=False)
    pd.concat(ledgers).to_csv(OUT / f"{phase}_attempts.csv", index=False)
    pd.DataFrame(costs).to_csv(OUT / f"{phase}_cost_ladder.csv", index=False)
    daily.groupby(["variant", "status", "wide"], dropna=False).net.agg(["size", "sum", "mean"]) \
        .to_csv(OUT / f"{phase}_filter_counts.csv")
    if phase == "dev":
        fold = pd.DataFrame(folds)
        fold.to_csv(OUT / "dev_folds.csv", index=False)
        ranking = fold.groupby("variant").agg(mean_fold_pass=("pass_pct", "mean"),
                                               min_fold_pass=("pass_pct", "min"),
                                               max_fold_pass=("pass_pct", "max")).reset_index()
        ranking = ranking.merge(summary.query("horizon == 20"), on="variant")
        ranking = ranking.merge(pd.DataFrame(partitions)[["variant", "net_usd"]], on="variant")
        ranking["is_baseline"] = ranking.variant.eq("baseline")
        ranking = ranking.sort_values(["mean_fold_pass", "pass_pct", "median_days", "is_baseline", "variant"],
                                      ascending=[False, False, True, False, True])
        selected = ranking.loc[ranking.variant.ne(CONTROL), "variant"].iloc[0]
        ranking["selected"] = ranking.variant.eq(selected)
        ranking.to_csv(OUT / "variants_comparison.csv", index=False)
        with freeze_path.open("x") as f:
            json.dump(dict(manifest, selected=selected), f, indent=2)
        print(f"DEV selection frozen: {selected}")
    else:
        names = list(daily.variant.unique())
        dev = pd.read_csv(OUT / "dev_daily.csv")
        chart(pd.concat([dev[dev.variant.isin(names)], daily], ignore_index=True))
    print(summary.query("horizon == 20").sort_values("pass_pct", ascending=False).head(5).to_string(index=False))


if __name__ == "__main__":
    main()
