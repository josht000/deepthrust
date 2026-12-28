"""Offline cash-flow replay. All balances are relative to funded start, in USD."""

import argparse
import csv
import hashlib
import json
from collections import Counter
from dataclasses import dataclass
from math import floor, log1p
from pathlib import Path
from statistics import mean, median

import yaml

from jj_firm_funding import OUT as ACQUISITION, read_path, replay

OUT = Path("results/jj_funded_payout")
CONFIG = Path("configs/jj_funded_payout.yaml")
ACQ_CONFIG = Path("configs/jj_firm_funding.yaml")
CORE = Path("results/jj_vwap/partition.csv")


@dataclass
class Cycle:
    profit: float = 0
    best: float = 0
    active: int = 0
    qualified: int = 0
    gross_wins: float = 0
    short_wins: float = 0
    short_count: int = 0

    def record(self, net, hold, threshold):
        self.profit += net
        self.best = max(self.best, net)
        self.active += 1
        self.qualified += net >= threshold
        self.gross_wins += max(0, net)
        if hold == 0:
            self.short_count += 1
            self.short_wins += max(0, net)


def request_amount(rule, policy, balance, loss_floor, cycle, count):
    days = rule.get("days", 0) if count else rule.get("first_days", rule.get("days", 0))
    if (cycle.qualified if "qualify" in rule else cycle.active) < days:
        return 0
    if balance < rule.get("request_balance", 0) or cycle.profit < rule.get("cycle_min", 0):
        return 0
    if count and cycle.profit < rule.get("new_profit", 0):
        return 0
    if "best" in rule and cycle.best > cycle.profit * rule["best"] + 1e-8:
        return 0
    if cycle.short_wins and cycle.short_wins >= cycle.gross_wins * rule.get("subminute_share", 2):
        return 0
    if cycle.active - cycle.short_count < cycle.active * rule.get("long_count_share", 0):
        return 0
    cap = rule["caps"][min(count, len(rule["caps"]) - 1)]
    floor_after = max(loss_floor, rule.get("first_lock", loss_floor))
    amount = min(cap, balance * rule.get("fraction", 1), balance - rule.get("buffer", 0),
                 balance - floor_after - max(policy["reserve"], 0.01))
    if "new_profit_fraction" in rule:
        amount = min(amount, cycle.profit / rule["new_profit_fraction"])
    inc = rule.get("increment", 0.01)
    amount = round(floor((amount + 1e-8) / inc) * inc, 2)
    if amount < rule["minimum"] or cycle.best > amount * rule.get("request_best", float("inf")):
        return 0
    return amount


def scaled_pnl(value, units, extra):
    # Remove embedded $4 NQ round trip, then apply $4/mini and $1.50/micro.
    minis, micros = divmod(units, 10)
    return (value + 4 - extra) * units / 10 - (4 * minis + 1.50 * micros)


