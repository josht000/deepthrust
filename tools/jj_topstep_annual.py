"""One-account-at-a-time Topstep XFA calendar-year replay."""

from collections import Counter
from datetime import timedelta
import json

import matplotlib.pyplot as plt
import pandas as pd
import yaml

from jj_firm_funding import Day, read_path, replay
from jj_funded_payout import ACQ_CONFIG, CONFIG as FUNDED_CONFIG, digest, funded, write_csv
from jj_indicator_report import partition, plot

CONFIG = ACQ_CONFIG.with_name("jj_topstep_annual.yaml")
OUT = ACQ_CONFIG.parent.parent / "results/jj_topstep_annual"


def simulate(days, paths, evaluation, rule, budget, extra):
    events, accounts = [], []
    fees = cash = i = credits = combine = 0
    due = None
    counts = Counter()
    stage = "idle"
    policy = dict(units=10, reserve=0, risk_fraction=0)
    month = timedelta(days=30)

    def event(date, name, amount=0):
        counts[name] += 1
        events.append(dict(date=date, event=name, combine=combine, amount=amount,
                           cumulative_cash=round(cash - fees, 2)))

    def charge(date, name, amount):
        nonlocal fees, stage
        if fees + amount > budget:
            stage = "budget_stop"
            event(date, stage)
            return False
        fees += amount
        event(date, name, -amount)
        return True

    while i < len(days):
        start = days[i].date
        if due is None:
            combine += 1
            if not charge(start, "purchase", evaluation["fee"]):
                break
            due = start + month
        else:
            # Early rebills process before that day's reset and trading session.
            if due <= start:
                if not charge(due, "renewal", evaluation["fee"]):
                    break
                credits += 1
                due += month
            if credits:
                credits -= 1
                event(start, "credit_reset")
            elif not charge(start, "paid_reset", evaluation.get("reset", evaluation["fee"])):
                break
            due = start + month
        stage = "evaluation"
        outcome, used, _ = replay(days[i:], evaluation)
        if used <= 0:
            raise ValueError("Evaluation replay must consume at least one day")
        for day in days[i:i + used]:
            if due <= day.date:
                if not charge(due, "renewal", evaluation["fee"]):
                    break
                credits += 1
                due += month
            counts["evaluation_sessions"] += 1
        if stage == "budget_stop":
            break
        i += used
        end = days[i - 1].date
        if outcome == "breach":
            event(end, "evaluation_breach")
            continue
        if outcome != "pass":
            break
        due = None
        if evaluation["activation"] and not charge(end, "activation", evaluation["activation"]):
            break
        event(end, "funded")
        stage = "funded"
        trace = []
        net, requests, _, status = funded(paths[i:], rule, policy, extra, trace=trace)
        terminal = trace[-1]
        n = terminal["session"]
        breached = status in {"drawdown", "dll", "inactive"}
        payouts = [e for e in trace if e["event"] == "payout"]
        for j, item in enumerate(payouts):
            cash += item["cash"]
            event(item["date"], "repeat_payout" if j else "first_payout", item["cash"])
        i += n
        counts["funded_sessions"] += n
        if breached:
            event(days[i - 1].date, "funded_breach")
            counts["breach_after_payout" if requests else "breach_before_payout"] += 1
            stage = "idle"
        accounts.append(dict(account=combine, passed=end, last_date=days[i - 1].date,
                             sessions=n, withdrawals=requests, cash=round(net, 2),
                             repeat_cash=round(sum(e["cash"] for e in payouts[1:]), 2),
                             status=status, year_end_balance=terminal["balance"] if status == "open" else 0))
        if not breached:
            break
    # Billing can run after the last market session through Dec 31.
    end_of_year = days[-1].date.replace(month=12, day=31)
    if stage == "evaluation" and due <= end_of_year:
        charge(due, "renewal", evaluation["fee"])
    values = [0.] + [e["cumulative_cash"] for e in events]
    peak = worst_dd = 0.
    for value in values:
        peak = max(peak, value)
        worst_dd = max(worst_dd, peak - value)
    result = dict(purchases=counts["purchase"], paid_resets=counts["paid_reset"],
                  renewals=counts["renewal"], credit_resets=counts["credit_reset"],
                  funded=counts["funded"], first=counts["first_payout"], repeat=counts["repeat_payout"],
                  repeat_accounts=sum(a["withdrawals"] >= 2 for a in accounts),
                  repeat_cash=round(sum(a["repeat_cash"] for a in accounts), 2),
                  breach_before=counts["breach_before_payout"], breach_after=counts["breach_after_payout"],
                  eval_sessions=counts["evaluation_sessions"], funded_sessions=counts["funded_sessions"],
                  net=round(cash - fees, 2), fees=fees, cash=round(cash, 2), worst_cash_dd=round(worst_dd, 2),
                  year_end_balance=round(sum(a["year_end_balance"] for a in accounts), 2), stage=stage)
    return result, accounts, events


