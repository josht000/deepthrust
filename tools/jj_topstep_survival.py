"""Trace repeat payouts with fixed evaluation and funded brackets."""

from dataclasses import replace
from html import escape
import json
from pathlib import Path
from statistics import mean

from jj_funded_brackets import OUT as BRACKETS, full_blocks
from jj_funded_payout import (
    ACQ_CONFIG, CONFIG as PAYOUT_CONFIG, cohorts, digest, funded, read_path, write_csv,
)

import pandas as pd
import yaml

OUT = BRACKETS.with_name("jj_topstep_survival")
CONFIG = ACQ_CONFIG.with_name("jj_topstep_survival.yaml")
RAW = BRACKETS.parent / "jj_eval/databento/global/nq.csv"


def load(path):
    return yaml.safe_load(path.read_text(encoding="utf-8"))


def premarket_range(raw):
    # Use only 08:00-08:29 ET, before the frozen signal window opens.
    ts = pd.to_datetime(raw.ts_event, utc=True).dt.tz_convert("America/New_York")
    morning = raw.loc[ts.dt.hour.eq(8) & ts.dt.minute.lt(30), ["high", "low"]].copy()
    morning["minute"] = ts.dt.minute
    stats = morning.groupby(ts.dt.date).agg(high=("high", "max"), low=("low", "min"),
                                             minutes=("minute", "nunique"))
    complete = stats.loc[stats.minutes.eq(30)]
    return (complete.high - complete.low).to_dict()


def apply_filter(path, policy, ranges):
    cap = policy.get("premarket_max")
    if cap is None:
        return path
    return [replace(d, traded=False) if ranges.get(d.date, float("inf")) > cap else d for d in path]


def evaluate(path, fee, rule, policy, extra):
    trace = []
    cash, count, first, status = funded(path, rule, policy, extra, trace=trace)
    paid = [e for e in trace if e["event"] == "payout"]
    trades = [e for e in trace if e["event"] == "trade"]
    terminal = trace[-1]
    return dict(
        funded_sessions=len(path), traded=len(trades), micro_trades=sum(e["units"] < 10 for e in trades),
        fee=fee, cash=cash, net=round(cash - fee, 2), requests=count,
        first_session=first, first_cash=paid[0]["cash"] if paid else None,
        first_cushion=round(paid[0]["cushion"], 2) if paid else None,
        sessions_left_at_first=len(path) - first if first else None,
        sessions_lived_after_first=terminal["session"] - first if first else None,
        second_session=paid[1]["session"] if count >= 2 else None,
        cycle_qualifying_at_end=terminal["qualifying"], ended=status,
        last_session=terminal["session"],
    )


def dashboard(summary):
    def chart(metric, title, percent=False):
        rows = [r for r in summary if r["extra"] in (0, 25)]
        labels = list(dict.fromkeys(r["policy"] for r in rows))
        lookup = {(r["horizon"], r["policy"], r["extra"]): r[metric] for r in rows}
        low = min(0, min(lookup.values()))
        high = 100 if percent else max(1, max(lookup.values()))
        parts = ['<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1000 520" role="img">',
                 f"<title>{escape(title)}</title>", '<rect width="1000" height="520" fill="#f8f5eb"/>',
                 '<g font-family="sans-serif" fill="#193332">',
                 f'<text x="30" y="35" font-size="23">{escape(title)}</text>',
                 '<text x="30" y="490" font-size="13">Teal: base costs · Ochre: +$25/NQ round trip · Five paired starts per panel</text>']
        for offset, horizon in ((280, "50_total"), (650, "30_funded")):
            name = "50 sessions from purchase" if horizon == "50_total" else "30 sessions from funding"
            parts.append(f'<text x="{offset}" y="75" font-size="16">{name}</text>')
            x = lambda v: offset + 30 + 245 * (v - low) / (high - low)
            parts.append(f'<path d="M{x(0):.1f} 90 V456" stroke="#9aa9a2"/>')
            for i, label in enumerate(labels):
                y = 105 + 44 * i
                if offset == 280:
                    parts.append(f'<text x="30" y="{y + 15}" font-size="13">{escape(label.replace("_", " "))}</text>')
                for j, (extra, color) in enumerate(((0, "#14766f"), (25, "#a15b22"))):
                    v = lookup[horizon, label, extra]
                    bar_y = y + 16 * j
                    parts.append(f'<rect x="{min(x(v), x(0)):.1f}" y="{bar_y}" width="{abs(x(v)-x(0)):.1f}" height="10" fill="{color}"/>')
                    text = f"{v:g}%" if percent else f"${v:,.0f}"
                    parts.append(f'<text x="{max(x(0), x(v))+4:.1f}" y="{bar_y + 9}" font-size="11">{text}</text>')
        return "\n".join(parts + ["</g></svg>"]) + "\n"

    for file, metric, title, pct in (
        ("net_cash.svg", "mean_net", "Cash after evaluation fees per start", False),
        ("repeat_payout.svg", "second_pct", "Starts with two or more payouts", True),
    ):
        (OUT / file).write_text(chart(metric, title, pct), encoding="utf-8")


