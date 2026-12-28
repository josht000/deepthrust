"""Apply the $50K account gates to the frozen JJ VWAP path, offline."""

import csv
from dataclasses import dataclass
from datetime import date
from pathlib import Path
from statistics import median

import yaml

OUT = Path("results/jj_firm_funding")
VWAP = Path("results/jj_vwap")
CONFIG = Path("configs/jj_firm_funding.yaml")


@dataclass(frozen=True)
class Day:
    date: date
    traded: bool
    net: float
    peak: float
    low: float
    entry: int | None = None
    hold: int = 0


def replay(path, rule):
    """Return outcome and sessions used. Zero-based P&L; one NQ per session."""
    dd = rule.get("dd", 2000)
    cap = rule.get("lock", 0)
    cap = float("inf") if cap is None else cap
    mode = rule.get("mode", "eod")
    dll = rule.get("dll", float("inf"))
    hard_after = 1 if rule.get("hard_dll") else rule.get("dll_hard_after", float("inf"))
    target = rule.get("target", 3000)
    best = rule.get("best", 100)
    expiry = rule.get("expiry", float("inf"))
    inactivity = rule.get("inactivity", float("inf"))
    balance, floor = 0, -dd
    active = qualifying = dll_hits = long_trades = 0
    long_net = 0
    positive = []
    if not path:
        return "timeout", 0, 0
    first = last = path[0].date
    for i, day in enumerate(path, 1):
        if (day.date - first).days >= expiry:
            return "expired", i - 1, dll_hits
        if (day.date - last).days > inactivity or (
            not day.traded and (day.date - last).days >= inactivity
        ):
            return "breach", i, dll_hits
        if not day.traded:
            continue
        last = day.date
        active += 1
        if mode == "intraday":
            floor = max(floor, min(balance + day.peak - dd, cap))
        hit_dll = day.low <= -dll
        if hit_dll:
            dll_hits += 1
        # A tighter soft guard closes the trade before its recorded later adverse excursion.
        low = -dll - 5 if hit_dll and dll_hits < hard_after else day.low
        if not rule.get("close_only") and balance + low <= floor:
            return "breach", i, dll_hits
        net = day.net
        if hit_dll:
            if dll_hits >= hard_after:
                return "breach", i, dll_hits
            # One-minute path cannot pin a liquidation fill; use threshold less one NQ tick.
            net = -dll - 5
        balance += net
        if balance <= floor:
            return "breach", i, dll_hits
        if mode != "static":
            floor = max(floor, min(balance - dd, cap))
        if net >= rule.get("qualify", float("inf")):
            qualifying += 1
        if net > 0:
            positive.append(net)
        if day.hold > 1:
            long_trades += 1
            long_net += net
        if balance < target or (
            qualifying if "qualify" in rule else active
        ) < rule.get("days", 1):
            continue
        highest = max(positive, default=0)
        if rule.get("best_three"):
            top = sorted(positive, reverse=True)
            if len(top) < 4 or sum(top[1:4]) * 100 < 80 * highest:
                continue
        denominator = sum(positive) if rule.get("gross_best") else balance
        if highest * 100 > best * denominator:
            continue
        share = rule.get("min_hold_share", 0)
        if share and (long_trades * 100 < share * active or long_net * 100 < share * balance):
            continue
        return "pass", i, dll_hits
    return "timeout", len(path), dll_hits


def simulate(days, plan, horizon):
    starts = len(days) + 1 - horizon
    passes, breaches, transition_count, dll_hits = [], 0, 0, 0
    for i in range(starts):
        window = days[i:i + horizon]
        outcome, n, hits = replay(window, plan)
        dll_hits += hits
        if outcome == "pass" and "second" in plan:
            transition_count += 1
            outcome, more, hits = replay(window[n:], plan["second"])
            n += more
            dll_hits += hits
            if outcome == "breach":
                # Stage two cannot use an evaluation reset.
                outcome = "restart"
        if outcome == "pass":
            passes.append(n)
        elif outcome == "breach":
            breaches += 1
    p = len(passes)
    restart = starts - p - breaches
    fee, activation = plan.get("fee"), plan.get("activation")
    cost = None
    if p and fee is not None and activation is not None:
        cost = (fee + activation + (breaches * plan.get("reset", fee) + restart * fee
                                    + transition_count * plan.get("transition_fee", 0)) / p)
    return {
        "starts": starts, "passes": p, "reset_failures": breaches, "other_restarts": restart,
        "transitions": transition_count, "dll_hits_across_attempts": dll_hits,
        "funding_pct": round(100 * p / starts, 4),
        "expected_cost_usd": round(cost, 2) if cost is not None else None,
        "median_sessions": median(passes) if p else None,
    }


def read_path():
    with (OUT / "daily_path.csv").open(newline="") as file:
        return [
            Day(date.fromisoformat(r["date"]), r["traded"] == "true", float(r["net"]),
                float(r["peak"]), float(r["low"]), int(r["entry_minute"]) if r["entry_minute"]
                else None, int(r["hold_bars"] or 0))
            for r in csv.DictReader(file)
        ]


def results(days, plans):
    for horizon in (10, 20):
        for plan in plans:
            row = {key: plan[key] for key in ("row", "name")}
            row.update(horizon=horizon, note=plan.get("blocked", plan.get("note", "")))
            if "blocked" not in plan:
                row.update(simulate(days, plan, horizon))
            yield row


