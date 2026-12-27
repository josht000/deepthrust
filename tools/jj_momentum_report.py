"""Report the recovered 912-variant momentum sweep with positive drawdown eligibility."""

import pandas as pd

from jj_indicator_report import COUNTS, ROOT, partition, plot


def main():
    out = ROOT / "jj_positive"
    scores = pd.read_csv(out / "scores.csv")
    signals = pd.read_csv(out / "signals.csv")
    dates = (out / "dates.txt").read_text().splitlines()
    full = scores.query("sample == 'full'")
    if len(full) != 912 * 3 or not full.starts.eq(249).all() or len(dates) != 258:
        raise ValueError("Expected 912 configurations, 258 sessions and 249 starts per firm")
    if signals.duplicated(["variant", "date"]).any():
        raise ValueError("Expected at most one trade per variant and session")
    if not scores[["passes", "breaches", "timeouts"]].sum(axis=1).eq(scores.starts).all():
        raise ValueError("Non-exhaustive attempt outcomes")
    if signals.variant.eq("control_0_100_200").sum() != 233:
        raise ValueError("Archived plain BOS 100/200 trade count does not match")
    body = full.query("variant == 'body_0.75_90_270'").set_index("firm")
    for firm in ("alpha_zero", "tpt_classic"):
        if tuple(body.loc[firm, ["passes", "breaches", "timeouts"]]) != (72, 95, 82):
            raise ValueError(f"{firm}: 90/270 body evaluation benchmark does not match")

    g = scores.groupby(["family", "variant", "sample"], as_index=False)[COUNTS].sum()
    g["pass_pct"] = 100 * g.passes / g.starts
    g["five_pct"] = 100 * g.by5 / g.starts
    g.round(4).to_csv(out / "rankings.csv", index=False)
    comparison = g.query("sample == 'full'").sort_values(
        ["passes", "by5", "variant"], ascending=[False, False, True]
    )
    comparison.round(4).to_csv(out / "variants_comparison.csv", index=False)
    t = comparison.join(full.pivot(index="variant", columns="firm", values="passes"),
                        on="variant")
    t.round(4).to_csv(out / "comparison.csv", index=False)
    partition(signals, "variant", 912, [
        ("dev", dates[:172]), ("historical_check", dates[172:]), ("full", dates)
    ]).round(4).to_csv(out / "partition.csv", index=False)
    plot(out, signals, dates, {"BOS + body (90/270)": "body_0.75_90_270",
                               "Plain BOS (100/200)": "control_0_100_200"}, index="variant")
    print(t.head(8).round(2).to_string(index=False))


if __name__ == "__main__":
    main()
