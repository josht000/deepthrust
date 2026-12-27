//! Study runner: `deepthrust --strategy <name> [--variant NAME[,NAME2] | --variants all] ...`
//! (CLI mirrors trading_framework's run.py).
//!
//! The CLI resolves the requested stages and runs each configured variant,
//! automatically including the baseline when named variants are requested.
//! Each run loads its configuration, checks inputs, and delegates the study
//! stages to `Study`. Partition results update the trial registry and variant
//! comparison; chart runs produce a combined symbol overview and interactive
//! dashboard. Outputs and input manifests are written under `results/`.
#![recursion_limit = "256"]

use clap::Parser;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use deepthrust::config::{self, Cli, Config};
use deepthrust::study::{self, Flags, Study, NAME};
use deepthrust::symbols_overview::Overview;
use deepthrust::{data, interactive_dashboard, timing};
use std::fs::OpenOptions;
use std::io::Write;

#[derive(Parser, Debug)]
#[command(
    name = "deepthrust",
    about = "Run a strategy study (Rust port of trading_framework run.py)"
)]
struct Args {
    #[arg(long, default_value = NAME)]
    strategy: String,
    #[arg(long)]
    config: Option<String>,
    #[arg(long, default_value = "trades,table,rank,partition,charts")]
    stages: String,
    #[arg(long)]
    test: bool,
    #[arg(long)]
    rebuild: bool,
    #[arg(long)]
    profile: bool,
    /// show warnings and the per-symbol trade-count table
    #[arg(long)]
    debug: bool,
    /// validate inputs and write a manifest without running the study
    #[arg(long)]
    check_data: bool,
    /// comma-separated names from the strategy config's variants: block (default: baseline)
    #[arg(long, conflicts_with = "variants")]
    variant: Option<String>,
    /// run all overlays from the strategy config, plus the baseline
    #[arg(long, value_parser = ["all"])]
    variants: Option<String>,
    /// run every cell of a `grids:` cross product from the strategy config (no baseline
    /// added); failed cells are logged to grid_errors.csv and skipped. Raw dev/test
    /// partition rows for every cell go to grid_raw.csv, unranked and unselected.
    #[arg(long, conflicts_with_all = ["variant", "variants"])]
    grid: Option<String>,
    /// folder containing daily-bar files (overrides every configured source directory)
    #[arg(long)]
    data_dir: Option<String>,
    /// comma-separated symbols (overrides the configured symbols; only for single-source configs)
    #[arg(long)]
    symbols: Option<String>,
}

// Validate configured input paths and record a manifest, including in check-only runs.
fn check_inputs(cfg: &Config, results: &Path) -> Result<String, String> {
    let _g = timing::stage("input check");
    let sources = cfg.source_list();
    let form4_symbols = if cfg.strategy == deepthrust::family5::S059_NAME {
        Some(deepthrust::family5::s059_symbols(&cfg.form4_symbols_file)?)
    } else {
        None
    };
    let mut symbol_names = vec![];
    let mut files = vec![];
    let mut source_manifest = vec![];
    for source in &sources {
        let mut symbols = config::split_csv(&source.symbols);
        if let Some(event_symbols) = &form4_symbols {
            symbols.retain(|symbol| event_symbols.contains(&symbol.to_ascii_uppercase()));
        }
        let mut source_files = vec![];
        for symbol in &symbols {
            let p = data::input_path(&source.data_dir, symbol, &source.data_suffix);
            if p.extension().and_then(|ext| ext.to_str()) != Some("parquet") {
                return Err(format!(
                    "{} is not a Parquet input; data_suffix must end in .parquet",
                    p.display()
                ));
            }
            if !p.exists() {
                return Err(format!("missing input data: {}", p.display()));
            }
            source_files.push(p.display().to_string());
            files.push(p.display().to_string());
            symbol_names.push(symbol.clone());
        }
        source_manifest.push(serde_json::json!({
            "name": source.name,
            "data_dir": source.data_dir,
            "symbols": symbols,
            "files": source_files,
            "cost_bps_per_side": source.cost_bps_per_side.unwrap_or(cfg.cost_bps_per_side)
        }));
    }
    for (name, value) in [
        ("vix_file", cfg.vix_file.as_str()),
        ("vix3m_file", cfg.vix3m_file.as_str()),
        ("vxv_file", cfg.vxv_file.as_str()),
        ("form4_transactions_file", cfg.form4_transactions_file.as_str()),
        ("form4_symbols_file", cfg.form4_symbols_file.as_str()),
    ] {
        if value.trim().is_empty() {
            continue;
        }
        let path = Path::new(value);
        if !path.is_file() {
            return Err(format!("missing configured {name}: {}", path.display()));
        }
        files.push(path.display().to_string());
    }
    let dir = results.join("manifests");
    let manifest = serde_json::json!({
        "strategy": cfg.strategy,
        "variant": cfg.variant,
        "inputs": {"sources": source_manifest, "files": files},
        "warnings": []
    });
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let path = dir.join(format!("{}__{}.json", cfg.strategy, cfg.variant));
    std::fs::write(&path, serde_json::to_string_pretty(&manifest).unwrap())
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(format!("{} symbols", symbol_names.len()))
}

