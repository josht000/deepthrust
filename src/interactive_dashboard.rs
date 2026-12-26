//! Offline interactive dashboard for a batch of strategy variants.

use crate::partition::Row;
use chrono::NaiveDate;
use serde_json::{json, Map, Number, Value};
use std::path::Path;

const TEMPLATE: &str = include_str!("../tools/dashboard_template.html");
const METRICS: &[&str] = &[
    "trades",
    "sharpe",
    "pf",
    "total_log",
    "cagr_pct",
    "max_dd_pct",
    "win_pct",
    "trend",
    "random_pick_universe",
    "skill",
    "bias",
    "skill_pct",
];

pub struct Fill {
    pub name: String,
    pub returns: Vec<f64>,
    pub rows: Vec<(String, Row)>,
    pub trades: Vec<(usize, usize, Option<f64>)>,
}

pub struct Variant {
    pub name: String,
    pub prefix: String,
    pub symbols: Vec<String>,
    pub dates: Vec<NaiveDate>,
    pub split: String,
    pub first_row: usize,
    pub periods_per_year: usize,
    pub benchmark: Option<(String, Vec<f64>)>,
    pub own_returns: Option<Vec<f64>>,
    pub fills: Vec<Fill>,
}

fn log_returns(
    values: &[f64],
    count: usize,
    first: usize,
    label: &str,
) -> Result<Vec<f64>, String> {
    if values.len() != count || first >= count {
        return Err(format!(
            "{label}: invalid dashboard calendar or return length"
        ));
    }
    values
        .iter()
        .enumerate()
        .map(|(index, value)| {
            if index < first {
                return Ok(0.0);
            }
            if !value.is_finite() || *value <= -1.0 {
                return Err(format!("{label}: invalid return at row {index}: {value}"));
            }
            Ok(value.ln_1p())
        })
        .collect()
}

fn document(dir: &Path, name: &str) -> Result<Value, String> {
    let path = dir.join(name);
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("cannot read dashboard document {}: {e}", path.display()))?;
    Ok(json!({ "name": name, "text": text }))
}

fn relative_url(name: &str) -> String {
    let mut result = String::new();
    for byte in name.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            result.push(byte as char);
        } else {
            result.push_str(&format!("%{byte:02X}"));
        }
    }
    result
}

fn escape_html(text: &str) -> String {
    let mut escaped = String::new();
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(character),
        }
    }
    escaped
}

fn render(title: &str, data: &Value) -> Result<String, String> {
    let serialized = serde_json::to_string(data)
        .map_err(|e| format!("cannot serialize interactive dashboard: {e}"))?
        .replace('<', "\\u003c");
    let escaped_title = escape_html(title);
    let replacements = [
        ("__TITLE__", escaped_title.as_str()),
        ("__STATUS__", ""),
        (
            "__SUBTITLE__",
            "Daily account returns; DEV and TEST metrics are reported separately.",
        ),
        (
            "__LINKS__",
            r#"<a href="report.md">Baseline report</a> · <a href="symbols_overview.svg">Symbol overview</a>"#,
        ),
        ("__DATA__", serialized.as_str()),
    ];
    let mut page = String::with_capacity(TEMPLATE.len() + serialized.len());
    let mut remaining = TEMPLATE;
    while let Some((offset, marker, value)) = replacements
        .iter()
        .filter_map(|(marker, value)| remaining.find(marker).map(|pos| (pos, *marker, *value)))
        .min_by_key(|(pos, _, _)| *pos)
    {
        page.push_str(&remaining[..offset]);
        page.push_str(value);
        remaining = &remaining[offset + marker.len()..];
    }
    page.push_str(remaining);
    Ok(page)
}

