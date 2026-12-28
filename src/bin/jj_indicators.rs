//! Offline JJ Simon indicator reconstruction on the frozen historical sample.
#[path = "../strategies/jj_eval/account.rs"]
mod account;
#[path = "../strategies/jj_eval/annual.rs"]
mod annual;
#[path = "../strategies/jj_eval/regimes.rs"]
mod regimes;
#[path = "../strategies/jj_eval/signals.rs"]
mod signals;
#[path = "../strategies/jj_eval/vwap.rs"]
mod vwap;

use account::{Config, Day, Outcome, replay_windows};
use chrono::Timelike;
use deepthrust::pal::{
    engine::Trade, ingest::sha256_file, raw::load_raw_file, sessions::into_sessions, types::Bar,
};
use signals::{EntryRule, Policy, qualified_setup, qualified_trade, rebracket};
use std::{collections::BTreeMap, fs, io::Write, path::Path};
use vwap::{ANCHORS, Filters, Series};

#[derive(serde::Deserialize)]
struct Grid {
    brackets: Vec<[u32; 2]>,
    ema_periods: Vec<usize>,
    rsi_periods: Vec<usize>,
    rsi_bounds: Vec<f64>,
    distance_points: Vec<f64>,
    sigma_bands: Vec<f64>,
    slope_minutes: Vec<usize>,
    dynamic_min_r: Vec<f64>,
}

#[derive(serde::Deserialize, Clone, Copy)]
struct Bracket {
    stop: u32,
    target: u32,
}

#[derive(serde::Deserialize)]
struct FundedGrid {
    baseline: Bracket,
    variants: BTreeMap<String, Bracket>,
}

// The original 70 masks are not available. This grid preserves the documented controls
// and filter examples; other EMA/RSI combinations are explicitly reconstructed.
fn reconstructed(
    history: &[Bar],
    start: usize,
    grid: &Grid,
    levels: &BTreeMap<&str, Series>,
) -> Filters {
    let bars = &history[start..];
    let anchor = bars[0].open;
    let side = |i: usize| (bars[i].close - anchor).signum();
    let mut masks = BTreeMap::from([("control".into(), vec![true; bars.len()])]);
    for &n in &grid.ema_periods {
        let mut value = history[0].close;
        let alpha = 2. / (n as f64 + 1.);
        let ema: Vec<_> = history
            .iter()
            .map(|bar| {
                value += alpha * (bar.close - value);
                value
            })
            .skip(start)
            .collect();
        for (label, threshold) in [("stretch", 0.), ("gap", 5.), ("gap", 10.), ("gap", 15.)] {
            masks.insert(
                format!("ema{n}_{label}{threshold}"),
                bars.iter()
                    .enumerate()
                    .map(|(i, b)| side(i) * (b.close - ema[i]) >= threshold)
                    .collect(),
            );
        }
        masks.insert(
            format!("ema{n}_fade"),
            bars.iter()
                .enumerate()
                .map(|(i, b)| side(i) * (b.close - ema[i]) < 0.)
                .collect(),
        );
    }
    for &n in &grid.rsi_periods {
        let (mut up, mut down) = (0., 0.);
        let mut rsi = vec![f64::NAN; history.len()];
        for j in 1..history.len() {
            let delta = history[j].close - history[j - 1].close;
            let n = n.min(j) as f64;
            up += (delta.max(0.) - up) / n;
            down += ((-delta).max(0.) - down) / n;
            rsi[j] = if up + down > 0. {
                100. * up / (up + down)
            } else {
                50.
            };
        }
        for &bound in &grid.rsi_bounds {
            masks.insert(
                format!("rsi{n}_recent{bound}"),
                (0..bars.len())
                    .map(|i| {
                        let j = start + i;
                        rsi[j - 10..j].iter().any(|v| {
                            if side(i) > 0. {
                                *v >= bound
                            } else {
                                *v <= 100. - bound
                            }
                        })
                    })
                    .collect(),
            );
        }
    }
    for name in ["CME", "0830"] {
        for &threshold in &grid.distance_points {
            let label = if threshold == 0. { "stretch" } else { "gap" };
            masks.insert(
                format!("vwap{name}_{label}{threshold}"),
                vwap::gap_mask(bars, &levels[name], threshold),
            );
        }
        masks.insert(
            format!("vwap{name}_reclaim"),
            bars.iter()
                .zip(&levels[name].mean)
                .enumerate()
                .map(|(i, (b, v))| side(i) * (b.close - v) < 0.)
                .collect(),
        );
    }
    masks
}