fn csv_field(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

fn update_comparison_row(existing: &str, variant: &str, fill: &str, row: &str) -> String {
    let mut output = String::new();
    let mut found = false;
    for (index, line) in existing.lines().enumerate() {
        if index == 0 {
            output.push_str(line);
            output.push('\n');
            continue;
        }
        let mut fields = line.splitn(3, ',');
        let matches = fields.next() == Some(variant) && fields.next() == Some(fill);
        if matches {
            if !found {
                output.push_str(row);
                output.push('\n');
                found = true;
            }
        } else {
            output.push_str(line);
            output.push('\n');
        }
    }
    if !found {
        output.push_str(row);
        output.push('\n');
    }
    output
}

// Record partition metrics per fill and refresh the strategy's comparison table.
fn append_trial_record(cfg: &Config, study: &Study<'_>, results: &Path) -> Result<(), String> {
    let strategy_dir = results.join(&cfg.strategy);
    std::fs::create_dir_all(&strategy_dir)
        .map_err(|e| format!("{}: {e}", strategy_dir.display()))?;
    let registry_path = results.join("trial_registry.jsonl");
    let existing_registry = if registry_path.exists() {
        std::fs::read_to_string(&registry_path)
            .map_err(|e| format!("{}: {e}", registry_path.display()))?
    } else {
        String::new()
    };
    let mut registry = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&registry_path)
        .map_err(|e| format!("{}: {e}", registry_path.display()))?;
    let comparison_path = strategy_dir.join("variants_comparison.csv");
    let source_params: Vec<_> = cfg
        .source_list()
        .iter()
        .map(|source| {
            serde_json::json!({
                "name": source.name,
                "data_dir": source.data_dir,
                "data_suffix": source.data_suffix,
                "symbols": source.symbols,
                "cost_bps_per_side": source.cost_bps_per_side.unwrap_or(cfg.cost_bps_per_side)
            })
        })
        .collect();
    let mut params = serde_json::json!({
        "variant_overlay": cfg.variant_overlay,
        "sources": source_params,
        "rsi_len": cfg.rsi_len,
        "rsi_threshold": cfg.rsi_threshold,
        "gate": cfg.gate,
        "sma_window": cfg.sma_window,
        "exit_mode": cfg.exit_mode,
        "exit_rsi": cfg.exit_rsi,
        "cost_bps_per_side": cfg.cost_bps_per_side,
        "fills": cfg.fills,
        "eval_start_date": cfg.eval_start_date,
        "gap_atr_multiple": cfg.gap_atr_multiple,
        "gap_volume_multiple": cfg.gap_volume_multiple,
        "gap_volume_window": cfg.gap_volume_window,
        "gap_volume_mode": cfg.gap_volume_mode,
        "gap_stop_mode": cfg.gap_stop_mode,
        "gap_reward_risk": cfg.gap_reward_risk,
        "gap_max_hold": cfg.gap_max_hold,
        "selection_mode": cfg.selection_mode,
        "ratio_floor": cfg.ratio_floor,
        "holding_months": cfg.holding_months,
        "formation_skip_months": cfg.formation_skip_months,
        "strategy_mode": cfg.strategy_mode,
        "sector_neutral": cfg.sector_neutral,
        "vol_window": cfg.vol_window,
        "beta_window": cfg.beta_window,
        "beta_min_obs": cfg.beta_min_obs,
        "universe_top_n": cfg.universe_top_n,
        "decile": cfg.decile,
        "benchmark": cfg.benchmark,
        "rank_cache_dir": cfg.rank_cache_dir,
        "simfin_dir": cfg.simfin_dir,
        "s023_eps_file": cfg.s023_eps_file,
        "earnings_dates_file": cfg.earnings_dates_file,
        "corporate_actions_file": cfg.corporate_actions_file,
        "s024_min_yield": cfg.s024_min_yield,
        "min_history": cfg.min_history,
        "rank_window": cfg.rank_window,
        "rank_min_observations": cfg.rank_min_observations,
        "min_price": cfg.min_price,
        "macd_fast": cfg.macd_fast,
        "macd_slow": cfg.macd_slow,
        "macd_signal": cfg.macd_signal,
        "volume_multiple": cfg.volume_multiple,
        "volume_window": cfg.volume_window,
        "volume_mode": cfg.volume_mode,
        "require_macd_positive": cfg.require_macd_positive,
        "max_hold": cfg.max_hold
    });
    if let Some(map) = params.as_object() {
        let mut map = map.clone();
        if cfg.strategy == deepthrust::family7::S063_NAME {
            map.insert("s063".into(), serde_json::json!({
                "vix_file": cfg.vix_file,
                "vix_ma_short": cfg.vix_ma_short,
                "vix_ma_long": cfg.vix_ma_long,
                "vix_fall_window": cfg.vix_fall_window,
                "regime_mode": cfg.regime_mode,
                "risk_symbol": cfg.risk_symbol,
                "defensive_asset": cfg.defensive_asset,
                "price_sma_gate": cfg.price_sma_gate,
                "vix_level_exit": cfg.vix_level_exit,
                "confirmation": cfg.s063_confirmation,
                "confirmation_window": cfg.s063_confirmation_window,
                "trailing_pct": cfg.s063_trailing_pct,
                "position": cfg.s063_position,
                "markov_mode": cfg.markov_mode,
                "markov_model": cfg.markov_model,
                "hmm_states": cfg.hmm_states,
                "hmm_refit_every": cfg.hmm_refit_every
            }));
        }
        map.insert("streak_days".into(), cfg.streak_days.into());
        map.insert("direction".into(), cfg.direction.clone().into());
        map.insert("borrow_bps_annual".into(), cfg.borrow_bps_annual.into());
        params = serde_json::Value::Object(map);
    }
    if let serde_json::Value::Object(map) = &mut params {
        map.extend(serde_json::json!({
            "kama_er_len": cfg.kama_er_len,
            "kama_fast": cfg.kama_fast,
            "kama_slow": cfg.kama_slow,
            "kama_slope_lookback": cfg.kama_slope_lookback,
            "kama_slope_floor": cfg.kama_slope_floor,
            "kama_side": cfg.kama_side,
            "kama_gate": cfg.kama_gate,
            "rv_gate": cfg.rv_gate,
            "rv_max": cfg.rv_max,
            "rv_quiet_lookback": cfg.rv_quiet_lookback,
            "vix_file": cfg.vix_file,
            "vix3m_file": cfg.vix3m_file,
            "vxv_file": cfg.vxv_file,
            "vix_ratio_threshold": cfg.vix_ratio_threshold,
            "vix_ratio_hold_sessions": cfg.vix_ratio_hold_sessions,
            "form4_transactions_file": cfg.form4_transactions_file,
            "form4_symbols_file": cfg.form4_symbols_file,
            "s059_min_buyers": cfg.s059_min_buyers,
            "s059_cluster_window": cfg.s059_cluster_window,
            "s059_hold_sessions": cfg.s059_hold_sessions,
            "s059_routine_years": cfg.s059_routine_years,
            "s059_exit_mode": cfg.s059_exit_mode,
            "s059_zero_sells": cfg.s059_zero_sells
        })
        .as_object()
        .unwrap()
        .clone());
    }
    for fill in cfg.fills_list() {
        let dev = study
            .row(&fill, "dev")
            .ok_or_else(|| format!("missing dev partition row for {fill}"))?;
        let test = study
            .row(&fill, "test")
            .ok_or_else(|| format!("missing test partition row for {fill}"))?;
        let record = serde_json::json!({
            "timestamp": chrono::Utc::now().to_rfc3339(),
            "strategy": cfg.strategy,
            "variant": cfg.variant,
            "fill": fill,
            "parameters": params,
            "dev": {"trades": dev.get("trades"), "total_log": dev.get("total_log"), "skill": dev.get("skill"), "sharpe": dev.get("sharpe"), "pf": dev.get("pf"), "win_pct": dev.get("win_pct")},
            "test": {"trades": test.get("trades"), "total_log": test.get("total_log"), "skill": test.get("skill"), "sharpe": test.get("sharpe"), "pf": test.get("pf"), "win_pct": test.get("win_pct")}
        });
        let previous = existing_registry.lines().try_fold(
            None,
            |found: Option<serde_json::Value>, line| -> Result<_, String> {
                let previous: serde_json::Value = serde_json::from_str(line).map_err(|e| {
                    format!("{} contains invalid JSON: {e}", registry_path.display())
                })?;
                if previous["strategy"] == record["strategy"]
                    && previous["variant"] == record["variant"]
                    && previous["fill"] == record["fill"]
                    && previous["parameters"] == record["parameters"]
                {
                    Ok(Some(previous))
                } else {
                    Ok(found)
                }
            },
        )?;
        if previous.as_ref().map_or(true, |previous| {
            previous["dev"] != record["dev"] || previous["test"] != record["test"]
        }) {
            let mut registry_line = record.to_string();
            registry_line.push('\n');
            registry
                .write_all(registry_line.as_bytes())
                .map_err(|e| format!("{}: {e}", registry_path.display()))?;
        }
        let row = format!(
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            csv_field(&cfg.variant),
            csv_field(&fill),
            dev.get("trades"),
            dev.get("total_log"),
            dev.get("skill"),
            dev.get("sharpe"),
            dev.get("pf"),
            dev.get("win_pct"),
            test.get("trades"),
            test.get("total_log"),
            test.get("skill"),
            test.get("sharpe"),
            test.get("pf"),
            test.get("win_pct")
        );
        let existing_comparison = if comparison_path.exists() {
            std::fs::read_to_string(&comparison_path)
                .map_err(|e| format!("{}: {e}", comparison_path.display()))?
        } else {
            String::new()
        };
        let header = "variant,fill,dev_trades,dev_total_log,dev_skill,dev_sharpe,dev_pf,dev_win_pct,test_trades,test_total_log,test_skill,test_sharpe,test_pf,test_win_pct";
        let existing_comparison = if existing_comparison.is_empty() {
            format!("{header}\n")
        } else {
            existing_comparison
        };
        let updated = update_comparison_row(&existing_comparison, &cfg.variant, &fill, &row);
        std::fs::write(&comparison_path, updated)
            .map_err(|e| format!("{}: {e}", comparison_path.display()))?;
    }
    Ok(())
}

