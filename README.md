# deepthrust
Deep market apha exporation in Rust.  On the road to implementing 5/1000 published trading strategies in search of alpha.

Goals:
  - Deep and thorough research on published strategies.
  - Keep record of all strategies and their metrics on various assets. 
  - Live trade results.

Identified: 264/1000 individual strategies
Implemented: 107/264

Method: Pure agentic approach to research and implementation. Python was ~120 seconds per run whereas Rust is less than 1
and still has all the plotting and data processing needed.

## Usage

### Active research tools

- [`tradingview_algo_scraper`](tools/tradingview_algo_scraper.py): download a publicly
  open-source TradingView indicator or strategy to `scripts\pinescript\`.

```powershell
& 'C:\data\envs\trading_framework\Scripts\python.exe' tools\tradingview_algo_scraper.py '<TradingView script URL>'
```

Scraped pinescript database in [Pine source collection](scripts/pinescript/).

### Strategy commands

Run from the repository root. Without a variant flag, only the baseline runs.
Named variants include the baseline; `--variants all` runs every configured
variant as an additional trial. `--variant all` instead names a variant `all`.
`--grid <name>` runs every cell of a `grids:` cross product (no baseline added,
failed cells skipped) and writes an unranked `grid_raw.csv`.

```powershell
# Run S006 variants with timing profiles.
cargo run --release --bin deepthrust -- --strategy s006_double_7s --variant lb5,lb10,stop3atr --profile

# Run S021 overnight variants.
cargo run --release --bin deepthrust -- --strategy s021_index_overnight --variant sma50,qqq,iwm

# Run the baseline and every variant in the S021 config.
cargo run --release --bin deepthrust -- --strategy s021_index_overnight --variants all

# Run S105 overnight-carry variants.
cargo run --release --bin deepthrust -- --strategy s105_overnight_carry --variant cap2x,daily_resize

# Show warnings and per-symbol trade counts.
cargo run --release --bin deepthrust -- --strategy s001_rsi2_connors --debug

# Run named variants with an overridden symbol list and data directory.
cargo run --release --bin deepthrust -- --strategy s001_rsi2_connors --variant rsi5,gate21 --symbols AAPL,MSFT --data-dir C:\data\trading\trading_framework\data\cache\daily_10years

# Run the configured strategy matrix.
.\scripts\run_strats.bat

# Include the S041 cash screen, or run it alone.
.\scripts\run_strats.bat --cash
.\scripts\run_strats.bat --cash-only
.\scripts\run_strats.bat --cash --debug

# Validate inputs and write a manifest without running the study.
cargo run --release --bin deepthrust -- --check-data

# Run the Rust tests.
cargo test

# Show all Rust runner options.
cargo run --release --bin deepthrust -- --help
```

- **Inputs:** Strategy YAMLs in `configs\` specify Parquet sources, symbols, costs,
  variants and an optional separate benchmark. See
  [`s001_rsi2_connors.yaml`](configs/s001_rsi2_connors.yaml) for single- and
  multi-source examples. Inputs are read without being rewritten.
- **Outputs:** `results\<strategy>\` contains trades, DEV/TEST partition tables,
  reports, charts and `timing.txt`. Open `dashboard.html` for interactive
  variant comparisons. The matrix script also rebuilds
  `results\all_trade_metrics.csv`.
- **Charts:** `symbols_overview.svg` includes symbols from all requested variants,
  selecting among variants containing each symbol by overall DEV skill.
  Variant-only symbols are labeled when no baseline exists. For more than
  24 symbols it shows the 12 strongest
  and 12 weakest by DEV excess return; `symbols_summary.csv` retains them all.
- **Research limits:** Hand-picked `stocks_*` samples have survivorship and
  classification bias.

Research details: [S041](<docs/strategies/Trading Strategy Catalog (105 strategies, markdown).md#s041-execution-research>),
[S063](<docs/strategies/Trading Strategy Catalog (105 strategies, markdown).md#s063--vix-moving-average-crossover-regime>),
and [Markov/HMM](<docs/strategies/Trading Strategy Catalog (105 strategies, markdown).md#markov-regime-layer>).

### Single-strategy processing flow

The default run follows the five stages below for the baseline. Named variants
or `--variants all` repeat the per-variant flow, with the baseline included.
Custom `--stages` run only the requested stages and their dependencies.

```mermaid
flowchart TD
    start(["Run deepthrust<br/>--strategy &lt;name&gt;"]) --> resolve["Validate strategy and options<br/>Resolve stages and variants"]
    resolve --> config["Load strategy YAML<br/>Apply CLI overrides and variant overlay"]
    config --> check["Check input paths<br/>Write input manifest"]
    check --> checkonly{"--check-data?"}
    checkonly -- Yes --> checked(["Input check complete"])
    checkonly -- No --> load

    subgraph study["Study · default stages, per variant"]
        direction TB
        load["Load and align market data<br/>and optional benchmark"] --> signals["Compute strategy signals<br/>Apply optional Markov overlay"]
        signals --> trades["1 · trades<br/>Simulate fills and write trades"]
        trades --> table["2 · table<br/>Reuse the prepared study state"]
        table --> rank["3 · rank<br/>Summarize DEV / TEST trades"]
        rank --> partition["4 · partition<br/>Evaluate DEV / TEST, baselines and costs<br/>Write metrics and report"]
        partition --> charts["5 · charts<br/>Write per-variant SVG dashboard"]
    end

    charts --> registry["Update trial registry<br/>and variant comparison"]
    registry --> overview["Combine variant results<br/>Write HTML dashboard, overview and summary"]
    overview --> timing["Write timing report"]
    timing --> done(["Results ready<br/>results/&lt;strategy&gt;/"])

    classDef terminal fill:#155e75,stroke:#67e8f9,color:#fff,stroke-width:2px;
    classDef setup fill:#334155,stroke:#94a3b8,color:#fff;
    classDef decision fill:#854d0e,stroke:#facc15,color:#fff;
    classDef process fill:#1e3a8a,stroke:#93c5fd,color:#fff;
    classDef output fill:#166534,stroke:#86efac,color:#fff;
    class start,checked,done terminal;
    class resolve,config,check setup;
    class checkonly decision;
    class load,signals,trades,table,rank,partition,charts process;
    class registry,overview,timing output;
    style study fill:#eff6ff,stroke:#60a5fa,stroke-width:2px,color:#172554
```

With `--check-data`, each requested variant is checked and its manifest is
written, but no study stages or timing report run.


🔥✅💀💯💪🚀📉📈💲🤑💰💸💵⚠️❌