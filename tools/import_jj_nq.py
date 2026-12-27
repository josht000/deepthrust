"""Import the private JJ Simon Databento OHLCV archive without an API call."""

import argparse
import hashlib
import json
from pathlib import Path

import databento as db
import pandas as pd


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("dbn", type=Path)
    parser.add_argument("--output-dir", type=Path,
                        default=Path("results/jj_eval/databento/global"))
    parser.add_argument("--ny-morning", action="store_true",
                        help="Write the legacy 09:30-11:00 ET input instead of full hours")
    args = parser.parse_args()
    csv_path = args.output_dir / "nq.csv"
    manifest_path = csv_path.with_suffix(".json")
    if csv_path.exists() or manifest_path.exists():
        parser.error("output already exists; use a fresh directory")
    store = db.DBNStore.from_file(args.dbn)
    meta = store.metadata
    if (meta.dataset, str(meta.schema), str(meta.stype_in), meta.symbols) != (
        "GLBX.MDP3", "ohlcv-1m", "continuous", ["NQ.v.0"]
    ):
        parser.error("expected GLBX.MDP3 continuous NQ.v.0 OHLCV-1m")
    cols = ["open", "high", "low", "close"]
    bars = store.to_df(map_symbols=False).reset_index().rename(
        columns={"instrument_id": "contract"}
    )[["ts_event", *cols, "volume", "contract"]]
    ts = bars.ts_event
    start, end = (pd.Timestamp(n, unit="ns", tz="UTC") for n in (meta.start, meta.end))
    if (bars.empty or bars.isna().any().any() or ts.duplicated().any()
        or not ts.is_monotonic_increasing or not ts.eq(ts.dt.floor("min")).all()
        or ts.min() < start or ts.max() >= end):
        parser.error("invalid OHLCV timestamps or missing fields")
    prices = bars[cols]
    if (not ((prices > 0) & (prices * 4 % 1 == 0)).all().all()
        or not prices.ge(bars.low, axis=0).all().all()
        or not prices.le(bars.high, axis=0).all().all()):
        parser.error("invalid OHLCV prices")
    if args.ny_morning:
        local = ts.dt.tz_convert("America/New_York")
        bars = bars.loc[(60 * local.dt.hour + local.dt.minute).between(570, 659)].copy()
        if bars.empty:
            parser.error("no bars in the 09:30-11:00 ET window")
    bars["ts_event"] = ts.dt.strftime("%Y-%m-%dT%H:%M:%SZ")
    args.output_dir.mkdir(parents=True, exist_ok=True)
    bars.to_csv(csv_path, index=False, lineterminator="\n", mode="x")
    info = dict(dataset=meta.dataset, symbols=meta.symbols[0], schema=str(meta.schema),
                stype_in=str(meta.stype_in), start=start.isoformat(), end=end.isoformat(),
                rows=len(bars), sha256=hashlib.sha256(csv_path.read_bytes()).hexdigest())
    with manifest_path.open("x", encoding="utf-8") as f:
        json.dump(info, f, indent=2)
        f.write("\n")
    print(json.dumps(info))


if __name__ == "__main__":
    main()