struct Sample<'a> {
    date: String,
    bars: &'a [Bar],
    filters: Filters,
    levels: BTreeMap<&'static str, Series>,
    premarket_range: f64,
}

#[derive(serde::Serialize)]
struct Variant {
    id: usize,
    indicator: String,
    body75: bool,
    stop: u32,
    target: u32,
    #[serde(skip)]
    exit: Option<(&'static str, f64)>,
}

fn variants(filters: &Filters, grid: &Grid, expanded: bool) -> Vec<Variant> {
    let mut variants = vec![];
    for name in filters.keys() {
        for body75 in [false, true] {
            for &[stop, target] in &grid.brackets {
                variants.push(Variant {
                    id: variants.len(),
                    indicator: name.clone(),
                    body75,
                    stop,
                    target,
                    exit: None,
                });
            }
        }
    }
    if expanded {
        for anchor in ANCHORS {
            for &min_r in &grid.dynamic_min_r {
                for body75 in [false, true] {
                    for stop in [90, 100] {
                        variants.push(Variant {
                            id: variants.len(),
                            indicator: format!("{anchor}_target{min_r}R"),
                            body75,
                            stop,
                            target: 0,
                            exit: Some((anchor, min_r)),
                        });
                    }
                }
            }
        }
    }
    variants
}

fn frozen_setup(day: &Sample<'_>) -> Option<(Trade, Option<f64>)> {
    let policy = Policy {
        entry: EntryRule::Bos,
        stop_ticks: 90,
        reward_ticks: 270,
    };
    qualified_setup(day.bars, policy, true, 1, None, |start, i, side| {
        day.filters["rolling60_gap15"][i] && has_outward_body(day.bars, start, i, side)
    })
}

fn frozen_trade(day: &Sample<'_>) -> Option<Trade> {
    frozen_setup(day).map(|(trade, _)| trade)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let export_funding = std::env::args().nth(1).as_deref() == Some("--funding-path");
    let export_brackets = std::env::args().nth(1).as_deref() == Some("--funded-brackets");
    let export_annual = std::env::args().nth(1).as_deref() == Some("--topstep-annual");
    let export_regimes = std::env::args().nth(1).as_deref() == Some("--topstep-regimes");
    let expanded =
        match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
            [] => false,
            [flag] if flag == "--vwap" => true,
            [flag] if flag == "--funding-path" => true,
            [flag] if flag == "--funded-brackets" => true,
            [flag] if flag == "--topstep-annual" => true,
            [flag] if flag == "--topstep-regimes" => true,
            _ => return Err(
                "Usage: jj_indicators [--vwap|--funding-path|--funded-brackets|--topstep-annual|--topstep-regimes]"
                    .into(),
            ),
        };
    let grid: Grid = serde_yaml::from_slice(&fs::read("configs/jj_indicators.yaml")?)?;
    let c: Config = serde_yaml::from_slice(&fs::read("configs/jj_bos.yaml")?)?;
    let input = Path::new("results/jj_eval/databento/global/nq.csv");
    let meta: serde_json::Value = serde_json::from_slice(&fs::read(input.with_extension("json"))?)?;
    let digest = sha256_file(input).map_err(|e| format!("{e:?}"))?;
    if meta["sha256"] != digest
        || meta["dataset"] != "GLBX.MDP3"
        || meta["schema"] != "ohlcv-1m"
        || meta["symbols"] != "NQ.v.0"
    {
        return Err("Databento NQ manifest mismatch".into());
    }
    let sessions = into_sessions(
        load_raw_file(input)?
            .into_iter()
            .map(|row| row.bar)
            .collect(),
    );
    let mut days = vec![];
    for s in &sessions {
        let Some(k) = s.bars.iter().position(|b| {
            b.ts_utc
                .with_timezone(&chrono_tz::America::New_York)
                .num_seconds_from_midnight()
                == 30600
        }) else {
            continue;
        };
        let Some(bars) = s.bars.get(k..k + 150) else {
            continue;
        };
        if !bars
            .windows(2)
            .all(|w| w[1].ts_utc - w[0].ts_utc == chrono::Duration::minutes(1))
        {
            continue;
        }
        if k < 100 {
            return Err(format!("Not enough premarket bars on {}", s.date).into());
        }
        let history = &s.bars[..k + bars.len()];
        let levels = vwap::levels(history, k);
        let filters = if expanded {
            vwap::expanded(
                bars,
                &levels,
                &grid.distance_points,
                &grid.sigma_bands,
                &grid.slope_minutes,
            )
        } else {
            reconstructed(history, k, &grid, &levels)
        };
        days.push(Sample {
            date: s.date.to_string(),
            bars,
            filters,
            levels,
            premarket_range: s.bars[k - 30..k]
                .iter()
                .map(|b| b.high)
                .fold(f64::NEG_INFINITY, f64::max)
                - s.bars[k - 30..k]
                    .iter()
                    .map(|b| b.low)
                    .fold(f64::INFINITY, f64::min),
        });
    }
    if days.len() != 258 || c.sessions != 10 {
        return Err(format!(
            "Expected 258 complete sessions and a 10-session horizon; got {}, {}",
            days.len(),
            c.sessions
        )
        .into());
    }
    if export_regimes {
        #[derive(serde::Deserialize)]
        struct RegimeGrid {
            variants: BTreeMap<String, regimes::Continuation>,
        }
        let cfg: RegimeGrid =
            serde_yaml::from_slice(&fs::read("configs/jj_topstep_regimes.yaml")?)?;
        let dir = Path::new("results/jj_topstep_regimes");
        fs::create_dir_all(dir)?;
        let mut out = csv::Writer::from_path(dir.join("daily_paths.csv"))?;
        out.write_record([
            "variant",
            "date",
            "traded",
            "net",
            "peak",
            "low",
            "entry_minute",
            "hold_bars",
            "entry",
            "exit",
            "benchmark_log",
            "slope",
            "persistence",
            "efficiency",
            "ema_gap",
            "price_ema",
            "premarket_proxy",
        ])?;
        for day in &days {
            let vwap = &day.levels["rolling60"].mean;
            let base = frozen_trade(day).map(|t| rebracket(day.bars, &t, 90, 150));
            let proxy = day.premarket_range;
            let mut emit = |name: &str, trade: Option<&Trade>, f: [f64; 5]| -> csv::Result<()> {
                let path = trade
                    .map(|t| Day::from_trade(t, day.bars))
                    .unwrap_or_default();
                out.serialize((
                    name,
                    &day.date,
                    path.traded,
                    path.net,
                    path.peak,
                    path.low,
                    trade.map(|t| t.entry_bar),
                    trade.map(|t| t.exit_bar - t.entry_bar),
                    trade.map(|t| t.entry_px),
                    trade.map(|t| t.exit_px),
                    (day.bars[149].close / day.bars[0].open).ln(),
                    f,
                    proxy,
                ))
            };
            let f = base
                .as_ref()
                .map(|t| regimes::features(day.bars, vwap, t.entry_bar - 1, -t.dir.sign()))
                .unwrap_or_default();
            emit("reversal", base.as_ref(), f)?;
            for (name, &variant) in &cfg.variants {
                let standalone = regimes::continuation(day.bars, vwap, variant, 0, None);
                emit(name, standalone.as_ref().map(|(_, t)| t), [0.; 5])?;
                let replacement = base.as_ref().and_then(|t| {
                    regimes::continuation(
                        day.bars,
                        vwap,
                        variant,
                        t.entry_bar - 1,
                        Some(-t.dir.sign()),
                    )
                });
                emit(
                    &format!("replacement_{name}"),
                    replacement.as_ref().map(|(_, t)| t),
                    [0.; 5],
                )?;
            }
        }
        out.flush()?;
        return Ok(());
    }
    if export_annual {
        #[derive(serde::Deserialize)]
        struct Grid {
            baseline: annual::Variant,
            variants: BTreeMap<String, annual::Variant>,
        }
        let cfg: Grid = serde_yaml::from_slice(&fs::read("configs/jj_topstep_annual.yaml")?)?;
        let dir = Path::new("results/jj_topstep_annual");
        fs::create_dir_all(dir)?;
        let mut out = csv::Writer::from_path(dir.join("daily_paths.csv"))?;
        out.write_record([
            "variant",
            "date",
            "traded",
            "net",
            "peak",
            "low",
            "entry_minute",
            "hold_bars",
            "entry",
            "exit",
            "benchmark_log",
        ])?;
        let grid = std::iter::once(("baseline".to_owned(), cfg.baseline))
            .chain(cfg.variants)
            .collect::<Vec<_>>();
        for day in &days {
            let setup = frozen_setup(day);
            for (name, variant) in &grid {
                let result = annual::simulate(day.bars, setup.as_ref(), *variant);
                let path = result.as_ref().map(|(p, _, _)| *p).unwrap_or_default();
                let trade = result.as_ref().map(|(_, t, _)| t);
                out.serialize((
                    name,
                    &day.date,
                    path.traded,
                    path.net,
                    path.peak,
                    path.low,
                    trade.map(|t| t.entry_bar),
                    trade.map(|t| t.exit_bar - t.entry_bar),
                    trade.map(|t| t.entry_px),
                    trade.map(|t| t.exit_px),
                    (day.bars[149].close / day.bars[0].open).ln(),
                ))?;
            }
        }
        out.flush()?;
        return Ok(());
    }
    if export_brackets {
        let cfg: FundedGrid =
            serde_yaml::from_slice(&fs::read("configs/jj_funded_brackets.yaml")?)?;
        if (cfg.baseline.stop, cfg.baseline.target) != (90, 270)
            || cfg.variants.contains_key("baseline")
            || cfg
                .variants
                .values()
                .any(|b| b.stop == 0 || b.target == 0 || b.target > 270)
        {
            return Err("Expected frozen 90/270 baseline and positive funded brackets within its anchor room".into());
        }
        let dir = Path::new("results/jj_funded_brackets");
        fs::create_dir_all(dir)?;
        let mut out = csv::Writer::from_path(dir.join("daily_paths.csv"))?;
        out.write_record([
            "variant",
            "date",
            "traded",
            "net",
            "peak",
            "low",
            "entry_minute",
            "hold_bars",
            "entry",
            "exit",
            "benchmark_log",
        ])?;
        let brackets = std::iter::once(("baseline".into(), cfg.baseline))
            .chain(cfg.variants)
            .collect::<Vec<_>>();
        for day in &days {
            let frozen = frozen_trade(day);
            for (name, b) in &brackets {
                let trade = frozen
                    .as_ref()
                    .map(|t| rebracket(day.bars, t, b.stop, b.target));
                let path = trade
                    .as_ref()
                    .map(|t| Day::from_trade(t, day.bars))
                    .unwrap_or_default();
                out.serialize((
                    name,
                    &day.date,
                    path.traded,
                    path.net,
                    path.peak,
                    path.low,
                    trade.as_ref().map(|t| t.entry_bar),
                    trade.as_ref().map(|t| t.exit_bar - t.entry_bar),
                    trade.as_ref().map(|t| t.entry_px),
                    trade.as_ref().map(|t| t.exit_px),
                    (day.bars[149].close / day.bars[0].open).ln(),
                ))?;
            }
        }
        out.flush()?;
        return Ok(());
    }
    if export_funding {
        let dir = Path::new("results/jj_firm_funding");
        fs::create_dir_all(dir)?;
        let mut out = csv::Writer::from_path(dir.join("daily_path.csv"))?;
        out.write_record([
            "date",
            "traded",
            "net",
            "peak",
            "low",
            "benchmark_log",
            "entry_minute",
            "hold_bars",
        ])?;
        for day in &days {
            let trade = frozen_trade(day);
            let day_path = trade
                .as_ref()
                .map(|t| Day::from_trade(t, day.bars))
                .unwrap_or_default();
            out.serialize((
                &day.date,
                day_path.traded,
                day_path.net,
                day_path.peak,
                day_path.low,
                (day.bars[149].close / day.bars[0].open).ln(),
                trade.as_ref().map(|t| t.entry_bar),
                trade.as_ref().map(|t| t.exit_bar - t.entry_bar),
            ))?;
        }
        out.flush()?;
        return Ok(());
    }
    let variants = variants(&days[0].filters, &grid, expanded);
    let expected = if expanded { 3376 } else { 560 };
    if variants.len() != expected {
        return Err(format!("Expected {expected} variants, got {}", variants.len()).into());
    }

