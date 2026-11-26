"""Validate S063 inputs and download missing cross-asset daily data."""

import argparse
import hashlib
import io
import json
import urllib.request
from pathlib import Path

import numpy as np
import pandas as pd
import yfinance as yf

FRAMEWORK = Path(r"C:\data\trading\trading_framework\data")
ASSETS = {
    "SPY": ("SPY", "etf"), "QQQ": ("QQQ", "etf"),
    "IWM": ("IWM", "etf"), "DIA": ("DIA", "etf"),
    "BIL": ("BIL", "etf"), "SHY": ("SHY", "etf"),
    "IEF": ("IEF", "etf"), "TLT": ("TLT", "etf"),
    "GLD": ("GLD", "etf"), "SLV": ("SLV", "etf"),
    "BTCUSD": ("BTC-USD", "crypto"), "ETHUSD": ("ETH-USD", "crypto"),
    "SOLUSD": ("SOL-USD", "crypto"), "BNBUSD": ("BNB-USD", "crypto"),
    "XRPUSD": ("XRP-USD", "crypto"), "DOGEUSD": ("DOGE-USD", "crypto"),
    "ADAUSD": ("ADA-USD", "crypto"), "LINKUSD": ("LINK-USD", "crypto"),
    "EURUSD": ("EURUSD=X", "fx"), "USDJPY": ("JPY=X", "fx"),
    "NDX": ("^NDX", "index"), "DOW": ("^DJI", "index"),
    "SILVER": ("SI=F", "futures"),
    "AAPL": ("AAPL", "stock"), "MSFT": ("MSFT", "stock"),
    "NVDA": ("NVDA", "stock"),
}


def normalized(frame):
    frame = frame.copy()
    if not isinstance(frame.index, pd.DatetimeIndex):
        date_column = next((c for c in ("date", "timestamp") if c in frame), None)
        if date_column is None:
            raise ValueError("input has no date index/column")
        frame.index = pd.to_datetime(frame.pop(date_column))
    if frame.index.tz is not None:
        frame.index = frame.index.tz_localize(None)
    frame.index = frame.index.normalize()
    if frame.index.has_duplicates:
        raise ValueError("duplicate input sessions")
    return frame.sort_index()


def validate(frame, symbol):
    required = ["open", "high", "low", "close", "volume"]
    if not all(c in frame for c in required) or frame.empty:
        raise ValueError(f"{symbol}: missing OHLCV or empty data")
    prices = frame[required[:4]].to_numpy(dtype=float)
    if not np.isfinite(prices).all() or (prices <= 0).any():
        raise ValueError(f"{symbol}: invalid prices")
    if (frame["high"] + 1e-7 < frame[["open", "close", "low"]].max(axis=1)).any():
        raise ValueError(f"{symbol}: high below OHLC")
    if (frame["low"] - 1e-7 > frame[["open", "close", "high"]].min(axis=1)).any():
        raise ValueError(f"{symbol}: low above OHLC")
    if not np.isfinite(frame["volume"]).all() or (frame["volume"] < 0).any():
        raise ValueError(f"{symbol}: invalid volume")


def yahoo(ticker, end):
    frame = yf.download(
        ticker, start="2008-01-01", end=str((end + pd.Timedelta(days=1)).date()),
        auto_adjust=False, actions=True, progress=False, threads=False, timeout=30,
    )
    if frame.empty:
        raise ValueError(f"{ticker}: public download returned no bars")
    if isinstance(frame.columns, pd.MultiIndex):
        frame.columns = frame.columns.get_level_values(0)
    frame = normalized(frame)
    factor = frame["Adj Close"] / frame["Close"]
    out = pd.DataFrame(index=frame.index)
    for column in ["Open", "High", "Low", "Close"]:
        out[column.lower()] = frame[column] * factor
    out["volume"] = frame["Volume"]
    out["close_raw"] = frame["Close"]
    out["close_tr"] = frame["Adj Close"]
    out["dividend"] = frame["Dividends"]
    out["split_factor"] = frame["Stock Splits"].replace(0, 1)
    return out


def stooq_fx(symbol, end):
    url = f"https://stooq.com/q/d/l/?s={symbol.lower()}&i=d&d1=20080101&d2={end:%Y%m%d}"
    with urllib.request.urlopen(url, timeout=30) as response:
        frame = pd.read_csv(io.BytesIO(response.read()))
    frame.columns = frame.columns.str.lower()
    frame = normalized(frame.set_index(pd.to_datetime(frame.pop("date"))))
    frame["volume"] = 0.0
    frame["close_raw"] = frame["close"]
    frame["close_tr"] = frame["close"]
    frame["dividend"] = 0.0
    frame["split_factor"] = 1.0
    return frame


