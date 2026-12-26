"""Run and report a DEV-selected S063 control study using the Rust engine."""

import argparse
import hashlib
import html
import json
import math
import shutil
import subprocess
from datetime import datetime, timezone
from pathlib import Path
from urllib.parse import quote

import numpy as np
import pandas as pd
import yaml
from scipy.stats import kurtosis, linregress, norm, skew

from prepare_s063_data import normalized
from generate_html import generate_html

ROOT = Path(__file__).resolve().parents[1]
NAME = "s063_vix_ma_regime"
SPLIT = pd.Timestamp("2024-01-01")
START = pd.Timestamp("2016-01-01")
COLUMNS = [
    "study", "variant", "symbol", "timeframe", "period", "win_pct",
    "mean_ret_pct", "pf", "sharpe", "cagr_pct", "max_dd_pct", "fill",
    "days", "trades", "total_log", "trend_beta", "beta", "beta_t",
    "avg_fraction_invested", "avg_positions", "bias", "avg_hold",
]


def read_csv(path):
    return pd.read_csv(path, na_values=["n/a", "nan", "NaN"])


def prefix(variant):
    return "" if variant == "baseline" else variant + "__"


def configuration(output, dev=False, symbol=None, frozen=None):
    config = yaml.safe_load((ROOT / "configs" / f"{NAME}.yaml").read_text())
    if len(config["variants"]) != 100:
        raise ValueError("S063 budget is baseline + 100 variants")
    inputs = output / ("inputs_dev" if dev else "inputs_aligned")
    config.update(
        data_dir=str(inputs), start_date="2015-01-01", eval_start_date="2016-01-01",
        vix_file=str(output / "inputs" / "VIX_History.csv"),
        benchmark_data_dir=str(inputs), n_draws=1000, n_boot=5000,
    )
    for name in ["vix3m", "vix9d"]:
        series = "VIX3M" if name == "vix3m" else "VIX9D"
        config["variants"][name]["vix_file"] = str(output / "inputs" / f"{series}_History.csv")
    if symbol is not None:
        overlays = {name: config["variants"].get(name, {}).copy() for name in frozen if name != "baseline"}
        for overlay in overlays.values():
            for key in ("symbols", "risk_symbol", "defensive_asset"):
                overlay.pop(key, None)
        config.update(symbols=symbol, risk_symbol=symbol, defensive_asset="cash", fills="next_open")
        config["variants"] = overlays
    return config


def grid_hash(config):
    return hashlib.sha256(json.dumps(config, sort_keys=True).encode()).hexdigest()


def aligned_inputs(output):
    spy = normalized(pd.read_parquet(output / "inputs" / "SPY.parquet"))
    for kind in ["inputs_aligned", "inputs_dev"]:
        folder = output / kind
        folder.mkdir(exist_ok=True)
        for path in (output / "inputs").glob("*.parquet"):
            destination = folder / path.name
            if destination.exists():
                continue
            frame = normalized(pd.read_parquet(path))
            frame = frame.loc[frame.index.intersection(spy.index)]
            if kind == "inputs_dev":
                frame = frame.loc[frame.index < SPLIT]
            frame.index.name = "date"
            frame.reset_index().to_parquet(destination, index=False)


def run_engine(config, variants, folder, charts=False, strategy=NAME):
    folder.mkdir(parents=True, exist_ok=True)
    config_path = folder / "config.yaml"
    encoded = yaml.safe_dump(config, sort_keys=False)
    if config_path.exists() and config_path.read_text() != encoded:
        raise ValueError(f"refusing to change a previously registered experiment: {config_path}")
    config_path.write_text(encoded, encoding="utf-8")
    completed = folder / "completed.json"
    if completed.exists():
        return folder / "results" / strategy
    args = [
        str(ROOT / "target" / "release" / "deepthrust.exe"),
        "--strategy", strategy, "--config", str(config_path),
        "--stages", "charts" if charts else "partition",
    ]
    if variants:
        args += ["--variant", ",".join(variants)]
    logs = ROOT / "logs" / "s063_iteration"
    logs.mkdir(parents=True, exist_ok=True)
    with (logs / (folder.name + ".log")).open("w", encoding="utf-8") as log:
        subprocess.run(args, cwd=folder, stdout=log, stderr=subprocess.STDOUT, check=True)
    completed.write_text(json.dumps({"utc": datetime.now(timezone.utc).isoformat()}), encoding="utf-8")
    return folder / "results" / strategy


def period_metrics(daily, trades, start, end, positions=None):
    part = daily.loc[(daily.date >= start) & (daily.date < end)]
    values = part.next_open_r_day.to_numpy(dtype=float)
    benchmark = part.b_day.to_numpy(dtype=float)
    if not len(values):
        raise ValueError("empty evaluation period")
    if not np.isfinite(values).all() or not np.isfinite(benchmark).all():
        raise ValueError("non-finite daily returns")
    closed = trades.loc[(trades.entry_date >= start) & (trades.exit_date < end)]
    ret = closed.ret.to_numpy(dtype=float)
    gains = ret[ret > 0].sum()
    losses = -ret[ret < 0].sum()
    total = float(values.sum())
    curve = np.r_[0.0, values.cumsum()]
    stdev = values.std(ddof=1)
    regression = linregress(benchmark, values) if benchmark.std() > 0 else None
    count = part.next_open_positions.to_numpy() if positions is None else positions
    return {
        "days": len(values), "trades": len(ret), "total_log": total,
        "sharpe": float(values.mean() / stdev * math.sqrt(252)) if stdev else np.nan,
        "cagr_pct": float(np.expm1(total * 252 / len(values)) * 100),
        "max_dd_pct": float(np.expm1((curve - np.maximum.accumulate(curve)).min()) * 100),
        "pf": float(gains / losses) if losses else np.nan,
        "win_pct": float((ret > 0).mean() * 100) if len(ret) else np.nan,
        "mean_ret_pct": float(ret.mean() * 100) if len(ret) else np.nan,
        "avg_hold": float(closed.hold.mean()) if len(ret) else np.nan,
        "beta": regression.slope if regression else np.nan,
        "beta_t": regression.slope / regression.stderr if regression and regression.stderr else np.nan,
        "trend_beta": float(regression.slope * benchmark.sum()) if regression else np.nan,
        "avg_fraction_invested": float((count > 0).mean()),
        "avg_positions": float(np.mean(count)), "bias": 0.0,
    }


