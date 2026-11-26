//! Family 7 ETF timing studies: regime switches, vol-compression breakout, pairs, copper/gold tilt.

use chrono::{Datelike, NaiveDate};
use std::collections::BTreeMap;
use std::path::Path;

use crate::config::{split_csv, Config};
use crate::data::Panel;
use crate::engine::{last_valid_rows, swing_trades, SwingParams, Trade};
use crate::family2::blank_signals;
use crate::family4::{benchmark_returns, rebalance_days};
use crate::signals::{rolling_extreme, rolling_mean, wilder_atr, wilder_rsi, Signals};

pub const S069_NAME: &str = "s069_tlt_crash_hedge";
pub const S069_TITLE: &str = "S069 TLT Crash-Hedge Rotation";
pub const S070_NAME: &str = "s070_qqq_regime_tqqq";
pub const S070_TITLE: &str = "S070 QQQ Regime Switches with Real TQQQ";
pub const S102_NAME: &str = "s102_copper_gold_tilt";
pub const S102_TITLE: &str = "S102 Copper/Gold Ratio Equity Tilt";
pub const S065_NAME: &str = "s065_vol_compression";
pub const S065_TITLE: &str = "S065 Realized-Vol Compression Breakout";
pub const S071_NAME: &str = "s071_cointegrated_pairs";
pub const S071_TITLE: &str = "S071 Cointegrated ETF Pair Z-Score";
pub const S072_NAME: &str = "s072_gold_silver_ratio";
pub const S072_TITLE: &str = "S072 Gold/Silver Ratio Mean Reversion";
pub const S063_NAME: &str = "s063_vix_ma_regime";
pub const S063_TITLE: &str = "S063 VIX Moving-Average Crossover Regime";
pub const S064_NAME: &str = "s064_hurst_regime";
pub const S064_TITLE: &str = "S064 Hurst Exponent Regime Switch";
pub const S066_NAME: &str = "s066_zweig_breadth_thrust";
pub const S066_TITLE: &str = "S066 Zweig Breadth Thrust";
pub const S062_NAME: &str = "s062_vix_vxv_ratio";
pub const S062_TITLE: &str = "S062 VIX/VXV Ratio Spike";

pub(crate) fn symbol_index(panel: &Panel, name: &str) -> Result<usize, String> {
    panel
        .symbols
        .iter()
        .position(|symbol| symbol == name)
        .ok_or_else(|| format!("{name} is required in the universe"))
}

fn ret_series(close: &[f64]) -> Vec<f64> {
    let mut out = vec![f64::NAN; close.len()];
    for t in 1..close.len() {
        if close[t].is_finite() && close[t - 1].is_finite() && close[t - 1] > 0.0 {
            out[t] = close[t] / close[t - 1] - 1.0;
        }
    }
    out
}

fn realized_vol(returns: &[f64], day: usize, window: usize) -> f64 {
    if day + 1 < window {
        return f64::NAN;
    }
    let slice = &returns[day + 1 - window..=day];
    if slice.iter().any(|value| !value.is_finite()) {
        return f64::NAN;
    }
    let mean = slice.iter().sum::<f64>() / window as f64;
    (slice
        .iter()
        .map(|value| (value - mean).powi(2))
        .sum::<f64>()
        / (window - 1) as f64)
        .sqrt()
}

/// Per-day target-weight switches: a change in w[j][t] closes the old leg and opens
/// the new one at the configured fill (signal day t -> close[t] or open[t+1]).
pub(crate) fn switch_trades(
    panel: &Panel,
    weights: &[Vec<f64>],
    sig: &Signals,
    cfg: &Config,
    fill: &str,
) -> Result<Vec<Trade>, String> {
    if !matches!(fill, "close" | "next_open") {
        return Err(format!("{} does not support fill {fill:?}", cfg.strategy));
    }
    let n = panel.dates.len();
    let last = last_valid_rows(&panel.close);
    let borrow_per_bar = cfg.borrow_bps_annual / 10_000.0 / cfg.periods_per_year as f64;
    let mut trades = Vec::new();
    for j in 0..panel.symbols.len() {
        let Some(last_row) = last[j] else { continue };
        let cost = cfg.cost_for_symbol(&panel.symbols[j]);
        let mut open_pos: Option<(usize, usize, f64, f64)> = None; // (signal_day, entry_idx, entry_px, weight)
        let mut cur_w = 0.0f64;
        for t in 0..n {
            let w_raw = weights[j][t];
            let w = if w_raw.is_finite() { w_raw } else { cur_w };
            if (w - cur_w).abs() < 1e-9 {
                continue;
            }
            let fill_row = if fill == "next_open" { t + 1 } else { t };
            if fill_row > last_row || fill_row >= n {
                cur_w = w;
                continue;
            }
            let px = if fill == "next_open" {
                panel.open[j][fill_row]
            } else {
                panel.close[j][fill_row]
            };
            if !px.is_finite() || px <= 0.0 {
                cur_w = w;
                continue;
            }
            if let Some((sig_day, entry_idx, entry_px, old_w)) = open_pos.take() {
                let direction = old_w.signum();
                let gross = direction * (px / entry_px - 1.0);
                let borrow = if old_w < 0.0 {
                    borrow_per_bar * (fill_row - entry_idx + 1) as f64
                } else {
                    0.0
                };
                trades.push(Trade {
                    sym_idx: j,
                    signal_idx: sig_day,
                    entry_idx,
                    exit_idx: fill_row,
                    entry_px,
                    exit_px: px,
                    ret: gross - cost * 2.0 * old_w.abs() - borrow,
                    ret_gross: gross,
                    exit_reason: "rebalance",
                    hold: fill_row - entry_idx,
                    signal_value: sig.rsi[j][t],
                    weight: old_w,
                    entry_turnover: old_w.abs(),
                    exit_turnover: old_w.abs(),
                    weighted: true,
                    borrow_cost_per_bar: if old_w < 0.0 { borrow_per_bar } else { 0.0 },
                    dir_sign: 1.0,
                });
            }
            if w.abs() > 1e-9 {
                open_pos = Some((t, fill_row, px, w));
            }
            cur_w = w;
        }
        if let Some((sig_day, entry_idx, entry_px, w)) = open_pos {
            let px = panel.close[j][last_row];
            let direction = w.signum();
            let gross = direction * (px / entry_px - 1.0);
            let borrow = if w < 0.0 {
                borrow_per_bar * (last_row - entry_idx + 1) as f64
            } else {
                0.0
            };
            trades.push(Trade {
                sym_idx: j,
                signal_idx: sig_day,
                entry_idx,
                exit_idx: last_row,
                entry_px,
                exit_px: px,
                ret: gross - cost * 2.0 * w.abs() - borrow,
                ret_gross: gross,
                exit_reason: "censored",
                hold: last_row - entry_idx,
                signal_value: sig.rsi[j][last_row],
                weight: w,
                entry_turnover: w.abs(),
                exit_turnover: w.abs(),
                weighted: true,
                borrow_cost_per_bar: if w < 0.0 { borrow_per_bar } else { 0.0 },
                dir_sign: 1.0,
            });
        }
    }
    trades.sort_by(|a, b| {
        (a.entry_idx, &panel.symbols[a.sym_idx]).cmp(&(b.entry_idx, &panel.symbols[b.sym_idx]))
    });
    Ok(trades)
}

// S069: SPY above SMA -> SPY, else defensive (TLT primary, BIL variant).
pub fn compute_s069_signals(panel: &Panel, cfg: &Config) -> Result<Signals, String> {
    if !matches!(cfg.strategy_mode.as_str(), "daily" | "monthly") {
        return Err(format!("S069 strategy_mode must be daily|monthly, got {}", cfg.strategy_mode));
    }
    let spy = symbol_index(panel, "SPY")?;
    let defensive = symbol_index(panel, &cfg.defensive_asset)?;
    let n = panel.dates.len();
    let sma = rolling_mean(&panel.close[spy], cfg.sma_window);
    let mut result = blank_signals(panel, "spy_sma_dist");
    let mut weights = vec![vec![f64::NAN; n]; panel.symbols.len()];
    let monthly = cfg.strategy_mode == "monthly";
    let mut regime_on = false;
    for t in 0..n {
        result.tradable[spy][t] = panel.close[spy][t].is_finite();
        result.tradable[defensive][t] = panel.close[defensive][t].is_finite();
        result.pool[spy][t] = result.tradable[spy][t];
        result.pool[defensive][t] = result.tradable[defensive][t];
        if !panel.close[spy][t].is_finite() || !sma[t].is_finite() {
            continue;
        }
        result.rsi[spy][t] = panel.close[spy][t] / sma[t] - 1.0;
        let month_edge = t + 1 == n
            || panel.dates[t].month() != panel.dates[t + 1].month()
            || panel.dates[t].year() != panel.dates[t + 1].year();
        if !monthly || month_edge {
            regime_on = panel.close[spy][t] > sma[t];
        }
        let (w_spy, w_def) = if regime_on { (1.0, 0.0) } else { (0.0, 1.0) };
        weights[spy][t] = w_spy;
        weights[defensive][t] = w_def;
        result.signal[spy][t] = regime_on;
        result.signal[defensive][t] = !regime_on;
    }
    result.trade_weights = Some(weights);
    result.benchmark_returns = benchmark_returns(panel, "SPY");
    Ok(result)
}

pub fn s069_trades(panel: &Panel, sig: &Signals, cfg: &Config, fill: &str) -> Result<Vec<Trade>, String> {
    let weights = sig
        .trade_weights
        .as_ref()
        .ok_or_else(|| "S069 requires target weights".to_string())?;
    switch_trades(panel, weights, sig, cfg, fill)
}

// S070: RSI(14) hysteresis -> TQQQ capped; else QQQ above SMA, else defensive.
pub fn compute_s070_signals(panel: &Panel, cfg: &Config) -> Result<Signals, String> {
    let qqq = symbol_index(panel, "QQQ")?;
    let tqqq = symbol_index(panel, "TQQQ")?;
    let defensive = symbol_index(panel, &cfg.defensive_asset)?;
    let n = panel.dates.len();
    let rsi = wilder_rsi(&panel.close[qqq], cfg.rsi_len)?;
    let sma = rolling_mean(&panel.close[qqq], cfg.sma_window);
    let mut result = blank_signals(panel, "qqq_rsi14");
    let mut weights = vec![vec![f64::NAN; n]; panel.symbols.len()];
    let mut oversold = false;
    for t in 0..n {
        for &j in &[qqq, tqqq, defensive] {
            result.tradable[j][t] = panel.close[j][t].is_finite();
            result.pool[j][t] = result.tradable[j][t];
        }
        result.rsi[qqq][t] = rsi[t];
        if !rsi[t].is_finite() || !sma[t].is_finite() || !panel.close[tqqq][t].is_finite() {
            continue;
        }
        if !oversold && rsi[t] < cfg.oversold_in {
            oversold = true;
        } else if oversold && rsi[t] > cfg.oversold_out {
            oversold = false;
        }
        if oversold {
            weights[tqqq][t] = cfg.levered_cap;
            result.signal[tqqq][t] = true;
        } else if panel.close[qqq][t] > sma[t] {
            weights[qqq][t] = 1.0;
            result.signal[qqq][t] = true;
        } else {
            weights[defensive][t] = 1.0;
            result.signal[defensive][t] = true;
        }
    }
    result.trade_weights = Some(weights);
    result.benchmark_returns = benchmark_returns(panel, "QQQ");
    Ok(result)
}

pub fn s070_trades(panel: &Panel, sig: &Signals, cfg: &Config, fill: &str) -> Result<Vec<Trade>, String> {
    let weights = sig
        .trade_weights
        .as_ref()
        .ok_or_else(|| "S070 requires target weights".to_string())?;
    switch_trades(panel, weights, sig, cfg, fill)
}

