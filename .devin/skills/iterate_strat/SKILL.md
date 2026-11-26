---
name: iterate_strat
description: Iterate on an existing trading strategy implementation, adjusting parameters, adding variants, and refining signals to improve performance while adhering to the established conventions and variant budget.
---

# iterate_strat

Take the users goals and expand on the existing strategy implementation by exploring parameter adjustments, adding new variants, and refining signals to enhance performance while staying within the defined variant budget if one is provided. 

## General Considerations
Treat indicators, timeframes, shorting, and extra symbols as candidate
experiments, not mandatory additions. For each, document a hypothesis tied to a
baseline failure, the expected benefit, and the cost. Test long-only first;
evaluate shorts separately with borrow and execution assumptions as specified
in the catalog.

Candidate indicators include HMM or 200 EMA for regime filtering and Volumatic
Vidya or Volumatic Trend for volume confirmation. For intraday strategies,
candidate timeframes include 1/3/5/15/30 minutes, 1 hour, 4 hours, and daily.
Trade mangement: For those strats that are held for a long time, consider trailing stops of various lengths and Adding to winners with a perodic .5R if the trade is going well. Cutting losers quickly.
Candidate symbols include BTC/USD, ETH/USD, SOL, BNB, XRP, DOGE, ADA, LINK,
GLD, silver, EURUSD, USDJPY, NDX, SLV, and DOW. Keep BNB, XRP, DOGE, ADA,
and LINK out of tuning when using them as an unseen-symbol evaluation set.
Report metrics from specific symbols separately as well as in aggregate as a portfolio
For technical (especially price action) strats with fixed profit targets try trailing stops, support zones, and other varible profit target methods. See [fn detect_sweep](file:///c%3A/data/trading/deepthrust/src/pal/setups.rs#L578)
Use five chronological walk-forward folds within DEV when the available history
supports them. Fit any model and choose fold-specific parameters using only data
available before each validation fold. If overlapping trade or label horizons
can leak across a boundary, purge the overlapping observations and apply an
embargo appropriate to the strategy's maximum relevant horizon. Record the
training and validation dates, purge and embargo lengths, and the reason for
those lengths. If five valid folds cannot be constructed, report the limitation
and the folds that can be evaluated; do not silently substitute random K-fold.
Report each fold's metrics, trade count, and the mean and range across folds,
including how undefined metrics were handled. Use DEV results only to select
the variant; freeze the selection before evaluating TEST. Never use TEST folds
or TEST results to choose or refine a variant.

Notional expanding-window manifest for a 2016-01-01 through 2023-12-31 DEV
partition (dates inclusive, before any purge or embargo):

| Fold | Training dates | Validation dates |
| --- | --- | --- |
| 1 | 2016-01-01 to 2018-12-31 | 2019-01-01 to 2019-12-31 |
| 2 | 2016-01-01 to 2019-12-31 | 2020-01-01 to 2020-12-31 |
| 3 | 2016-01-01 to 2020-12-31 | 2021-01-01 to 2021-12-31 |
| 4 | 2016-01-01 to 2021-12-31 | 2022-01-01 to 2022-12-31 |
| 5 | 2016-01-01 to 2022-12-31 | 2023-01-01 to 2023-12-31 |

Adapt the manifest to the study's actual DEV dates and data coverage, keeping
every validation period strictly inside DEV. Record the actual dates and
excluded observations after applying any purge and embargo.

An optional short experiment can examine flipped entry and exit signals and
combined long-short returns, subject to the catalog's short assumptions.


## Inputs
- Consider expanding the strategy's tested symbols using the candidates above
  and other single stocks where the hypothesis and available data justify it.
- aim for 10x of the original varaints. 
- Save the trades for each tested symbol of each variant separately, ensuring that the results are organized and easily accessible for analysis inside the original strat's dir C:\data\trading\deepthrust\results\iterated_strats\<strategy_name>\.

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
5. Begin with a thorough plan first that is shown to the user outlining steps for approval. 
6. Consider the tools and we already have implemented and the source code for referene pine scripts in C:\data\trading\deepthrust\scripts\pinescript for reference when iterating on the strategy.

## Implementation
- Name: `sNNN_<short_name>` for catalog entries (mirror `s075_residual_reversal`).
- `configs/<name>.yaml`: all baseline parameters at top level; optional levers with
  baseline defaults; a `variants:` block of named overlays (dicts of key overrides).
- Every variant is a trial: `log_trials()` per (strategy, variant, parameter set)
  into `results/trial_registry.jsonl`; `results/iterated_strats/<name>/variants_comparison.csv`
  tracks them. Select on DEV only; report TEST once.
- All outputs under `results/iterated_strats/<name>/` (never `reports/`)
- Python: `C:\data\envs\trading_framework\Scripts\python.exe` (plain `python` may
  be 2.7 on this machine).
- Attempt to download missing data.

## Report
Answer the question: "Can I improve upon the baseline and variants by adding
additional experts, confirmation, edge, etc. to create alpha in specific
markets?"

Start with a short **iterate / investigate / funnel** verdict, followed by:
1. Baseline versus DEV-selected variant, with the required partition metrics for
   DEV and TEST.
2. Benchmark-relative returns, drawdown, costs, and turnover, using comparable
   dates and an appropriate benchmark.
3. Per-symbol and portfolio results with explicit weights, rebalancing, and
   cash assumptions.
4. Evidence limits: trade counts, date ranges, missing data, costs, leakage
   checks, and whether TEST is fresh.
5. The experiment count, selection rule, exact reproduction commands, and links
   to saved outputs.

- Put reports in strat's dir `C:\data\trading\deepthrust\results\iterated_strats\<strategy_name>\`
- study_variant_summary.xlsx with these columns for BOTH dev and test: 
  study, variant, symbol, timeframe, period, win_pct, mean_ret_pct, pf, sharpe, cagr_pct, max_dd_pct,	fill,	days,	trades,	total_log, trend_beta,	beta,	beta_t,	avg_fraction_invested,	avg_positions,	bias, avg_hold
- include our standard SVG dashboard page.
- Include a folder for each variant the saved trade logs and the saved trade svg files which show trades taken, SPY benchmark performance, and other relevant visualizations.
- Include an interactive HTML dashboard for visualizing the performance of different strategy variants across symbols and timeframes.