def daily_and_trades(results, variant):
    daily = read_csv(results / (prefix(variant) + "daily_returns.csv"))
    paths = [results / (prefix(variant) + f"trades_{fill}.csv") for fill in ("next_open", "close")]
    trades = pd.concat([read_csv(path) for path in paths if path.exists()], ignore_index=True)
    daily["date"] = pd.to_datetime(daily["date"])
    for column in ["entry_date", "exit_date", "signal_date"]:
        trades[column] = pd.to_datetime(trades[column])
    return daily, trades


def paper_replay(prices, trades):
    prices = prices.loc[prices.index >= START].copy()
    if not (prices.split_factor == 1).all():
        raise ValueError("SPY paper replay requires a split-free snapshot")
    prices["raw_open"] = prices.open * prices.close_raw / prices.close_tr
    events = {}
    for trade in trades.to_dict("records"):
        for key in ("entry_date", "exit_date"):
            if trade[key] not in prices.index:
                raise ValueError(f"paper trade date missing from snapshot: {trade[key]}")
        events.setdefault(trade["entry_date"], []).append(("entry", trade))
        action = "close_exit" if trade["exit_reason"] == "censored" else "open_exit"
        events.setdefault(trade["exit_date"], []).append((action, trade))
    cash, position, rows, completed = 5000.0, None, [], []
    fee = 0.0001
    previous_nav = 5000.0
    previous_close = None

    def exit_position(price, date):
        nonlocal cash, position
        if position is None:
            raise ValueError("paper exit has no open position")
        proceeds = position["quantity"] * price * (1 - fee)
        cash += proceeds
        pnl = proceeds + position["dividend_cash"] - position["entry_value"]
        completed.append({
            **position["trade"], "exit_date": date, "entry_px": position["entry_px"],
            "exit_px": price, "quantity": position["quantity"],
            "dividend_cash": position["dividend_cash"], "net_pnl": pnl,
            "ret": pnl / position["entry_value"],
        })
        position = None

    for date, price in prices.iterrows():
        if position is not None:
            dividend = position["quantity"] * price.dividend
            cash += dividend
            position["dividend_cash"] += dividend
        orders = events.get(date, [])
        for action, _ in orders:
            if action == "open_exit":
                exit_position(price.raw_open, date)
        for action, trade in orders:
            if action != "entry":
                continue
            if position is not None:
                raise ValueError("overlapping SPY paper positions")
            quantity = math.floor(min(1000.0, cash) / (price.raw_open * (1 + fee)))
            if quantity < 1:
                raise ValueError("paper slot cannot fund one whole SPY share")
            value = quantity * price.raw_open * (1 + fee)
            cash -= value
            position = {
                "trade": trade, "quantity": quantity, "entry_px": price.raw_open,
                "entry_value": value, "dividend_cash": 0.0,
            }
        quantity = position["quantity"] if position else 0
        exposure = quantity * price.raw_open / (cash + quantity * price.raw_open)
        for action, _ in orders:
            if action == "close_exit":
                exit_position(price.close_raw, date)
        shares = position["quantity"] if position else 0
        nav = cash + shares * price.close_raw
        if nav <= 0 or cash < 0:
            raise ValueError("invalid paper account balance")
        rows.append({
            "date": date, "next_open_r_day": math.log(nav / previous_nav),
            "b_day": math.log(price.close_tr / previous_close) if previous_close else 0.0,
            "next_open_positions": int(quantity > 0), "fraction_invested": exposure,
            "nav": nav, "cash": cash, "shares": shares,
        })
        previous_nav, previous_close = nav, price.close_tr
    if position is not None:
        raise ValueError("paper replay ended with an unregistered open position")
    return pd.DataFrame(rows), pd.DataFrame(completed)


def dev_study(output):
    if (output / "locked_test_engine").exists():
        raise ValueError("DEV reselection is forbidden after opening the locked TEST experiment")
    aligned_inputs(output)
    config = configuration(output, dev=True)
    results = run_engine(config, list(config["variants"]), output / "dev_engine")
    fold_rows = []
    for variant in ["baseline", *config["variants"]]:
        daily, trades = daily_and_trades(results, variant)
        if "next_open_r_day" not in daily:
            continue
        if daily.date.max() >= SPLIT:
            raise ValueError("DEV screening accessed locked TEST")
        days = daily.loc[daily.date >= START, "date"].reset_index(drop=True)
        # One initial year precedes five equal-duration forward validation blocks.
        boundaries = np.linspace(252, len(days), 6, dtype=int)
        for fold in range(5):
            start = days.iloc[boundaries[fold]]
            end = days.iloc[boundaries[fold + 1]] if boundaries[fold + 1] < len(days) else SPLIT
            metrics = period_metrics(daily, trades.loc[trades.fill == "next_open"], start, end)
            overlay = config["variants"].get(variant, {})
            comparable = overlay.get("risk_symbol", "SPY") == "SPY" and overlay.get("defensive_asset", "cash") == "cash"
            fold_rows.append({
                "variant": variant, "fold": fold + 1, "start": str(start.date()),
                "end_exclusive": str(end.date()), "train_end": str((start - pd.Timedelta(days=1)).date()),
                "comparable_spy_cash": comparable, **metrics,
            })
    folds = pd.DataFrame(fold_rows)
    folds.to_csv(output / "dev_folds.csv", index=False)
    average = folds.groupby("variant", sort=False).mean(numeric_only=True).reset_index()
    average = average.sort_values(["sharpe", "total_log"], ascending=False)
    average.to_csv(output / "dev_fold_averages.csv", index=False)
    selected = average.loc[average.comparable_spy_cash == 1].iloc[0]
    selection = {
        "strategy": NAME, "purpose": "demoted incremental-information/control study",
        "grid_sha256": grid_hash(config), "variant_count": 100,
        "selected": selected.variant, "mean_dev_fold_sharpe": float(selected.sharpe),
        "selection_rule": "highest mean five forward DEV-fold Sharpe among SPY/cash controls; mean total_log breaks ties",
        "test_used_for_selection": False, "held_out_coins_used_for_selection": False,
        "utc": datetime.now(timezone.utc).isoformat(),
    }
    (output / "selection.json").write_text(json.dumps(selection, indent=2), encoding="utf-8")
    print(json.dumps(selection, indent=2), flush=True)


