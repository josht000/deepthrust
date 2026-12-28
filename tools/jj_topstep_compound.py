"""Reinvest Topstep payouts on one common historical tape, without leverage on fees."""

from collections import Counter, defaultdict
from datetime import timedelta

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
import pandas as pd
import yaml

from jj_firm_funding import Day, read_path, replay
from jj_funded_payout import ACQ_CONFIG, CONFIG as PAYOUT_CONFIG, funded, write_csv
from jj_topstep_annual import OUT as ANNUAL

OUT = ANNUAL.with_name("jj_topstep_compound")
CONFIG = ACQ_CONFIG.with_name("jj_topstep_compound.yaml")


def simulate(days, path, evaluation, rule, starting_cash, target, extra, *,
             settlement=None, transfer_fee=0, reserve=None, monthly_purchases=None):
    if not days or [d.date for d in days] != [d.date for d in path] or evaluation["activation"]:
        raise ValueError("Expected aligned paths and a no-activation-fee evaluation")
    cash, pocketed, fees, payouts = starting_cash, 0, 0, 0
    low, peak = cash, 0
    target_date = None
    counts = Counter()
    purchases = Counter()
    accounts, events, timeline = {}, [], []
    active = set()
    pending = defaultdict(list)
    transfers = defaultdict(list)
    combine = None
    credits = 0
    month = timedelta(days=30)

    def record(date, event, account=None, amount=0):
        nonlocal low
        counts[event] += 1
        low = min(low, cash)
        events.append(dict(date=date, event=event, account=account, amount=amount,
                           bankroll=cash, pocketed=pocketed, active=len(active)))

    def charge(date, event, account, amount):
        nonlocal cash, fees
        if cash < amount:
            return False
        cash = round(cash - amount, 2)
        fees += amount
        record(date, event, account, -amount)
        return True

    def bill(date):
        nonlocal combine, credits
        while combine and combine["due"] <= date:
            due, account = combine["due"], combine["id"]
            if not charge(due, "renewal", account, evaluation["fee"]):
                record(due, "cancel_no_cash", account)
                combine = None
                break
            credits += 1
            combine["due"] += month

    def settle(date, account, amount):
        nonlocal cash, pocketed, payouts
        payouts = round(payouts + amount, 2)
        cash = round(cash + amount, 2)
        keep = reserve if reserve is not None else 0
        if reserve is not None or (target_date is not None and target != 1):
            swept = round(max(0, cash - keep) if reserve is not None else amount, 2)
            cash = round(cash - swept, 2)
            pocketed = round(pocketed + swept, 2)
        accounts[account]["withdrawals"] += 1
        accounts[account]["paid"] = round(accounts[account]["paid"] + amount, 2)
        record(date, "payout", account, amount)

    def advance(date):
        for arrival in sorted(d for d in transfers if d <= date):
            bill(arrival)
            for account, amount in transfers.pop(arrival):
                settle(arrival, account, amount)
        bill(date)

    for i, day in enumerate(days):
        date = day.date
        advance(date)
        if combine and combine["failed"]:
            account = combine["id"]
            if credits:
                credits -= 1
                record(date, "credit_reset", account)
            elif not charge(date, "paid_reset", account, evaluation.get("reset", evaluation["fee"])):
                record(date, "cancel_no_cash", account)
                combine = None
            if combine:
                combine.update(due=date + month, failed=False, start=i)
        elif combine is None and len(active) < target and (not active or payouts):
            account = counts["purchase"] + 1
            month_key = (date.year, date.month)
            if monthly_purchases is not None and purchases[month_key] >= monthly_purchases:
                record(date, "purchase_cap", account)
            elif charge(date, "purchase", account, evaluation["fee"]):
                purchases[month_key] += 1
                combine = dict(id=account, due=date + month, failed=False, start=i)
            else:
                record(date, "entry_blocked", account)

        for kind, account, amount in pending.pop(i, []):
            if kind == "payout":
                if settlement is None:
                    settle(date, account, amount)
                else:
                    transfers[settlement(date)].append((account, round(amount - transfer_fee, 2)))
                    record(date, "payout_requested", account, amount)
            else:
                active.remove(account)
                accounts[account]["breached"] = date
                record(date, kind, account, amount)
        if combine:
            start = combine["start"]
            # The evaluation runner sees only sessions through today.
            outcome, _, _ = replay(days[start:i + 1], evaluation)
            if outcome == "breach":
                combine["failed"] = True
                record(date, "evaluation_breach", combine["id"])
            elif outcome == "pass":
                account = combine["id"]
                combine = None
                active.add(account)
                accounts[account] = dict(account=account, passed=date, breached=None, withdrawals=0, paid=0)
                record(date, "funded", account)
                peak = max(peak, len(active))
                if target_date is None and len(active) == target:
                    target_date = date
                    record(date, "target_reached")
                trace = []
                _, _, _, status = funded(path[i + 1:], rule, dict(units=10, reserve=0, risk_fraction=0),
                                         extra, trace=trace)
                for item in trace:
                    if item["event"] == "payout":
                        pending[i + item["session"]].append(("payout", account, item["cash"]))
                if status != "open":
                    pending[i + trace[-1]["session"]].append(("funded_breach", account, 0))
        timeline.append(dict(date=date, active=len(active), bankroll=cash, pocketed=pocketed))

    end = days[-1].date.replace(month=12, day=31)
    advance(end)
    if end != days[-1].date:
        timeline.append(dict(date=end, active=len(active), bankroll=cash, pocketed=pocketed))
    breaches = Counter(a["breached"] for a in accounts.values() if a["breached"])
    summary = dict(target=target, first_target_date=target_date, max_active=peak, year_end_active=len(active),
                   funded=len(accounts), purchased=counts["purchase"], paid_resets=counts["paid_reset"],
                   renewals=counts["renewal"], cancellations=counts["cancel_no_cash"],
                   blocked_entry_sessions=counts["entry_blocked"],
                   purchase_cap_sessions=counts["purchase_cap"],
                   sessions_at_target=sum(r["active"] == target for r in timeline if r["date"] <= days[-1].date),
                   payout_count=counts["payout"], biggest_breach_day=max(breaches.values(), default=0),
                   repeat_accounts=sum(a["withdrawals"] >= 2 for a in accounts.values()),
                   zero_active_sessions=sum(not r["active"] for r in timeline if r["date"] <= days[-1].date),
                   unsettled_cash=round(sum(amount for items in transfers.values() for _, amount in items), 2),
                   min_bankroll=low, payouts=payouts, fees=fees, year_end_bankroll=cash, pocketed=pocketed,
                   net=round(cash + pocketed - starting_cash, 2))
    return summary, list(accounts.values()), events, timeline


