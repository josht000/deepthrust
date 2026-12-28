"""Separate Topstep cash mechanics, trend vetoes, and continuation substitution."""

from datetime import timedelta
from itertools import product
import json

from pandas.tseries.holiday import USFederalHolidayCalendar

from jj_funded_payout import digest
from jj_indicator_report import partition, plot
from jj_topstep_compound import (
    ACQ_CONFIG, ANNUAL, PAYOUT_CONFIG, Day, pd, plt, read_path, simulate, write_csv, yaml,
)

OUT = ANNUAL.with_name("jj_topstep_regimes")
CONFIG = ACQ_CONFIG.with_name("jj_topstep_regimes.yaml")


def settlement_delay(delay):
    holidays = set(USFederalHolidayCalendar().holidays("2026-01-01", "2028-01-01").date)

    def arrival(date):
        for _ in range(delay):
            date += timedelta(days=1)
            while date.weekday() >= 5 or date in holidays:
                date += timedelta(days=1)
        return date
    return arrival


def paths(panel, cfg):
    groups = {k: g.reset_index(drop=True) for k, g in panel.groupby("variant")}
    rev = groups["reversal"]
    for name, frame in groups.items():
        if not frame.date.equals(rev.date):
            raise ValueError(f"Unaligned signal variant: {name}")
        if name.startswith("replacement_"):
            trades = frame.traded
            if not (rev.traded[trades].all()
                    and frame.entry_minute[trades].ge(rev.entry_minute[trades] + 1).all()):
                raise ValueError(f"Replacement not strictly after original entry: {name}")
    filters = {}
    for slope, share in product(cfg["vwap_veto"]["slopes"], cfg["vwap_veto"]["persistence"]):
        filters[f"vwap_{slope}_{round(100 * share)}"] = rev.slope.gt(slope) & rev.persistence.ge(share)
    for bound in cfg["efficiency_veto"]:
        filters[f"er_{round(100 * bound)}"] = rev.efficiency.ge(bound)
    for gap in cfg["ema_veto"]:
        filters[f"ema_{gap}"] = rev.ema_gap.gt(gap) & rev.price_ema.gt(0)
    strategies = {"reversal": ("control", "", rev)}
    for name, veto in filters.items():
        off = rev.traded & veto
        sit = rev.copy()
        sit.loc[off, ["traded", "net", "peak", "low"]] = [False, 0., 0., 0.]
        strategies[name] = ("veto", "reversal", sit)
        # Compare replacements against the exact same skipped days.
        if name.startswith("vwap_"):
            for variant in cfg["variants"]:
                repl = groups[f"replacement_{variant}"]
                mixed = sit.copy()
                mixed.loc[off, mixed.columns] = repl.loc[off, mixed.columns]
                strategies[f"{name}+{variant}"] = ("hybrid", name, mixed)
    for variant in cfg["variants"]:
        strategies[variant] = ("continuation", "reversal", groups[variant])
    return strategies


def show_chart(results, trajectories):
    sample = results[(results["start"] == results["start"].min()) & results.cost.eq("volatile")]
    fig, axes = plt.subplots(3, 1, figsize=(11, 8), sharex=True, layout="constrained")
    for name in ("naive", "ach_wait", "ach_reserve", "wire_reserve"):
        rows = trajectories[name]
        for ax, key, title in zip(axes, ("active", "bankroll", "pocketed"),
                                   ("Active funded accounts", "Spendable cash ($)", "Pocketed cash ($)"), strict=True):
            ax.step(pd.to_datetime(rows.date), rows[key], where="post", label=name)
            ax.set_ylabel(title)
            ax.grid(alpha=.2)
    axes[0].legend(ncol=4, fontsize=8)
    fig.savefig(OUT / "operations.svg")
    plt.close(fig)
    sample = sample[sample.stage.ne("operations")].copy()
    fig, ax = plt.subplots(figsize=(11, 5), layout="constrained")
    for name, group in sample.groupby("family"):
        ax.scatter(group.zero_active_sessions, group.net, label=name, alpha=.75)
    baseline = sample[sample.variant.eq("reversal")].iloc[0]
    ax.axhline(baseline.net, ls="--", lw=1, color="#555", label="Reversal control")
    ax.set(xlabel="Sessions without an active funded account", ylabel="Net external cash ($)",
           title="Cash versus funded-account downtime | primary start, volatile-fill stress")
    ax.legend()
    fig.savefig(OUT / "strategy_grid.svg")
    plt.close(fig)