def main():
    cfg = load(CONFIG)
    rule = next(r for r in load(PAYOUT_CONFIG)["plans"] if r["label"] == "Topstep XFA Standard")
    evaluation = next(r for r in load(ACQ_CONFIG)["plans"] if r["name"] == "Topstep No Activation Fee")
    baseline = read_path()
    panel_file = BRACKETS / "daily_paths.csv"
    panel = pd.read_csv(panel_file, float_precision="round_trip").query("variant == 's090_t150'")
    dates = [d.date for d in baseline]
    if panel.date.tolist() != [str(d) for d in dates]:
        raise ValueError("Funded variant and evaluation sessions differ")
    overlay = [replace(d, net=r.net, peak=r.peak, low=r.low, hold=int(r.hold_bars) if d.traded else 0)
               for d, r in zip(baseline, panel.itertuples(), strict=True)]
    ranges = premarket_range(pd.read_csv(RAW, usecols=["ts_event", "high", "low"]))
    blocks = full_blocks(baseline, cfg["horizon"])
    paths = {"50_total": [], "30_funded": []}
    for block in blocks:
        tail, fee = next(cohorts(block, evaluation, len(block)))
        idx = dates.index(tail[0].date) if tail else len(dates)
        n = cfg["funded_horizon"]
        if len(overlay[idx:idx + n]) != n:
            raise ValueError("Fixed-funded comparison requires a complete follow-up for each start")
        paths["50_total"].append((overlay[idx:idx + len(tail)], fee))
        paths["30_funded"].append((overlay[idx:idx + n], fee))
    policies = {"baseline": cfg["baseline"], **{k: cfg["baseline"] | v for k, v in cfg["variants"].items()}}
    details, summary = [], []
    for horizon, starts in paths.items():
        for label, policy in policies.items():
            for extra in (0, 10, 25):
                key = dict(horizon=horizon, policy=label, extra=extra)
                outcomes = [evaluate(apply_filter(p, policy, ranges), fee, rule, policy, extra)
                            for p, fee in starts]
                details.extend(key | dict(block=i, funding_start=p[0].date, last_available=p[-1].date) | r
                               for i, ((p, _), r) in enumerate(zip(starts, outcomes, strict=True), 1))
                count = len(outcomes)
                second = sum(r["requests"] >= 2 for r in outcomes)
                summary.append(key | dict(starts=count, first=sum(r["requests"] > 0 for r in outcomes),
                                          second=second, second_pct=100 * second / count,
                                          recovered=sum(r["net"] > 0 for r in outcomes),
                                          breached=sum(r["ended"] == "drawdown" for r in outcomes),
                                          mean_cash=round(mean(r["cash"] for r in outcomes), 2),
                                          mean_net=round(mean(r["net"] for r in outcomes), 2)))
    OUT.mkdir(exist_ok=True)
    write_csv(OUT / "policies.csv", summary)
    write_csv(OUT / "blocks.csv", details)
    dashboard(summary)
    tracked_inputs = [CONFIG, ACQ_CONFIG, PAYOUT_CONFIG, RAW, panel_file,
                      Path("tools/jj_funded_payout.py"), Path("tools/jj_topstep_survival.py")]
    (OUT / "manifest.json").write_text(json.dumps({p.as_posix(): digest(p) for p in tracked_inputs},
                                                indent=2) + "\n", encoding="utf-8")
    with (OUT.parent / "trial_registry.jsonl").open("a", encoding="utf-8") as f:
        for r in summary:
            f.write(json.dumps(dict(study=OUT.name, sample="all_dev", **r)) + "\n")


if __name__ == "__main__":
    main()
