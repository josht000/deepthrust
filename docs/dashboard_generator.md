# Shared performance dashboard

The Rust runner writes `results/<strategy>/dashboard.html` when the `charts`
stage runs. It embeds the shared offline UI in `tools/dashboard_template.html`;
normal Rust runs do not require Python. Select variants using the table
checkboxes, and right-click a row to view its trade file, report or SVG.

Single-symbol rows show their symbol, trade marks and asset buy-and-hold.
Multi-symbol rows show the portfolio's account returns and metrics, not
individual-symbol returns or trade marks. The configured benchmark is shown
separately. Returns before each variant's evaluation start are zero in the
chart. Variants must share a calendar, partition split and annualization.
Use DEV for selection; displaying TEST does not make it a fresh holdout.

`tools/generate_html.py` also renders this UI from a study-neutral JSON payload.
Study adapters load their own CSVs and build the payload; the renderer does not
know strategy names, directory layouts, execution fills or APIs.

## Python API

```python
from pathlib import Path
from tools.generate_html import generate_html

generate_html(Path("results/example/dashboard.html"), {
    "title": "Example control study",
    "dates": ["2025-01-02", "2025-01-03", "2025-01-06"],
    "rows": [
        {"variant": "baseline", "period": "dev", "sharpe": 0.8,
         "series_id": "baseline"},
        {"variant": "control", "period": "dev", "sharpe": 1.1,
         "series_id": "control"},
    ],
    "series": {
        "baseline": {"label": "Baseline", "log_returns": [0.01, -0.02, 0.03]},
        "control": {"label": "Control", "log_returns": [0.02, -0.01, 0.03],
                    "trades": [[0, 2, 4.08]]},
    },
    "benchmarks": {"SPY": [0.015, -0.02, 0.025]},
    "selected": ["baseline", "control"],
})
```

From a script in `tools/`, use `from generate_html import generate_html`.
For a JSON payload with the same structure:

```powershell
& 'C:\data\envs\trading_framework\Scripts\python.exe' -B tools\generate_html.py `
    --input results\example\dashboard_input.json --output results\example\dashboard.html
```

Keep inputs, HTML, exports and all other study outputs in `results/<study>/`.

## Payload contract

- Required: `title`, increasing unique ISO `dates` (`YYYY-MM-DD`), scalar-value
  `rows`, and an ID-keyed `series` object.
- Each series has `log_returns`: **per-observation natural-log returns**, not
  cumulative values or simple returns. Arrays must align exactly to `dates`.
  No quantization or implicit missing-data filling occurs. Adapters must decide
  whether unavailable dates represent cash or are an error.
- Optional series properties: `label`, `own_log_returns` (asset buy-and-hold),
  `own_benchmark` (reuse an existing named benchmark without duplicating its array),
  `trades` (`[entry_index, exit_index, closed_trade_return_percent_or_null]`).
  Indices are zero-based and must exist on the calendar. Closed-trade returns
  are explicitly retrospective, not live/unrealized trade PnL. For pooled
  multi-leg portfolios, omit trade marks rather than implying a single position.
- Optional `trade_document` and `description_document`: objects with `name`
  and `text` strings. Right-click a row (or use Shift+F10) to view their
  embedded, plain-text contents in a popup, even when opened as a local file.
  Supply a relative `svg_url` to open the corresponding SVG in a new tab.
  Missing resources are disabled; the renderer never fetches documents.
- Rows optionally use `series_id` to identify their curve. DEV and TEST rows
  may refer to the same curve; selection is synchronized. Rows without an ID
  remain informational. Unknown IDs and invalid/non-finite inputs fail before
  writing HTML. Use `null`/`None` for undefined table metrics.
- `fields`: displayed column names/order; default is the union of row fields,
  excluding `series_id`. `filters`: dropdown fields; default is any present
  `variant`, `symbol`, `scope`, `period`, `fill`. Custom names are supported.
- `benchmarks`: any named, aligned log-return arrays, e.g. SPY, QQQ, BTC or DAX.
  The first benchmark is enabled initially unless `default_benchmark` names
  another one; every benchmark has its own toggle.
- `selected`: initial series IDs, default none; at most 40 are displayed.
- `ranking_period`: optionally restricts the Top 5 Sharpe button to rows in
  that period. Rust and S063 dashboards use DEV; selecting curves does not
  change a study's frozen selection.
- `split`: optional ISO partition boundary; `partition_labels` defaults to
  `["DEV", "TEST"]`. Partition controls disappear when no interior split exists.
- `periods_per_year`: positive integer, default 252. Sets Sharpe annualization
  and the 1Y/3Y observation windows; use 365 for daily calendar observations.
- `return_scale`: default 1, preserving floating-point log returns. For compact
  payloads adapters can supply scaled integer returns for all return arrays;
  the browser divides by this positive scale before computing statistics.
  S063 retains its original `100000` scale and rounding (maximum per-observation
  log-return error `0.000005`); table metrics remain unrounded source statistics.
- `status`, `subtitle`, `links` (label-to-relative/HTTP(S)-URL mapping): optional
  header metadata. These are text, not arbitrary HTML.

The chart supports checkbox overlays, crosshair feedback, zoom/pan, benchmarks,
log-return/return-percent/window-drawdown views, trade marks and PNG export.
Selected variants use distinct colors; benchmarks use muted solid lines.
Same-color asset buy-and-hold comparisons and temporary previews use dashed lines.
Window statistics use rebased cumulative daily returns; Sharpe uses sample
standard deviation with no additional risk-free subtraction. The table retains
the adapter's original statistics, sorting, resizing and column filters.
Filtering rows does not deselect curves. Selection is encoded in the URL hash.

The renderer does **not** compute the partition decomposition, trade PF or win
rate. Every simulation adapter must still supply the required DEV and TEST
report metrics: trend, random-pick baseline, skill, bias, skill %, Sharpe,
profit factor, trade count and win rate %. UI comparison never changes frozen
DEV selection or authorizes reselecting on TEST.

S063's adapter is `dashboard_series()` / `write_html()` in
`tools/iterate_s063.py`; it delegates rendering to this shared tool. Its popup
uses the fill-specific trade CSV; portfolio and paper rows show their own trade
files and fall back to the primary variant report when no local report exists.
The popup names the actual source file; a fallback primary report describes
the primary control, not the paper or pooled portfolio construction. Native
reports and SVG summaries use entry-period trade attribution, including
partition-crossing trades; the dashboard table uses contained-trade statistics.
The SVG action opens the local native summary when present, otherwise the
scope's trade chart.