def svg_chart(destination, daily, trades, spy, title):
    dates = pd.DatetimeIndex(daily.date)
    benchmark = np.log(spy / spy.shift()).reindex(dates)
    if benchmark.isna().any():
        raise ValueError(f"SPY benchmark coverage missing for {title}")
    spy_log = benchmark.cumsum().to_numpy()
    strategy = daily.next_open_r_day.cumsum().to_numpy() if "next_open_r_day" in daily else daily.close_r_day.cumsum().to_numpy()
    low = min(0.0, float(strategy.min()), float(spy_log.min()))
    high = max(0.01, float(strategy.max()), float(spy_log.max()))
    def point(i, value):
        return f"{60 + i / max(1, len(dates)-1) * 990:.2f},{320 - (value-low)/(high-low)*250:.2f}"
    polylines = []
    for values, color in [(spy_log, "#94a3b8"), (strategy, "#22c55e")]:
        points = " ".join(point(i, value) for i, value in enumerate(values))
        polylines.append(f'<polyline fill="none" stroke="{color}" stroke-width="2" points="{points}"/>')
    marks = []
    for row in trades.itertuples():
        for date, color in [(row.entry_date, "#38bdf8"), (row.exit_date, "#f97316")]:
            i = dates.get_indexer([date], method="nearest")[0]
            x, y = point(i, strategy[i]).split(",")
            marks.append(f'<circle cx="{x}" cy="{y}" r="2.5" fill="{color}"/>')
    text = (
        '<svg xmlns="http://www.w3.org/2000/svg" width="1100" height="380" viewBox="0 0 1100 380">'
        '<rect width="1100" height="380" fill="#0f172a"/>'
        f'<text x="30" y="30" fill="white" font-size="18">{html.escape(title)}</text>'
        '<text x="30" y="53" fill="#cbd5e1" font-size="12">Cumulative log returns: strategy green; SPY grey; entries blue; exits orange</text>'
        + "".join(polylines + marks)
        + f'<text x="60" y="355" fill="white">{dates[0].date()}</text>'
        + f'<text x="940" y="355" fill="white">{dates[-1].date()}</text></svg>'
    )
    destination.write_text(text, encoding="utf-8")


def save_experiment(output, results, variant, label, spy):
    directory = output / "variants" / variant / label
    directory.mkdir(parents=True, exist_ok=True)
    for path in results.glob(prefix(variant) + "*"):
        if variant == "baseline" and "__" in path.stem:
            continue
        if path.is_file() and path.name != "variants_comparison.csv":
            shutil.copy2(path, directory / path.name.removeprefix(prefix(variant)))
    daily, trades = daily_and_trades(results, variant)
    primary_fill = "next_open" if "next_open_r_day" in daily else "close"
    charts = {primary_fill: directory / "trades.svg"}
    svg_chart(charts[primary_fill], daily, trades.loc[trades.fill == primary_fill], spy, variant + " / " + label)
    if primary_fill == "next_open" and "close_r_day" in daily:
        charts["close"] = directory / "trades_close.svg"
        svg_chart(charts["close"], daily.drop(columns="next_open_r_day"), trades.loc[trades.fill == "close"], spy, variant + " / " + label + " / close")
    for symbol, group in trades.groupby("symbol"):
        group.to_csv(directory / (symbol + "__trades.csv"), index=False)
        svg_chart(directory / (symbol + "__trades.svg"), daily, group.loc[group.fill == primary_fill], spy, variant + " / " + symbol)
    rows = []
    for period in ["dev", "test"]:
        table = read_csv(results / (prefix(variant) + f"partition_{period}.csv"))
        for record in table.to_dict("records"):
            start, end = (START, SPLIT) if period == "dev" else (SPLIT, pd.Timestamp("2100-01-01"))
            closed = trades.loc[(trades.fill == record["fill"]) & (trades.entry_date >= start) & (trades.exit_date < end)]
            returns = closed.ret
            losses = -returns.loc[returns < 0].sum()
            record.update(
                trades=len(closed), pf=returns.loc[returns > 0].sum() / losses if losses else np.nan,
                win_pct=(returns > 0).mean() * 100 if len(closed) else np.nan,
                mean_ret_pct=returns.mean() * 100 if len(closed) else np.nan,
                avg_hold=closed.hold.mean() if len(closed) else np.nan,
            )
            rows.append({
                "study": NAME, "variant": variant, "symbol": label, "timeframe": "1D",
                "period": period, **record,
                "chart": str(charts[record["fill"]].relative_to(output)).replace("\\", "/"),
            })
    return rows, daily, trades


def deflated_sharpe(values, trial_sharpe, trials):
    sr = values.mean() / values.std(ddof=1)
    dispersion = np.std(trial_sharpe, ddof=1) / math.sqrt(252)
    expected = dispersion * (
        (1 - 0.5772156649) * norm.ppf(1 - 1 / trials)
        + 0.5772156649 * norm.ppf(1 - 1 / (trials * math.e))
    )
    denominator = 1 - skew(values) * sr + (kurtosis(values, fisher=False) - 1) * sr * sr / 4
    return float(norm.cdf((sr - expected) * math.sqrt(len(values) - 1) / math.sqrt(denominator)))