    let study = if expanded { "jj_vwap" } else { "jj_indicators" };
    let dir = Path::new("results").join(study);
    fs::create_dir_all(&dir)?;
    let mut signals = csv::Writer::from_path(dir.join("signals.csv"))?;
    let mut attempts = csv::Writer::from_path(dir.join("attempts.csv"))?;
    let mut variants_csv = csv::Writer::from_path(dir.join("variants.csv"))?;
    let mut scores = csv::Writer::from_path(dir.join("firms.csv"))?;
    let mut registry = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("results/trial_registry.jsonl")?;
    signals.write_record([
        "id",
        "date",
        "entry_minute",
        "exit_minute",
        "net",
        "entry",
        "exit",
        "direction",
    ])?;
    attempts.write_record(["id", "firm", "start", "end", "outcome", "days"])?;
    scores.write_record([
        "id",
        "firm",
        "starts",
        "passes",
        "by5",
        "breaches",
        "timeouts",
        "indicator",
        "body75",
        "stop",
        "target",
        "pct",
        "median_days",
        "expected_cost_usd",
    ])?;
    fs::write(
        dir.join("dates.txt"),
        days.iter()
            .map(|d| d.date.as_str())
            .collect::<Vec<_>>()
            .join("\n"),
    )?;
    let mut bench = csv::Writer::from_path(dir.join("benchmark.csv"))?;
    bench.write_record(["date", "log_return"])?;
    for day in &days {
        bench.serialize((&day.date, (day.bars[149].close / day.bars[0].open).ln()))?;
    }
    bench.flush()?;
    for v in variants {
        variants_csv.serialize(&v)?;
        writeln!(
            registry,
            "{}",
            serde_json::json!({"strategy":study,"variant": &v,
            "period":"reused_historical","input_sha256": &digest,"sessions": c.sessions})
        )?;
        let mut paths = vec![];
        for day in &days {
            let p = Policy {
                entry: EntryRule::Bos,
                stop_ticks: v.stop,
                reward_ticks: v.target,
            };
            let levels = v
                .exit
                .map(|(anchor, r)| (day.levels[anchor].mean.as_slice(), r));
            let trade = qualified_trade(day.bars, p, true, 1, levels, |start, i, side| {
                (v.exit.is_some() || day.filters[&v.indicator][i])
                    && (!v.body75 || has_outward_body(day.bars, start, i, side))
            });
            paths.push(if let Some(t) = trade {
                signals.serialize((
                    v.id,
                    &day.date,
                    t.entry_bar,
                    t.exit_bar,
                    t.pnl_usd,
                    t.entry_px,
                    t.exit_px,
                    t.dir.sign(),
                ))?;
                vec![Day::from_trade(&t, day.bars)]
            } else {
                vec![]
            });
        }
        for (firm, f) in &c.firms {
            let mut wins = vec![];
            let mut breaches = 0;
            let starts = days.len() + 1 - c.sessions;
            for (i, window) in paths.windows(c.sessions).enumerate() {
                let (outcome, n) = replay_windows(&c, f, window);
                if outcome == Outcome::Pass {
                    wins.push(n);
                }
                breaches += usize::from(outcome == Outcome::Breach);
                attempts.serialize((
                    v.id,
                    firm,
                    &days[i].date,
                    &days[i + c.sessions - 1].date,
                    format!("{outcome:?}"),
                    n,
                ))?;
            }
            wins.sort_unstable();
            let m = wins.len();
            let median = (m > 0).then(|| (wins[m / 2] + wins[(m - 1) / 2]) as f64 / 2.);
            scores.serialize((
                v.id,
                firm,
                starts,
                m,
                wins.partition_point(|&n| n <= 5),
                breaches,
                starts - m - breaches,
                &v.indicator,
                v.body75,
                v.stop,
                v.target,
                100. * m as f64 / starts as f64,
                median,
                f.expected_cost(starts, m, breaches),
            ))?;
        }
    }
    signals.flush()?;
    attempts.flush()?;
    variants_csv.flush()?;
    scores.flush()?;
    Ok(())
}