// S102: weekly copper/gold tilt between cyclical {XLB,XLI} and defensive {XLP,XLU} baskets.
pub fn compute_s102_signals(panel: &Panel, cfg: &Config) -> Result<Signals, String> {
    if !matches!(cfg.signal_mode.as_str(), "copper_gold" | "momentum") {
        return Err(format!(
            "S102 signal_mode must be copper_gold|momentum, got {}",
            cfg.signal_mode
        ));
    }
    let n = panel.dates.len();
    let mut result = blank_signals(panel, "copper_gold");
    let mut weights = vec![vec![0.0; n]; panel.symbols.len()];
    let cyclical: Vec<usize> = split_csv(&cfg.cyclical_symbols)
        .iter()
        .map(|name| symbol_index(panel, name))
        .collect::<Result<_, _>>()?;
    let defensive: Vec<usize> = split_csv(&cfg.defensive_symbols)
        .iter()
        .map(|name| symbol_index(panel, name))
        .collect::<Result<_, _>>()?;
    let (cper, gld) = (symbol_index(panel, "CPER")?, symbol_index(panel, "GLD")?);
    let mom_days = (cfg.mom_window / 5).max(1);
    let mut ratio = vec![f64::NAN; n];
    let mut ratio_z = vec![f64::NAN; n];
    for t in 0..n {
        for &j in cyclical.iter().chain(&defensive) {
            result.tradable[j][t] = panel.close[j][t].is_finite();
            result.pool[j][t] = result.tradable[j][t];
        }
        if !panel.close[cper][t].is_finite() || !panel.close[gld][t].is_finite() {
            continue;
        }
        ratio[t] = panel.close[cper][t] / panel.close[gld][t];
        if t + 1 > cfg.z_window {
            let slice = &ratio[t + 1 - cfg.z_window..=t];
            if !slice.iter().any(|v| !v.is_finite()) {
                let mean = slice.iter().sum::<f64>() / cfg.z_window as f64;
                let sd = (slice.iter().map(|v| (v - mean).powi(2)).sum::<f64>()
                    / (cfg.z_window - 1) as f64)
                    .sqrt();
                if sd > 0.0 {
                    ratio_z[t] = (ratio[t] - mean) / sd;
                }
            }
        }
        result.rsi[cper][t] = ratio_z[t];
    }
    for &day in &rebalance_days(panel, &cfg.rebalance)? {
        let pick_cyclical = match cfg.signal_mode.as_str() {
            "momentum" => {
                let cyc: f64 = cyclical
                    .iter()
                    .filter_map(|&j| {
                        (day >= mom_days && panel.close[j][day].is_finite()
                            && panel.close[j][day - mom_days].is_finite())
                        .then(|| panel.close[j][day] / panel.close[j][day - mom_days] - 1.0)
                    })
                    .sum::<f64>()
                    / cyclical.len().max(1) as f64;
                let def: f64 = defensive
                    .iter()
                    .filter_map(|&j| {
                        (day >= mom_days && panel.close[j][day].is_finite()
                            && panel.close[j][day - mom_days].is_finite())
                        .then(|| panel.close[j][day] / panel.close[j][day - mom_days] - 1.0)
                    })
                    .sum::<f64>()
                    / defensive.len().max(1) as f64;
                cyc > def
            }
            _ => {
                day >= mom_days
                    && ratio[day].is_finite()
                    && ratio[day - mom_days].is_finite()
                    && ratio_z[day].is_finite()
                    && ratio[day] > ratio[day - mom_days]
                    && ratio_z[day] > 0.0
            }
        };
        let basket = if pick_cyclical { &cyclical } else { &defensive };
        for &j in basket {
            weights[j][day] = 1.0 / basket.len().max(1) as f64;
            result.signal[j][day] = true;
        }
        result.rsi[cper][day] = ratio_z[day];
    }
    result.trade_weights = Some(weights);
    result.benchmark_returns = benchmark_returns(panel, "SPY");
    Ok(result)
}

// S065: RV short/long compression arms stop orders at the N-day extremes.
pub fn compute_s065_signals(panel: &Panel, cfg: &Config) -> Result<Signals, String> {
    if cfg.rv_short == 0 || cfg.rv_long <= cfg.rv_short {
        return Err(format!(
            "S065 needs 0 < rv_short < rv_long, got {}/{}",
            cfg.rv_short, cfg.rv_long
        ));
    }
    let mut result = blank_signals(panel, "rv_ratio");
    for j in 0..panel.symbols.len() {
        let returns = ret_series(&panel.close[j]);
        for t in 0..panel.dates.len() {
            if !panel.close[j][t].is_finite() {
                continue;
            }
            result.tradable[j][t] = true;
            result.pool[j][t] = true;
            let (rv_s, rv_l) = (realized_vol(&returns, t, cfg.rv_short), realized_vol(&returns, t, cfg.rv_long));
            if rv_s.is_finite() && rv_l.is_finite() && rv_l > 0.0 {
                result.rsi[j][t] = rv_s / rv_l;
                if rv_s < cfg.rv_ratio * rv_l {
                    result.signal[j][t] = true;
                }
            }
        }
    }
    result.benchmark_returns = benchmark_returns(panel, "SPY");
    Ok(result)
}