def publish(output):
    selection = json.loads((output / "selection.json").read_text())
    if selection["grid_sha256"] != grid_hash(configuration(output, dev=True)):
        raise ValueError("variant grid changed after DEV selection")
    manifest = json.loads((output / "data_manifest.json").read_text())
    for asset in manifest["assets"]:
        actual = hashlib.sha256((output / "inputs" / (asset["symbol"] + ".parquet")).read_bytes()).hexdigest()
        if actual != asset["sha256"]:
            raise ValueError(f"registered input snapshot changed: {asset['symbol']}")
    engine_sha = hashlib.sha256((ROOT / "target" / "release" / "deepthrust.exe").read_bytes()).hexdigest()
    implementation_path = output / "implementation_manifest.json"
    if implementation_path.exists() and json.loads(implementation_path.read_text())["engine_sha256"] != engine_sha:
        raise ValueError("execution engine changed; use a fresh registered study directory")
    config = configuration(output)
    results = run_engine(config, list(config["variants"]), output / "locked_test_engine", charts=True)
    s069_config = yaml.safe_load((ROOT / "configs" / "s069_tlt_crash_hedge.yaml").read_text())
    s069_config.update(
        data_dir=str(output / "inputs_aligned"), benchmark_data_dir=str(output / "inputs_aligned"),
        start_date="2015-01-01", eval_start_date="2016-01-01", variants={},
    )
    s069 = run_engine(s069_config, [], output / "control_s069", strategy="s069_tlt_crash_hedge")
    s069_rows = []
    for period in ("dev", "test"):
        s069_rows.extend(read_csv(s069 / f"partition_{period}.csv").to_dict("records"))
    pd.DataFrame(s069_rows).to_csv(output / "s069_control.csv", index=False)
    spy = normalized(pd.read_parquet(output / "inputs" / "SPY.parquet")).close
    all_rows, plots, series, position_series, leg_partitions, portfolio_trades = [], {}, {}, {}, {}, {}
    test_windows = []
    for variant in ["baseline", *config["variants"]]:
        overlay = config["variants"].get(variant, {})
        label = overlay.get("risk_symbol", "SPY")
        if overlay.get("defensive_asset", "cash") != "cash":
            label = "PORTFOLIO"
        rows, daily, trades = save_experiment(output, results, variant, label, spy)
        for row in rows:
            row["scope"] = "primary"
        all_rows.extend(rows)
        plots[variant + "|" + label] = rows[0]["chart"]
        if "next_open_r_day" in daily:
            dates = daily.loc[daily.date >= SPLIT, "date"].reset_index(drop=True)
            edges = np.linspace(0, len(dates), 3, dtype=int)
            for window in range(2):
                start = dates.iloc[edges[window]]
                end = dates.iloc[edges[window + 1]] if edges[window + 1] < len(dates) else dates.iloc[-1] + pd.Timedelta(days=1)
                test_windows.append({
                    "variant": variant, "window": window + 1, "period": "test",
                    "start": str(start.date()), "end_exclusive": str(end.date()),
                    **period_metrics(daily, trades.loc[trades.fill == "next_open"], start, end),
                })
    windows = pd.DataFrame(test_windows)
    windows.to_csv(output / "test_windows.csv", index=False)
    test_average = windows.groupby("variant").mean(numeric_only=True).reset_index()
    test_average["period"], test_average["window_count"] = "test", 2
    dev_average = read_csv(output / "dev_fold_averages.csv")
    dev_average["period"], dev_average["window_count"] = "dev", 5
    matched = pd.concat([dev_average, test_average], ignore_index=True)
    matched.to_csv(output / "matched_window_summary.csv", index=False)
    folds = read_csv(output / "dev_folds.csv")
    fold_metrics = ["trades", "total_log", "sharpe", "pf", "win_pct", "cagr_pct", "max_dd_pct"]
    ranges = folds.groupby("variant")[fold_metrics].agg(["mean", "min", "max", "count"])
    ranges.columns = ["_".join(column) for column in ranges.columns]
    ranges = ranges.reset_index()
    ranges.to_csv(output / "dev_fold_metric_ranges.csv", index=False)
    frozen = list(dict.fromkeys(["baseline", selection["selected"], "short_flat", "long_short"]))
    assets = [a for a in manifest["assets"] if a["symbol"] not in {"BIL", "SHY", "IEF", "TLT"}]
    for asset in assets:
        symbol = asset["symbol"]
        external_config = configuration(output, symbol=symbol, frozen=frozen)
        if asset["zero_volume"]:
            external_config["variants"] = {
                name: overlay for name, overlay in external_config["variants"].items()
                if overlay.get("s063_confirmation") != "volume"
            }
        external = run_engine(external_config, list(external_config["variants"]), output / ("external_" + symbol))
        for variant in ["baseline", *external_config["variants"]]:
            label = symbol + "_external"
            rows, daily, trades = save_experiment(output, external, variant, label, spy)
            for row in rows:
                row["symbol"] = symbol
                row["held_out"] = asset["held_out"]
                row["scope"] = "fixed external control"
                leg_partitions[(variant, symbol, row["period"])] = row
            all_rows.extend(rows)
            plots[variant + "|" + symbol] = rows[0]["chart"]
            if "next_open_r_day" in daily:
                series[(variant, symbol)] = daily.set_index("date").next_open_r_day
                position_series[(variant, symbol)] = daily.set_index("date").next_open_positions
                portfolio_trades[(variant, symbol)] = trades.loc[trades.fill == "next_open"]
        print(f"External fixed controls: {symbol}", flush=True)
    portfolio_rows = []
    for variant in frozen:
        for held_out, label in [(False, "PORTFOLIO_EXTERNAL"), (True, "PORTFOLIO_HELD_OUT_COINS")]:
            symbols = [a["symbol"] for a in assets if a["held_out"] == held_out
                       and a["kind"] not in {"index", "futures"} and (variant, a["symbol"]) in series]
            calendar = pd.DatetimeIndex(spy.loc[spy.index >= START].index)
            returns = pd.DataFrame({s: series[(variant, s)].reindex(calendar).fillna(0) for s in symbols})
            counts = pd.DataFrame({s: position_series[(variant, s)].reindex(calendar).fillna(0) for s in symbols})
            daily = pd.DataFrame({
                "date": calendar, "next_open_r_day": np.log1p(np.expm1(returns).mean(axis=1)),
                "b_day": np.log(spy / spy.shift()).reindex(calendar).fillna(0),
                "next_open_positions": counts.sum(axis=1),
            })
            trades = pd.concat([portfolio_trades[(variant, s)] for s in symbols], ignore_index=True)
            path = output / "variants" / variant / label
            path.mkdir(parents=True, exist_ok=True)
            daily.to_csv(path / "daily_returns.csv", index=False)
            trades.to_csv(path / "trades.csv", index=False)
            svg_chart(path / "trades.svg", daily, trades, spy, variant + " / " + label)
            plots[variant + "|" + label] = str((path / "trades.svg").relative_to(output)).replace("\\", "/")
            for period, start, end in [("dev", START, SPLIT), ("test", SPLIT, pd.Timestamp("2100-01-01"))]:
                metric = period_metrics(daily, trades, start, end)
                part = daily.loc[(daily.date >= start) & (daily.date < end)]
                exposure = np.mean((counts.reindex(part.date).fillna(0) > 0).to_numpy(), axis=1)
                legs = [leg_partitions[(variant, symbol, period)] for symbol in symbols]
                trend = float(np.mean([leg["trend"] for leg in legs]))
                random_pick = float(np.mean([leg["random_pick_universe"] for leg in legs]))
                bias = float(np.mean([leg["bias"] for leg in legs]))
                skill = metric["total_log"] - trend - bias
                row = {
                    "study": NAME, "variant": variant, "symbol": label, "timeframe": "1D",
                    "period": period, "fill": "next_open", **metric, "trend": trend,
                    "random_pick_universe": random_pick, "skill": skill,
                    "bias": bias,
                    "skill_pct": skill / metric["total_log"] if metric["total_log"] else np.nan,
                    "avg_fraction_invested": float(exposure.mean()),
                    "scope": "portfolio",
                    "chart": plots[variant + "|" + label],
                }
                portfolio_rows.append(row)
    all_rows.extend(portfolio_rows)
    for variant in dict.fromkeys(["baseline", selection["selected"]]):
        overlay = config["variants"].get(variant, {})
        if overlay.get("s063_position", "long_flat") != "long_flat" or overlay.get("markov_mode") == "size":
            raise ValueError("paper replay requires an unscaled long/flat SPY control")
        _, trades = daily_and_trades(results, variant)
        prices = normalized(pd.read_parquet(output / "inputs" / "SPY.parquet"))
        daily, trades = paper_replay(prices, trades.loc[trades.fill == "next_open"])
        daily["b_day"] = np.log(prices.close_tr / prices.close_tr.shift()).reindex(daily.date).to_numpy()
        directory = output / "variants" / variant / "SPY_PAPER"
        directory.mkdir(parents=True, exist_ok=True)
        daily.to_csv(directory / "daily_returns.csv", index=False)
        trades.to_csv(directory / "SPY__trades.csv", index=False)
        svg_chart(directory / "trades.svg", daily, trades, spy, variant + " / $5,000 paper account")
        chart = str((directory / "trades.svg").relative_to(output)).replace("\\", "/")
        for period, start, end in [("dev", START, SPLIT), ("test", SPLIT, pd.Timestamp("2100-01-01"))]:
            metric = period_metrics(daily, trades, start, end)
            part = daily.loc[(daily.date >= start) & (daily.date < end)]
            trend = float((part.fraction_invested * part.b_day).sum())
            random_pick = float(part.fraction_invested.mean() * part.b_day.sum())
            skill = metric["total_log"] - trend
            all_rows.append({
                "study": NAME, "variant": variant, "symbol": "SPY_PAPER", "timeframe": "1D",
                "period": period, "fill": "next_open", **metric, "trend": trend,
                "random_pick_universe": random_pick, "skill": skill,
                "skill_pct": skill / metric["total_log"] if metric["total_log"] else np.nan,
                "avg_fraction_invested": float(part.fraction_invested.mean()),
                "scope": "paper", "chart": chart,
            })
    summary = pd.DataFrame(all_rows)
    summary["evidence"] = np.where(
        summary.trades >= np.where(summary.period == "dev", 100, 30),
        "trade-count threshold met; independence still required", "insufficient evidence",
    )
    summary.loc[summary.scope == "portfolio", "evidence"] = "insufficient independent evidence: pooled synchronous legs"
    summary["unusual_metric_review"] = (summary.pf > 2) | (summary.sharpe > 2)
    summary["decayed"] = False
    for _, group in summary.groupby(["variant", "symbol", "fill", "scope"], dropna=False):
        if len(group) == 2 and np.sign(group.iloc[0].skill) != np.sign(group.iloc[1].skill):
            summary.loc[group.index, "decayed"] = True
    for column in COLUMNS:
        if column not in summary:
            raise ValueError(f"missing required report column {column}")
    summary = summary[COLUMNS + [c for c in summary if c not in COLUMNS]]
    summary.to_csv(output / "study_variant_summary.csv", index=False)
    with pd.ExcelWriter(output / "study_variant_summary.xlsx", engine="openpyxl") as writer:
        for period in ["dev", "test"]:
            summary.loc[summary.period == period].to_excel(writer, sheet_name=period.upper(), index=False)
            sheet = writer.sheets[period.upper()]
            sheet.freeze_panes = "A2"
            sheet.auto_filter.ref = sheet.dimensions
        read_csv(output / "dev_folds.csv").to_excel(writer, sheet_name="DEV_folds", index=False)
        read_csv(output / "dev_fold_averages.csv").to_excel(writer, sheet_name="DEV_fold_averages", index=False)
        ranges.to_excel(writer, sheet_name="DEV_fold_ranges", index=False)
        windows.to_excel(writer, sheet_name="TEST_windows", index=False)
        matched.to_excel(writer, sheet_name="Matched_windows", index=False)
        pd.DataFrame(manifest["assets"]).to_excel(writer, sheet_name="Data", index=False)
        pd.DataFrame(manifest["blocked"]).to_excel(writer, sheet_name="Blocked", index=False)
    comparison = read_csv(results / "variants_comparison.csv")
    keys = pd.MultiIndex.from_frame(comparison[["variant", "fill"]])
    for period in ("dev", "test"):
        bounded = summary.loc[(summary.scope == "primary") & (summary.period == period)].set_index(["variant", "fill"])
        for metric in ("trades", "pf", "win_pct"):
            comparison[f"{period}_{metric}"] = bounded.loc[keys, metric].to_numpy()
    comparison.to_csv(output / "variants_comparison.csv", index=False)
    registry_paths = [output / "dev_engine" / "results" / "trial_registry.jsonl",
                      output / "locked_test_engine" / "results" / "trial_registry.jsonl"]
    registry_paths += [p / "results" / "trial_registry.jsonl" for p in output.glob("external_*") if p.is_dir()]
    registry_paths.append(output / "control_s069" / "results" / "trial_registry.jsonl")
    registry = "".join(p.read_text() for p in registry_paths)
    templates = {
        record["variant"]: record
        for record in map(json.loads, registry_paths[1].read_text().splitlines())
        if record["fill"] == "next_open"
    }
    registry_path = output / "trial_registry.jsonl"
    timestamps = {}
    if registry_path.exists():
        timestamps = {
            record["variant"]: record["timestamp"]
            for record in map(json.loads, registry_path.read_text().splitlines())
            if record.get("scope") == "paper" and "timestamp" in record
        }
    for variant in dict.fromkeys(["baseline", selection["selected"]]):
        template = templates[variant]
        paper = summary.loc[(summary.scope == "paper") & (summary.variant == variant)].set_index("period")
        metrics = json.loads(paper[list(template["dev"])].to_json(orient="index", double_precision=15))
        registry += json.dumps({
            **template, "scope": "paper", "dev": metrics["dev"], "test": metrics["test"],
            "timestamp": timestamps.get(variant, datetime.now(timezone.utc).isoformat()),
            "parameters": {**template["parameters"], "paper_account": {
                "capital": 5000, "entry_budget": 1000, "max_positions": 5, "whole_shares": True,
            }},
            "selection_eligible": False, "source_selection_utc": selection["utc"],
        }) + "\n"
    registry_path.write_text(registry, encoding="utf-8")
    implementation = {
        "worktree": str(ROOT), "branch": "s063-iteration-control",
        "engine_sha256": engine_sha,
        "source_sha256": {
            path: hashlib.sha256((ROOT / path).read_bytes()).hexdigest()
            for path in [r"src\family7.rs", r"src\config.rs", r"src\main.rs",
                         r"tools\iterate_s063.py", r"tools\prepare_s063_data.py",
                         r"tools\generate_html.py", r"tools\dashboard_template.html",
                         r"configs\s063_vix_ma_regime.yaml", "requirements-data.txt"]
        },
    }
    (output / "implementation_manifest.json").write_text(json.dumps(implementation, indent=2), encoding="utf-8")
    dev_average = read_csv(output / "dev_fold_averages.csv")
    selected = selection["selected"]
    winner = summary.loc[(summary.variant == selected) & (summary.symbol == "SPY") & (summary.fill == "next_open") & (summary.scope == "primary")]
    baseline = summary.loc[(summary.variant == "baseline") & (summary.symbol == "SPY") & (summary.fill == "next_open") & (summary.scope == "primary")]
    daily, _ = daily_and_trades(results, selected)
    dsr = []
    for period, start, end in [("dev", START, SPLIT), ("test", SPLIT, pd.Timestamp("2100-01-01"))]:
        values = daily.loc[(daily.date >= start) & (daily.date < end), "next_open_r_day"].to_numpy()
        dsr.append({"period": period, "DSR": deflated_sharpe(values, dev_average.sharpe.dropna(), 140),
                    "trials": 140, "note": "raw grid count: 39 prior + 101 current including baselines; inspected TEST is not a fresh holdout"})
    pd.DataFrame(dsr).to_csv(output / "deflated_sharpe.csv", index=False)
    baselines = read_csv(results / (prefix(selected) + "baselines.csv"))
    report(output, summary, baseline, winner, selection, manifest, dsr, baselines)
    write_html(output, summary, selection)
    shutil.copy2(results / (prefix(selected) + "summary.svg"), output / "summary.svg")
    print(f"Published {len(summary)} metric rows; DEV-selected control: {selected}", flush=True)