fn has_outward_body(bars: &[Bar], start: usize, i: usize, side: f64) -> bool {
    bars[start..i].iter().any(|bar| {
        let body = side * (bar.close - bar.open);
        body > 0. && body >= 0.75 * (bar.high - bar.low)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn future_prices_do_not_change_indicator_masks_or_targets() {
        let grid: Grid =
            serde_yaml::from_str(include_str!("../../configs/jj_indicators.yaml")).unwrap();
        let start = 100;
        let cutoff = 119;
        let mut bars: Vec<_> = (0..250)
            .map(|i| {
                let price = 20000. + ((i * 17) % 31) as f64;
                Bar {
                    ts_utc: chrono::DateTime::UNIX_EPOCH,
                    open: price,
                    high: price + 1.,
                    low: price - 1.,
                    close: price + 0.25,
                    volume: 1 + (i * 3 % 17) as u64,
                }
            })
            .collect();
        let snapshot = |b: &[Bar]| {
            let levels = vwap::levels(b, start);
            let mut masks = vwap::expanded(
                &b[start..],
                &levels,
                &grid.distance_points,
                &grid.sigma_bands,
                &grid.slope_minutes,
            );
            masks.extend(reconstructed(b, start, &grid, &levels));
            (levels, masks)
        };
        let (levels, masks) = snapshot(&bars);
        for bar in &mut bars[start + cutoff..] {
            bar.high += 20_000.;
            bar.close += 10_000.;
            bar.volume *= 100;
        }
        let (updated, updated_masks) = snapshot(&bars);
        assert_eq!(masks.len(), 485);
        for (name, mask) in masks {
            assert_eq!(mask[..cutoff], updated_masks[&name][..cutoff], "{name}");
        }
        for (name, s) in levels {
            for (&a, &b) in s.mean[..cutoff].iter().zip(&updated[name].mean) {
                assert!(a == b || (a.is_nan() && b.is_nan()), "{name}");
            }
        }
    }
}
