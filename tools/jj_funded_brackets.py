"""Compare funded-only brackets on disjoint, all-development 50-session blocks."""

from collections import defaultdict
from datetime import date
import json
from pathlib import Path

import pandas as pd
import yaml

from jj_firm_funding import Day, read_path
from jj_funded_payout import ACQ_CONFIG, CONFIG as PAYOUT_CONFIG, cohorts, digest, roster, score, write_csv
from jj_indicator_report import partition, plot

OUT = Path("results/jj_funded_brackets")
CONFIG = Path("configs/jj_funded_brackets.yaml")


def full_blocks(days, horizon):
    return [days[i:i + horizon] for i in range(0, len(days) - horizon + 1, horizon)]


def splice(paths, variant):
    return [(tuple(variant[d.date] for d in path), fee) for path, fee in paths]


def main():
    cfg = yaml.safe_load(CONFIG.read_text(encoding="utf-8"))
    payout = yaml.safe_load(PAYOUT_CONFIG.read_text(encoding="utf-8"))
    evaluations = {r["name"]: r for r in yaml.safe_load(ACQ_CONFIG.read_text(encoding="utf-8"))["plans"]}
    ranks = roster()
    assert {r["row"] for r in payout["plans"]} == set(ranks)
    paths_file = OUT / "daily_paths.csv"
    panel = pd.read_csv(paths_file, dtype={"variant": str, "date": str}, float_precision="round_trip")
    variants = {"baseline": cfg["baseline"], **cfg["variants"]}
    daily = defaultdict(dict)
    for r in panel.itertuples(index=False):
        d = date.fromisoformat(r.date)
        if d in daily[r.variant]:
            raise ValueError("Duplicate variant/session record")
        daily[r.variant][d] = Day(d, r.traded, r.net, r.peak, r.low,
                                  int(r.entry_minute) if r.traded else None,
                                  int(r.hold_bars) if r.traded else 0)
    baseline = read_path()
    if list(daily["baseline"].values()) != baseline or len(baseline) != 258:
        raise ValueError("Bracket control must exactly match the frozen evaluation ledger")
    if set(daily) != set(variants) or set(panel.groupby("variant").size()) != {len(baseline)}:
        raise ValueError("Incomplete bracket grid")
    frozen_entries = panel[panel.variant.eq("baseline")].set_index("date")[["entry", "entry_minute"]]
    for variant, entries in panel.groupby("variant"):
        if not entries.set_index("date")[["entry", "entry_minute"]].equals(frozen_entries):
            raise ValueError(f"Entry not frozen for {variant}")

    blocks = full_blocks(baseline, cfg["horizon"])
    if len(blocks) != 5:
        raise ValueError("Unexpected count of complete blocks")
    starts = {idx: [next(cohorts(block, evaluations[row["name"]], len(block))) for block in blocks]
              for idx, row in ranks.items()}
    rules = {r["label"]: r for r in payout["plans"]}
    rows, detailed = [], []
    for label, rule in rules.items():
        for name, bracket in variants.items():
            paths = splice(starts[rule["row"]], daily[name])
            key = dict(row=rule["row"], label=label, variant=name, **bracket)
            for cost in (0, 10, 25):
                params = key | {"extra_per_mini": cost}
                rows.append(params | score(paths, rule, payout["baseline"], cost))
                for i, (block, path) in enumerate(zip(blocks, paths, strict=True), 1):
                    detailed.append(params | dict(block=i, start=block[0].date, end=block[-1].date,
                                                  evaluation_sessions=len(block) - len(path[0]))
                                    | score([path], rule, payout["baseline"], cost))
    write_csv(OUT / "variants_comparison.csv", rows)
    write_csv(OUT / "blocks.csv", detailed)
    chosen = []
    for label in rules:
        candidates = [r for r in rows if r["label"] == label and not r["extra_per_mini"]]
        baseline_row = candidates[0]
        winner = max(candidates, key=lambda r: (r["paid"], r["profitable"], r["mean_net"]))
        for role, row in (("control", baseline_row), ("payout_pick", winner)):
            chosen.extend({"role": role} | r for r in rows
                          if r["label"] == label and r["variant"] == row["variant"])
    write_csv(OUT / "selected.csv", chosen)
    # One common policy across firms; count only the pre-existing Standard XFA path here.
    common = []
    for name, bracket in variants.items():
        group = [r for r in rows if r["variant"] == name and not r["extra_per_mini"]
                 and r["label"] != "Topstep XFA Consistency" and not rules[r["label"]].get("provisional")]
        common.append(dict(variant=name, **bracket, starts=sum(r["starts"] for r in group),
                           paid=sum(r["paid"] for r in group),
                           recovered=sum(r["profitable"] for r in group),
                           mean_net=round(sum(r["mean_net"] for r in group) / len(group), 2)))
    common.sort(key=lambda r: (r["paid"], r["recovered"], r["mean_net"]), reverse=True)
    write_csv(OUT / "common_brackets.csv", common)

    dates = [str(d.date) for block in blocks for d in block]
    signals = panel.loc[panel.traded]
    periods = [("dev", dates)]
    diagnostics = partition(signals, "variant", len(variants), periods)
    diagnostics.round(4).to_csv(OUT / "partition.csv", index=False)
    panel.loc[panel.variant.eq("baseline"), ["date", "benchmark_log"]].rename(
        columns={"benchmark_log": "log_return"}).to_csv(OUT / "benchmark.csv", index=False)
    topstep = next(r for r in chosen if r["role"] == "payout_pick" and r["label"] == "Topstep XFA Standard")
    plot(OUT, signals, dates, {"90/270 control": "baseline",
                              "XFA Standard pick": topstep["variant"]}, index="variant")
    sources = [CONFIG, PAYOUT_CONFIG, ACQ_CONFIG, paths_file,
               Path("results/jj_firm_funding/daily_path.csv"),
               Path("results/jj_firm_funding/funding_comparison.csv"),
               Path("results/jj_eval/databento/global/nq.json"),
               Path("tools/jj_funded_brackets.py"), Path("tools/jj_funded_payout.py"),
               Path("tools/jj_firm_funding.py"), Path("src/bin/jj_indicators.rs"),
               Path("src/strategies/jj_eval/signals.rs")]
    manifest = {p.as_posix(): digest(p) for p in sources}
    (OUT / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    with (OUT.parent / "trial_registry.jsonl").open("a", encoding="utf-8") as f:
        for row in rows:
            if not row["extra_per_mini"]:
                f.write(json.dumps(dict(study=OUT.name, sample="dev", config_sha256=digest(CONFIG), **row)) + "\n")
    print(f"{len(variants)} brackets, {len(rules)} funded paths, {len(blocks)} full blocks")


if __name__ == "__main__":
    main()