def funded(path, rule, policy, extra=0, *, trace=None):
    balance = cash = 0
    dd = rule.get("dd", 2000)
    loss_floor = -dd
    lock = rule.get("lock", 0)
    cycle = Cycle()
    count = idle_sessions = 0
    first = last_trade = last_paid = paused = None
    monthly = Counter()
    status = "open"
    for i, day in enumerate(path, 1):
        day_extra = extra(day.date) if callable(extra) else extra
        if last_trade is None:
            last_trade = day.date
        gap = (day.date - last_trade).days
        if gap > rule.get("inactivity", 999):
            status = "inactive"
            break
        units = min(policy["units"], rule.get("limit", policy["units"]))
        if balance - loss_floor < policy.get("micro_below", 0):
            units = min(units, policy["micro_units"])
        if "scaling" in rule:
            units = min(units, max(n for threshold, n in rule["scaling"]
                                   if balance >= threshold or threshold == 0))
        if policy["risk_fraction"]:
            # Use the bracket loss plus costs and a two-tick reserve, not the day's realized low.
            risk_budget = (balance - loss_floor) * policy["risk_fraction"]
            units = min(units, max(0, int(risk_budget // ((460 + day_extra) / 10 + 1.5))))
        taken = day.traded and units and (paused is None or (day.date - paused).days > 1)
        month = (day.date.year, day.date.month)

        def eligible():
            if monthly[month] >= rule.get("monthly_max", 999):
                return 0
            if last_paid and (day.date - last_paid).days < rule.get("calendar_wait", 0):
                return 0
            return request_amount(rule, policy, balance, loss_floor, cycle, count)

        # DayTraders counts only prior completed qualifying days on a request date.
        amount = eligible() if rule.get("no_request_day_credit") else 0
        if taken:
            last_trade = day.date
            idle_sessions = 0
            low, net = (scaled_pnl(value, units, day_extra) for value in (day.low, day.net))
            if trace is not None:
                trace.append(dict(event="trade", session=i, date=day.date, units=units,
                                  cushion=balance - loss_floor))
            dll = rule.get("dll", float("inf"))
            if low <= -dll:
                if rule.get("hard_dll"):
                    status = "dll"
                    break
                low = net = -dll - 0.5 * units
                if rule.get("pause_hours"):
                    paused = day.date
            if (not rule.get("close_only") and balance + low <= loss_floor) or balance + net <= loss_floor:
                status = "drawdown"
                break
            balance += net
            loss_floor = max(loss_floor, min(balance - dd, lock))
            cycle.record(net, day.hold, rule.get("qualify", float("inf")))
        else:
            idle_sessions += 1
            if gap >= rule.get("inactivity", 999) or idle_sessions >= rule.get("inactivity_sessions", 999):
                status = "inactive"
                break
        if not rule.get("no_request_day_credit"):
            amount = eligible()
        elif amount:
            # The subsequent trade must not make the previously eligible request unsafe.
            amount = min(amount, eligible())
        if amount:
            balance -= amount
            loss_floor = max(loss_floor, rule.get("first_lock", loss_floor))
            paid = round(amount * rule["split"], 2)
            cash += paid
            if trace is not None:
                trace.append(dict(event="payout", session=i, date=day.date, gross=amount,
                                  cash=paid, cushion=balance - loss_floor))
            first = i if first is None else first
            last_paid = day.date
            monthly[month] += 1
            count += 1
            cycle = Cycle()
            if count >= rule.get("stop_after", 999):
                status = "sim_limit"
                break
    if trace is not None:
        trace.append(dict(event=status, session=i if path else 0,
                          cushion=balance - loss_floor, qualifying=cycle.qualified, balance=balance))
    return cash, count, first, status


def cohorts(days, evaluation, horizon):
    for start in range(len(days) - horizon + 1):
        window = days[start:start + horizon]
        offset, fee = 0, evaluation["fee"]
        while offset + 10 < horizon:
            outcome, used, _ = replay(window[offset:offset + 10], evaluation)
            offset += used
            if outcome == "pass":
                yield window[offset:], fee + evaluation["activation"]
                break
            if offset + 10 >= horizon:
                yield (), fee
                break
            fee += evaluation.get("reset", evaluation["fee"]) if outcome == "breach" else evaluation["fee"]
        else:
            yield (), fee


def score(paths, rule, policy, extra):
    outcomes = [(fee, bool(path), *funded(path, rule, policy, extra)) for path, fee in paths]
    first = [first for _, _, _, _, first, _ in outcomes if first is not None]
    n = len(outcomes)
    net = [round(cash - fee, 2) for fee, _, cash, _, _, _ in outcomes]
    funded_count = sum(hit for _, hit, *_ in outcomes)
    return dict(starts=n, funded=funded_count, paid=len(first),
                paid_given_funded_pct=round(100 * len(first) / funded_count, 2) if funded_count else None,
                profitable=sum(cash > 0 for cash in net),
                mean_fees=round(mean(r[0] for r in outcomes), 2),
                mean_cash=round(mean(r[2] for r in outcomes), 2),
                mean_net=round(mean(net), 2), median_net=round(median(net), 2),
                requests=sum(r[3] for r in outcomes),
                first_funded_sessions=median(first) if first else None,
                closed=sum(r[-1] in {"dll", "drawdown", "inactive"} for r in outcomes),
                sim_limit=sum(r[-1] == "sim_limit" for r in outcomes))


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def roster():
    with (ACQUISITION / "funding_comparison.csv").open(encoding="utf-8", newline="") as f:
        rows = [r for r in csv.DictReader(f) if r["horizon"] == "10" and r["expected_cost_usd"]]
    distinct = {}
    for row in sorted(rows, key=lambda r: float(r["expected_cost_usd"])):
        distinct.setdefault(int(row["row"]), row)
    return dict(list(distinct.items())[:10])


def write_csv(path, rows):
    with path.open("w", encoding="utf-8", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(rows[0]))
        writer.writeheader()
        writer.writerows(rows)


def write_chart(days):
    with (ACQUISITION / "daily_path.csv").open(encoding="utf-8", newline="") as f:
        benchmark = [float(r["benchmark_log"]) for r in csv.DictReader(f)]
    series = [[0.], [0.]]
    for day, mark in zip(days, benchmark, strict=True):
        series[0].append(series[0][-1] + log1p(day.net / 50000))
        series[1].append(series[1][-1] + mark)
    lo, hi = min(map(min, series)), max(map(max, series))
    x = lambda i: 35 + (i * 670 / len(days))
    y = lambda v: 218 - (v - lo) * 166 / (hi - lo)
    colors = ("#15766a", "#8a4b20")
    chart = ['<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 740 250" role="img">',
             '<title>Frozen signal and NQ window benchmark cumulative log returns</title>',
             '<rect width="740" height="250" fill="#f8f6ef"/>',
             '<text x="35" y="24" font-family="sans-serif" font-size="13">'
             'Frozen signal on $50K (green) vs. NQ 08:30-11:00 window (brown)</text>',
             f'<path d="M35 {y(0):.2f} H705" stroke="#aaa"/>']
    for values, color in zip(series, colors, strict=True):
        points = " ".join(f"{x(i):.2f},{y(value):.2f}" for i, value in enumerate(values))
        chart.append(f'<polyline points="{points}" fill="none" stroke="{color}" stroke-width="2"/>')
    chart.append(f'<text x="35" y="242" font-family="sans-serif" font-size="12">'
                 f'{days[0].date} to {days[-1].date} | cumulative log-return range '
                 f'{100 * lo:.1f}% to {100 * hi:.1f}%</text></svg>')
    (OUT / "cumulative_log_returns.svg").write_text("\n".join(chart) + "\n", encoding="utf-8")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("phase", choices=("dev", "report"))
    args = parser.parse_args()
    OUT.mkdir(parents=True, exist_ok=True)
    cfg = yaml.safe_load(CONFIG.read_text(encoding="utf-8"))
    evaluations = {r["name"]: r for r in yaml.safe_load(ACQ_CONFIG.read_text(encoding="utf-8"))["plans"]}
    ranks = roster()
    rules = cfg["plans"]
    assert set(ranks) == {r["row"] for r in rules}
    baseline = cfg["baseline"]
    policies = {"baseline": baseline, **{k: baseline | v for k, v in cfg["variants"].items()}}
    by_label = {r["label"]: r for r in rules}
    days = read_path()
    assert len(days) == 258 and sum(d.traded for d in days) == 197
    dev = [d for d in days if d.date <= cfg["split"]]
    test = [d for d in days if d.date > cfg["split"]]
    horizon = cfg["horizon"]
    manifest = {p.as_posix(): digest(p) for p in (CONFIG, ACQ_CONFIG, CORE,
                                                ACQUISITION / "daily_path.csv",
                                                ACQUISITION / "funding_comparison.csv",
                                                Path("tools/jj_firm_funding.py"),
                                                Path("tools/jj_funded_payout.py"))}
    selection_path = OUT / "selection.json"
    if args.phase == "dev":
        if (OUT / "comparison.csv").exists():
            raise SystemExit("Later historical results already opened; use a fresh study output to retune.")
        candidates = []
        for rule in rules:
            paths = list(cohorts(dev, evaluations[ranks[rule["row"]]["name"]], horizon))
            for name, policy in policies.items():
                candidates.append(dict(label=rule["label"], row=rule["row"], policy=name,
                                       **score(paths, rule, policy, 0)))
        picks = {}
        for row in candidates:
            prior = picks.get(row["row"])
            if prior is None or row["mean_net"] > prior["mean_net"]:
                picks[row["row"]] = row
        selection_path.write_text(json.dumps(dict(manifest=manifest, picks=list(picks.values())),
                                             indent=2) + "\n", encoding="utf-8")
        write_csv(OUT / "variants_comparison.csv", candidates)
        with (OUT.parent / "trial_registry.jsonl").open("a", encoding="utf-8") as f:
            for r in candidates:
                f.write(json.dumps(dict(study=OUT.name, sample="dev", config_sha256=manifest[CONFIG.as_posix()],
                                    **r)) + "\n")
        print(f"Froze {len(picks)} DEV choices from {len(candidates)} policy/plan trials")
        return

    selection = json.loads(selection_path.read_text(encoding="utf-8"))
    if selection["manifest"] != manifest:
        raise SystemExit("Inputs or code changed since DEV selection")
    rows = []
    for pick in selection["picks"]:
        idx = pick["row"]
        first_rule = next(r for r in rules if r["row"] == idx)
        for kind, rule, name in (("baseline", first_rule, "baseline"),
                                 ("selected", by_label[pick["label"]], pick["policy"])):
            for sample, partition in (("DEV", dev), ("later_historical", test)):
                paths = list(cohorts(partition, evaluations[ranks[idx]["name"]], horizon))
                for extra in ((0, 10, 25) if sample == "later_historical" else (0,)):
                    rows.append(dict(row=idx, label=rule["label"], kind=kind, policy=name,
                                     sample=sample, extra_per_mini=extra,
                                     status=rule.get("provisional", ""),
                                     acquisition_rank_cost=ranks[idx]["expected_cost_usd"],
                                     **score(paths, rule, policies[name], extra)))
    write_csv(OUT / "comparison.csv", rows)
    with CORE.open(encoding="utf-8", newline="") as f:
        core = [r for r in csv.DictReader(f) if r["id"] == "3109" and r["sample"] != "full"]
    write_csv(OUT / "signal_partition.csv", core)
    write_chart(days)
    print(f"Wrote {len(rows)} payout comparisons")


if __name__ == "__main__":
    main()
