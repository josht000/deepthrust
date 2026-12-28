//! Offline JJ Simon indicator reconstruction on the frozen historical sample.
#[path = "../strategies/jj_eval/account.rs"]
mod account;
#[path = "../strategies/jj_eval/signals.rs"]
mod signals;
#[path = "../strategies/jj_eval/vwap.rs"]
mod vwap;

use account::{Config, Day, Outcome, replay_windows};
use chrono::Timelike;
use deepthrust::pal::{
    ingest::sha256_file, raw::load_raw_file, sessions::into_sessions, types::Bar,
};
use signals::{EntryRule, Policy, qualified_trade};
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let export_funding = std::env::args().nth(1).as_deref() == Some("--funding-path");
    let expanded = match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => false,
        [flag] if flag == "--vwap" => true,
        [flag] if flag == "--funding-path" => true,
        _ => return Err("Usage: jj_indicators [--vwap|--funding-path]".into()),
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
        let policy = Policy {
            entry: EntryRule::Bos,
            stop_ticks: 90,
            reward_ticks: 270,
        };
        for day in &days {
            let trade = qualified_trade(day.bars, policy, true, 1, None, |start, i, side| {
                day.filters["rolling60_gap15"][i] && has_outward_body(day.bars, start, i, side)
            });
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
