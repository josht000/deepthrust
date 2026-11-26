---
name: iterate_strat
description: Iterate on an existing trading strategy implementation, adjusting parameters, adding variants, and refining signals to improve performance while adhering to the established conventions and variant budget.
---

# iterate_strat

Take the users goals and expand on the existing strategy implementation by exploring parameter adjustments, adding new variants, and refining signals to enhance performance while staying within the defined variant budget if one is provided. 

## General Considerations
Adding a technical indicator such as HMM, 200 EMA for regime filtering if not already done.
Add volume indicators for confirmation such as Volumatic Vidya or Volumatic Trend from Tradingview.
For intraday strats, test different time frames, 1/3/5/15/30 min, 1 hour, 4 hour and daily timeframes.
Trade mangement: For those strats that are held for a long time, consider trailing stops of various lengths and Adding to winners with a perodic .5R if the trade is going well. Cutting losers quickly.
Add these: BTC/USD, ETH/USD, SOL, five coins never used for tuning (BNB, XRP, DOGE, ADA, LINK), GLD, silver, EURUSD, USDJPY, NDX, SLV, DOW.
Report metrics from specific symbols separately as well as in aggregate as a portfolio
For technical (especially price action) strats with fixed profit targets try trailing stops, support zones, and other varible profit target methods. See [fn detect_sweep](file:///c%3A/data/trading/deepthrust/src/pal/setups.rs#L578)
Do a K-fold 5x study to balance out the time (length) discrepancy between our current dev and test sets and report average of this study.
if at all possible test a short biased strategy by flipping the entry and exit signals and combine the long+short returns into one strategy. Since you'll never hold the same asset long and short simulateously this makes sense.


## Inputs
- expand on the strategies tested symbols such as BTC/USD, ETH/USD, SOL, five coins never used for tuning (BNB, XRP, DOGE, ADA, LINK), GLD, silver, EURUSD, USDJPY, NDX, SLV, DOW and other single stock symbols.
- aim for 10x of the original varaints. 
- Save the trades for each tested symbol of each variant separately, ensuring that the results are organized and easily accessible for analysis inside the original strat's dir C:\data\trading\deepthrust\results\iterated_strats\<strategy_name>\.
- Include 

## before you begin - required

1. Read the whole strategy entry plus every field: `status`, `priority`,
   `data_needs`, `parameter_variants`, `merged_from`, `notes`, `review`.
   - `status: dropped` or `demoted`: do NOT implement as a normal study. Tell the
     user; run only the documented purpose (e.g. falsification, control).
   - A `data_needs` code whose table row says "to build" means BLOCKED: tell the
     user which prerequisite is missing instead of faking the data.
2. Scan the results for for the metrics and performance indicators relevant to the strategy, such as profit factor, win rate, drawdown, and other key statistics. Try to get a sense for HOW these strategies work under different market conditions and parameter settings and WHEN they fail. 
3. Before editing, inspect the repository guidance and working-tree state. Use a dedicated git worktree and task branch; do not use `git stash`. Preserve other agents' changes and untracked files. Never delete or overwrite work you did not create.
4. Do not use git stash or destroy code. 
5. Begin with a thorough plan first that is shown to the outlining steps for approval. 
6. Consider the tools and we already have implemented and the source code for referene pine scripts in C:\data\trading\deepthrust\scripts\pinescript for reference when iterating on the strategy.

## Implementation
- Name: `sNNN_<short_name>` for catalog entries (mirror `s075_residual_reversal`).
- `configs/<name>.yaml`: all baseline parameters at top level; optional levers with
  baseline defaults; a `variants:` block of named overlays (dicts of key overrides).
- Every variant is a trial: `log_trials()` per (strategy, variant, parameter set)
  into `results/trial_registry.jsonl`; `results/<name>/variants_comparison.csv`
  tracks them. Select on DEV only; report TEST once.
- All outputs under `results/<name>/` (never `reports/`)
- Python: `C:\data\envs\trading_framework\Scripts\python.exe` (plain `python` may
  be 2.7 on this machine).
- Attempt to download missing data.

## Report
- Put reports in strat's dir `C:\data\trading\deepthrust\results\iterated_strats\<strategy_name>\`
- study_variant_summary.xlsx with these columns for BOTH dev and test: 
  study, variant, symbol, timeframe, period, win_pct, mean_ret_pct, pf, sharpe, cagr_pct, max_dd_pct,	fill,	days,	trades,	total_log, trend_beta,	beta,	beta_t,	avg_fraction_invested,	avg_positions,	bias, avg_hold
- include our standard SVG dashboard page.
- Include a folder for each variant the saved trade logs and the saved trade svg files which show trades taken, SPY benchmark performance, and other relevant visualizations.
- Include an interactive HTML dashboard for visualizing the performance of different strategy variants across symbols and timeframes.