def report(output, summary, baseline, winner, selection, manifest, dsr, baselines):
    columns = ["variant", "period", "trades", "total_log", "sharpe", "pf", "cagr_pct", "max_dd_pct", "win_pct", "trend", "random_pick_universe", "skill", "bias", "skill_pct"]
    chosen = pd.concat([baseline, winner])
    text = [
        "# S063 VIX MA Cross — iteration control study", "",
        "**Status remains DEMOTED. This is an incremental-information/falsification study.**", "",
        f"- Grid: baseline + 100 variants (38 retained, 62 added); selected `{selection['selected']}` on five chronological DEV folds.",
        "- Selection uses SPY/cash controls only. The five held-out coins and all TEST prices were excluded from selection.",
        "- Source discrepancy: the cited article's example code labels the rising-VIX-MA state as positive, contrary to its narrative. The catalog's risk-on direction and catalog-only five-session falling clause were preserved.",
        "- The referenced R1 review file is absent; the catalog's explicit DEMOTE/GENERIC verdict remains authoritative.",
        "- Initial DEV training year: 2016. Five approximately equal forward validation blocks: 2017–2023.",
        "- Time-balanced comparison: five 352-session DEV validation windows versus two 353-session TEST windows; TEST window averages are descriptive only and cannot change selection.",
        "- Fold return metrics include causally carried positions; fold trade statistics exclude trades crossing fold boundaries. HMM fits use past data only.",
        "- No forward-labeled supervised fit is used: feature-observation purge and embargo are zero sessions. Boundary-crossing trades are excluded from fold trade statistics. Actual training/validation dates are in DEV_folds; DEV_fold_ranges gives mean/min/max and defined-value counts. Means skip undefined metrics rather than replacing them with zero.",
        "- All summary trade counts, PF and win rates now exclude trades crossing partition boundaries; native engine archives retain entry-period attribution. One crossing trade previously inflated each primary control's DEV PF with TEST P&L. Selection used strictly DEV-only returns and is unchanged.",
        "- Research results use fractional sizing. Separate SPY_PAPER rows replay only baseline and the frozen winner with $5,000 capital, whole shares, one $1,000 SPY slot and four unused cash slots, zero cash interest and 1 bp per side. Raw open is recovered from the recorded Yahoo adjustment factor; dividends are accrued once on the ex-date for prior-close holdings. Paper partition trend is exposure-weighted SPY; random-pick is expected shuffled exposure; bias is zero, not a search-bias adjustment. Plots compare the account with fully invested SPY, not equal exposure.",
        "- Primary execution: next open. Close rows remain upper-bound controls. Trailing exits use completed close drawdown and execute next open; no intraday stop is claimed.",
        "- EMA uses the existing Rust helper. VIDYA is a price-seeded CMO-adaptive line plus SMA15, not the complete BigBeluga ATR-band/volume indicator.",
        "- Volumatic Trend references ChartPrime's smoothed-price EMA comparison; its volume labels are descriptive, not an invented volume entry rule.",
        "- HMM/Markov use existing weight-sizing overlays; entry/exit overlay modes are not used because S063 executes target weights.",
        "- Partition bias retains the engine's fill-model adjustment. Parameter-search risk is reported separately through a deflated-Sharpe estimate using 140 historical/current grid trials, including baselines.",
        "- No pyramiding: the existing switch executor closes/reopens resized legs and would confound an incremental 0.5R-add experiment.",
        "- FX and index zero volume cannot be interpreted as volume confirmation. Index and continuous silver futures are price controls, not executable cash portfolios.",
        "- External experiments freeze baseline, the DEV-selected control, short-only and long/short; no per-symbol retuning.",
        "- External portfolios use equal fixed capital per symbol; missing early histories remain cash. Trade PF/win-rate are pooled leg statistics, not portfolio round trips.",
        "- Index price controls are excluded from the tradable aggregate. Portfolio trend/random/bias are capital-weighted leg decompositions; the portfolio skill residual includes diversification/rebalancing and is not independent timing skill.",
        "- Undefined leg metrics propagate to portfolio components rather than dropping that capital allocation; the DEV held-out-coin random-pick component is undefined for short-only and long/short controls.",
        "- Shorts use 0.3% annual borrow; registered SPY controls also test 3% and 10%.",
        "- Short controls invert the original risk-on state; no separately tuned short signal was introduced.",
        "", "## Baseline versus DEV-selected control", "",
        "| " + " | ".join(columns) + " |", "|" + "|".join(["---"] * len(columns)) + "|",
    ]
    for row in chosen.to_dict("records"):
        text.append("| " + " | ".join(f"{row[c]:.4f}" if isinstance(row[c], (int, float)) else str(row[c]) for c in columns) + " |")
    text += ["", "## Paper-scale frozen controls", "",
             "| " + " | ".join(columns) + " |", "|" + "|".join(["---"] * len(columns)) + "|"]
    for row in summary.loc[summary.scope == "paper"].to_dict("records"):
        text.append("| " + " | ".join(f"{row[c]:.4f}" if isinstance(row[c], (int, float)) else str(row[c]) for c in columns) + " |")
    text += ["", "## Evidence and incremental value", ""]
    for row in pd.concat([chosen, summary.loc[summary.scope == "paper"]]).to_dict("records"):
        threshold = 100 if row["period"] == "dev" else 30
        if row["trades"] < threshold:
            text.append(f"- `{row['variant']}` {row['period']} ({row['scope']}): **insufficient evidence**, {row['trades']:.0f} trades < {threshold}.")
        if row["pf"] > 2 or row["sharpe"] > 2:
            text.append(f"- `{row['variant']}` {row['period']} ({row['scope']}): **PF or Sharpe > 2 — review required**; causal-prefix tests pass, but small samples are not proof of an edge.")
    for variant, group in chosen.groupby("variant"):
        if len(group) == 2 and np.sign(group.iloc[0].skill) != np.sign(group.iloc[1].skill):
            text.append(f"- `{variant}` is **DECAYED**: TEST skill sign differs from DEV.")
    for row in dsr:
        text.append(f"- {row['period'].upper()} deflated Sharpe probability: {row['DSR']:.4f}, N={row['trials']}; previously inspected TEST is not independent confirmation.")
    for period in ["dev", "test"]:
        w = winner.loc[winner.period == period].iloc[0]
        for control in ["ew_buy_hold", "sma200_timing"]:
            b = baselines.loc[(baselines.period == period) & (baselines.baseline == control)].iloc[0]
            margin = (np.expm1(w.total_log) - np.expm1(b.total_log)) * 100
            text.append(f"- {period.upper()} versus {control}: cumulative-return margin {margin:+.2f} percentage points"
                        + (" — **outperformance exceeds 10 percentage points**." if margin > 10 else "."))
        s069 = read_csv(output / "s069_control.csv")
        control = s069.loc[(s069.period == period) & (s069.fill == "next_open")].iloc[0]
        margin = (np.expm1(w.total_log) - np.expm1(control.total_log)) * 100
        text.append(f"- {period.upper()} versus S069 SPY/TLT SMA200 rotation: cumulative-return margin {margin:+.2f} percentage points"
                    + (" — **outperformance exceeds 10 percentage points**." if margin > 10 else "."))
    text += ["", "## Data integrity", "", "- Original cached SPY baseline reproduced exactly with all new controls disabled: DEV total_log 0.6187025143458494.",
             "- Study uses separate public raw/adjusted OHLC and action snapshots, ending " + manifest["end_date"] + "; source caches and previous results are untouched."]
    for asset in manifest["assets"]:
        error = asset["cached_tr_max_relative_discrepancy"]
        if error is not None and error > 0.02:
            text.append(f"- {asset['symbol']}: cached/public adjusted-price discrepancy {error:.2%}; do not compare old-cache results as if they were the same dataset.")
    for blocked in manifest["blocked"]:
        text.append(f"- **BLOCKED {blocked['symbol']}**: {blocked['reason']}")
    text += ["", "## Outputs and reproduction", "",
             "- [Workbook](study_variant_summary.xlsx), [all metrics](study_variant_summary.csv), [interactive dashboard](dashboard.html), [native standard SVG](summary.svg).",
             "- The native SVG retains whole-trade entry-period statistics, including boundary-crossing trades; use the workbook/dashboard for contained-trade PF and counts.",
             "- Partition tables, costs, incremental regressions, individual trade logs and SVGs are in `variants/<variant>/<symbol>/`.",
             "- `trial_registry.jsonl`, `dev_folds.csv`, `dev_fold_averages.csv`, `selection.json`, and `data_manifest.json` preserve the study decisions.", "",
             "- Reproduction requires a fresh output directory. Existing results can be regenerated with `--phase report`; DEV reselection after opening TEST is rejected.",
             "```powershell",
             f"Set-Location '{ROOT}'",
             f"$out = '{output}_reproduce'",
             "& 'C:\\data\\envs\\trading_framework\\Scripts\\python.exe' -B tools\\prepare_s063_data.py --output-dir $out",
             "& 'C:\\data\\envs\\trading_framework\\Scripts\\python.exe' -B tools\\iterate_s063.py --output-dir $out --phase dev",
             "& 'C:\\data\\envs\\trading_framework\\Scripts\\python.exe' -B tools\\iterate_s063.py --output-dir $out --phase report",
             "```", ""]
    (output / "report.md").write_text("\n".join(text), encoding="utf-8")