def prepare(output):
    output = Path(output)
    inputs = output / "inputs"
    inputs.mkdir(parents=True, exist_ok=True)
    cache = FRAMEWORK / "cache"
    spy = normalized(pd.read_parquet(cache / "etf_tr" / "SPY.parquet"))
    end = spy.index.max()
    records = []
    blocked = []
    for symbol, (ticker, kind) in ASSETS.items():
        path = inputs / f"{symbol}.parquet"
        provider_discrepancy = None
        if path.exists():
            frame = normalized(pd.read_parquet(path))
            source = "retained immutable study snapshot"
        else:
            cache_path = cache / ("etf_tr" if kind == "etf" else "crypto") / f"{symbol}.parquet"
            if kind == "stock":
                cache_path = cache / "daily_10years_raw" / f"{symbol}.parquet"
            if kind in {"etf", "crypto"} and cache_path.exists():
                frame = normalized(pd.read_parquet(cache_path)).loc[:end]
                source = str(cache_path)
                if kind == "etf":
                    actions = yahoo(ticker, end)
                    frame = actions
                    source = f"Yahoo Finance {ticker}; original cache cross-check retained in manifest"
                else:
                    frame["close_raw"] = frame["close"]
                    frame["close_tr"] = frame["close"]
                    frame["dividend"] = 0.0
                    frame["split_factor"] = 1.0
            else:
                frame = yahoo(ticker, end)
                source = f"Yahoo Finance {ticker}, raw/adjusted OHLC and actions"
            if kind == "fx":
                try:
                    validate(frame, symbol)
                except ValueError as primary_error:
                    print(f"{symbol}: {primary_error}; attempting Stooq FX history", flush=True)
                    try:
                        frame = stooq_fx(symbol, end)
                        validate(frame, symbol)
                        source = f"Stooq {symbol}, after Yahoo OHLC validation failure"
                    except (ValueError, OSError, KeyError) as alternate_error:
                        reason = f"Yahoo: {primary_error}; Stooq: {alternate_error}"
                        blocked.append({"symbol": symbol, "reason": reason})
                        print(f"BLOCKED {symbol}: {reason}", flush=True)
                        continue
            if kind == "futures":
                try:
                    validate(frame, symbol)
                except ValueError as primary_error:
                    print(f"{symbol}: {primary_error}; attempting Yahoo spot silver", flush=True)
                    try:
                        frame = yahoo("XAGUSD=X", end)
                        validate(frame, symbol)
                        ticker, kind = "XAGUSD=X", "fx"
                        source = "Yahoo spot silver; futures settlement OHLC rejected"
                    except (ValueError, OSError) as alternate_error:
                        reason = f"Silver futures: {primary_error}; spot silver: {alternate_error}"
                        blocked.append({"symbol": symbol, "reason": reason})
                        print(f"BLOCKED {symbol}: {reason}", flush=True)
                        continue
            validate(frame, symbol)
            frame = frame.loc[:end]
            frame.index.name = "date"
            frame.reset_index().to_parquet(path, index=False)
        validate(frame, symbol)
        if kind == "etf":
            cached = normalized(pd.read_parquet(cache / "etf_tr" / f"{symbol}.parquet"))
            common = cached.index.intersection(frame.index)
            if len(common) != len(cached.loc[:end]):
                raise ValueError(f"{symbol}: public raw/TR/actions coverage incomplete")
            ratio = cached.loc[common, "close"] / frame.loc[common, "close_tr"]
            provider_discrepancy = float((ratio / ratio.median() - 1).abs().max())
            print(f"{symbol}: cached/public TR difference {provider_discrepancy:.2%}", flush=True)
        records.append({
            "symbol": symbol, "ticker": ticker, "kind": kind, "source": source,
            "start": str(frame.index.min().date()), "end": str(frame.index.max().date()),
            "rows": len(frame), "zero_volume": bool((frame["volume"] == 0).all()),
            "cached_tr_max_relative_discrepancy": provider_discrepancy,
            "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
            "held_out": symbol in {"BNBUSD", "XRPUSD", "DOGEUSD", "ADAUSD", "LINKUSD"},
            "tradeability": "price-index control only" if kind == "index" else
                "continuous uncollateralized futures price control; not a roll P&L" if kind == "futures" else
                "spot/cash instrument",
        })
        print(f"{symbol}: {len(frame)} valid rows, {records[-1]['start']} .. {records[-1]['end']}", flush=True)
    volatility = FRAMEWORK / "pit" / "market" / "cboe_volatility"
    for symbol in ["VIX", "VIX3M", "VIX9D"]:
        original = volatility / f"{symbol}_History.csv"
        frame = pd.read_csv(original)
        dates = pd.to_datetime(frame["DATE"], format="%m/%d/%Y")
        values = pd.to_numeric(frame["CLOSE"], errors="raise")
        if dates.duplicated().any() or not dates.is_monotonic_increasing or (values <= 0).any():
            raise ValueError(f"{symbol}: invalid CBOE chronology/values")
        destination = inputs / original.name
        if not destination.exists():
            destination.write_bytes(original.read_bytes())
    manifest = {
        "strategy": "s063_vix_ma_regime", "status": "control_only",
        "end_date": str(end.date()), "assets": records,
        "blocked": blocked,
        "dp_etf": "public raw/TR/actions snapshots; original provider cache unchanged; cached-price discrepancies explicitly reported",
        "volume_rule": "Zero-volume FX/index instruments cannot use volume confirmation.",
        "calendar_rule": "Crypto/FX controls use the US-session calendar; VIX close is available before next daily open.",
    }
    (output / "data_manifest.json").write_text(json.dumps(manifest, indent=2), encoding="utf-8")
    pd.DataFrame(blocked, columns=["symbol", "reason"]).to_csv(output / "blocked_assets.csv", index=False)
    return manifest


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output-dir", type=Path, required=True)
    prepare(parser.parse_args().output_dir)


if __name__ == "__main__":
    main()