def charts(rows, events, compare):
    fig, axes = plt.subplots(2, 1, figsize=(11, 7), layout="constrained")
    marks = {"purchase": "v", "first_payout": "o", "repeat_payout": "*", "funded_breach": "x"}
    for ax, cost in zip(axes, (0, 25), strict=True):
        for name in compare:
            e = [r for r in events if r["variant"] == name and r["extra"] == cost]
            line, = ax.step([e[0]["date"].replace(month=1, day=1)] + [r["date"] for r in e]
                            + [e[-1]["date"].replace(month=12, day=31)],
                            [0] + [r["cumulative_cash"] for r in e] + [e[-1]["cumulative_cash"]],
                            where="post", label=name)
            for kind, marker in marks.items():
                subset = [r for r in e if r["event"] == kind]
                ax.scatter([r["date"] for r in subset], [r["cumulative_cash"] for r in subset],
                           color=line.get_color(), marker=marker, s=24)
        ax.axhline(0, color="gray", lw=.6)
        ax.set_ylabel("Cash after fees ($)")
        ax.set_title(f"+${cost} per funded NQ-equivalent round trip")
    axes[0].legend(loc="best", fontsize=8)
    fig.suptitle("2026 cash path | triangle purchase · circle first · star repeat · cross breach")
    fig.savefig(OUT / "annual_cash.svg")
    plt.close(fig)
    fig, (a, b) = plt.subplots(1, 2, figsize=(12, 7), layout="constrained")
    base = [r for r in rows if r["extra"] == 0]
    stress = {r["variant"]: r for r in rows if r["extra"] == 25}
    labels = [r["variant"] for r in base]
    for ax, key, title in ((a, "net", "Annual net cash ($)"), (b, "repeat_accounts", "Accounts with ≥2 payouts")):
        ys = range(len(labels))
        ax.barh([i - .18 for i in ys], [r[key] for r in base], .35, label="Base", color="#16796c")
        ax.barh([i + .18 for i in ys], [stress[n][key] for n in labels], .35, label="+$25", color="#aa642b")
        ax.set_yticks(list(ys), labels if ax is a else [""] * len(labels))
        ax.invert_yaxis()
        ax.set_title(title)
        ax.axvline(0, color="gray", lw=.6)
    a.legend()
    fig.savefig(OUT / "grid.svg")
    plt.close(fig)


def main():
    load = lambda p: yaml.safe_load(p.read_text(encoding="utf-8"))
    cfg = load(CONFIG)
    evaluation = next(r for r in load(ACQ_CONFIG)["plans"] if r["name"] == "Topstep No Activation Fee")
    rule = next(r for r in load(FUNDED_CONFIG)["plans"] if r["label"] == "Topstep XFA Standard")
    days = [d for d in read_path() if d.date.year == cfg["year"]]
    variants = {"baseline": cfg["baseline"], **cfg["variants"]}
    panel = pd.read_csv(OUT / "daily_paths.csv", float_precision="round_trip")
    panel = panel[panel.date.str.startswith(str(cfg["year"]))]
    rows, accounts, events = [], [], []
    for name, params in variants.items():
        p = panel[panel.variant.eq(name)]
        if p.date.tolist() != [str(d.date) for d in days]:
            raise ValueError(f"Session mismatch for {name}")
        path = [Day(d.date, r.traded, r.net, r.peak, r.low,
                    int(r.entry_minute) if r.traded else None, int(r.hold_bars) if r.traded else 0)
                for d, r in zip(days, p.itertuples(), strict=True)]
        for extra in cfg["extra_costs"]:
            s, a, e = simulate(days, path, evaluation, rule, cfg["fee_budget"], extra)
            labels = dict(variant=name, kind=params["kind"], extra=extra)
            rows.append(labels | s)
            accounts.extend(labels | r for r in a)
            events.extend(labels | r for r in e)
    for fname, data in (("variants_comparison.csv", rows), ("accounts.csv", accounts), ("cash_events.csv", events)):
        write_csv(OUT / fname, data)
    stress = {r["variant"]: r for r in rows if r["extra"] == 25}
    def rank(r):
        stressed = stress[r["variant"]]
        return (stressed["net"] >= stress["baseline"]["net"], r["repeat_accounts"],
                stressed["repeat_accounts"], stressed["net"], r["net"])
    candidates = sorted((r for r in rows if r["extra"] == 0), key=rank, reverse=True)
    write_csv(OUT / "ranking.csv", [r | dict(stressed_net=stress[r["variant"]]["net"],
                                           passes_cash_guardrail=rank(r)[0]) for r in candidates])
    compare = list(dict.fromkeys(["baseline"] + [next(r["variant"] for r in candidates if r["kind"] == k)
                                                for k in ("retest", "swing", "partial")]))
    charts(rows, events, compare)
    dates = [str(d.date) for d in days]
    signals = panel.loc[panel.traded]
    metrics = partition(signals, "variant", len(variants), [("dev", dates)]).set_index("variant")
    for name in variants.keys() - set(metrics.index):
        metrics.loc[name] = dict(trades=0, evidence="insufficient evidence", sample="dev",
                                 sample_start=dates[0], sample_end=dates[-1])
    metrics.reindex(variants).round(4).to_csv(OUT / "partition.csv")
    panel.loc[panel.variant.eq("baseline"), ["date", "benchmark_log"]].rename(
        columns={"benchmark_log": "log_return"}).to_csv(OUT / "benchmark.csv", index=False)
    plot(OUT, signals, dates, {"Fixed bracket": "baseline", "Top ranked": candidates[0]["variant"]}, index="variant")
    sources = [CONFIG, ACQ_CONFIG, FUNDED_CONFIG, OUT / "daily_paths.csv",
               OUT.parent / "jj_firm_funding/daily_path.csv", OUT.parent / "jj_eval/databento/global/nq.json"]
    (OUT / "manifest.json").write_text(json.dumps({p.as_posix(): digest(p) for p in sources},
                                                 indent=2) + "\n", encoding="utf-8")
    with (OUT.parent / "trial_registry.jsonl").open("a", encoding="utf-8") as f:
        for r in rows:
            f.write(json.dumps(dict(study=OUT.name, sample="dev", config_sha256=digest(CONFIG), **r)) + "\n")


if __name__ == "__main__":
    main()
