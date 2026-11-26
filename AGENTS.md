- Refer to this repo as "DeepThrust"
- Layout: every strategy lives in `src/strategies/<name>/` (config in `configs/<name>.yaml`); one-off python tools live in `tools/`; all shell/batch scripts go in `scripts/` and log files go in the logs dir. 
- A study keeps ALL its outputs (trades, tables, partition CSV/report, figures, golden) in `results/<name>/`. Do not write study outputs to `reports/`.
- Envs should always be repeatble so the cargo and other install/setup scripts need to be kept up to date. Notify the user (me) if updates are needed here. 
- Windows python env is in C:\data\envs\trading_framework\Scripts\python.exe
- DO NOT EVER USE THE SCHWAB API TO MAKE REAL TRADES! IT IS FOR DATA ONLY!
- Every simulation report must include the partition test (trend, random-pick baseline, skill, bias, skill %), sharpe ratio, profit factor, # trades, Win rate %, for dev and test.
- Strategy variants: put named overlays in the strategy yaml `variants:` block and run `python run.py --strategy <name> --variant a,b`; variant outputs are `results/<name>/<variant>__<file>`, and `results/<name>/variants_comparison.csv` tracks every variant tried (count them as trials; select on dev only, report test once).
- Plot the cumulative log returns of the benchmark such as SPY or QQQ alongside the strategy's cumulative log returns to visualize performance.
- When refactoring code or adding new features, make sure to update the documentation and examples especially in the docs\strategies\Trading Strategy Catalog (105 strategies, markdown).md file or any other relevant documentation.
- always implement strategies with the rules from .devin/skills/implement_strat/SKILL.md

## Active research tools

- `tools\tradingview_algo_scraper.py`: download publicly open-source TradingView indicator
  or strategy Pine source without authentication. Run with the Windows Python environment:
  `C:\data\envs\trading_framework\Scripts\python.exe tools\tradingview_algo_scraper.py "<script URL>"`.
  Default output is `scripts\pinescript\<descriptive_title>__<publication_id>.pine` plus
  `.metadata.json` provenance; override with `--output-dir` or `--output-file`.
  Never bypass protected/invite-only access; preserve source/license notices and refuse
  existing-file overwrite. Open-source visibility does not waive license restrictions.
  The initial Volumatic VIDYA sample by BigBeluga is CC BY-NC-SA 4.0 (noncommercial).
  Uses only the standard library; public endpoint changes fail explicitly and need maintenance.
  Supports legacy numeric/alphanumeric publication IDs and versionless Pine v1 without
  modifying the source. See README for generic-name collection equivalents; do not
  attribute supplied rankings or profit factors to those implementations without validation.
  Focused validation: `C:\data\envs\trading_framework\Scripts\python.exe -m unittest discover -s tests -p test_tradingview_algo_scraper.py`.