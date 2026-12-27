//! Offline NY BOS screen. No trade or data API calls.
#[path = "../strategies/jj_eval/account.rs"]
mod account;
#[path = "../strategies/jj_eval/signals.rs"]
mod signals;
use account::*;
use chrono::Timelike;
use deepthrust::pal::{raw::load_raw_file, sessions::into_sessions, types::Bar};
use signals::*;
use std::{collections::BTreeMap, fs, io::Write, path::Path};
#[derive(serde::Deserialize)]
struct Grid {
    split: usize,
    stops: Vec<u32>,
    ratios: Vec<f64>,
    variants: BTreeMap<String, Vec<f64>>,
}
struct Features<'a> {
    bars: &'a [Bar],
    volume: Vec<f64>,
    atr: Vec<f64>,
    news: bool,
}
impl Features<'_> {
    fn accepts(&self, kind: &str, x: f64, start: usize, i: usize, d: f64) -> bool {
        let b = self.bars;
        let a = b[0].open;
        let prior = &b[start..i];
        let body = |v: &Bar| d * (v.close - v.open);
        let far = |v: &Bar| if d > 0. { v.high - a } else { a - v.low };
        let near = |v: &Bar| if d > 0. { v.low - a } else { a - v.high };
        let peak = || prior.iter().map(far).fold(0., f64::max);
        let opening = |n: usize, min: f64| i >= n && (b[n - 1].close - a) * d >= min;
        let volume = |r: f64| {
            prior
                .iter()
                .enumerate()
                .any(|(j, v)| body(v) > 0. && self.volume[start + j] >= r)
        };
        let flag = |n: usize| {
            if prior.len() <= n {
                return false;
            }
            let (pole, rest) = prior.split_at(prior.len() - n);
            let h = pole.iter().map(far).fold(0., f64::max);
            h >= 25.
                && rest
                    .iter()
                    .all(|v| near(v) >= h * 0.65 && far(v) <= h && d * (b[i].close - a) < near(v))
        };
        let exhaustion = |n: usize| {
            prior.len() >= n
                && prior[prior.len() - n..]
                    .windows(2)
                    .all(|w| body(&w[0]) > body(&w[1]) && body(&w[1]) > 0.)
        };
        let n = x as usize;
        match kind {
            "control" | "pivot" => true,
            "excursion" => peak() >= x,
            "opening" => opening(n, 15.),
            "atr" => peak() >= x * self.atr[start],
            "volume" => volume(x),
            "streak" => prior.windows(n).any(|w| w.iter().all(|v| body(v) > 0.)),
            "body" => prior
                .iter()
                .any(|v| body(v) > 0. && body(v) >= x * (v.high - v.low)),
            "flag" => flag(n),
            "news" => self.news && opening(5, x),
            "exhaustion" => exhaustion(n),
            "excursion_volume" => peak() >= x && volume(2.),
            "opening_flag" => opening(n, 15.) && flag(3),
            "atr_exhaustion" => peak() >= x * self.atr[start] && exhaustion(2),
            _ => panic!("unknown filter"),
        }
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let g: Grid = serde_yaml::from_str(&fs::read_to_string("configs/jj_momentum.yaml")?)?;
    let c: Config = serde_yaml::from_str(&fs::read_to_string("configs/jj_bos.yaml")?)?;
    let news = fs::read_to_string("configs/jj_bls_0830.txt")?;
    let path = Path::new("results/jj_eval/databento/global/nq.csv");
    let meta: serde_json::Value = serde_json::from_slice(&fs::read(path.with_extension("json"))?)?;
    let digest = deepthrust::pal::ingest::sha256_file(path).map_err(|e| format!("{e:?}"))?;
    if meta["sha256"] != digest
        || meta["dataset"] != "GLBX.MDP3"
        || meta["schema"] != "ohlcv-1m"
        || meta["symbols"] != "NQ.v.0"
    {
        return Err("Databento NQ manifest mismatch".into());
    }
    let sessions = into_sessions(load_raw_file(path)?.into_iter().map(|r| r.bar).collect());
    let mut days = vec![];
    let mut dates = vec![];
    let mut hist: Vec<&[Bar]> = vec![];
    for s in &sessions {
        let Some(k) = s.bars.iter().position(|v| {
            v.ts_utc
                .with_timezone(&chrono_tz::America::New_York)
                .num_seconds_from_midnight()
                == 30600
        }) else {
            continue;
        };
        let Some(b) = s.bars.get(k..k + 150) else {
            continue;
        };
        if !b
            .windows(2)
            .all(|w| w[1].ts_utc - w[0].ts_utc == chrono::Duration::minutes(1))
        {
            continue;
        }
        let date = s.date.to_string();
        let mut atr = vec![f64::INFINITY; 150];
        let mut volume = vec![0.; 150];
        for i in 0..150 {
            let j = k + i;
            if j >= 15 {
                let w = &s.bars[j - 15..=j];
                if w[15].ts_utc - w[0].ts_utc == chrono::Duration::minutes(15) {
                    atr[i] = w[..15]
                        .windows(2)
                        .map(|p| p[1].high.max(p[0].close) - p[1].low.min(p[0].close))
                        .sum::<f64>()
                        / 14.;
                }
            }
            if hist.len() >= 5 {
                let sum = hist.iter().rev().take(20).map(|d| d[i].volume).sum::<u64>();
                volume[i] = b[i].volume as f64 * hist.len().min(20) as f64 / sum.max(1) as f64;
            }
        }
        days.push(Features {
            bars: b,
            volume,
            atr,
            news: news.lines().any(|x| x == date),
        });
        hist.push(b);
        dates.push(date);
    }
    assert_eq!(days.len(), 258);
    let dir = Path::new("results/jj_positive");
    fs::create_dir_all(dir)?;
    let mut registry = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("results/trial_registry.jsonl")?;
    let mut bench = csv::Writer::from_path(dir.join("benchmark.csv"))?;
    bench.write_record(["date", "log_return"])?;
    for (date, day) in dates.iter().zip(&days) {
        bench.serialize((date, (day.bars[149].close / day.bars[0].open).ln()))?;
    }
    bench.flush()?;
    let mut trades = csv::Writer::from_path(dir.join("signals.csv"))?;
    trades.write_record([
        "variant",
        "date",
        "entry_minute",
        "exit_minute",
        "net",
        "direction",
        "entry",
        "exit",
    ])?;
    let mut out = csv::Writer::from_path(dir.join("scores.csv"))?;
    out.write_record([
        "variant",
        "family",
        "threshold",
        "stop",
        "target",
        "sample",
        "firm",
        "starts",
        "passes",
        "by5",
        "breaches",
        "timeouts",
        "median",
        "cost_per_pass",
    ])?;
    for (kind, xs) in &g.variants {
        for &x in xs {
            for &stop in &g.stops {
                for &ratio in &g.ratios {
                    let target = (stop as f64 * ratio) as u32;
                    let name = format!("{kind}_{x}_{stop}_{target}");
                    writeln!(
                        registry,
                        "{}",
                        serde_json::json!({"strategy":"jj_positive",
                        "variant": &name,"family":kind,"threshold":x,"stop":stop,"target":target,
                        "period":"reused_historical","input_sha256": &digest,"sessions":c.sessions})
                    )?;
                    let p = Policy {
                        entry: EntryRule::Bos,
                        stop_ticks: stop,
                        reward_ticks: target,
                    };
                    let mut paths = vec![];
                    for (date, day) in dates.iter().zip(&days) {
                        let radius = if kind == "pivot" { x as usize / 2 } else { 1 };
                        let t = filtered_trade(day.bars, p, true, radius, |start, i, d| {
                            day.accepts(kind, x, start, i, d)
                        });
                        if let Some(t) = t {
                            trades.serialize((
                                &name,
                                date,
                                t.entry_bar,
                                t.exit_bar,
                                t.pnl_usd,
                                t.dir.sign(),
                                t.entry_px,
                                t.exit_px,
                            ))?;
                            paths.push(vec![Day::from_trade(&t, day.bars)]);
                        } else {
                            paths.push(vec![]);
                        }
                    }
                    for (sample, part) in [
                        ("dev", &paths[..g.split]),
                        ("check", &paths[g.split..]),
                        ("full", &paths[..]),
                    ] {
                        for (firm, f) in &c.firms {
                            let mut wins = vec![];
                            let mut breaches = 0;
                            for w in part.windows(c.sessions) {
                                let (o, n) = replay_windows(&c, f, w);
                                match o {
                                    Outcome::Pass => wins.push(n),
                                    Outcome::Breach => breaches += 1,
                                    Outcome::Unresolved => {}
                                }
                            }
                            wins.sort_unstable();
                            let m = wins.len();
                            let starts = part.len() + 1 - c.sessions;
                            let med =
                                (m > 0).then(|| (wins[m / 2] + wins[(m - 1) / 2]) as f64 / 2.);
                            let cost = f.expected_cost(starts, m, breaches);
                            out.serialize((
                                &name,
                                kind,
                                x,
                                stop,
                                target,
                                sample,
                                firm,
                                starts,
                                m,
                                wins.iter().filter(|&&v| v <= 5).count(),
                                breaches,
                                starts - m - breaches,
                                med,
                                cost,
                            ))?;
                        }
                    }
                }
            }
        }
    }
    trades.flush()?;
    out.flush()?;
    fs::write(dir.join("dates.txt"), dates.join("\n"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filters_do_not_use_break_or_future_bars() {
        let mut bars = vec![
            Bar {
                ts_utc: chrono::DateTime::UNIX_EPOCH,
                open: 100.,
                high: 103.,
                low: 100.,
                close: 101.,
                volume: 1
            };
            6
        ];
        bars[3].close = 140.;
        bars[3].high = 140.;
        let f = Features {
            bars: &bars,
            volume: vec![1., 1., 1., 5., 5., 5.],
            atr: vec![5.; 6],
            news: true,
        };
        for (kind, x) in [
            ("body", 0.75),
            ("volume", 2.),
            ("excursion", 25.),
            ("atr", 3.),
            ("news", 10.),
        ] {
            assert!(!f.accepts(kind, x, 0, 3, 1.));
        }
        assert!(f.accepts("body", 0.75, 0, 4, 1.));
        assert!(!f.accepts("body", 0.75, 4, 5, 1.));
    }
    #[test]
    fn flag_requires_break_toward_anchor() {
        let mut b = vec![
            Bar {
                ts_utc: chrono::DateTime::UNIX_EPOCH,
                open: 129.,
                high: 130.,
                low: 125.,
                close: 128.,
                volume: 1
            };
            5
        ];
        b[0].open = 100.;
        b[0].low = 100.;
        b[0].high = 132.;
        b[4].low = 120.;
        b[4].close = 122.;
        let f = Features {
            bars: &b,
            volume: vec![],
            atr: vec![],
            news: false,
        };
        assert!(f.accepts("flag", 3., 0, 4, 1.));
        assert!(!f.accepts("flag", 3., 0, 4, -1.));
    }
}