def chart(timelines):
    fig, axes = plt.subplots(3, 2, figsize=(13, 8), sharex="col", layout="constrained")
    for col, (cost, group) in enumerate(timelines.groupby("extra", sort=True)):
        for name, rows in group.groupby("scenario", sort=False):
            dates = pd.to_datetime(rows.date)
            for row, key in enumerate(("active", "bankroll", "pocketed")):
                axes[row, col].step(dates, rows[key], where="post", label=name.replace("_", " "))
        axes[0, col].set_title(f"+${cost} per funded NQ round trip")
        for row, label in enumerate(("Active funded accounts", "Spendable bankroll ($)", "Pocketed cash ($)")):
            axes[row, col].set_ylabel(label)
            axes[row, col].grid(alpha=.2)
    axes[0, 0].legend(fontsize=8)
    fig.savefig(OUT / "compounding.svg")
    plt.close(fig)


def main():
    load = lambda p: yaml.safe_load(p.read_text(encoding="utf-8"))
    cfg = load(CONFIG)
    evaluation = next(r for r in load(ACQ_CONFIG)["plans"] if r["name"] == "Topstep No Activation Fee")
    rule = next(r for r in load(PAYOUT_CONFIG)["plans"] if r["label"] == "Topstep XFA Standard")
    days = [d for d in read_path() if d.date.year == cfg["year"]]
    panel = pd.read_csv(ANNUAL / "daily_paths.csv", float_precision="round_trip")
    panel = panel[panel.variant.eq("baseline") & panel.date.str.startswith(str(cfg["year"]))]
    if panel.date.tolist() != [str(d.date) for d in days]:
        raise ValueError("Annual baseline does not match evaluation sessions")
    path = [Day(d.date, r.traded, r.net, r.peak, r.low,
                int(r.entry_minute) if r.traded else None, int(r.hold_bars) if r.traded else 0)
            for d, r in zip(days, panel.itertuples(), strict=True)]
    summary, accounts, events, timeline = [], [], [], []
    for name, variant in {"one_account": cfg["baseline"], **cfg["variants"]}.items():
        for extra in cfg["extra_costs"]:
            s, a, e, t = simulate(days, path, evaluation, rule, cfg["starting_cash"], variant["target"], extra)
            key = dict(scenario=name, extra=extra)
            summary.append(key | s)
            for output, rows in ((accounts, a), (events, e), (timeline, t)):
                output.extend(key | r for r in rows)
    OUT.mkdir(exist_ok=True)
    for label, rows in (("variants_comparison", summary), ("accounts", accounts),
                        ("cash_events", events), ("daily_portfolio", timeline)):
        write_csv(OUT / f"{label}.csv", rows)
    chart(pd.DataFrame(timeline))


if __name__ == "__main__":
    main()