const RAW_METRICS: [&str; 13] = [
    "trades",
    "total_log",
    "trend",
    "random_pick_universe",
    "random_pick_pool",
    "bias",
    "skill",
    "skill_pct",
    "skill_p",
    "sharpe",
    "pf",
    "win_pct",
    "max_dd_pct",
];

// One unranked row per grid cell and fill: full partition metrics for dev and test side by side.
fn append_grid_raw(cfg: &Config, study: &Study<'_>, results: &Path) -> Result<(), String> {
    let path = results.join(&cfg.strategy).join("grid_raw.csv");
    let mut header = String::from("variant,fill");
    for period in ["dev", "test"] {
        for m in RAW_METRICS {
            header.push_str(&format!(",{period}_{m}"));
        }
    }
    let mut text = match std::fs::read_to_string(&path) {
        Ok(t) if !t.is_empty() => t,
        _ => format!("{header}\n"),
    };
    for fill in cfg.fills_list() {
        let mut row = format!("{},{}", csv_field(&cfg.variant), csv_field(&fill));
        for period in ["dev", "test"] {
            let r = study
                .row(&fill, period)
                .ok_or_else(|| format!("missing {period} partition row for {fill}"))?;
            for m in RAW_METRICS {
                row.push_str(&format!(",{}", r.get(m)));
            }
        }
        text = update_comparison_row(&text, &cfg.variant, &fill, &row);
    }
    std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))
}