def dashboard_series(output, summary, selection):
    """Daily-return series and trade marks behind every plottable dashboard row."""
    charts = list(summary.chart.dropna().unique())
    scopes = summary.drop_duplicates("chart").set_index("chart").scope
    daily = {}

    def load(folder):
        if folder not in daily:
            frame = read_csv(folder / "daily_returns.csv")
            frame["date"] = pd.to_datetime(frame["date"])
            daily[folder] = frame.set_index("date")
        return daily[folder]

    for chart in charts:
        load((output / chart).parent)
    calendar = pd.DatetimeIndex(sorted(set().union(*(frame.index for frame in daily.values()))))

    def encode(values):
        if not np.isfinite(values.to_numpy(dtype=float)).all():
            raise ValueError("S063 dashboard source contains non-finite daily returns")
        # Missing dates in the study's fixed-capital calendar remain cash.
        return np.rint(values.reindex(calendar).fillna(0).to_numpy(dtype=float) * 1e5).astype(int).tolist()

    bench = {}
    for name, label in [("SPY", "SPY"), ("QQQ", "QQQ_external")]:
        folder = output / "variants" / "baseline" / label
        if (folder / "daily_returns.csv").exists():
            bench[name] = encode(load(folder).b_day)
    series = {}
    for chart in charts:
        path = Path(chart)
        folder = (output / chart).parent
        frame = load(folder)
        close = path.stem == "trades_close"
        column = "close_r_day" if close or "next_open_r_day" not in frame else "next_open_r_day"
        entry = {"log_returns": encode(frame[column])}
        row = summary.loc[summary.chart == chart].iloc[0]
        tag = {"fixed external control": " [ext]", "portfolio": " [port]", "paper": " [paper]"}.get(row.scope, "")
        entry["label"] = row.variant + " · " + row.symbol + (" (close)" if close else "") + tag
        own = encode(frame.b_day)
        own_name = next((name for name, values in bench.items() if values == own), None)
        if own_name is not None:
            entry["own_benchmark"] = own_name
        else:
            entry["own_log_returns"] = own
        names = ["trades_close.csv"] if close else ["trades_next_open.csv", "trades.csv"]
        files = [folder / name for name in names] + sorted(folder.glob("*__trades.csv"))
        source = next((file for file in files if file.exists()), None)
        if source is not None:
            entry["trade_document"] = {
                "name": source.relative_to(output).as_posix(), "text": source.read_text(encoding="utf-8"),
            }
        description = folder / "report.md"
        if not description.exists():
            primary = summary.loc[(summary.variant == row.variant) & (summary.scope == "primary"), "chart"]
            if not primary.empty:
                description = (output / primary.iloc[0]).parent / "report.md"
        if description.exists():
            entry["description_document"] = {
                "name": description.relative_to(output).as_posix(),
                "text": description.read_text(encoding="utf-8"),
            }
        svg = folder / "summary.svg"
        if not svg.exists():
            svg = output / chart
        if svg.exists():
            entry["svg_url"] = quote(svg.relative_to(output).as_posix(), safe="/")
        if source is not None and scopes[chart] != "portfolio":
            trades = read_csv(source)
            if "fill" in trades:
                trades = trades.loc[trades.fill == ("close" if close else "next_open")]
            entries = calendar.searchsorted(pd.to_datetime(trades.entry_date))
            exits = calendar.searchsorted(pd.to_datetime(trades.exit_date))
            last = len(calendar) - 1
            entry["trades"] = [[int(min(e, last)), int(min(x, last)), round(float(r) * 100, 2)]
                          for e, x, r in zip(entries, exits, trades.ret)]
        series[chart] = entry
    default = [
        summary.loc[(summary.scope == "primary") & (summary.symbol == "SPY") & (summary.fill == "next_open")
                    & (summary.variant == name), "chart"].iloc[0]
        for name in dict.fromkeys(["baseline", selection["selected"]])
    ]
    return {
        "dates": [d.strftime("%Y-%m-%d") for d in calendar], "series": series, "benchmarks": bench,
        "split": str(SPLIT.date()), "selected": default, "return_scale": 1e5,
    }