/// Daily-bar approximation of the intraday stop-entry/stop-exit rules: entry fills at
/// max(open, buy_stop)/min(open, sell_stop), exits fill through the opposite N-day
/// extreme, and both-side triggers resolve to the side nearer the open.
pub fn s065_trades(panel: &Panel, sig: &Signals, cfg: &Config, fill: &str) -> Result<Vec<Trade>, String> {
    if fill != "stop" {
        return Err(format!("S065 supports fill \"stop\" only, got {fill:?}"));
    }
    let last = last_valid_rows(&panel.close);
    let mut trades = Vec::new();
    for j in 0..panel.symbols.len() {
        let Some(last_row) = last[j] else { continue };
        let cost = cfg.cost_for_symbol(&panel.symbols[j]);
        let hi = rolling_extreme(&panel.high[j], cfg.entry_window, false);
        let lo = rolling_extreme(&panel.low[j], cfg.entry_window, true);
        let exit_hi = rolling_extreme(&panel.high[j], cfg.exit_extreme_window, false);
        let exit_lo = rolling_extreme(&panel.low[j], cfg.exit_extreme_window, true);
        let mut armed: Option<(usize, usize, f64, f64)> = None; // (arm_day, expires, buy_level, sell_level)
        let mut pos: Option<(usize, usize, f64, f64)> = None; // (sig_day, entry_idx, entry_px, dir)
        for t in 0..=last_row {
            // manage open position first (stops evaluated on the day bar)
            if let Some((sig_day, entry_idx, entry_px, dir)) = pos {
                if t > entry_idx {
                    let mut exit: Option<(f64, &'static str)> = None;
                    if dir > 0.0 && exit_lo[t - 1].is_finite() && panel.low[j][t] <= exit_lo[t - 1] {
                        exit = Some((panel.open[j][t].min(exit_lo[t - 1]), "stop"));
                    } else if dir < 0.0
                        && exit_hi[t - 1].is_finite()
                        && panel.high[j][t] >= exit_hi[t - 1]
                    {
                        exit = Some((panel.open[j][t].max(exit_hi[t - 1]), "stop"));
                    }
                    if exit.is_none() && t - entry_idx >= cfg.max_hold {
                        exit = Some((panel.close[j][t], "time"));
                    }
                    if let Some((px, reason)) = exit {
                        if px.is_finite() && px > 0.0 {
                            let gross = dir * (px / entry_px - 1.0);
                            let borrow = if dir < 0.0 {
                                cfg.borrow_bps_annual / 10_000.0 / cfg.periods_per_year as f64
                                    * (t - entry_idx + 1) as f64
                            } else {
                                0.0
                            };
                            trades.push(Trade {
                                sym_idx: j,
                                signal_idx: sig_day,
                                entry_idx,
                                exit_idx: t,
                                entry_px,
                                exit_px: px,
                                ret: gross - cost * 2.0 - borrow,
                                ret_gross: gross,
                                exit_reason: reason,
                                hold: t - entry_idx,
                                signal_value: sig.rsi[j][sig_day],
                                weight: 1.0,
                                entry_turnover: 1.0,
                                exit_turnover: 1.0,
                                weighted: false,
                                borrow_cost_per_bar: 0.0,
                                dir_sign: 1.0,
                            });
                            pos = None;
                        }
                    }
                }
                continue;
            }
            if pos.is_none() {
                // arm orders on the compression signal (orders valid from the next session)
                if sig.signal[j][t]
                    && hi[t].is_finite()
                    && lo[t].is_finite()
                    && t + 1 <= last_row
                {
                    armed = Some((t, t + cfg.order_validity, hi[t], lo[t]));
                }
                if let Some((arm_day, expires, buy_level, sell_level)) = armed {
                    if t > expires {
                        armed = None;
                        continue;
                    }
                    if t <= arm_day {
                        continue;
                    }
                    let buy_hit = panel.high[j][t] >= buy_level;
                    let sell_hit = panel.low[j][t] <= sell_level;
                    if !buy_hit && !sell_hit {
                        continue;
                    }
                    let dir = if buy_hit && sell_hit {
                        if (buy_level - panel.open[j][t]).abs() <= (panel.open[j][t] - sell_level).abs()
                        {
                            1.0
                        } else {
                            -1.0
                        }
                    } else if buy_hit {
                        1.0
                    } else {
                        -1.0
                    };
                    let px = if dir > 0.0 {
                        panel.open[j][t].max(buy_level)
                    } else {
                        panel.open[j][t].min(sell_level)
                    };
                    if !px.is_finite() || px <= 0.0 {
                        continue;
                    }
                    pos = Some((t - 1, t, px, dir));
                    armed = None;
                }
            }
        }
        if let Some((sig_day, entry_idx, entry_px, dir)) = pos {
            let px = panel.close[j][last_row];
            let gross = dir * (px / entry_px - 1.0);
            trades.push(Trade {
                sym_idx: j,
                signal_idx: sig_day,
                entry_idx,
                exit_idx: last_row,
                entry_px,
                exit_px: px,
                ret: gross - cost * 2.0,
                ret_gross: gross,
                exit_reason: "censored",
                hold: last_row - entry_idx,
                signal_value: sig.rsi[j][sig_day],
                weight: 1.0,
                entry_turnover: 1.0,
                exit_turnover: 1.0,
                weighted: false,
                borrow_cost_per_bar: 0.0,
                dir_sign: 1.0,
            });
        }
    }
    trades.sort_by(|a, b| {
        (a.entry_idx, &panel.symbols[a.sym_idx]).cmp(&(b.entry_idx, &panel.symbols[b.sym_idx]))
    });
    Ok(trades)
}

// ---------------- S071 cointegrated ETF pairs ----------------

/// Small dense OLS: solve beta = argmin ||y - X beta||^2 via normal equations.
pub(crate) fn ols(x: &[Vec<f64>], y: &[f64]) -> Option<Vec<f64>> {
    let n = y.len();
    let p = x.len();
    let mut xtx = vec![vec![0.0; p]; p];
    let mut xty = vec![0.0; p];
    for row in 0..n {
        for a in 0..p {
            for b in 0..p {
                xtx[a][b] += x[a][row] * x[b][row];
            }
            xty[a] += x[a][row] * y[row];
        }
    }
    for i in 0..p {
        let mut pivot = i;
        for r in i + 1..p {
            if xtx[r][i].abs() > xtx[pivot][i].abs() {
                pivot = r;
            }
        }
        if xtx[pivot][i].abs() < 1e-12 {
            return None;
        }
        xtx.swap(i, pivot);
        xty.swap(i, pivot);
        for r in i + 1..p {
            let f = xtx[r][i] / xtx[i][i];
            for c in i..p {
                xtx[r][c] -= f * xtx[i][c];
            }
            xty[r] -= f * xty[i];
        }
    }
    let mut beta = vec![0.0; p];
    for i in (0..p).rev() {
        beta[i] = (xty[i] - (i + 1..p).map(|c| xtx[i][c] * beta[c]).sum::<f64>()) / xtx[i][i];
    }
    Some(beta)
}

pub(crate) fn ols_se(x: &[Vec<f64>], y: &[f64], beta: &[f64]) -> Option<Vec<f64>> {
    let n = y.len();
    let p = x.len();
    let mut resid = vec![0.0; n];
    for r in 0..n {
        resid[r] = y[r] - (0..p).map(|k| x[k][r] * beta[k]).sum::<f64>();
    }
    if n <= p {
        return None;
    }
    let sigma2 = resid.iter().map(|e| e * e).sum::<f64>() / (n - p) as f64;
    // invert X'X
    let mut xtx = vec![vec![0.0; p]; p];
    for r in 0..n {
        for a in 0..p {
            for b in 0..p {
                xtx[a][b] += x[a][r] * x[b][r];
            }
        }
    }
    // Gauss-Jordan on [X'X | I]
    let mut inv = vec![vec![0.0; p]; p];
    for i in 0..p {
        inv[i][i] = 1.0;
    }
    for i in 0..p {
        let mut pivot = i;
        for r in i + 1..p {
            if xtx[r][i].abs() > xtx[pivot][i].abs() {
                pivot = r;
            }
        }
        if xtx[pivot][i].abs() < 1e-12 {
            return None;
        }
        xtx.swap(i, pivot);
        inv.swap(i, pivot);
        let d = xtx[i][i];
        for c in 0..p {
            xtx[i][c] /= d;
            inv[i][c] /= d;
        }
        for r in 0..p {
            if r == i {
                continue;
            }
            let f = xtx[r][i];
            for c in 0..p {
                xtx[r][c] -= f * xtx[i][c];
                inv[r][c] -= f * inv[i][c];
            }
        }
    }
    Some((0..p).map(|k| (sigma2 * inv[k][k]).sqrt()).collect())
}

/// Engle-Granger residual ADF t-statistic on log-price residuals over a window.
pub(crate) fn pair_adf(log_a: &[f64], log_b: &[f64], lags: usize) -> Option<(f64, f64)> {
    let n = log_a.len();
    if n < 60 || lags + 2 >= n {
        return None;
    }
    // stage 1: logA = a + b*logB + e
    let xa = vec![vec![1.0; n], log_b.to_vec()];
    let beta = ols(&xa, log_a)?;
    let beta_b = beta[1];
    let resid: Vec<f64> = (0..n)
        .map(|t| log_a[t] - beta[0] - beta_b * log_b[t])
        .collect();
    // stage 2: d e_t = c + phi e_{t-1} + sum gamma_k d e_{t-k}
    let rows = n - 1 - lags;
    let mut x = vec![vec![0.0; rows]; 2 + lags];
    let mut y = vec![0.0; rows];
    for r in 0..rows {
        let t = lags + 1 + r;
        x[0][r] = 1.0;
        x[1][r] = resid[t - 1];
        for k in 0..lags {
            x[2 + k][r] = resid[t - 1 - k] - resid[t - 2 - k];
        }
        y[r] = resid[t] - resid[t - 1];
    }
    let beta2 = ols(&x, &y)?;
    let se = ols_se(&x, &y, &beta2)?;
    Some((beta2[1] / se[1], beta_b))
}

pub(crate) fn adf_critical(max_p: f64) -> f64 {
    // MacKinnon asymptotic values, constant included, no trend
    if max_p <= 0.01 {
        -3.43
    } else if max_p <= 0.05 {
        -2.86
    } else {
        -2.57
    }
}

struct PairState {
    a: usize,
    b: usize,
    active: bool,
    dir: f64,      // +1 long spread (long B, short A); -1 short spread
    hedge: f64,    // beta from Engle-Granger stage 1
    entry_px_a: f64,
    entry_px_b: f64,
    sig_day: usize,
    entry_idx: usize,
}

pub fn compute_s071_signals(panel: &Panel, cfg: &Config) -> Result<Signals, String> {
    let pairs: Vec<(String, String)> = split_csv(&cfg.pairs)
        .into_iter()
        .filter_map(|entry| {
            let mut parts = entry.split(':');
            Some((parts.next()?.to_string(), parts.next()?.to_string()))
        })
        .collect();
    if pairs.is_empty() {
        return Err("S071 requires a `pairs` list like 'SPY:IVV,TLT:IEF'".into());
    }
    let n = panel.dates.len();
    let mut result = blank_signals(panel, "pair_z");
    for j in 0..panel.symbols.len() {
        for t in 0..n {
            result.tradable[j][t] = panel.close[j][t].is_finite();
            result.pool[j][t] = result.tradable[j][t];
        }
    }
    // monthly verification rows
    let formation = cfg.formation_window;
    for pair in &pairs {
        let a = symbol_index(panel, &pair.0)?;
        let b = symbol_index(panel, &pair.1)?;
        for t in formation..n {
            let month_edge = t + 1 == n
                || panel.dates[t].month() != panel.dates[t + 1].month()
                || panel.dates[t].year() != panel.dates[t + 1].year();
            if !month_edge {
                continue;
            }
            let win: Vec<f64> = (t + 1 - formation..=t).map(|u| panel.close[a][u].ln()).collect();
            let winb: Vec<f64> = (t + 1 - formation..=t).map(|u| panel.close[b][u].ln()).collect();
            if win.iter().chain(&winb).any(|v| !v.is_finite()) {
                continue;
            }
            if let Some((tstat, _hedge)) = pair_adf(&win, &winb, cfg.adf_lags) {
                if tstat < adf_critical(cfg.adf_max_p) {
                    result.rsi[a][t] = tstat;
                }
            }
        }
    }
    result.benchmark_returns = benchmark_returns(panel, "SPY");
    Ok(result)
}

/// Monthly ADF-verified z-band entries and exits; two weighted legs per pair.
pub fn s071_trades(panel: &Panel, _sig: &Signals, cfg: &Config, fill: &str) -> Result<Vec<Trade>, String> {
    if !matches!(fill, "close" | "next_open") {
        return Err(format!("S071 does not support fill {fill:?}"));
    }
    let pairs: Vec<(String, String)> = split_csv(&cfg.pairs)
        .into_iter()
        .filter_map(|entry| {
            let mut parts = entry.split(':');
            Some((parts.next()?.to_string(), parts.next()?.to_string()))
        })
        .collect();
    let n = panel.dates.len();
    let borrow_per_bar = cfg.borrow_bps_annual / 10_000.0 / cfg.periods_per_year as f64;
    let mut trades = Vec::new();
    for pair in &pairs {
        let a = symbol_index(panel, &pair.0)?;
        let b = symbol_index(panel, &pair.1)?;
        let mut state = PairState {
            a,
            b,
            active: false,
            dir: 0.0,
            hedge: 1.0,
            entry_px_a: 0.0,
            entry_px_b: 0.0,
            sig_day: 0,
            entry_idx: 0,
        };
        let log_a: Vec<f64> = panel.close[a].iter().map(|v| if v.is_finite() && *v > 0.0 { v.ln() } else { f64::NAN }).collect();
        let log_b: Vec<f64> = panel.close[b].iter().map(|v| if v.is_finite() && *v > 0.0 { v.ln() } else { f64::NAN }).collect();
        let resid_at = |t: usize, hedge: f64| -> f64 {
            if log_a[t].is_finite() && log_b[t].is_finite() {
                log_a[t] - hedge * log_b[t]
            } else {
                f64::NAN
            }
        };
        for t in 0..n {
            let month_edge = t + 1 == n
                || panel.dates[t].month() != panel.dates[t + 1].month()
                || panel.dates[t].year() != panel.dates[t + 1].year();
            if month_edge && t >= cfg.formation_window {
                let win: Vec<f64> = (t + 1 - cfg.formation_window..=t).map(|u| log_a[u]).collect();
                let winb: Vec<f64> = (t + 1 - cfg.formation_window..=t).map(|u| log_b[u]).collect();
                let adf = if win.iter().chain(&winb).any(|v| !v.is_finite()) {
                    None
                } else {
                    pair_adf(&win, &winb, cfg.adf_lags)
                };
                state.active = adf
                    .as_ref()
                    .is_some_and(|(tstat, _)| *tstat < adf_critical(cfg.adf_max_p));
                if let Some((_, hedge)) = &adf {
                    state.hedge = hedge.max(0.05);
                }
                if !state.active && state.dir != 0.0 {
                    // monthly re-verification failed: close at fill
                    let fill_row = if fill == "next_open" { t + 1 } else { t };
                    if fill_row < n {
                        let px_a = if fill == "next_open" { panel.open[a][fill_row] } else { panel.close[a][fill_row] };
                        let px_b = if fill == "next_open" { panel.open[b][fill_row] } else { panel.close[b][fill_row] };
                        push_pair_legs(&mut trades, panel, cfg, &state, px_a, px_b, fill_row, "inactive", borrow_per_bar);
                        state.dir = 0.0;
                    }
                }
            }
            if state.dir == 0.0 {
                if !state.active || t + 1 < cfg.z_window {
                    continue;
                }
                let slice: Vec<f64> = (t + 1 - cfg.z_window..=t)
                    .map(|u| resid_at(u, state.hedge))
                    .collect();
                if slice.iter().any(|v| !v.is_finite()) {
                    continue;
                }
                let mean = slice.iter().sum::<f64>() / cfg.z_window as f64;
                let sd = (slice.iter().map(|v| (v - mean).powi(2)).sum::<f64>()
                    / (cfg.z_window - 1) as f64)
                    .sqrt();
                if sd <= 0.0 {
                    continue;
                }
                let z = (resid_at(t, state.hedge) - mean) / sd;
                // spread = log(Pa/Pb): high z -> short A, long hedge*B
                let dir = if z > cfg.z_entry {
                    -1.0
                } else if z < -cfg.z_entry {
                    1.0
                } else {
                    continue;
                };
                let fill_row = if fill == "next_open" { t + 1 } else { t };
                if fill_row >= n {
                    continue;
                }
                let px_a = if fill == "next_open" { panel.open[a][fill_row] } else { panel.close[a][fill_row] };
                let px_b = if fill == "next_open" { panel.open[b][fill_row] } else { panel.close[b][fill_row] };
                if !px_a.is_finite() || !px_b.is_finite() || px_a <= 0.0 || px_b <= 0.0 {
                    continue;
                }
                state.dir = dir;
                state.entry_px_a = px_a;
                state.entry_px_b = px_b;
                state.sig_day = t;
                state.entry_idx = fill_row;
            } else if state.dir != 0.0 {
                let slice: Vec<f64> = (t + 1 - cfg.z_window..=t)
                    .map(|u| resid_at(u, state.hedge))
                    .collect();
                if slice.iter().any(|v| !v.is_finite()) {
                    continue;
                }
                let mean = slice.iter().sum::<f64>() / cfg.z_window as f64;
                let sd = (slice.iter().map(|v| (v - mean).powi(2)).sum::<f64>()
                    / (cfg.z_window - 1) as f64)
                    .sqrt();
                if sd <= 0.0 {
                    continue;
                }
                let z = (resid_at(t, state.hedge) - mean) / sd;
                let exit = (state.dir < 0.0 && z < cfg.z_exit_short)
                    || (state.dir > 0.0 && z > cfg.z_exit_long);
                if exit {
                    let fill_row = if fill == "next_open" { t + 1 } else { t };
                    if fill_row >= n {
                        continue;
                    }
                    let px_a = if fill == "next_open" { panel.open[a][fill_row] } else { panel.close[a][fill_row] };
                    let px_b = if fill == "next_open" { panel.open[b][fill_row] } else { panel.close[b][fill_row] };
                    push_pair_legs(&mut trades, panel, cfg, &state, px_a, px_b, fill_row, "z_exit", borrow_per_bar);
                    state.dir = 0.0;
                }
            }
        }
        if state.dir != 0.0 {
            push_pair_legs(
                &mut trades,
                panel,
                cfg,
                &state,
                panel.close[a][n - 1],
                panel.close[b][n - 1],
                n - 1,
                "censored",
                borrow_per_bar,
            );
        }
    }
    trades.sort_by(|a, b| {
        (a.entry_idx, &panel.symbols[a.sym_idx]).cmp(&(b.entry_idx, &panel.symbols[b.sym_idx]))
    });
    Ok(trades)
}

#[allow(clippy::too_many_arguments)]
fn push_pair_legs(
    trades: &mut Vec<Trade>,
    panel: &Panel,
    cfg: &Config,
    state: &PairState,
    px_a: f64,
    px_b: f64,
    exit_idx: usize,
    reason: &'static str,
    borrow_per_bar: f64,
) {
    if !px_a.is_finite() || !px_b.is_finite() {
        return;
    }
    let hedge = state.hedge;
    // dollar weights normalized so |wa| + |wb| = 1; dir=-1 => short A, long B
    let wa = state.dir * 1.0 / (1.0 + hedge);
    let wb = -state.dir * hedge / (1.0 + hedge);
    for (j, w, entry_px, exit_px) in [
        (state.a, wa, state.entry_px_a, px_a),
        (state.b, wb, state.entry_px_b, px_b),
    ] {
        if w.abs() < 1e-9 {
            continue;
        }
        let direction = w.signum();
        let gross = direction * (exit_px / entry_px - 1.0);
        let cost = cfg.cost_for_symbol(&panel.symbols[j]);
        let borrow = if w < 0.0 {
            borrow_per_bar * (exit_idx - state.entry_idx + 1) as f64
        } else {
            0.0
        };
        trades.push(Trade {
            sym_idx: j,
            signal_idx: state.sig_day,
            entry_idx: state.entry_idx,
            exit_idx,
            entry_px,
            exit_px,
            ret: gross - cost * 2.0 * w.abs() - borrow,
            ret_gross: gross,
            exit_reason: reason,
            hold: exit_idx - state.entry_idx,
            signal_value: state.dir,
            weight: w,
            entry_turnover: w.abs(),
            exit_turnover: w.abs(),
            weighted: true,
            borrow_cost_per_bar: if w < 0.0 { borrow_per_bar } else { 0.0 },
            dir_sign: 1.0,
        });
    }
}

// ---------------- S072 gold/silver ratio mean reversion ----------------

/// Trailing OLS slope of log_a on log_b (regression hedge ratio);
/// `hedge_mode` "ratio" forces a fixed 1.0 hedge.
fn rolling_hedge(log_a: &[f64], log_b: &[f64], t: usize, window: usize, mode: &str) -> f64 {
    if mode == "ratio" {
        return 1.0;
    }
    if t + 1 < window {
        return f64::NAN;
    }
    let x = &log_b[t + 1 - window..=t];
    let y = &log_a[t + 1 - window..=t];
    if x.iter().chain(y.iter()).any(|v| !v.is_finite()) {
        return f64::NAN;
    }
    let n = window as f64;
    let mx = x.iter().sum::<f64>() / n;
    let my = y.iter().sum::<f64>() / n;
    let (mut sxy, mut sxx) = (0.0, 0.0);
    for i in 0..x.len() {
        sxy += (x[i] - mx) * (y[i] - my);
        sxx += (x[i] - mx) * (x[i] - mx);
    }
    if sxx <= 0.0 {
        f64::NAN
    } else {
        sxy / sxx
    }
}

/// Z-score of the hedged spread residual over the trailing `window`.
fn spread_z(log_a: &[f64], log_b: &[f64], hedge: f64, t: usize, window: usize) -> f64 {
    if !hedge.is_finite() || t + 1 < window {
        return f64::NAN;
    }
    let (mut sum, mut sq) = (0.0, 0.0);
    for u in t + 1 - window..=t {
        let r = log_a[u] - hedge * log_b[u];
        if !r.is_finite() {
            return f64::NAN;
        }
        sum += r;
        sq += r * r;
    }
    let n = window as f64;
    let mean = sum / n;
    let var = (sq - sum * mean) / (n - 1.0);
    if var <= 0.0 {
        return f64::NAN;
    }
    (log_a[t] - hedge * log_b[t] - mean) / var.sqrt()
}

pub fn compute_s072_signals(panel: &Panel, cfg: &Config) -> Result<Signals, String> {
    let pairs: Vec<(String, String)> = split_csv(&cfg.pairs)
        .into_iter()
        .filter_map(|entry| {
            let mut parts = entry.split(':');
            Some((parts.next()?.to_string(), parts.next()?.to_string()))
        })
        .collect();
    if pairs.is_empty() {
        return Err("S072 requires a `pairs` list like 'GLD:SLV'".into());
    }
    let n = panel.dates.len();
    let mut result = blank_signals(panel, "spread_z");
    for j in 0..panel.symbols.len() {
        for t in 0..n {
            result.tradable[j][t] = panel.close[j][t].is_finite();
            result.pool[j][t] = result.tradable[j][t];
        }
    }
    for pair in &pairs {
        let a = symbol_index(panel, &pair.0)?;
        let b = symbol_index(panel, &pair.1)?;
        let log_a: Vec<f64> = panel.close[a]
            .iter()
            .map(|v| if v.is_finite() && *v > 0.0 { v.ln() } else { f64::NAN })
            .collect();
        let log_b: Vec<f64> = panel.close[b]
            .iter()
            .map(|v| if v.is_finite() && *v > 0.0 { v.ln() } else { f64::NAN })
            .collect();
        let mut hedge = 1.0;
        for t in 0..n {
            let h = rolling_hedge(&log_a, &log_b, t, cfg.formation_window, &cfg.hedge_mode);
            if h.is_finite() {
                hedge = h;
            }
            let z = spread_z(&log_a, &log_b, hedge, t, cfg.z_window);
            result.rsi[a][t] = z;
            result.rsi[b][t] = z;
        }
    }
    Ok(result)
}

/// Z-band mean-reversion pair trades on the gold/silver ratio; two weighted legs
/// per position, same accounting as S071. `signal_mode` "qs_rsi" reproduces the
/// published Quantified Strategies overlay (RSI(rsi_len) > rsi_threshold -> long
/// leg A / short leg B, exit RSI < exit_rsi, equal-dollar legs).
pub fn s072_trades(panel: &Panel, _sig: &Signals, cfg: &Config, fill: &str) -> Result<Vec<Trade>, String> {
    if !matches!(fill, "close" | "next_open") {
        return Err(format!("S072 does not support fill {fill:?}"));
    }
    if !matches!(cfg.hedge_mode.as_str(), "ols" | "ratio") {
        return Err(format!("S072 hedge_mode must be ols|ratio, got {}", cfg.hedge_mode));
    }
    if !matches!(cfg.leg_mode.as_str(), "both" | "long_spread" | "short_spread") {
        return Err(format!(
            "S072 leg_mode must be both|long_spread|short_spread, got {}",
            cfg.leg_mode
        ));
    }
    if !matches!(cfg.signal_mode.as_str(), "z" | "qs_rsi") {
        return Err(format!("S072 signal_mode must be z|qs_rsi, got {}", cfg.signal_mode));
    }
    let pairs: Vec<(String, String)> = split_csv(&cfg.pairs)
        .into_iter()
        .filter_map(|entry| {
            let mut parts = entry.split(':');
            Some((parts.next()?.to_string(), parts.next()?.to_string()))
        })
        .collect();
    let n = panel.dates.len();
    let borrow_per_bar = cfg.borrow_bps_annual / 10_000.0 / cfg.periods_per_year as f64;
    let fill_px = |j: usize, row: usize| -> f64 {
        if fill == "next_open" {
            panel.open[j][row]
        } else {
            panel.close[j][row]
        }
    };
    let mut trades = Vec::new();
    for pair in &pairs {
        let a = symbol_index(panel, &pair.0)?;
        let b = symbol_index(panel, &pair.1)?;
        let rsi_a = if cfg.signal_mode == "qs_rsi" {
            wilder_rsi(&panel.close[a], cfg.rsi_len)?
        } else {
            Vec::new()
        };
        let mut state = PairState {
            a,
            b,
            active: true,
            dir: 0.0,
            hedge: 1.0,
            entry_px_a: 0.0,
            entry_px_b: 0.0,
            sig_day: 0,
            entry_idx: 0,
        };
        let log_a: Vec<f64> = panel.close[a]
            .iter()
            .map(|v| if v.is_finite() && *v > 0.0 { v.ln() } else { f64::NAN })
            .collect();
        let log_b: Vec<f64> = panel.close[b]
            .iter()
            .map(|v| if v.is_finite() && *v > 0.0 { v.ln() } else { f64::NAN })
            .collect();
        let mut cur_hedge = 1.0;
        for t in 0..n {
            let h = rolling_hedge(&log_a, &log_b, t, cfg.formation_window, &cfg.hedge_mode);
            if h.is_finite() {
                cur_hedge = h;
            }
            let z = spread_z(&log_a, &log_b, cur_hedge, t, cfg.z_window);
            if state.dir == 0.0 {
                let dir = if cfg.signal_mode == "qs_rsi" {
                    if rsi_a[t].is_finite() && rsi_a[t] > cfg.rsi_threshold {
                        1.0
                    } else {
                        continue;
                    }
                } else {
                    if !z.is_finite() {
                        continue;
                    }
                    if z > cfg.z_entry && cfg.leg_mode != "long_spread" {
                        -1.0
                    } else if z < -cfg.z_entry && cfg.leg_mode != "short_spread" {
                        1.0
                    } else {
                        continue;
                    }
                };
                let fill_row = if fill == "next_open" { t + 1 } else { t };
                if fill_row >= n {
                    continue;
                }
                let px_a = fill_px(a, fill_row);
                let px_b = fill_px(b, fill_row);
                if !px_a.is_finite() || !px_b.is_finite() || px_a <= 0.0 || px_b <= 0.0 {
                    continue;
                }
                state.dir = dir;
                // the published QS overlay is equal-dollar; the z-spec uses the
                // rolling regression hedge frozen at entry for position weights
                state.hedge = if cfg.signal_mode == "qs_rsi" {
                    1.0
                } else {
                    cur_hedge.max(0.05)
                };
                state.entry_px_a = px_a;
                state.entry_px_b = px_b;
                state.sig_day = t;
                state.entry_idx = fill_row;
            } else {
                let reason = if cfg.signal_mode == "qs_rsi" {
                    if rsi_a[t].is_finite() && rsi_a[t] < cfg.exit_rsi {
                        Some("rsi_exit")
                    } else {
                        None
                    }
                } else {
                    if !z.is_finite() {
                        continue;
                    }
                    if (state.dir < 0.0 && z < cfg.z_exit_short)
                        || (state.dir > 0.0 && z > cfg.z_exit_long)
                    {
                        Some("z_exit")
                    } else if cfg.z_stop > 0.0
                        && ((state.dir < 0.0 && z > cfg.z_stop)
                            || (state.dir > 0.0 && z < -cfg.z_stop))
                    {
                        Some("z_stop")
                    } else {
                        None
                    }
                };
                let reason = if reason.is_none()
                    && cfg.max_hold > 0
                    && t - state.entry_idx >= cfg.max_hold
                {
                    Some("time")
                } else {
                    reason
                };
                if let Some(reason) = reason {
                    let fill_row = if fill == "next_open" { t + 1 } else { t };
                    if fill_row >= n {
                        continue;
                    }
                    let px_a = fill_px(a, fill_row);
                    let px_b = fill_px(b, fill_row);
                    push_pair_legs(&mut trades, panel, cfg, &state, px_a, px_b, fill_row, reason, borrow_per_bar);
                    state.dir = 0.0;
                }
            }
        }
        if state.dir != 0.0 {
            push_pair_legs(
                &mut trades,
                panel,
                cfg,
                &state,
                panel.close[a][n - 1],
                panel.close[b][n - 1],
                n - 1,
                "censored",
                borrow_per_bar,
            );
        }
    }
    trades.sort_by(|a, b| {
        (a.entry_idx, &panel.symbols[a.sym_idx]).cmp(&(b.entry_idx, &panel.symbols[b.sym_idx]))
    });
    Ok(trades)
}

// ---------------- S063 VIX moving-average crossover regime ----------------

/// CBOE VIX history CSV (DATE,OPEN,HIGH,LOW,CLOSE; %m/%d/%Y or %Y-%m-%d dates).
fn read_vix_history(path: &str) -> Result<Vec<(NaiveDate, f64)>, String> {
    if path.trim().is_empty() {
        return Err("S063 requires vix_file (CBOE VIX daily history CSV)".into());
    }
    let path = Path::new(path);
    let mut reader = csv::ReaderBuilder::new()
        .from_path(path)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    let headers = reader
        .headers()
        .map_err(|error| format!("{}: {error}", path.display()))?
        .clone();
    let column = |names: &[&str]| {
        names
            .iter()
            .find_map(|name| {
                headers
                    .iter()
                    .position(|header| header.trim().eq_ignore_ascii_case(name))
            })
            .ok_or_else(|| format!("{}: missing {:?} column", path.display(), names[0]))
    };
    let date_col = column(&["date"])?;
    let close_col = column(&["close", "vix close"])?;
    let mut rows = vec![];
    for (row, result) in reader.records().enumerate() {
        let record =
            result.map_err(|error| format!("{} row {}: {error}", path.display(), row + 2))?;
        let raw = record.get(date_col).unwrap_or_default().trim();
        let date = NaiveDate::parse_from_str(raw, "%m/%d/%Y")
            .or_else(|_| NaiveDate::parse_from_str(raw, "%Y-%m-%d"))
            .map_err(|error| {
                format!("{} row {}: bad date {raw:?}: {error}", path.display(), row + 2)
            })?;
        let close: f64 = record
            .get(close_col)
            .unwrap_or_default()
            .trim()
            .parse()
            .unwrap_or(f64::NAN);
        if close.is_finite() && close > 0.0 {
            rows.push((date, close));
        }
    }
    rows.sort_by_key(|row| row.0);
    rows.dedup_by_key(|row| row.0);
    if rows.is_empty() {
        return Err(format!("{}: no VIX rows", path.display()));
    }
    Ok(rows)
}

// S063: long the risk asset while the short VIX MA sits below the long VIX MA
// (entry also needs VIX falling over `vix_fall_window`); flat/defensive otherwise.
fn s063_confirmation(close: &[f64], volume: &[f64], mode: &str, window: usize) -> Vec<bool> {
    let n = close.len();
    match mode {
        "" | "none" => vec![true; n],
        "volume" => {
            let mean = rolling_mean(volume, window);
            (0..n).map(|t| mean[t] > 0.0 && volume[t] >= mean[t]).collect()
        }
        "ema" => {
            let average = crate::ta_indicators::ema(close, window);
            (0..n).map(|t| close[t] > average[t]).collect()
        }
        "volumatic_trend" => {
            let mut filtered = vec![f64::NAN; n];
            for t in 3..n {
                filtered[t] = (close[t - 3] + 2.0 * close[t - 2]
                    + 2.0 * close[t - 1] + close[t]) / 6.0;
            }
            let slow = crate::ta_indicators::ema(&filtered, window);
            let fast = crate::ta_indicators::ema(close, window);
            (0..n).map(|t| t > 0 && slow[t - 1] < fast[t]).collect()
        }
        "vidya" => {
            // CMO-adaptive average, price-seeded; not a copy of the Pine bands/volume study.
            let mut adaptive = vec![f64::NAN; n];
            let alpha = 2.0 / (window as f64 + 1.0);
            let mut state = f64::NAN;
            for t in 10..n {
                let changes: Vec<_> = (t - 9..=t).map(|u| close[u] - close[u - 1]).collect();
                if changes.iter().any(|v| !v.is_finite()) {
                    state = f64::NAN;
                    continue;
                }
                let movement: f64 = changes.iter().map(|v| v.abs()).sum();
                let cmo = if movement > 0.0 {
                    changes.iter().sum::<f64>().abs() / movement
                } else { 0.0 };
                state = if state.is_finite() {
                    alpha * cmo * close[t] + (1.0 - alpha * cmo) * state
                } else { close[t] };
                adaptive[t] = state;
            }
            let average = rolling_mean(&adaptive, 15);
            (0..n).map(|t| close[t] > average[t]).collect()
        }
        _ => unreachable!("confirmation mode validated"),
    }
}

fn s063_manage_weights(weights: &mut [f64], close: &[f64], trailing_pct: f64) {
    let mut peak = 0.0f64;
    let mut previous = 0.0f64;
    let mut stopped = 0.0f64;
    for t in 0..weights.len() {
        let desired = weights[t];
        let sign = if desired == 0.0 { 0.0 } else { desired.signum() };
        if sign != stopped {
            stopped = 0.0;
        }
        if trailing_pct > 0.0 && previous != 0.0 && close[t].is_finite() {
            let direction = previous.signum();
            peak = if direction > 0.0 { peak.max(close[t]) } else { peak.min(close[t]) };
            let hit = if direction > 0.0 {
                close[t] <= peak * (1.0 - trailing_pct / 100.0)
            } else {
                close[t] >= peak * (1.0 + trailing_pct / 100.0)
            };
            if hit && sign == direction {
                stopped = direction;
            }
        }
        weights[t] = if stopped != 0.0 && sign == stopped { 0.0 } else { desired };
        if previous == 0.0 || weights[t] == 0.0 || weights[t].signum() != previous.signum() {
            peak = close[t];
        }
        previous = weights[t];
    }
}

pub fn compute_s063_signals(panel: &Panel, cfg: &Config) -> Result<Signals, String> {
    if !matches!(cfg.s063_confirmation.as_str(), "" | "none" | "ema" | "volume" | "vidya" | "volumatic_trend")
        || cfg.s063_confirmation_window == 0
        || !cfg.s063_trailing_pct.is_finite()
        || !(0.0..100.0).contains(&cfg.s063_trailing_pct)
        || !matches!(cfg.s063_position.as_str(), "" | "long_flat" | "short_flat" | "long_short")
    {
        return Err("S063 invalid confirmation, window, trailing percentage, or position mode".into());
    }
    if !matches!(cfg.regime_mode.as_str(), "hysteresis" | "strict") {
        return Err(format!(
            "S063 regime_mode must be hysteresis|strict, got {:?}",
            cfg.regime_mode
        ));
    }
    if cfg.vix_ma_short == 0 || cfg.vix_ma_long <= cfg.vix_ma_short {
        return Err(format!(
            "S063 needs 0 < vix_ma_short < vix_ma_long, got {}/{}",
            cfg.vix_ma_short, cfg.vix_ma_long
        ));
    }
    let risk = symbol_index(panel, &cfg.risk_symbol)?;
    let defensive = match cfg.defensive_asset.trim() {
        "" | "cash" | "CASH" => None,
        name => Some(symbol_index(panel, name)?),
    };
    if defensive.is_some() && matches!(cfg.s063_position.as_str(), "short_flat" | "long_short") {
        return Err("S063 short controls require cash risk-off".into());
    }
    let n = panel.dates.len();
    let vix = read_vix_history(&cfg.vix_file)?;
    let vix_close: Vec<f64> = vix.iter().map(|row| row.1).collect();
    let ma_short = rolling_mean(&vix_close, cfg.vix_ma_short);
    let ma_long = rolling_mean(&vix_close, cfg.vix_ma_long);
    let price_sma = if cfg.price_sma_gate > 0 {
        rolling_mean(&panel.close[risk], cfg.price_sma_gate)
    } else {
        vec![f64::NAN; n]
    };
    let mut result = blank_signals(panel, "vix_ma_spread");
    let confirmed = s063_confirmation(&panel.close[risk], &panel.volume[risk],
        &cfg.s063_confirmation, cfg.s063_confirmation_window);
    let mut weights = vec![vec![0.0; n]; panel.symbols.len()];
    let mut long = false;
    let mut vi = 0usize;
    for t in 0..n {
        while vi + 1 < vix.len() && vix[vi + 1].0 <= panel.dates[t] {
            vi += 1;
        }
        let mapped = vix[vi].0 <= panel.dates[t];
        result.tradable[risk][t] = panel.close[risk][t].is_finite() && mapped;
        result.pool[risk][t] = result.tradable[risk][t];
        if let Some(d) = defensive {
            result.tradable[d][t] = panel.close[d][t].is_finite() && mapped;
            result.pool[d][t] = result.tradable[d][t];
        }
        if !mapped {
            continue;
        }
        let (ms, ml, vx) = (ma_short[vi], ma_long[vi], vix_close[vi]);
        if !ms.is_finite() || !ml.is_finite() {
            continue;
        }
        result.rsi[risk][t] = ms - ml;
        let vix_falling = cfg.vix_fall_window == 0
            || (vi >= cfg.vix_fall_window && vx < vix_close[vi - cfg.vix_fall_window]);
        let enter = ms < ml && vix_falling && confirmed[t];
        let exit = ms > ml;
        let level_off = cfg.vix_level_exit > 0.0 && vx > cfg.vix_level_exit;
        let price_ok = cfg.price_sma_gate == 0
            || (price_sma[t].is_finite() && panel.close[risk][t] > price_sma[t]);
        long = if cfg.regime_mode == "strict" || !long {
            enter && price_ok && !level_off
        } else {
            !(exit || level_off || !price_ok || !confirmed[t])
        };
        weights[risk][t] = if long { 1.0 } else { 0.0 };
        result.signal[risk][t] = long;
        if let Some(d) = defensive {
            weights[d][t] = if long { 0.0 } else { 1.0 };
            result.signal[d][t] = !long;
        }
    }
    if cfg.s063_position == "short_flat" || cfg.s063_position == "long_short" {
        for t in 0..n {
            if result.rsi[risk][t].is_finite() {
                weights[risk][t] = if weights[risk][t] > 0.0 {
                    if cfg.s063_position == "long_short" { 1.0 } else { 0.0 }
                } else { -1.0 };
            }
        }
    }
    s063_manage_weights(&mut weights[risk], &panel.close[risk], cfg.s063_trailing_pct);
    for t in 0..n {
        result.signal[risk][t] = weights[risk][t] != 0.0;
        if let Some(d) = defensive {
            if result.rsi[risk][t].is_finite() {
                weights[d][t] = if weights[risk][t] == 0.0 { 1.0 } else { 0.0 };
                result.signal[d][t] = weights[d][t] != 0.0;
            }
        }
    }
    result.trade_weights = Some(weights);
    result.benchmark_returns = benchmark_returns(panel, &cfg.risk_symbol);
    Ok(result)
}

#[cfg(test)]
mod s063_iteration_tests {
        use super::*;

        #[test]
        fn confirmation_is_causal_and_warms_up() {
            let close: Vec<f64> = (0..100).map(|t| 100.0 + t as f64).collect();
            for mode in ["ema", "vidya", "volumatic_trend", "volume"] {
                let full = s063_confirmation(&close, &vec![100.0; 100], mode, 20);
                let prefix = s063_confirmation(&close[..60], &vec![100.0; 60], mode, 20);
                assert_eq!(&full[..60], prefix.as_slice(), "{mode}");
                assert!(!full[0], "{mode}");
                assert!(full[99], "{mode}");
            }
        }

        #[test]
        fn trailing_exit_stays_flat_until_regime_resets_and_is_symmetric() {
            let close = [100.0, 110.0, 103.0, 105.0, 104.0, 103.0];
            let mut long = [1.0, 1.0, 1.0, 1.0, 0.0, 1.0];
            s063_manage_weights(&mut long, &close, 5.0);
            assert_eq!(long, [1.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
            let mut short = [-1.0, -1.0, -1.0, -1.0, 0.0, -1.0];
            s063_manage_weights(&mut short, &[100.0, 90.0, 96.0, 94.0, 94.0, 93.0], 5.0);
            assert_eq!(short, [-1.0, -1.0, 0.0, 0.0, 0.0, -1.0]);
        }

        #[test]
        fn disabled_management_preserves_baseline_weights() {
            let mut weights = [0.0, 1.0, 1.0, 0.0, 1.0];
            s063_manage_weights(&mut weights, &[100.0, 110.0, 50.0, 90.0, 100.0], 0.0);
            assert_eq!(weights, [0.0, 1.0, 1.0, 0.0, 1.0]);
        }
}

pub fn s063_trades(
    panel: &Panel,
    sig: &Signals,
    cfg: &Config,
    fill: &str,
) -> Result<Vec<Trade>, String> {
    let weights = sig
        .trade_weights
        .as_ref()
        .ok_or_else(|| "S063 requires target weights".to_string())?;
    switch_trades(panel, weights, sig, cfg, fill)
}
// ---------------- S064 Hurst exponent regime switch ----------------

const S064_CASH: i32 = 0;
const S064_MR: i32 = 1;
const S064_TREND: i32 = 2;

fn log_ret_series(close: &[f64]) -> Vec<f64> {
    let mut out = vec![f64::NAN; close.len()];
    for t in 1..close.len() {
        if close[t].is_finite() && close[t - 1].is_finite() && close[t] > 0.0 && close[t - 1] > 0.0
        {
            out[t] = (close[t] / close[t - 1]).ln();
        }
    }
    out
}

/// Chan's variance term structure: Var(tau-period log returns) ~ tau^(2H);
/// H = slope of log-variance vs log-horizon over powers of two, divided by 2.
pub(crate) fn hurst_exponent(returns: &[f64], max_horizon: usize) -> f64 {
    let w = returns.len();
    if w < 9 {
        return f64::NAN;
    }
    let mut prefix = vec![0.0; w + 1];
    for (i, &r) in returns.iter().enumerate() {
        prefix[i + 1] = prefix[i] + r;
    }
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    let mut tau = 1usize;
    while tau <= max_horizon && tau < w {
        let n_tau = w - tau + 1;
        let (mut sum, mut sum2) = (0.0, 0.0);
        for i in 0..n_tau {
            let r = prefix[i + tau] - prefix[i];
            sum += r;
            sum2 += r * r;
        }
        let mean = sum / n_tau as f64;
        let var = sum2 / n_tau as f64 - mean * mean;
        if var.is_finite() && var > 0.0 {
            xs.push((tau as f64).ln());
            ys.push(var.ln());
        }
        tau *= 2;
    }
    if xs.len() < 3 {
        return f64::NAN;
    }
    crate::stats::ols(&ys, &xs).0 / 2.0
}

/// Point estimate plus a moving-block bootstrap CI of H (seeded per eval day).
fn hurst_with_ci(returns: &[f64], cfg: &Config, seed: u64) -> (f64, f64, f64) {
    let h = hurst_exponent(returns, cfg.hurst_max_horizon);
    let w = returns.len();
    let block = cfg.hurst_block.max(1);
    if !h.is_finite() || cfg.hurst_boot == 0 || w <= block + 8 {
        return (h, f64::NAN, f64::NAN);
    }
    let n_start = w - block + 1;
    let mut rng = crate::stats::Rng::new(seed);
    let mut boots = Vec::with_capacity(cfg.hurst_boot);
    let mut sample = vec![0.0; w];
    for _ in 0..cfg.hurst_boot {
        let mut pos = 0usize;
        while pos < w {
            let start = rng.below(n_start);
            let take = block.min(w - pos);
            sample[pos..pos + take].copy_from_slice(&returns[start..start + take]);
            pos += take;
        }
        let hb = hurst_exponent(&sample, cfg.hurst_max_horizon);
        if hb.is_finite() {
            boots.push(hb);
        }
    }
    if boots.len() < 10 {
        return (h, f64::NAN, f64::NAN);
    }
    boots.sort_by(f64::total_cmp);
    let tail = (1.0 - cfg.hurst_ci) / 2.0;
    (
        h,
        crate::stats::quantile_sorted(&boots, tail),
        crate::stats::quantile_sorted(&boots, 1.0 - tail),
    )
}

fn s064_classify(h: f64, lo: f64, hi: f64, cfg: &Config) -> i32 {
    if cfg.hurst_gate == "bands" {
        if h < cfg.hurst_band_lo {
            S064_MR
        } else if h > cfg.hurst_band_hi {
            S064_TREND
        } else {
            S064_CASH
        }
    } else if hi.is_finite() && hi < 0.5 {
        S064_MR
    } else if lo.is_finite() && lo > 0.5 {
        S064_TREND
    } else {
        S064_CASH
    }
}

// S064: weekly Hurst gate; mean-reverting -> S001 RSI(2) leg, trending -> S036 Donchian leg.
pub fn compute_s064_signals(panel: &Panel, cfg: &Config) -> Result<Signals, String> {
    if !matches!(cfg.hurst_gate.as_str(), "ci" | "bands" | "static") {
        return Err(format!(
            "S064 hurst_gate must be ci|bands|static, got {}",
            cfg.hurst_gate
        ));
    }
    if !matches!(cfg.hurst_neutral.as_str(), "cash" | "hold") {
        return Err(format!(
            "S064 hurst_neutral must be cash|hold, got {}",
            cfg.hurst_neutral
        ));
    }
    if cfg.hurst_window <= cfg.hurst_max_horizon {
        return Err(format!(
            "S064 needs hurst_window > hurst_max_horizon, got {}/{}",
            cfg.hurst_window, cfg.hurst_max_horizon
        ));
    }
    if cfg.mr_stop_atr > 0.0 && cfg.disaster_stop_atr <= 0.0 {
        return Err("S064 mr_stop_atr requires disaster_stop_atr > 0".into());
    }
    if !matches!(cfg.gate.as_str(), "sma200" | "ret21" | "none") {
        return Err(format!("S064 gate must be sma200|ret21|none, got {}", cfg.gate));
    }
    if !matches!(cfg.exit_mode.as_str(), "sma5" | "rsi") {
        return Err(format!(
            "S064 exit_mode must be sma5|rsi, got {}",
            cfg.exit_mode
        ));
    }
    let n = panel.dates.len();
    let mut is_eval = vec![false; n];
    for &day in &rebalance_days(panel, &cfg.rebalance)? {
        is_eval[day] = true;
    }
    let mut result = blank_signals(panel, "hurst");
    let mut add = vec![vec![false; n]; panel.symbols.len()];
    let mut atr_stop = vec![vec![f64::NAN; n]; panel.symbols.len()];
    let mut regime_csv = String::from("symbol,date,h,ci_lo,ci_hi,label\n");
    let mut summary_csv =
        String::from("symbol,evals,mr_weeks,trend_weeks,cash_weeks,persist_frac,label_autocorr,h_mean\n");
    let label_name = |l: i32| match l {
        S064_MR => "mr",
        S064_TREND => "trend",
        _ => "cash",
    };
    for j in 0..panel.symbols.len() {
        let close = &panel.close[j];
        let rsi = wilder_rsi(close, cfg.rsi_len)?;
        let sma_gate = rolling_mean(close, cfg.sma_window);
        let sma_exit = rolling_mean(close, cfg.exit_sma);
        let hi_d = rolling_extreme(&panel.high[j], cfg.entry_window, false);
        let lo_d = rolling_extreme(&panel.low[j], cfg.exit_extreme_window, true);
        let atr_d = wilder_atr(&panel.high[j], &panel.low[j], close, cfg.atr_len);
        let atr_mr = wilder_atr(&panel.high[j], &panel.low[j], close, 14);
        let lr = log_ret_series(close);
        let mut labels = vec![S064_CASH; n];
        let mut eval_labels: Vec<i32> = Vec::new();
        let (mut h_sum, mut h_cnt) = (0.0, 0usize);
        if cfg.hurst_gate == "static" {
            // instrument-level classification on the full sample, once per symbol
            let all: Vec<f64> = lr.iter().copied().filter(|v| v.is_finite()).collect();
            let (h, lo, hi) = hurst_with_ci(&all, cfg, cfg.seed.wrapping_add(j as u64 * 1_000_003));
            let label = s064_classify(h, lo, hi, cfg);
            for l in labels.iter_mut() {
                *l = label;
            }
            for t in 0..n {
                result.rsi[j][t] = h;
            }
            eval_labels.push(label);
            if h.is_finite() {
                h_sum += h;
                h_cnt += 1;
            }
            if let Some(&last) = panel.dates.last() {
                regime_csv += &format!(
                    "{},{last},{h},{lo},{hi},{}\n",
                    panel.symbols[j],
                    label_name(label)
                );
            }
        } else {
            let mut label = S064_CASH;
            let w = cfg.hurst_window;
            for t in 0..n {
                if is_eval[t] && t >= w {
                    let win = &lr[t + 1 - w..=t];
                    if win.iter().all(|v| v.is_finite()) {
                        let seed = cfg
                            .seed
                            .wrapping_add((j as u64) << 32)
                            .wrapping_add(t as u64);
                        let (h, lo, hi) = if cfg.hurst_gate == "bands" {
                            (hurst_exponent(win, cfg.hurst_max_horizon), f64::NAN, f64::NAN)
                        } else {
                            hurst_with_ci(win, cfg, seed)
                        };
                        let next = s064_classify(h, lo, hi, cfg);
                        label = if next == S064_CASH && cfg.hurst_neutral == "hold" {
                            label
                        } else {
                            next
                        };
                        result.rsi[j][t] = h;
                        if h.is_finite() {
                            h_sum += h;
                            h_cnt += 1;
                        }
                        eval_labels.push(label);
                        regime_csv += &format!(
                            "{},{},{h},{lo},{hi},{}\n",
                            panel.symbols[j],
                            panel.dates[t],
                            label_name(label)
                        );
                    }
                }
                labels[t] = label;
            }
            let mut last_h = f64::NAN;
            for t in 0..n {
                if result.rsi[j][t].is_finite() {
                    last_h = result.rsi[j][t];
                } else {
                    result.rsi[j][t] = last_h;
                }
            }
        }
        let evals = eval_labels.len();
        if evals > 0 {
            let mr_n = eval_labels.iter().filter(|&&l| l == S064_MR).count();
            let tr_n = eval_labels.iter().filter(|&&l| l == S064_TREND).count();
            let persist = if evals > 1 {
                eval_labels.windows(2).filter(|w| w[0] == w[1]).count() as f64
                    / (evals - 1) as f64
            } else {
                f64::NAN
            };
            let nums: Vec<f64> = eval_labels.iter().map(|&l| l as f64).collect();
            let autocorr = if evals > 2 {
                crate::stats::corr(&nums[..evals - 1], &nums[1..])
            } else {
                f64::NAN
            };
            summary_csv += &format!(
                "{},{evals},{mr_n},{tr_n},{},{persist},{autocorr},{}\n",
                panel.symbols[j],
                evals - mr_n - tr_n,
                if h_cnt > 0 { h_sum / h_cnt as f64 } else { f64::NAN }
            );
        }
        let mut hist = 0usize;
        let mut shadow: Option<(usize, f64, f64)> = None; // (entry_idx, entry_px, stop)
        let mut last_shadow_win = false;
        for t in 0..n {
            if close[t].is_finite() {
                hist += 1;
            }
            let trad = close[t].is_finite() && hist >= cfg.min_history;
            result.tradable[j][t] = trad;
            result.pool[j][t] = trad;
            if !close[t].is_finite() {
                continue;
            }
            let label = labels[t];
            if label != S064_TREND {
                shadow = None;
                last_shadow_win = false;
            }
            if label == S064_TREND {
                if let Some((_e, s_px, s_stop)) = shadow {
                    let stop_hit = s_stop.is_finite() && panel.low[j][t] <= s_stop;
                    let chan_exit = t >= 1 && lo_d[t - 1].is_finite() && close[t] < lo_d[t - 1];
                    if stop_hit || chan_exit {
                        let exit_px = if stop_hit {
                            panel.open[j][t].min(s_stop)
                        } else {
                            close[t]
                        };
                        last_shadow_win = exit_px > s_px;
                        shadow = None;
                    }
                }
            }
            let mr_exit = if cfg.exit_mode == "rsi" {
                rsi[t] > cfg.exit_rsi
            } else {
                close[t] > sma_exit[t]
            };
            let d_exit = t >= 1 && lo_d[t - 1].is_finite() && close[t] < lo_d[t - 1];
            let leg_exit = if cfg.regime_exit {
                match label {
                    S064_MR => mr_exit,
                    S064_TREND => d_exit,
                    _ => true,
                }
            } else {
                mr_exit || d_exit
            };
            let switched = cfg.regime_exit && t >= 1 && labels[t] != labels[t - 1];
            result.exit_now[j][t] = leg_exit || switched;
            if !trad {
                continue;
            }
            add[j][t] = label == S064_MR && rsi[t] < cfg.add_rsi;
            if label == S064_MR {
                let gate_ok = match cfg.gate.as_str() {
                    "ret21" => {
                        t >= cfg.gate_ret_window
                            && close[t - cfg.gate_ret_window].is_finite()
                            && close[t] / close[t - cfg.gate_ret_window] - 1.0 > 0.0
                    }
                    "none" => true,
                    _ => close[t] > sma_gate[t],
                };
                if gate_ok && rsi[t] < cfg.rsi_threshold {
                    result.signal[j][t] = true;
                    if cfg.mr_stop_atr > 0.0 && atr_mr[t].is_finite() {
                        // engine multiplies by disaster_stop_atr; pre-scale to mr_stop_atr
                        atr_stop[j][t] = atr_mr[t] * cfg.mr_stop_atr / cfg.disaster_stop_atr;
                    }
                }
            } else if label == S064_TREND {
                let breakout = t >= 1 && hi_d[t - 1].is_finite() && close[t] > hi_d[t - 1];
                if breakout && shadow.is_none() {
                    if !cfg.donchian_skip_winner || !last_shadow_win {
                        result.signal[j][t] = true;
                        if cfg.disaster_stop_atr > 0.0 && atr_d[t].is_finite() {
                            atr_stop[j][t] = atr_d[t];
                        }
                    }
                    if t + 1 < n && panel.open[j][t + 1].is_finite() {
                        let px = panel.open[j][t + 1];
                        let stop = if cfg.disaster_stop_atr > 0.0 && atr_d[t].is_finite() {
                            px - cfg.disaster_stop_atr * atr_d[t]
                        } else {
                            f64::NAN
                        };
                        shadow = Some((t + 1, px, stop));
                    }
                }
            }
        }
    }
    result.add_signal = if cfg.sizing == "pyramid3" {
        Some(add)
    } else {
        None
    };
    result.atr = if cfg.disaster_stop_atr > 0.0 {
        Some(atr_stop)
    } else {
        None
    };
    result.benchmark_returns =
        benchmark_returns(panel, &cfg.benchmark).or_else(|| benchmark_returns(panel, "SPY"));
    let dir = std::path::Path::new("results").join(&cfg.strategy);
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(
        dir.join(format!("{}hurst_regimes.csv", cfg.prefix())),
        regime_csv,
    );
    let _ = std::fs::write(
        dir.join(format!("{}hurst_summary.csv", cfg.prefix())),
        summary_csv,
    );
    Ok(result)
}

pub fn s064_trades(panel: &Panel, sig: &Signals, cfg: &Config, fill: &str) -> Result<Vec<Trade>, String> {
    let params = crate::engine::SwingParams {
        signal: &sig.signal,
        exit_now: &sig.exit_now,
        add_signal: sig.add_signal.as_ref(),
        max_units: cfg.max_units,
        stop_atr: sig.atr.as_ref(),
        stop_pct: sig.stop_pct.as_ref(),
        stop_mult: cfg.disaster_stop_atr,
        signal_value: &sig.rsi,
    };
    Ok(crate::engine::swing_trades(panel, &params, cfg, fill))
}

// ---------------- S066 Zweig breadth thrust ----------------

/// TA-Lib-style EMA: seeds on the SMA of the first `len` finite values, NaN-safe.
fn ema(series: &[f64], len: usize) -> Vec<f64> {
    let alpha = 2.0 / (len as f64 + 1.0);
    let mut out = vec![f64::NAN; series.len()];
    let mut state = f64::NAN;
    let mut warm: Vec<f64> = Vec::with_capacity(len);
    for (t, &x) in series.iter().enumerate() {
        if !x.is_finite() {
            continue;
        }
        if state.is_nan() {
            warm.push(x);
            if warm.len() == len {
                state = warm.iter().sum::<f64>() / len as f64;
            }
        } else {
            state = alpha * x + (1.0 - alpha) * state;
        }
        out[t] = state;
    }
    out
}

// S066: EMA(10) of the own-universe advance ratio thrusts from <thrust_low to
// >thrust_high within thrust_window sessions -> long the traded symbol; exit on
// close < SMA(sma_window) (or optional defensive asset / max_hold).
pub fn compute_s066_signals(panel: &Panel, cfg: &Config) -> Result<Signals, String> {
    if !matches!(cfg.breadth_universe.as_str(), "liquid" | "all") {
        return Err(format!(
            "S066 breadth_universe must be liquid|all, got {}",
            cfg.breadth_universe
        ));
    }
    if !matches!(cfg.breadth_metric.as_str(), "adv_dec" | "pct_above_sma") {
        return Err(format!(
            "S066 breadth_metric must be adv_dec|pct_above_sma, got {}",
            cfg.breadth_metric
        ));
    }
    let spy = symbol_index(panel, &cfg.traded_symbol)?;
    let defensive: Option<usize> = if matches!(cfg.defensive_asset.as_str(), "" | "cash" | "flat") {
        None
    } else {
        Some(symbol_index(panel, &cfg.defensive_asset)?)
    };
    let n = panel.dates.len();
    let member_cols: Vec<usize> = (0..panel.symbols.len())
        .filter(|&j| {
            j != spy
                && Some(j) != defensive
                && cfg
                    .symbol_sources
                    .get(&panel.symbols[j])
                    .map_or(true, |source| source == &cfg.breadth_source)
        })
        .collect();
    if member_cols.is_empty() {
        return Err(format!(
            "S066 found no breadth members in source {:?}",
            cfg.breadth_source
        ));
    }
    let ranks = if cfg.breadth_universe == "liquid" {
        Some(crate::family5::load_ranks(panel, cfg, &member_cols)?)
    } else {
        None
    };
    let member = |j: usize, t: usize| -> bool {
        match &ranks {
            Some(ranks) => ranks[j][t].is_finite() && ranks[j][t] <= cfg.universe_top_n as f64,
            None => true,
        }
    };
    // daily breadth ratio series
    let mut ratio = vec![f64::NAN; n];
    if cfg.breadth_metric == "pct_above_sma" {
        let sma: Vec<Vec<f64>> = member_cols
            .iter()
            .map(|&j| rolling_mean(&panel.close[j], cfg.breadth_sma_len))
            .collect();
        for t in 0..n {
            let (mut above, mut total) = (0usize, 0usize);
            for (k, &j) in member_cols.iter().enumerate() {
                if member(j, t) && panel.close[j][t].is_finite() && sma[k][t].is_finite() {
                    total += 1;
                    if panel.close[j][t] > sma[k][t] {
                        above += 1;
                    }
                }
            }
            if total >= cfg.min_peers {
                ratio[t] = above as f64 / total as f64;
            }
        }
    } else {
        for t in 1..n {
            let (mut adv, mut dec) = (0usize, 0usize);
            for &j in &member_cols {
                let (a, b) = (panel.close[j][t - 1], panel.close[j][t]);
                if !member(j, t) || !a.is_finite() || a <= 0.0 || !b.is_finite() {
                    continue;
                }
                if b > a {
                    adv += 1;
                } else if b < a {
                    dec += 1;
                }
            }
            if adv + dec >= cfg.min_peers {
                ratio[t] = adv as f64 / (adv + dec) as f64;
            }
        }
    }
    let osc = if cfg.breadth_metric == "adv_dec" {
        ema(&ratio, cfg.breadth_ema_len.max(1))
    } else {
        ratio.clone()
    };
    let exit_sma = rolling_mean(&panel.close[spy], cfg.sma_window);
    let mut result = blank_signals(panel, "breadth_thrust_ema");
    let mut weights = vec![vec![f64::NAN; n]; panel.symbols.len()];
    let mut holding = false;
    let mut entry_day = 0usize;
    for t in 0..n {
        for j in 0..panel.symbols.len() {
            let tradable = (j == spy || Some(j) == defensive) && panel.close[j][t].is_finite();
            result.tradable[j][t] = tradable;
            result.pool[j][t] = tradable;
        }
        result.rsi[spy][t] = osc[t];
        if !osc[t].is_finite() || !exit_sma[t].is_finite() || !panel.close[spy][t].is_finite() {
            continue;
        }
        let crossed = osc[t] > cfg.thrust_high && t >= 1 && osc[t - 1] <= cfg.thrust_high;
        let dipped = (t.saturating_sub(cfg.thrust_window.saturating_sub(1))..=t)
            .any(|u| osc[u].is_finite() && osc[u] < cfg.thrust_low);
        let thrust = crossed && dipped;
        if thrust {
            holding = true;
            entry_day = t;
        } else if holding
            && (panel.close[spy][t] < exit_sma[t]
                || (cfg.max_hold > 0 && t.saturating_sub(entry_day) >= cfg.max_hold))
        {
            holding = false;
        }
        weights[spy][t] = if holding { 1.0 } else { 0.0 };
        if let Some(def) = defensive {
            weights[def][t] = if holding { 0.0 } else { 1.0 };
        }
        result.signal[spy][t] = holding;
    }
    result.trade_weights = Some(weights);
    result.benchmark_returns = benchmark_returns(panel, &cfg.traded_symbol);
    Ok(result)
}

pub fn s066_trades(panel: &Panel, sig: &Signals, cfg: &Config, fill: &str) -> Result<Vec<Trade>, String> {
    let weights = sig
        .trade_weights
        .as_ref()
        .ok_or_else(|| "S066 requires target weights".to_string())?;
    switch_trades(panel, weights, sig, cfg, fill)
}

#[cfg(test)]
mod s062_tests {
    use super::*;
    use std::fs;

    fn test_config() -> Config {
        let path = format!(
            "{}/configs/s001_rsi2_connors.yaml",
            env!("CARGO_MANIFEST_DIR").replace('\\', "/")
        );
        crate::config::load_config(
            "s001_rsi2_connors",
            Some(&path),
            &crate::config::Cli {
                data_dir: None,
                symbols: None,
            },
            None,
        )
        .unwrap()
    }

    fn vix_files(root: &Path, bad_overlap: bool) -> (String, String, String) {
        fs::create_dir_all(root).unwrap();
        let vix_path = root.join("vix.csv");
        let vxv_path = root.join("vxv.csv");
        let vix3m_path = root.join("vix3m.csv");
        let dates: Vec<_> = (0..80)
            .map(|day| {
                NaiveDate::from_ymd_opt(2008, 1, 1).unwrap()
                    + chrono::Duration::days(day as i64)
            })
            .collect();
        let spikes = [2usize, 3, 10, 24, 25, 47];
        let mut vix = String::from("DATE,OPEN,HIGH,LOW,CLOSE\n");
        let mut vxv = String::from("observation_date,VXVCLS\n");
        let mut vix3m = String::from("DATE,OPEN,HIGH,LOW,CLOSE\n");
        for (row, date) in dates.iter().enumerate() {
            let vix_close = if spikes.contains(&row) { 28.0 } else { 20.0 };
            let date_cboe = date.format("%m/%d/%Y");
            let date_fred = date.format("%Y-%m-%d");
            vix.push_str(&format!("{date_cboe},0,0,0,{vix_close}\n"));
            vxv.push_str(&format!("{date_fred},25.0\n"));
            if row >= 10 {
                let close = if bad_overlap { 30.0 } else { 25.0 };
                vix3m.push_str(&format!("{date_cboe},0,0,0,{close}\n"));
            }
        }
        fs::write(&vix_path, vix).unwrap();
        fs::write(&vxv_path, vxv).unwrap();
        fs::write(&vix3m_path, vix3m).unwrap();
        (
            vix_path.display().to_string(),
            vxv_path.display().to_string(),
            vix3m_path.display().to_string(),
        )
    }

    fn panel() -> Panel {
        let n = 80;
        let close = (0..n).map(|i| 100.0 + i as f64).collect::<Vec<_>>();
        Panel {
            dates: (0..n)
                .map(|day| {
                    NaiveDate::from_ymd_opt(2008, 1, 1).unwrap()
                        + chrono::Duration::days(day as i64)
                })
                .collect(),
            symbols: vec!["SPY".into()],
            open: vec![close.iter().map(|price| price * 1.001).collect()],
            high: vec![close.iter().map(|price| price * 1.01).collect()],
            low: vec![close.iter().map(|price| price * 0.99).collect()],
            close: vec![close],
            volume: vec![vec![1.0; n]],
        }
    }

    #[test]
    fn s062_splices_vxv_and_deoverlaps_21_session_holds() {
        let root = std::env::temp_dir().join(format!("s062_data_{}", std::process::id()));
        let (vix_file, vxv_file, vix3m_file) = vix_files(&root, false);
        let mut cfg = test_config();
        cfg.vix_file = vix_file;
        cfg.vxv_file = vxv_file;
        cfg.vix3m_file = vix3m_file;
        cfg.vix_ratio_threshold = 1.10;
        cfg.vix_ratio_hold_sessions = 21;
        cfg.cost_bps_per_side = 0.0;

        let panel = panel();
        let sig = compute_s062_signals(&panel, &cfg).unwrap();
        let spy = 0;
        assert_eq!(
            (0..80).filter(|&t| sig.rsi[spy][t] >= 1.10).collect::<Vec<_>>(),
            vec![2, 3, 10, 24, 25, 47]
        );
        assert_eq!(
            (0..80).filter(|&t| sig.signal[spy][t]).collect::<Vec<_>>(),
            vec![2, 24, 47]
        );
        let close = s062_trades(&panel, &sig, &cfg, "close").unwrap();
        assert_eq!((close[0].entry_idx, close[0].exit_idx), (2, 23));
        let open = s062_trades(&panel, &sig, &cfg, "next_open").unwrap();
        assert_eq!((open[0].entry_idx, open[0].exit_idx), (3, 24));
        assert_eq!(open[0].hold, 21);

        let stats = s062_event_statistics(&panel, &sig, &cfg);
        assert!(stats.iter().any(|row| row.population == "all_days"));
        assert!(stats.iter().any(|row| row.population == "incidents"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn s062_rejects_mismatched_vxv_splice() {
        let root = std::env::temp_dir().join(format!("s062_bad_splice_{}", std::process::id()));
        let (vix_file, vxv_file, vix3m_file) = vix_files(&root, true);
        let mut cfg = test_config();
        cfg.vix_file = vix_file;
        cfg.vxv_file = vxv_file;
        cfg.vix3m_file = vix3m_file;
        let error = match compute_s062_signals(&panel(), &cfg) {
            Ok(_) => panic!("mismatched VXV splice was accepted"),
            Err(error) => error,
        };
        assert!(error.contains("disagree"), "{error}");
        fs::remove_dir_all(root).unwrap();
    }
}

// ---------------- S062 VIX/VXV ratio spike ----------------

fn parse_vol_date(value: &str, path: &Path, row: usize) -> Result<NaiveDate, String> {
    let value = value.trim();
    NaiveDate::parse_from_str(value, "%m/%d/%Y")
        .or_else(|_| NaiveDate::parse_from_str(value, "%Y-%m-%d"))
        .map_err(|error| format!("{} row {row}: bad date {value:?}: {error}", path.display()))
}

pub(crate) fn read_vol_series(
    path: &str,
    date_name: &str,
    value_name: &str,
) -> Result<BTreeMap<NaiveDate, f64>, String> {
    if path.trim().is_empty() {
        return Err(format!("missing required volatility file for column {value_name}"));
    }
    let path = Path::new(path);
    let mut reader =
        csv::Reader::from_path(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let headers = reader
        .headers()
        .map_err(|error| format!("{}: {error}", path.display()))?
        .clone();
    let column = |name: &str| {
        headers
            .iter()
            .position(|header| header.trim().eq_ignore_ascii_case(name))
            .ok_or_else(|| format!("{}: missing {name:?} column", path.display()))
    };
    let date_col = column(date_name)?;
    let value_col = column(value_name)?;
    let mut values = BTreeMap::new();
    for (row, record) in reader.records().enumerate() {
        let record =
            record.map_err(|error| format!("{} row {}: {error}", path.display(), row + 2))?;
        let date = parse_vol_date(record.get(date_col).unwrap_or_default(), path, row + 2)?;
        let raw = record.get(value_col).unwrap_or_default().trim();
        let Ok(value) = raw.parse::<f64>() else {
            continue;
        };
        if value.is_finite() && value > 0.0 && values.insert(date, value).is_some() {
            return Err(format!("{}: duplicate observation for {date}", path.display()));
        }
    }
    if values.is_empty() {
        return Err(format!("{}: no valid {value_name} values", path.display()));
    }
    Ok(values)
}

fn read_vix_vxv(cfg: &Config) -> Result<BTreeMap<NaiveDate, (f64, f64)>, String> {
    let vix = read_vol_series(&cfg.vix_file, "DATE", "CLOSE")?;
    let vxv_fred = read_vol_series(&cfg.vxv_file, "observation_date", "VXVCLS")?;
    let vix3m = read_vol_series(&cfg.vix3m_file, "DATE", "CLOSE")?;
    let overlap: Vec<_> = vxv_fred
        .iter()
        .filter_map(|(date, value)| vix3m.get(date).map(|other| (*date, *value, *other)))
        .collect();
    if overlap.is_empty() {
        return Err("FRED VXVCLS and CBOE VIX3M have no overlapping dates".into());
    }
    if let Some((date, fred, cboe)) = overlap
        .iter()
        .find(|(_, fred, cboe)| (fred - cboe).abs() > 0.011)
    {
        return Err(format!(
            "FRED VXVCLS and CBOE VIX3M disagree on {date}: {fred} vs {cboe}"
        ));
    }
    let mut vxv = vxv_fred;
    vxv.extend(vix3m);
    Ok(vix
        .into_iter()
        .filter_map(|(date, vix)| vxv.get(&date).map(|vxv| (date, (vix, *vxv))))
        .collect())
}

pub fn compute_s062_signals(panel: &Panel, cfg: &Config) -> Result<Signals, String> {
    if cfg.vix_ratio_threshold <= 0.0 || cfg.vix_ratio_hold_sessions == 0 {
        return Err("S062 requires a positive ratio threshold and holding period".into());
    }
    let spy = symbol_index(panel, "SPY")?;
    let ratio_data = read_vix_vxv(cfg)?;
    let mut result = blank_signals(panel, "vix_vxv_ratio");
    for (t, date) in panel.dates.iter().enumerate() {
        let close = panel.close[spy][t];
        if !close.is_finite() || close <= 0.0 {
            continue;
        }
        result.tradable[spy][t] = true;
        result.pool[spy][t] = true;
        if let Some((vix, vxv)) = ratio_data.get(date) {
            result.rsi[spy][t] = vix / vxv;
        }
    }

    let n = panel.dates.len();
    let all_days: Vec<usize> = (0..n)
        .filter(|&t| {
            result.tradable[spy][t] && result.rsi[spy][t] >= cfg.vix_ratio_threshold
        })
        .collect();
    let mut last_incident = None;
    for t in all_days {
        let separated = last_incident
            .map(|last: usize| t.saturating_sub(last) > cfg.vix_ratio_hold_sessions)
            .unwrap_or(true);
        if !separated {
            continue;
        }
        result.signal[spy][t] = true;
        if t + cfg.vix_ratio_hold_sessions < n {
            result.exit_now[spy][t + cfg.vix_ratio_hold_sessions] = true;
        }
        last_incident = Some(t);
    }
    result.benchmark_returns = benchmark_returns(panel, "SPY");
    Ok(result)
}

pub fn s062_trades(
    panel: &Panel,
    sig: &Signals,
    cfg: &Config,
    fill: &str,
) -> Result<Vec<Trade>, String> {
    let params = SwingParams {
        signal: &sig.signal,
        exit_now: &sig.exit_now,
        add_signal: None,
        max_units: 1,
        stop_atr: None,
        stop_pct: None,
        stop_mult: 0.0,
        signal_value: &sig.rsi,
    };
    Ok(swing_trades(panel, &params, cfg, fill))
}

#[derive(Debug, Clone)]
pub struct S062EventStat {
    pub population: String,
    pub period: String,
    pub signals: usize,
    pub mean_forward_ret_pct: f64,
    pub median_forward_ret_pct: f64,
    pub win_rate_pct: f64,
    pub random_pick_mean_pct: f64,
}

pub fn s062_event_statistics(
    panel: &Panel,
    sig: &Signals,
    cfg: &Config,
) -> Vec<S062EventStat> {
    let Some(spy) = panel.symbols.iter().position(|symbol| symbol == "SPY") else {
        return Vec::new();
    };
    let hold = cfg.vix_ratio_hold_sessions;
    let n = panel.dates.len();
    let split = crate::data::parse_date(&cfg.partition_split_date)
        .map(|date| panel.dates.partition_point(|day| *day < date))
        .unwrap_or(n);
    let mut spans = vec![
        ("dev".to_string(), 0, split),
        ("test".to_string(), split, n),
    ];
    for (label, start, end) in [
        ("2008-2015", "2008-01-01", "2016-01-01"),
        ("2016-2019", "2016-01-01", "2020-01-01"),
        ("2020", "2020-01-01", "2021-01-01"),
        ("2021", "2021-01-01", "2022-01-01"),
        ("2022", "2022-01-01", "2023-01-01"),
        ("2023-2026", "2023-01-01", "2027-01-01"),
    ] {
        let lo = crate::data::parse_date(start)
            .map(|date| panel.dates.partition_point(|day| *day < date))
            .unwrap_or(0);
        let hi = crate::data::parse_date(end)
            .map(|date| panel.dates.partition_point(|day| *day < date))
            .unwrap_or(n);
        spans.push((label.to_string(), lo, hi));
    }

    let populations = [
        ("all_days", None),
        ("incidents", Some(sig.signal[spy].as_slice())),
    ];
    let close = &panel.close[spy];
    let mut rows = Vec::new();
    for (population, selected) in populations {
        for (period, start, end) in &spans {
            let lo = (*start).min(n);
            let hi = end.saturating_sub(hold).min(n.saturating_sub(hold)).max(lo);
            let eligible = |t: usize| {
                close[t].is_finite()
                    && close[t] > 0.0
                    && close[t + hold].is_finite()
                    && close[t + hold] > 0.0
            };
            let signal_rows: Vec<usize> = (lo..hi)
                .filter(|&t| {
                    eligible(t)
                        && selected
                            .map(|mask| mask[t])
                            .unwrap_or(sig.rsi[spy][t] >= cfg.vix_ratio_threshold)
                })
                .collect();
            let returns: Vec<f64> = signal_rows
                .iter()
                .map(|&t| close[t + hold] / close[t] - 1.0)
                .collect();
            let random_returns: Vec<f64> = (lo..hi)
                .filter(|&t| eligible(t))
                .map(|t| close[t + hold] / close[t] - 1.0)
                .collect();
            let mean = |values: &[f64]| {
                if values.is_empty() {
                    f64::NAN
                } else {
                    values.iter().sum::<f64>() / values.len() as f64
                }
            };
            let median = |values: &[f64]| {
                if values.is_empty() {
                    return f64::NAN;
                }
                let mut sorted = values.to_vec();
                sorted.sort_by(f64::total_cmp);
                let middle = sorted.len() / 2;
                if sorted.len() % 2 == 0 {
                    (sorted[middle - 1] + sorted[middle]) / 2.0
                } else {
                    sorted[middle]
                }
            };
            let win_rate = if returns.is_empty() {
                f64::NAN
            } else {
                100.0 * returns.iter().filter(|&&value| value > 0.0).count() as f64
                    / returns.len() as f64
            };
            rows.push(S062EventStat {
                population: population.into(),
                period: period.clone(),
                signals: returns.len(),
                mean_forward_ret_pct: 100.0 * mean(&returns),
                median_forward_ret_pct: 100.0 * median(&returns),
                win_rate_pct: win_rate,
                random_pick_mean_pct: 100.0 * mean(&random_returns),
            });
        }
    }
    rows
}
