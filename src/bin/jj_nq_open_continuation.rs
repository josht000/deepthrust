//! Standalone research on the private Databento NQ archive; never opens PAL sealed data.
#[path = "../strategies/jj_nq_open_continuation/signals.rs"]
mod signals;

use chrono::{Duration, NaiveDate};
use chrono_tz::America::New_York;
use deepthrust::pal::{
    ingest::sha256_file, raw::load_raw_file, sessions::bar_session_date, types::Bar,
};
use serde::{Deserialize, Serialize};
use signals::{Policy, execute, signal};
use std::{collections::BTreeMap, fs, io::Write, path::Path};

const STUDY: &str = "jj_nq_open_continuation";

#[derive(Deserialize)]
struct Grid {
    dev_end: String,
    capital: f64,
    #[serde(flatten)]
    baseline: Policy,
    variants: BTreeMap<String, BTreeMap<String, serde_yaml::Value>>,
}

#[derive(Deserialize)]
struct Freeze {
    input_sha256: String,
    config_sha256: String,
    selected: String,
}

#[derive(Serialize)]
struct Daily<'a> {
    variant: &'a str,
    date: &'a str,
    status: &'static str,
    signal_utc: String,
    contract: &'a str,
    overnight_move: Option<f64>,
    structure_level: Option<f64>,
    opening_range: f64,
    opening_body: f64,
    wide: bool,
    side: Option<f64>,
    size: Option<u32>,
    entry_utc: Option<String>,
    exit_utc: Option<String>,
    entry: Option<f64>,
    exit: Option<f64>,
    exit_reason: Option<String>,
    hold_minutes: Option<usize>,
    commission: f64,
    net: f64,
    net_r: f64,
    stopped_risk: f64,
    mae_usd: f64,
    mfe_usd: f64,
    random_net: f64,
    benchmark_log: f64,
    capital: f64,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let phase = match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [arg] if arg == "--dev" => "dev",
        [arg] if arg == "--test" => "test",
        _ => return Err("Usage: jj_nq_open_continuation --dev|--test".into()),
    };
    let path = Path::new("results/jj_eval/databento/global/nq.csv");
    let meta: serde_json::Value = serde_json::from_slice(&fs::read(path.with_extension("json"))?)?;
    let digest = sha256_file(path).map_err(|e| format!("{e:?}"))?;
    if meta["sha256"] != digest
        || meta["dataset"] != "GLBX.MDP3"
        || meta["schema"] != "ohlcv-1m"
        || meta["symbols"] != "NQ.v.0"
    {
        return Err("Databento NQ manifest mismatch".into());
    }
    let config = Path::new("configs/jj_nq_open_continuation.yaml");
    let config_hash = sha256_file(config).map_err(|e| format!("{e:?}"))?;
    let grid: Grid = serde_yaml::from_slice(&fs::read(config)?)?;
    let cut = grid.dev_end.parse::<NaiveDate>()?;
    let dir = Path::new("results").join(STUDY);
    let freeze = dir.join("selection.json");
    let selected = if phase == "test" {
        let saved: Freeze = serde_json::from_slice(&fs::read(&freeze)?)?;
        if saved.input_sha256 != digest || saved.config_sha256 != config_hash {
            return Err("Input or config changed since DEV selection".into());
        }
        Some(saved.selected)
    } else {
        if freeze.exists() {
            return Err("DEV selection already frozen; use a fresh output directory".into());
        }
        None
    };
    let mut policies = BTreeMap::from([("baseline".to_string(), grid.baseline)]);
    for (name, overlay) in grid.variants {
        let mut vals = serde_yaml::to_value(grid.baseline)?;
        let map = vals.as_mapping_mut().unwrap();
        for (key, val) in overlay {
            let key = serde_yaml::Value::String(key);
            if !map.contains_key(&key) {
                return Err(format!("Unknown setting: {key:?}").into());
            }
            map.insert(key, val);
        }
        policies.insert(name, serde_yaml::from_value(vals)?);
    }
    if !(31..=101).contains(&policies.len())
        || !grid.capital.is_finite()
        || grid.capital <= 0.
        || policies.values().any(|p| {
            ![0, 6, 12].contains(&p.bias_hours)
                || p.range_minutes == 0
                || p.contracts < 2
                || p.contracts % 2 != 0
                || [p.stop_points, p.target_points, p.wide_points]
                    .into_iter()
                    .any(|x| !x.is_finite() || x <= 0. || (4. * x).fract() != 0.)
        })
    {
        return Err("Invalid continuation settings".into());
    }
    if let Some(name) = &selected {
        if !policies.contains_key(name) {
            return Err("Unknown frozen variant".into());
        }
        policies.retain(|k, _| k == "baseline" || k == "first_candle" || k == name);
    }
    let raw = load_raw_file(path)?;
    if raw.windows(2).any(|w| w[0].bar.ts_utc >= w[1].bar.ts_utc) {
        return Err("Input minutes are duplicated or unordered".into());
    }
    let mut grouped = BTreeMap::new();
    for row in raw {
        if let Some(date) = bar_session_date(row.bar.ts_utc) {
            if (phase == "dev") == (date <= cut) {
                grouped.entry(date).or_insert_with(Vec::new).push(row);
            }
        }
    }
    fs::create_dir_all(&dir)?;
    let mut daily = csv::Writer::from_writer(
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(dir.join(format!("{phase}_daily.csv")))?,
    );
    let mut audit = csv::Writer::from_path(dir.join(format!("{phase}_session_audit.csv")))?;
    audit.write_record(["date", "status"])?;
    let mut registry = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("results/trial_registry.jsonl")?;
    for (name, p) in &policies {
        writeln!(
            registry,
            "{}",
            serde_json::json!({"strategy":STUDY,"variant":name,"period":phase,
            "policy":p,"input_sha256":digest,"config_sha256":config_hash})
        )?;
    }
    for (date, rows) in grouped {
        let ts = date
            .and_hms_opt(9, 30, 0)
            .unwrap()
            .and_local_timezone(New_York)
            .single()
            .unwrap()
            .to_utc();
        let date = date.to_string();
        let Ok(k) = rows.binary_search_by_key(&ts, |r| r.bar.ts_utc) else {
            audit.write_record([&date, "missing_open"])?;
            continue;
        };
        let Some(window) = rows.get(k..k + 90) else {
            audit.write_record([&date, "incomplete_morning"])?;
            continue;
        };
        if k == 0
            || rows[k - 1].bar.ts_utc != ts - Duration::minutes(1)
            || window
                .iter()
                .enumerate()
                .any(|(i, r)| r.bar.ts_utc != ts + Duration::minutes(i as i64))
        {
            audit.write_record([&date, "incomplete_morning"])?;
            continue;
        }
        let contract = &window[0].contract;
        let start = rows[..k]
            .iter()
            .rposition(|r| &r.contract != contract)
            .map_or(0, |i| i + 1);
        if contract.is_empty() || window.iter().any(|r| &r.contract != contract) || start == k {
            audit.write_record([&date, "contract_change"])?;
            continue;
        }
        // Keep identical eligible sessions even for controls and the 6/12-hour overlays.
        if [6, 12].into_iter().any(|h| {
            rows[start..k]
                .binary_search_by_key(&(ts - Duration::hours(h)), |r| r.bar.ts_utc)
                .is_err()
        }) {
            audit.write_record([&date, "missing_bias_reference"])?;
            continue;
        }
        audit.write_record([&date, "accepted"])?;
        let bars: Vec<Bar> = rows[start..k + 90].iter().map(|r| r.bar.clone()).collect();
        let at = k - start;
        let morning = &bars[at..];
        let opening = &morning[0];
        for (name, p) in &policies {
            let s = signal(&bars, at, *p);
            let mut row = Daily {
                variant: name,
                date: &date,
                status: s.status,
                signal_utc: (ts + Duration::minutes(1)).to_rfc3339(),
                contract,
                overnight_move: s.prior_move,
                structure_level: s.level,
                wide: s.wide,
                opening_range: opening.high - opening.low,
                opening_body: opening.close - opening.open,
                side: None,
                size: None,
                entry_utc: None,
                exit_utc: None,
                entry: None,
                exit: None,
                exit_reason: None,
                hold_minutes: None,
                commission: 0.,
                net: 0.,
                net_r: 0.,
                stopped_risk: 0.,
                mae_usd: 0.,
                mfe_usd: 0.,
                random_net: 0.,
                benchmark_log: (morning[89].close / morning[0].open).ln(),
                capital: grid.capital,
            };
            if let Some(dir) = s.dir {
                let (t, n, fee, low, high) = execute(morning, *p, dir, s.wide);
                let (other, _, _, _, _) = execute(morning, *p, dir.other(), s.wide);
                row.side = Some(dir.sign());
                row.size = Some(n);
                row.entry_utc = Some(morning[t.entry_bar].ts_utc.to_rfc3339());
                row.exit_utc = Some(morning[t.exit_bar].ts_utc.to_rfc3339());
                row.entry = Some(t.entry_px);
                row.exit = Some(t.exit_px);
                row.exit_reason = Some(format!("{:?}", t.reason));
                row.hold_minutes = Some(t.exit_bar - t.entry_bar + 1);
                row.commission = fee;
                row.net = t.pnl_usd;
                let risk = p.stop_points * if s.wide { 2. } else { 1. } * f64::from(n) * 20.;
                row.net_r = t.pnl_usd / risk;
                row.stopped_risk = risk + 5. * f64::from(n) + fee;
                row.mae_usd = low;
                row.mfe_usd = high;
                row.random_net = (other.pnl_usd + t.pnl_usd) / 2.;
            }
            daily.serialize(row)?;
        }
    }
    daily.flush()?;
    audit.flush()?;
    if phase == "dev" {
        fs::write(
            dir.join("dev_manifest.json"),
            serde_json::to_vec_pretty(&serde_json::json!({
                "input_sha256":digest,"config_sha256":config_hash,"trials":policies.len()
            }))?,
        )?;
    }
    Ok(())
}