def write_html(output, summary, selection):
    fields = ["variant", "symbol", "scope", "period", "fill", "trades", "sharpe", "pf", "total_log", "cagr_pct", "max_dd_pct", "win_pct", "trend", "random_pick_universe", "skill", "bias", "skill_pct", "evidence"]
    records = json.loads(summary[fields + ["chart"]].to_json(orient="records", double_precision=15))
    for row in records:
        row["series_id"] = row.pop("chart")
    generate_html(output / "dashboard.html", {
        "title": "S063 VIX MA Cross — control study",
        "status": "DEMOTED",
        "subtitle": f"DEV-selected control: {selection['selected']} · Daily timeframe · inspected TEST is not a fresh holdout",
        "links": {
            "Study report": "report.md", "Workbook": "study_variant_summary.xlsx",
            "Native SVG (entry-period trade statistics)": "summary.svg", "Blocked assets": "blocked_assets.csv",
        },
        "rows": records, "fields": fields, "ranking_period": "dev", **dashboard_series(output, summary, selection),
    })


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output-dir", type=Path, required=True)
    parser.add_argument("--phase", choices=["dev", "report"], required=True)
    args = parser.parse_args()
    if args.phase == "dev":
        dev_study(args.output_dir.resolve())
    else:
        publish(args.output_dir.resolve())


if __name__ == "__main__":
    main()