/// Publish a self-contained dashboard using the same UI as the S063 control study.
pub fn write(dir: &Path, strategy: &str, variants: &[Variant]) -> Result<(), String> {
    let first = variants
        .first()
        .ok_or("interactive dashboard needs a variant")?;
    if first.dates.is_empty() || first.periods_per_year == 0 {
        return Err("interactive dashboard needs a nonempty calendar and annualization".into());
    }
    let count = first.dates.len();
    let mut rows = Vec::new();
    let mut series = Map::new();
    let mut benchmarks: Vec<(String, Vec<f64>)> = Vec::new();
    let mut default_benchmark = None;
    let mut selected = Vec::new();

    for variant in variants {
        if variant.dates != first.dates
            || variant.split != first.split
            || variant.periods_per_year != first.periods_per_year
        {
            return Err(format!(
                "variant {:?} has a different dashboard calendar, split or annualization",
                variant.name
            ));
        }
        let symbol = if variant.symbols.len() == 1 {
            variant.symbols[0].clone()
        } else {
            format!("Portfolio ({} symbols)", variant.symbols.len())
        };
        let own = variant
            .own_returns
            .as_ref()
            .map(|values| log_returns(values, count, variant.first_row, &symbol))
            .transpose()?;
        if let Some((name, values)) = &variant.benchmark {
            let values = log_returns(values, count, variant.first_row, name)?;
            let existing = benchmarks.iter().find(|(label, existing)| {
                (label == name || label.starts_with(&format!("{name} ("))) && *existing == values
            });
            let label = if let Some((label, _)) = existing {
                label.clone()
            } else {
                let base = if benchmarks.iter().any(|(label, _)| label == name) {
                    format!("{name} ({})", variant.name)
                } else {
                    name.clone()
                };
                let mut label = base.clone();
                let mut suffix = 2;
                while benchmarks.iter().any(|(existing, _)| existing == &label) {
                    label = format!("{base} {suffix}");
                    suffix += 1;
                }
                benchmarks.push((label.clone(), values));
                label
            };
            if variant.name == "baseline" {
                default_benchmark = Some(label);
            }
        }
        let description = document(dir, &format!("{}report.md", variant.prefix))?;
        let svg = format!("{}summary.svg", variant.prefix);
        if !dir.join(&svg).is_file() {
            return Err(format!(
                "missing dashboard SVG: {}",
                dir.join(&svg).display()
            ));
        }
        for fill in &variant.fills {
            let id = format!("series-{}", series.len());
            let returns = log_returns(
                &fill.returns,
                count,
                variant.first_row,
                &format!("{}:{}", variant.name, fill.name),
            )?;
            let trade_name = format!("{}trades_{}.csv", variant.prefix, fill.name);
            let mut item = json!({
                "label": format!("{} · {} · {}", variant.name, symbol, fill.name),
                "log_returns": returns,
                "trade_document": document(dir, &trade_name)?,
                "description_document": description,
                "svg_url": relative_url(&svg),
            });
            if let Some(values) = &own {
                item["own_log_returns"] = json!(values);
            }
            if variant.symbols.len() == 1 {
                for (entry, exit, _) in &fill.trades {
                    if entry > exit || *exit >= count {
                        return Err(format!("{}: invalid trade indices", variant.name));
                    }
                }
                item["trades"] = json!(fill.trades);
            }
            if variant.name == "baseline" && selected.is_empty() {
                selected.push(id.clone());
            }
            for (period, values) in &fill.rows {
                let mut row = Map::new();
                row.insert("variant".into(), json!(variant.name));
                row.insert("symbol".into(), json!(symbol));
                row.insert(
                    "scope".into(),
                    json!(if variant.symbols.len() == 1 {
                        "single symbol"
                    } else {
                        "portfolio"
                    }),
                );
                row.insert("fill".into(), json!(fill.name));
                row.insert("period".into(), json!(period));
                row.insert("series_id".into(), json!(id));
                for metric in METRICS {
                    row.insert(
                        (*metric).into(),
                        Number::from_f64(values.get(metric))
                            .map(Value::Number)
                            .unwrap_or(Value::Null),
                    );
                }
                rows.push(Value::Object(row));
            }
            series.insert(id, item);
        }
    }
    if selected.is_empty() {
        if let Some(id) = series.keys().next() {
            selected.push(id.clone());
        }
    }
    let fields: Vec<&str> = ["variant", "symbol", "scope", "period", "fill"]
        .into_iter()
        .chain(METRICS.iter().copied())
        .collect();
    let benchmark_map: Map<String, Value> = benchmarks
        .into_iter()
        .map(|(name, values)| (name, json!(values)))
        .collect();
    let title = format!("{strategy} — strategy variants");
    let mut data = json!({
        "title": title,
        "dates": first.dates.iter().map(ToString::to_string).collect::<Vec<_>>(),
        "rows": rows,
        "series": series,
        "fields": fields,
        "filters": ["variant", "symbol", "scope", "period", "fill"],
        "benchmarks": benchmark_map,
        "selected": selected,
        "split": first.split,
        "partition_labels": ["DEV", "TEST"],
        "ranking_period": "dev",
        "periods_per_year": first.periods_per_year,
        "return_scale": 1,
    });
    if let Some(name) = default_benchmark {
        data["default_benchmark"] = json!(name);
    }
    let page = render(&title, &data)?;
    let path = dir.join("dashboard.html");
    std::fs::write(&path, page).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn variant(name: &str, prefix: &str, symbol: &str) -> Variant {
        Variant {
            name: name.into(),
            prefix: prefix.into(),
            symbols: vec![symbol.into()],
            dates: vec![
                NaiveDate::from_ymd_opt(2023, 12, 29).unwrap(),
                NaiveDate::from_ymd_opt(2024, 1, 2).unwrap(),
                NaiveDate::from_ymd_opt(2024, 1, 3).unwrap(),
            ],
            split: "2024-01-01".into(),
            first_row: 1,
            periods_per_year: 252,
            benchmark: Some((symbol.into(), vec![0.0, 0.02, -0.01])),
            own_returns: Some(vec![0.0, 0.02, -0.01]),
            fills: vec![Fill {
                name: "next_open".into(),
                returns: vec![0.0, 0.01, -0.02],
                rows: vec![
                    ("dev".into(), Row(vec![("trades", 1.0), ("skill", 0.3)])),
                    (
                        "test".into(),
                        Row(vec![("trades", 1.0), ("skill", f64::NAN)]),
                    ),
                ],
                trades: vec![(1, 2, Some(2.0))],
            }],
        }
    }

    #[test]
    fn dashboard_embeds_variants_metrics_and_safe_documents() {
        let dir = std::env::temp_dir().join(format!(
            "deepthrust_interactive_dashboard_{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        for prefix in ["", "qqq__", "book__"] {
            std::fs::write(dir.join(format!("{prefix}report.md")), "</script> report").unwrap();
            std::fs::write(
                dir.join(format!("{prefix}trades_next_open.csv")),
                "trade data",
            )
            .unwrap();
            std::fs::write(dir.join(format!("{prefix}summary.svg")), "<svg/>").unwrap();
        }
        std::fs::write(dir.join("book__trades_close.csv"), "close trade data").unwrap();
        let mut portfolio = variant("book", "book__", "SPY");
        portfolio.symbols.push("QQQ".into());
        portfolio.own_returns = None;
        portfolio.fills.push(Fill {
            name: "close".into(),
            returns: vec![0.0, 0.02, -0.01],
            rows: vec![("dev".into(), Row(vec![("trades", 2.0)]))],
            trades: Vec::new(),
        });
        write(
            &dir,
            "test",
            &[
                variant("baseline", "", "SPY"),
                variant("qqq", "qqq__", "QQQ"),
                portfolio,
            ],
        )
        .unwrap();
        let html = std::fs::read_to_string(dir.join("dashboard.html")).unwrap();
        assert!(html.contains("\\u003c/script> report"));
        let json = html
            .split_once(r#"<script id="dashboard-data" type="application/json">"#)
            .unwrap()
            .1
            .split_once("</script>")
            .unwrap()
            .0;
        let data: Value = serde_json::from_str(json).unwrap();
        assert_eq!(data["rows"].as_array().unwrap().len(), 7);
        assert_eq!(data["rows"][2]["symbol"], "QQQ");
        assert_eq!(data["rows"][0]["skill"], 0.3);
        assert!(data["rows"][1]["skill"].is_null());
        assert_eq!(data["selected"][0], "series-0");
        assert_eq!(data["series"]["series-1"]["svg_url"], "qqq__summary.svg");
        assert_eq!(data["series"]["series-0"]["trades"][0], json!([1, 2, 2.0]));
        assert_eq!(data["rows"][4]["scope"], "portfolio");
        assert_eq!(data["rows"][6]["fill"], "close");
        assert!(data["series"]["series-2"].get("trades").is_none());
        assert!(data["series"]["series-2"].get("own_log_returns").is_none());
        assert_eq!(
            data["series"]["series-3"]["trade_document"]["name"],
            "book__trades_close.csv"
        );
        assert!(
            (data["series"]["series-0"]["log_returns"][1]
                .as_f64()
                .unwrap()
                - 0.01_f64.ln_1p())
            .abs()
                < 1e-12
        );
        assert!(data["benchmarks"].get("SPY").is_some());
        assert!(data["benchmarks"].get("QQQ").is_some());
        assert_eq!(data["default_benchmark"], "SPY");
        for prefix in ["", "qqq__", "book__"] {
            for name in ["report.md", "trades_next_open.csv", "summary.svg"] {
                std::fs::remove_file(dir.join(format!("{prefix}{name}"))).unwrap();
            }
        }
        std::fs::remove_file(dir.join("book__trades_close.csv")).unwrap();
        std::fs::remove_file(dir.join("dashboard.html")).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn dashboard_rejects_invalid_returns_and_lengths() {
        assert!(log_returns(&[0.0, -1.0], 2, 0, "test").is_err());
        assert!(log_returns(&[0.0, f64::NAN], 2, 0, "test").is_err());
        assert!(log_returns(&[0.0], 2, 0, "test").is_err());
    }
}
