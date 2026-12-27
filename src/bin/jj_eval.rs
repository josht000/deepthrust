//! PAL discovery or a separate Databento sample. Never opens PAL final data.
#[path = "../strategies/jj_eval/account.rs"]
mod account;
#[path = "../strategies/jj_eval/signals.rs"]
mod signals;
use account::*;

use chrono_tz::America::New_York;
use deepthrust::pal::{audit, store::Store, types::*, windows::*};
use signals::*;
use std::{fs, io::Write, path::Path};

#[derive(Clone, Copy, Debug)]
enum Window {
    Asia,
    London,
    NewYork,
    Early,
}

fn minutes(s: &Session, window: Window) -> Option<&[Bar]> {
    // The CME session date is the day on which the session ends.
    let start = match window {
        Window::Asia => s.date.pred_opt()?.and_hms_opt(23, 0, 0)?.and_utc(),
        Window::London => s.date.and_hms_opt(8, 0, 0)?.and_utc(),
        Window::NewYork | Window::Early => s
            .date
            .and_hms_opt(
                if matches!(window, Window::Early) {
                    8
                } else {
                    9
                },
                30,
                0,
            )?
            .and_local_timezone(New_York)
            .single()?
            .to_utc(),
    };
    let i = s.bars.iter().position(|b| b.ts_utc == start)?;
    let bars = s.bars.get(
        i..i + if matches!(window, Window::Early) {
            150
        } else {
            90
        },
    )?;
    bars.iter()
        .enumerate()
        .all(|(j, b)| {
            b.ts_utc == bars[0].ts_utc + chrono::Duration::minutes(j as i64)
                && [b.open, b.high, b.low, b.close]
                    .iter()
                    .all(|p| p.is_finite() && *p >= b.low && *p <= b.high)
        })
        .then_some(bars)
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let bos = args.get(1).is_some_and(|v| v.starts_with("bos-"));
    let config = if bos {
        "configs/jj_bos.yaml"
    } else if args.len() == 2 {
        "configs/jj_eval_global.yaml"
    } else {
        "configs/jj_eval.yaml"
    };
    let c: Config = serde_yaml::from_str(&fs::read_to_string(config)?)?;
    if c.sessions == 0
        || c.firms.is_empty()
        || c.target <= 0.
        || c.drawdown <= 0.
        || c.firms
            .values()
            .any(|f| f.days == 0 || !(1..=100).contains(&f.best_pct))
        || std::iter::once(&c.baseline)
            .chain(c.variants.values())
            .any(|p| {
                p.stop_ticks == 0
                    || p.reward_ticks == 0
                    || p.stop_ticks > 100
                    || p.reward_ticks > 200
                    || p.reward_ticks > p.stop_ticks * 2
            })
    {
        return Err("Invalid evaluation settings or policy outside conservative grid".into());
    }
    let store = Store::cwd();
    use Window::*;
    let (windows, label): (&[Window], _) = match args.get(1).map(String::as_str) {
        None => (&[NewYork], "new_york"),
        Some("bos-asia") => (&[Asia], "bos-asia"),
        Some("bos-london") => (&[London], "bos-london"),
        Some("bos-ny") => (&[Early], "bos-ny"),
        Some("bos-all") => (&[Asia, London, Early], "bos-all"),
        Some("asia") => (&[Asia], "asia"),
        Some("london") => (&[London], "london"),
        Some("all") => (&[Asia, London, NewYork], "all"),
        _ => return Err("Expected asia, london or all".into()),
    };
    let extended = args.len() == 2;
    let base = Path::new("results/jj_eval/databento");
    let global = base.join("global");
    let report = global.join(label);
    let (sessions, rolls, period, out) = match args.as_slice() {
        [] => {
            let sessions = store
                .read_1m(Market::Nq, DISCOVERY_START, DISCOVERY_END, None)
                .map_err(|e| format!("{e:?}"))?;
            let rolls = audit::load_rolls(&store.rolls_file(Market::Nq))?;
            if rolls.is_empty() {
                return Err("Missing NQ roll calendar".into());
            }
            (sessions, rolls, "discovery", Path::new("results/jj_eval"))
        }
        [flag] | [flag, _] if flag == "--databento" => {
            let folder = if extended { global.as_path() } else { base };
            let input = folder.join("nq.csv");
            let meta: serde_json::Value =
                serde_json::from_slice(&fs::read(input.with_extension("json"))?)?;
            let hash =
                deepthrust::pal::ingest::sha256_file(&input).map_err(|e| format!("{e:?}"))?;
            if meta["sha256"] != hash
                || meta["symbols"] != "NQ.v.0"
                || meta["schema"] != "ohlcv-1m"
                || meta["dataset"] != "GLBX.MDP3"
            {
                return Err("Databento NQ manifest mismatch".into());
            }
            let rows = deepthrust::pal::raw::load_raw_file(&input)?;
            let sessions =
                deepthrust::pal::sessions::into_sessions(rows.into_iter().map(|r| r.bar).collect());
            (
                sessions,
                vec![],
                "databento",
                if extended { report.as_path() } else { folder },
            )
        }
        _ => return Err("Usage: jj_eval [--databento [asia|london|all]]".into()),
    };
    let days: Vec<_> = sessions
        .iter()
        .map(|s| {
            windows
                .iter()
                .map(|&window| {
                    minutes(s, window).filter(|b| {
                        !rolls.iter().any(|r| {
                            r.roll_time_utc >= b[0].ts_utc
                                && r.roll_time_utc
                                    <= b[b.len() - 1].ts_utc + chrono::Duration::hours(1)
                        })
                    })
                })
                .collect::<Vec<_>>()
        })
        .collect();
    if !days
        .windows(c.sessions)
        .any(|w| w.iter().flatten().all(Option::is_some))
    {
        return Err("No complete evaluation windows".into());
    }
    fs::create_dir_all(out)?;
    let mut registry = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("results/trial_registry.jsonl")?;
    let mut table = csv::Writer::from_path(out.join("variants_comparison.csv"))?;
    let mut ledger = csv::Writer::from_path(out.join("attempts.csv"))?;
    let mut trades = csv::Writer::from_path(out.join("signals.csv"))?;
    let mut header = vec![
        "variant",
        "date",
        "status",
        "entry_minute",
        "entry",
        "exit_minute",
        "exit",
        "net",
    ];
    if extended {
        header.push("window");
    }
    trades.write_record(header)?;
    ledger.write_record(["firm", "variant", "start", "outcome", "sessions"])?;
    table.write_record([
        "firm",
        "variant",
        "starts",
        "passes",
        "breaches",
        "unresolved",
        "pass_rate",
        "passed_5",
        "passed_10",
        "median_sessions_to_pass",
        "expected_acquisition_cost_usd",
    ])?;
    for (name, p) in std::iter::once(("baseline", &c.baseline))
        .chain(c.variants.iter().map(|(n, p)| (n.as_str(), p)))
    {
        let mut paths = vec![];
        for (s, blocks) in sessions.iter().zip(&days) {
            let mut day = vec![];
            for (window, b) in windows.iter().zip(blocks) {
                let mut row = vec![name.to_string(), s.date.to_string()];
                if let Some((bars, t)) =
                    b.and_then(|bars| trade_with_fill(bars, *p, bos).map(|t| (bars, t)))
                {
                    row.extend([
                        format!("{:?}", t.reason),
                        t.entry_bar.to_string(),
                        t.entry_px.to_string(),
                        t.exit_bar.to_string(),
                        t.exit_px.to_string(),
                        t.pnl_usd.to_string(),
                    ]);
                    day.push(Day::from_trade(&t, bars));
                } else {
                    row.push(if b.is_none() { "excluded" } else { "flat" }.into());
                    row.resize(8, String::new());
                }
                if extended {
                    row.push(format!("{window:?}"));
                }
                trades.write_record(row)?;
            }
            paths.push(day);
        }
        for (firm, f) in &c.firms {
            writeln!(
                registry,
                "{}",
                serde_json::json!({"strategy":"jj_eval","variant":name,"firm":firm,"policy":p,"rules":f,"sessions":c.sessions,"target":c.target,"drawdown":c.drawdown,"window":label,"period":period,"first":sessions[0].date.to_string(),"last":sessions.last().unwrap().date.to_string()})
            )?;
            let mut durations = vec![];
            let (mut n, mut failed) = (0, 0);
            for (i, w) in paths.windows(c.sessions).enumerate() {
                if days[i..i + c.sessions]
                    .iter()
                    .flatten()
                    .any(Option::is_none)
                {
                    continue;
                }
                let (result, count) = replay_windows(&c, f, w);
                if result == Outcome::Pass {
                    durations.push(count);
                }
                n += 1;
                failed += usize::from(result == Outcome::Breach);
                ledger.serialize((
                    firm,
                    name,
                    sessions[i].date.to_string(),
                    format!("{result:?}"),
                    count,
                ))?;
            }
            durations.sort_unstable();
            let wins = durations.len();
            let median =
                (wins > 0).then(|| (durations[(wins - 1) / 2] + durations[wins / 2]) as f64 / 2.);
            let cost = f.expected_cost(n, wins, failed);
            table.serialize((
                firm,
                name,
                n,
                wins,
                failed,
                n - wins - failed,
                wins as f64 / n as f64,
                durations.partition_point(|x| *x <= 5),
                durations.partition_point(|x| *x <= 10),
                median,
                cost,
            ))?;
        }
    }
    table.flush()?;
    ledger.flush()?;
    trades.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone, Utc};
    fn cfg() -> Config {
        serde_yaml::from_str(include_str!("../../configs/jj_eval.yaml")).unwrap()
    }
    fn day(net: f64) -> Day {
        Day {
            net,
            peak: net.max(0.),
            low: net.min(0.),
            traded: true,
        }
    }
    fn bars() -> Vec<Bar> {
        [
            (100., 150., 100., 145.),
            (145., 149., 140., 145.),
            (145., 147., 130., 135.),
            (135., 155., 132., 150.),
            (150., 151., 128., 129.),
            (129., 130., 125., 126.),
            (126., 127., 105., 106.),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (open, high, low, close))| Bar {
            ts_utc: Utc
                .with_ymd_and_hms(2023, 1, 3, 14, 30 + i as u32, 0)
                .unwrap(),
            open,
            high,
            low,
            close,
            volume: 1,
        })
        .collect()
    }
    #[test]
    fn pivot_break_next_open_and_cost() {
        let c = cfg();
        assert_eq!(c.variants.len(), 31);
        let mut b = bars();
        let t = first_trade(&b, c.baseline).unwrap();
        assert_eq!((t.entry_bar, t.entry_px, t.pnl_usd), (5, 128.75, 371.));
        b[4].close = 130.;
        b[5].close = 130.;
        assert!(first_trade(&b, c.baseline).is_none());
    }
    #[test]
    fn mirror_and_target_space() {
        let p = cfg().baseline;
        let mut b = bars();
        for x in &mut b {
            (x.open, x.high, x.low, x.close) =
                (300. - x.open, 300. - x.low, 300. - x.high, 300. - x.close);
        }
        assert_eq!(first_trade(&b, p).unwrap().pnl_usd, 371.);
        b[5].open = 190.;
        assert!(first_trade(&b, p).is_none());
    }
    #[test]
    fn displacement_needs_opposite_color() {
        let mut p = cfg().baseline;
        p.entry = EntryRule::Displacement;
        let mut b = bars();
        assert_eq!(first_trade(&b, p).unwrap().entry_bar, 5);
        b[3].open = 151.;
        assert!(first_trade(&b, p).is_none());
    }
    #[test]
    fn same_bar_does_not_complete_sequence() {
        let mut p = cfg().baseline;
        p.entry = EntryRule::Sequence;
        assert!(first_trade(&bars(), p).is_none());
    }
    #[test]
    fn consistency_and_active_days() {
        let c = cfg();
        let f = &c.firms["tradeday_quick"];
        let mut w = vec![day(1000.), day(800.), day(700.), day(500.), Day::default()];
        assert_eq!(replay(&c, f, &w).0, Outcome::Unresolved);
        w.push(day(100.));
        assert_eq!(replay(&c, f, &w).0, Outcome::Unresolved);
        w.push(day(250.));
        assert_eq!(replay(&c, f, &w), (Outcome::Pass, 7));
        assert_eq!(
            replay(&c, &c.firms["alpha_zero"], &[day(3000.)]),
            (Outcome::Pass, 1)
        );
    }
    #[test]
    fn peak_changes_intraday_floor() {
        let c = cfg();
        let mut w = [day(-500.); 4];
        w[0].peak = 500.;
        assert_eq!(
            replay(&c, &c.firms["tradeday_quick"], &w),
            (Outcome::Unresolved, 4)
        );
        w[2] = day(-700.);
        w[0].peak = 400.;
        assert_eq!(
            replay(&c, &c.firms["tradeday_quick"], &w),
            (Outcome::Breach, 3)
        );
        assert_eq!(
            replay(&c, &c.firms["tpt_classic"], &w).0,
            Outcome::Unresolved
        );
    }
    #[test]
    fn floor_touch_fails_even_with_recovery() {
        let c = cfg();
        let mut d = day(100.);
        d.low = -2000.;
        assert_eq!(replay(&c, &c.firms["tpt_classic"], &[d]).0, Outcome::Breach);
    }

    #[test]
    fn positive_cushion_allows_recovery_or_breach() {
        let c = cfg();
        let f = &c.firms["alpha_zero"];
        assert_eq!(
            replay(&c, f, &[day(-1999.), day(5000.)]),
            (Outcome::Pass, 2)
        );
        assert_eq!(
            replay(&c, f, &[day(-1999.), day(-1.)]),
            (Outcome::Breach, 2)
        );
    }

    #[test]
    fn schedule_across_dst_and_midnight() {
        for (month, ny_hour) in [(1, 14), (7, 13)] {
            let date = chrono::NaiveDate::from_ymd_opt(2026, month, 6).unwrap();
            let mut session = Session { date, bars: vec![] };
            for (window, offset) in [
                (Window::Asia, -60),
                (Window::London, 480),
                (Window::NewYork, ny_hour * 60 + 30),
            ] {
                let start = date.and_hms_opt(0, 0, 0).unwrap().and_utc()
                    + chrono::Duration::minutes(offset);
                for i in 0..90 {
                    let mut bar = bars()[0].clone();
                    bar.ts_utc = start + chrono::Duration::minutes(i);
                    assert_eq!(
                        deepthrust::pal::sessions::bar_session_date(bar.ts_utc),
                        Some(date)
                    );
                    session.bars.push(bar);
                }
                let slice = minutes(&session, window).unwrap();
                assert_eq!(slice.len(), 90);
                assert_eq!(slice[0].ts_utc, start);
            }
            session.bars.remove(63);
            assert!(minutes(&session, Window::Asia).is_none());
        }
    }

    #[test]
    fn three_windows_share_one_day() {
        let c = cfg();
        let f = &c.firms["alpha_zero"];
        let three = vec![day(1000.); 3];
        assert_eq!(replay_windows(&c, f, &[three.clone()]), (Outcome::Pass, 1));
        assert_eq!(
            replay_windows(&c, f, &[vec![day(800.); 4]]).0,
            Outcome::Unresolved
        );
        assert_eq!(
            replay_windows(&c, &c.firms["tpt_classic"], &[three.clone(), three]).0,
            Outcome::Unresolved
        );
        assert_eq!(
            replay_windows(&c, f, &[vec![day(3000.), day(-5000.)]]),
            (Outcome::Pass, 1)
        );
    }
}