def main():
    load = lambda file: yaml.safe_load(file.read_text(encoding="utf-8"))
    cfg = load(CONFIG)
    evaluation = next(r for r in load(ACQ_CONFIG)["plans"] if r["name"] == "Topstep No Activation Fee")
    payout = next(r for r in load(PAYOUT_CONFIG)["plans"] if r["label"] == "Topstep XFA Standard")
    days = [d for d in read_path() if d.date.year == cfg["year"]]
    panel = pd.read_csv(OUT / "daily_paths.csv", float_precision="round_trip")
    panel = panel[panel.date.str.startswith(str(cfg["year"]))]
    strategies = paths(panel, cfg)
    rev = strategies["reversal"][2]
    original = pd.read_csv(ANNUAL / "daily_paths.csv", float_precision="round_trip")
    original = original[original.variant.eq("baseline") & original.date.isin(rev.date)]
    keys = list(original.columns.drop("variant"))
    pd.testing.assert_frame_equal(rev[keys], original[keys].reset_index(drop=True))
    if rev.date.tolist() != [str(d.date) for d in days]:
        raise ValueError("Evaluation and funded dates differ")
    high_range = dict(zip((d.date for d in days), rev.premarket_proxy, strict=True))
    costs = {"base": 0, "flat25": 25, "volatile": lambda d: 25 if high_range[d] > 90 else 10}
    outcomes, ledger, trajectories = [], [], {}

    def run(stage, name, family, parent, frame, method, use_reserve, start, cost):
        i = next(i for i, d in enumerate(days) if str(d.date) >= start)
        path = [Day(d.date, r.traded, r.net, r.peak, r.low, int(r.entry_minute) if r.traded else None,
                    int(r.hold_bars) if r.traded else 0)
                for d, r in zip(days[i:], frame.iloc[i:].itertuples(), strict=True)]
        real = method != "instant"
        rule = payout | {"inactivity": 30} if real else payout
        summary, _, events, timeline = simulate(
            days[i:], path, evaluation, rule, cfg["starting_cash"], cfg["target"], costs[cost],
            settlement=settlement_delay(cfg["settlement_delays"][method]) if real else None,
            transfer_fee=cfg["transfer_fees"].get(method, 0), reserve=cfg["reserve"] if use_reserve else None,
            monthly_purchases=5 if real else None)
        labels = dict(stage=stage, variant=name, family=family, parent=parent, start=start, cost=cost)
        outcomes.append(labels | summary)
        ledger.extend(labels | e for e in events)
        if stage == "operations" and start == cfg["start_dates"][0] and cost == "volatile":
            trajectories[name] = pd.DataFrame(timeline)

    for start, cost in product(cfg["start_dates"], costs):
        for name, method, reserve in [("naive", "instant", False)] + [
            (f"{m}_{p}", m, p == "reserve")
            for m, p in product(cfg["settlement_delays"], ("wait", "reserve"))
        ]:
            run("operations", name, "", "", rev, method, reserve, start, cost)
        for name, (family, parent, frame) in strategies.items():
            run("signals", name, family, parent, frame, "ach", True, start, cost)

    write_csv(OUT / "variants_comparison.csv", outcomes)
    write_csv(OUT / "cash_events.csv", ledger)
    results = pd.DataFrame(outcomes)
    s = results[results.stage.eq("signals")].copy()
    lookup = s.set_index(["variant", "start", "cost"]).net
    s["net_delta_vs_parent"] = [r.net - lookup[r.parent, r.start, r.cost] if r.parent else 0
                                for r in s.itertuples()]
    s.round(2).to_csv(OUT / "paired_signals.csv", index=False)
    signals = pd.concat([frame[frame.traded].assign(variant=name)
                         for name, (_, _, frame) in strategies.items()], ignore_index=True)
    metrics = partition(signals, "variant", len(strategies), [("dev", rev.date.tolist())])
    metrics.round(4).to_csv(OUT / "partition.csv", index=False)
    rev[["date", "benchmark_log"]].rename(columns={"benchmark_log": "log_return"}).to_csv(
        OUT / "benchmark.csv", index=False)
    plot(OUT, signals, rev.date.tolist(), {"Reversal": "reversal", "30-min breakout + retest": "range_30_wait_05"},
         index="variant")
    show_chart(results, trajectories)
    sources = [CONFIG, ACQ_CONFIG, PAYOUT_CONFIG, OUT / "daily_paths.csv",
               ANNUAL / "daily_paths.csv", ANNUAL.parent / "jj_firm_funding/daily_path.csv"]
    (OUT / "manifest.json").write_text(json.dumps({p.as_posix(): digest(p) for p in sources},
                                                 indent=2) + "\n", encoding="utf-8")
    with (OUT.parent / "trial_registry.jsonl").open("a", encoding="utf-8") as log:
        for row in outcomes:
            log.write(json.dumps(dict(study=OUT.name, sample="dev", **row), default=str) + "\n")


if __name__ == "__main__":
    main()