fn append_grid_error(results: &Path, strategy: &str, variant: &str, err: &str) {
    let path = results.join(strategy).join("grid_errors.csv");
    let _ = std::fs::create_dir_all(results.join(strategy));
    let mut text = std::fs::read_to_string(&path).unwrap_or_else(|_| "variant,error\n".into());
    text.push_str(&format!("{},{}\n", csv_field(variant), csv_field(err)));
    let _ = std::fs::write(&path, text);
}

fn requested_variants(args: &Args) -> Result<Vec<Option<String>>, String> {
    if let Some(grid) = &args.grid {
        return Ok(
            config::grid_variant_names(&args.strategy, args.config.as_deref(), grid)?
                .into_iter()
                .map(Some)
                .collect(),
        );
    }
    if args.variants.is_some() {
        let mut variants = vec![Some("baseline".to_string())];
        variants.extend(
            config::variant_names(&args.strategy, args.config.as_deref())?
                .into_iter()
                .map(Some),
        );
        Ok(variants)
    } else {
        let mut variants = config::split_csv(args.variant.as_deref().unwrap_or(""));
        if !variants.is_empty() && !variants.iter().any(|name| name == "baseline") {
            variants.insert(0, "baseline".into());
        }
        if variants.is_empty() {
            Ok(vec![None])
        } else {
            Ok(variants.into_iter().map(Some).collect())
        }
    }
}