def write_report(rows):
    def fmt(row):
        if "passes" not in row:
            return "Not modeled", "—"
        p = f"{row['funding_pct']:.2f}% ({row['passes']}/{row['starts']})"
        cost = row["expected_cost_usd"]
        return p, f"${cost:,.2f}" if cost is not None else (
            "No estimate (0 passes)" if not row["passes"] else "Price unverified"
        )

    lines = [
        "# Cost to first funded account: JJ NQ VWAP",
        "",
        "Frozen variant 3109: one NQ, 08:30–11:00 ET BOS reversion, 75% outward body, "
        "rolling 60-minute VWAP distance strictly above **15 points (60 ticks)**, "
        "90-tick stop and 270-tick target. Funded means first simulated funded account "
        "unless the row explicitly says Live; not first payout.",
        "",
        "| # | $50K plan | Funded by 10 sessions | Expected cost | Funded by 20 sessions | Expected cost |",
        "|--:|---|---:|---:|---:|---:|",
    ]
    for a, b in zip(rows[:len(rows)//2], rows[len(rows)//2:], strict=True):
        a_pct, a_cost = fmt(a)
        b_pct, b_cost = fmt(b)
        lines.append(f"| {a['row']} | {a['name']} | {a_pct} | {a_cost} | {b_pct} | {b_cost} |")
    lines += ["", "## How to read the numbers", "",
              "- A fresh evaluation starts on every eligible session. The 10- and 20-session "
              "cohorts overlap heavily. These are historical pass frequencies on a previously "
              "searched year, not independent estimates of anyone's future funding odds.",
              "- Standard list prices, no promotions. Restart on breach or when the horizon "
              "ends. Cost = first fee + activation + (breaches × reset fee + other restarts × "
              "purchase fee + all phase-transition fees) ÷ passes. A new purchase substitutes for "
              "a reset when the reset price is unknown or doesn't renew access under this policy. "
              "Zero passes gives no finite empirical cost. No tax, first-withdrawal fees, refunds "
              "or post-funding costs. This is a fixed-horizon restart budget, not an optimal "
              "billing strategy or a lifetime probability.",
              "- Ten sessions reproduces the original comparison. Twenty is a sensitivity check, "
              "not a common firm deadline. Plans with a published 30-day expiry also stop at "
              "that calendar boundary. For the 20-session cost, use the same restart formula; "
              "a reset that retains a billing anniversary can trigger an extra rebill in practice. "
              "The longest single windows here span 14 and 28 calendar days, respectively. "
              "No unlimited-duration estimates are implied.",
              "- Drawdown and applicable DLL are checked using one-minute trade excursions. "
              "Intraday trailing uses conservative peak-before-trough ordering. Soft DLL closes "
              "at threshold less one tick if triggered; real liquidation prices vary. The worst "
              "modeled trade excursion was -$459, so none of the configured daily loss limits "
              "triggered. TradeDay's NQ release windows end by 08:32 ET and Topstep's by 08:35 "
              "ET, or occur after 11:00; earliest frozen entry was 08:36. Discretionary review, "
              "firm-specific commissions, account eligibility, KYC and automation permissions "
              "are not simulated. Approximate rows and pricing assumptions are listed here "
              "rather than assuming all firms share one rulebook.",
              "", "## Source and plan notes", "",
              "Base sources are the rule and price links in [the firm inventory]"
              "(../../docs/futures_prop_firms.md). Overrides come from the sources linked there "
              "and the supplemental sources listed in the inventory.",
              ""]
    for row in rows[:len(rows)//2]:
        if row["note"]:
            lines.append(f"- **{row['name']}:** {row['note']}")
    lines += ["", "## Frozen Signal Diagnostics", "",
              "Unchanged from the original VWAP replay. The historical check is the original "
              "TEST slice; the full year had already influenced selection.", "",
              "| Slice | Trades | Win % | Sharpe | PF | Trend (pts) | Random (pts) | "
              "Bias (pts) | Skill (pts) | Skill % |",
              "|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|"]
    with (VWAP / "partition.csv").open(newline="") as file:
        for row in csv.DictReader(file):
            if row["id"] != "3109" or row["sample"] == "full":
                continue
            values = [row[k] for k in ("sample", "trades", "win_pct", "sharpe",
                                       "profit_factor", "trend", "random_pick_points",
                                       "bias", "skill", "skill_pct")]
            lines.append("| " + " | ".join(values) + " |")
    lines += ["", "Sharpe exceeds 2 in both slices. The signal uses completed bars and next-open "
              "execution; existing Rust tests check future-bar invariance. The large historical "
              "check result is not independent corroboration after full-period selection. "
              "See the [original benchmark chart](../jj_vwap/cumulative_log_returns.svg).",
              "", "[CSV](funding_comparison.csv) · [Rule config]"
              "(../../configs/jj_firm_funding.yaml) · [Reproduction]"
              "(../../docs/futures_prop_firms.md#table-3-jj-vwap-funding-replay)", ""]
    (OUT / "summary.md").write_text("\n".join(lines), encoding="utf-8")


def main():
    plans = yaml.safe_load(CONFIG.read_text(encoding="utf-8"))["plans"]
    days = read_path()
    if {p["row"] for p in plans} != set(range(1, 34)):
        raise ValueError("Missing firm inventory row")
    if len(days) != 258 or sum(d.traded for d in days) != 197 or any(
        a.date >= b.date for a, b in zip(days, days[1:])
    ):
        raise ValueError("Unexpected frozen VWAP session cohort")
    if any(d.entry is not None and d.entry <= 5 for d in days):
        raise ValueError("Recheck Topstep and TradeDay news blackouts before using this path")
    rows = list(results(days, plans))
    fields = list(dict.fromkeys(k for row in rows for k in row))
    with (OUT / "funding_comparison.csv").open("w", newline="", encoding="utf-8") as file:
        writer = csv.DictWriter(file, fields)
        writer.writeheader()
        writer.writerows(rows)
    write_report(rows)
    print(f"Replayed {len(days)} sessions for {len(plans)} plan rows at two horizons.")


if __name__ == "__main__":
    main()
