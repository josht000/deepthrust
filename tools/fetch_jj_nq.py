"""Fetch one year of volume-ranked CME NQ minutes without modifying PAL data."""
import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path

import pandas as pd


def extract(frame, start, end, *, global_hours=False):
    bars = frame.reset_index().rename(columns={"instrument_id": "contract"})
    bars = bars[["ts_event", "open", "high", "low", "close", "volume", "contract"]].copy()
    ts = bars.ts_event.dt.tz_convert("UTC")
    if bars.empty or ts.duplicated().any() or not ts.is_monotonic_increasing:
        raise ValueError("Empty, duplicate or unordered NQ minutes")
    if ts.min() < start or ts.max() >= end or not ts.eq(ts.dt.floor("min")).all():
        raise ValueError("Unexpected bar timestamps")
    local = ts.dt.tz_convert("America/New_York")
    keep = local.dt.hour.mul(60).add(local.dt.minute).between(570, 659)
    if global_hours:
        # Asia belongs to the following CME trade date. Work in UTC across midnight.
        minute = ts.dt.hour * 60 + ts.dt.minute
        keep |= minute.between(480, 569) | (minute >= 1380) | (minute < 30)
    bars = bars[keep].copy()
    if bars.empty or bars.isna().any().any():
        raise ValueError("Missing NQ data")
    if bars.groupby((ts + pd.Timedelta(hours=1)).dt.date).contract.nunique().max() != 1:
        raise ValueError("Intraday contract change in the study window")
    prices = bars[["open", "high", "low", "close"]]
    if not ((prices > 0) & (prices * 4 % 1 == 0)).all().all():
        raise ValueError("Invalid NQ tick prices")
    bars["ts_event"] = ts.loc[bars.index].dt.strftime("%Y-%m-%dT%H:%M:%SZ")
    return bars


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--end", help="Exclusive UTC date, default yesterday")
    parser.add_argument("--max-cost", type=float, default=0, help="Maximum approved USD quote")
    parser.add_argument("--global-hours", action="store_true",
                        help="Save Asia, London and New York in a separate archive")
    args = parser.parse_args()
    if not os.getenv("DATABENTO_API_KEY"):
        raise SystemExit("DATABENTO_API_KEY is not available in this runtime")
    import databento as db

    end = (pd.Timestamp(args.end, tz="UTC") if args.end else
           pd.Timestamp(datetime.now(timezone.utc)).normalize() - pd.Timedelta(days=1))
    start = end - pd.DateOffset(years=1)
    params = dict(dataset="GLBX.MDP3", symbols="NQ.v.0", schema="ohlcv-1m",
                  stype_in="continuous", start=str(start.date()), end=str(end.date()))
    folder = Path("results/jj_eval/databento")
    if args.global_hours:
        folder = folder / "global"
        start -= pd.Timedelta(hours=1)
        end -= pd.Timedelta(hours=1)
        params.update(start=start.isoformat(), end=end.isoformat())
    path = folder / "nq.csv"
    if path.exists():
        raise SystemExit(f"Existing input at {path}. Move it before requesting another download.")
    client = db.Historical()
    cost = client.metadata.get_cost(**params)
    print(params, "USD estimate", cost)
    if not 0 <= cost <= args.max_cost:
        raise SystemExit("Quote exceeds approved amount. No data requested.")
    bars = extract(client.timeseries.get_range(**params).to_df(), start, end, global_hours=args.global_hours)
    folder.mkdir(parents=True, exist_ok=True)
    bars.to_csv(path, index=False, mode="x")
    info = dict(params, quote_usd=cost, rows=len(bars), sha256=hashlib.sha256(path.read_bytes()).hexdigest())
    path.with_suffix(".json").write_text(json.dumps(info, indent=2))
    print(path, len(bars), "study bars")


if __name__ == "__main__":
    main()