fn run(args: Args) -> Result<(), String> {
    if !study::supports_strategy(&args.strategy) {
        return Err(format!(
            "unknown strategy {:?}; implemented: {}, {}",
            args.strategy,
            study::NAME,
            study::S003_NAME
        ));
    }
    let results: PathBuf = PathBuf::from("results");
    if !args.check_data {
        timing::install("run");
    }
    let stages_req: Vec<String> = config::split_csv(&args.stages);
    let stages = study::resolve(&stages_req)?;
    let flags = Flags {
        test: args.test,
        rebuild: args.rebuild,
        profile: args.profile,
        debug: args.debug,
    };
    let cli = Cli {
        data_dir: args.data_dir.clone(),
        symbols: args.symbols.clone(),
    };
    // Named overlays are separate runs; include the baseline for comparison.
    let variants = requested_variants(&args)?;
    // Resolve each variant independently, then execute its requested study stages.
    let mut symbol_overview: Option<Overview> = None;
    let mut interactive_variants = Vec::new();
    for variant in variants {
        let mut cell = || -> Result<(), String> {
            let cfg = config::load_config(
                &args.strategy,
                args.config.as_deref(),
                &cli,
                variant.as_deref(),
            )?;
            let checked = check_inputs(&cfg, &results)?;
            println!("Input check {}:{}: {}", args.strategy, cfg.variant, checked);
            if args.check_data {
                return Ok(());
            }
            let _v = timing::stage(&format!("variant {}", cfg.variant));
            let mut study = Study::new(&cfg, &results, &flags);
            for name in &stages {
                let _g = timing::stage(name);
                study
                    .run_stage(name)
                    .map_err(|e| format!("study stage {name:?} failed: {e}"))?;
            }
            // Partition results feed the trial registry; charts feed the cross-variant overview.
            if stages.contains(&"partition") {
                append_trial_record(&cfg, &study, &results)?;
                if args.grid.is_some() {
                    append_grid_raw(&cfg, &study, &results)?;
                }
            }
            if stages.contains(&"charts") {
                interactive_variants.push(study.interactive_variant()?);
                let next = study.symbol_overview()?;
                if let Some(all) = &mut symbol_overview {
                    if all.dates != next.dates || all.split_row != next.split_row {
                        return Err("variant symbol-overview calendars do not match".into());
                    }
                    all.variants.extend(next.variants);
                } else {
                    symbol_overview = Some(next);
                }
            }
            Ok(())
        };
        if let Err(e) = cell() {
            if args.grid.is_none() {
                return Err(e);
            }
            let name = variant.as_deref().unwrap_or("baseline");
            eprintln!("grid cell {name} failed: {e}");
            append_grid_error(&results, &args.strategy, name, &e);
        }
    }
    // Publish the combined overview after all variant calendars have been checked.
    if let Some(overview) = symbol_overview {
        let out = results.join(&args.strategy);
        std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
        let svg = out.join("symbols_overview.svg");
        let csv = out.join("symbols_summary.csv");
        overview.write(&svg, &csv)?;
        interactive_dashboard::write(&out, &args.strategy, &interactive_variants)?;
        println!("symbol overview: {}", svg.display());
        println!(
            "interactive dashboard: {}",
            out.join("dashboard.html").display()
        );
    }
    if !args.check_data {
        timing::finish(args.profile, &results.join(&args.strategy))?;
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(Args::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{requested_variants, update_comparison_row, Args};
    use clap::Parser;

    #[test]
    fn all_variants_expands_s021_config_with_baseline_first() {
        let config_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("configs")
            .join("s021_index_overnight.yaml");
        let args = Args::try_parse_from([
            "deepthrust",
            "--strategy",
            "s021_index_overnight",
            "--config",
            config_path.to_str().unwrap(),
            "--variants",
            "all",
        ])
        .unwrap();
        let variants = requested_variants(&args).unwrap();
        let yaml: serde_yaml::Value =
            serde_yaml::from_str(&std::fs::read_to_string(config_path).unwrap()).unwrap();
        let configured = yaml["variants"].as_mapping().unwrap();
        assert_eq!(variants.len(), configured.len() + 1);
        assert_eq!(variants[0].as_deref(), Some("baseline"));
        for key in configured.keys() {
            assert!(variants.iter().any(|name| name.as_deref() == key.as_str()));
        }
    }

    #[test]
    fn singular_all_remains_a_named_variant_and_flags_conflict() {
        let args = Args::try_parse_from(["deepthrust", "--variant", "all"]).unwrap();
        assert_eq!(
            requested_variants(&args).unwrap(),
            vec![Some("baseline".into()), Some("all".into())]
        );
        assert!(
            Args::try_parse_from(["deepthrust", "--variant", "sma50", "--variants", "all"])
                .is_err()
        );
        assert!(Args::try_parse_from(["deepthrust", "--variants", "sma50"]).is_err());
        let baseline = Args::try_parse_from(["deepthrust"]).unwrap();
        assert_eq!(requested_variants(&baseline).unwrap(), vec![None]);
    }

    #[test]
    fn comparison_refreshes_the_matching_variant_and_removes_duplicates() {
        let existing = concat!(
            "variant,fill,metrics\n",
            "baseline,close_to_open,old\n",
            "cost05,close_to_open,stale\n",
            "cost05,close_to_open,duplicate\n",
        );
        let updated = update_comparison_row(
            existing,
            "cost05",
            "close_to_open",
            "cost05,close_to_open,new",
        );
        assert_eq!(
            updated,
            concat!(
                "variant,fill,metrics\n",
                "baseline,close_to_open,old\n",
                "cost05,close_to_open,new\n",
            )
        );
    }

    #[test]
    fn comparison_appends_missing_rows() {
        let updated = update_comparison_row(
            "variant,fill,metrics\nbaseline,close_to_open,old\n",
            "cost05",
            "close_to_open",
            "cost05,close_to_open,new",
        );
        assert!(updated.ends_with("cost05,close_to_open,new\n"));
    }
}
