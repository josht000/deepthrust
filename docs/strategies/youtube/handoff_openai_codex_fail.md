Good news. I recovered a substantial portion of the earlier work from the GitHub **`work` branch**, including the original findings, momentum study, execution engine and historical rankings.

The following is a self-contained recovery document for your local agent. It includes the 15 outstanding files, implementation requirements, study definitions, recovered results and regression benchmarks.

**Copy everything below this line into your local agent.**

---

# DeepThrust — JJ Simon Futures Strategy Recovery and Research Handoff

## 1. Assignment

Recover and reproduce the JJ Simon NQ futures evaluation research previously conducted in a Codex Cloud workspace that became inaccessible before the final changes could be committed.

Repository: https://github.com/josht000/deepthrust

Primary objectives:

1. Recover existing research from the GitHub `work` branch.
2. Reconstruct the 15 outstanding modified and new files.
3. Reproduce the historical backtests.
4. Verify the results against the benchmarks in this document.
5. Update the findings and handoff documents.
6. Commit the recovered source code, configurations, documentation and derived research results.
7. Synchronize the completed work to `origin/main`.

The user has privately retained the purchased Databento NQ data. Reuse that data. Do not purchase additional data or publish the raw market data.

### Recovery status

The GitHub `work` branch was independently inspected during recovery. It contains substantial earlier research that is missing from `main`.

The final 15 uncommitted files were inaccessible when this document was prepared. Their intended behavior and many implementation details were recovered from the previous conversation and source-code excerpts.

Treat the numerical results below as regression benchmarks. Do not manufacture results to match them. Investigate and document discrepancies.

---

# 2. Repository recovery

Start by inspecting both branches.

```bash
git fetch origin

git branch -a

git log --oneline --decorate -15 origin/work

git log --oneline --decorate -15 origin/main

git diff --stat origin/main origin/work
```

The previous local workspace reported these commits:

```text
144477e Archive private NQ history, JJ BOS evaluation studies and reproducible momentum findings

f0d9539 Archive private NQ morning bars and reproduce the 32 JJ reversion rankings offline
```

Inspect whether these commits are available locally or remotely.

The following files were confirmed accessible on GitHub's `work` branch:

```text
docs/jj_eval_handoff.md

docs/strategies/youtube/
    futures_fair_price_reversal_and_continuation_findings.md

configs/jj_bos.yaml
configs/jj_momentum.yaml

src/bin/jj_eval.rs
src/bin/jj_momentum.rs

src/strategies/jj_eval/account.rs
src/strategies/jj_eval/signals.rs

src/pal/engine.rs

tools/jj_momentum_report.py

results/jj_eval/databento/reversion_ranking.csv
```

Start with the existing `work` implementation.

**Important:** Inspect the branch history for raw vendor data before merging into `main`. If necessary, selectively transfer source code, documentation, configurations and derived results to a clean branch based on `origin/main`.

Preserve existing unrelated repository changes.

---

# 3. Outstanding files to recover

This was the exact final Git working-tree status before the workspace disconnected.

## Modified files — 10

| File | Required changes |
|---|---|
| `configs/jj_bos.yaml` | Positive remaining drawdown rules and retry fee configuration |
| `configs/jj_eval.yaml` | Updated evaluation and fee assumptions |
| `configs/jj_eval_global.yaml` | Consistent account and retry rules |
| `docs/jj_eval_handoff.md` | Latest reproduction instructions and research decisions |
| `docs/strategies/youtube/futures_fair_price_reversal_and_continuation_findings.md` | Full results, indicators, VWAP and funding costs |
| `src/bin/jj_eval.rs` | Updated evaluation replay and regression tests |
| `src/bin/jj_momentum.rs` | Full-year scoring and revised drawdown eligibility |
| `src/strategies/jj_eval/account.rs` | Positive drawdown eligibility and account outcomes |
| `src/strategies/jj_eval/signals.rs` | Filtered BOS entries and optional dynamic VWAP exits |
| `tools/jj_momentum_report.py` | Updated reporting, ranking and cost calculations |

## New files — 5

| File | Purpose |
|---|---|
| `configs/jj_indicators.yaml` | Indicator study configuration |
| `src/bin/jj_indicators.rs` | Indicator and expanded VWAP backtesting |
| `src/strategies/jj_eval/vwap.rs` | VWAP calculations and signal filters |
| `tools/jj_funding_cost.py` | Expected acquisition cost and 200-path simulation |
| `tools/jj_indicator_report.py` | Indicator rankings and historical monthly selection analysis |

Total: **15 files**.

Additional generated research outputs existed under:

```text
results/jj_positive/
results/jj_indicators/
results/jj_vwap/
```

Recreate these directories and preserve their derived research outputs.

---

# 4. Research objective

The primary objective is:

**Maximize the probability of passing a futures prop firm evaluation within ten trading sessions.**

The primary objective is independent of traditional strategy profitability.

Secondary metrics:

- Expected cost to obtain a funded account.
- Probability of passing within five sessions.
- Evaluation breach probability.
- Evaluation timeout probability.
- Median trading days to pass.
- Trade win rate.
- Number of qualifying trading opportunities.
- Sensitivity to execution assumptions.

Continue reporting profitability and risk diagnostics where available, but rank evaluation strategies primarily by evaluation pass probability.

Funded-account profitability and payout eligibility have not been studied.

---

# 5. Current best strategy

## JJ Simon fair-price reversion

| Parameter | Value |
|---|---|
| Instrument | CME NQ futures |
| Position size | 1 NQ |
| Candle timeframe | 1 minute |
| Trading session | New York |
| Time zone | America/New_York |
| Trading window | 08:30–11:00 ET |
| Fair price | 08:30 candle opening price |
| Direction | Reversion toward fair price |
| Entry | Break of structure |
| Momentum filter | At least one outward candle with ≥75% body |
| Indicator | Rolling 60-minute VWAP |
| VWAP distance | Strictly greater than 15 points |
| Stop loss | 90 ticks |
| Profit target | 270 ticks |
| Risk/reward | 1:3 |
| Maximum trades | One per New York session |
| Entry | Next candle open |
| Evaluation horizon | 10 trading sessions |
| Evaluation eligibility | Remaining drawdown greater than zero |

### Historical results

| Firm | Pass rate |
|---|---:|
| Alpha Futures Zero | **34.94%** |
| Take Profit Trader Classic | **34.94%** |
| TradeDay Quick Pay | 6.02% |
| Equal-weight average | **25.30%** |

This configuration was selected after extensive historical optimization. It has not been tested on new live market data.

---

# 6. Market data

The original study used purchased Databento CME NQ one-minute historical data.

Two datasets were obtained:

1. New York morning-only data.
2. Full-hours data covering overnight and international trading.

The second dataset is required for the rolling indicator studies.

Existing repository handoff identified:

```text
results/jj_eval/databento/global/nq.csv
```

The full-hours archive contained:

- 354,681 one-minute bars.
- Original DBN data.
- SHA-256 manifest.
- 258 eligible New York trading sessions.

The first recorded evaluation start was December 26, 2025. The study extended through December 2026. Recover exact endpoints from the archived files and manifests.

### Data requirements

- Preserve the original NQ continuous-contract and rollover methodology.
- Use existing PAL raw-file loading and session grouping.
- Preserve timestamps in UTC internally.
- Convert timestamps using `America/New_York`.
- Observe daylight saving time.
- Require 150 consecutive one-minute bars for the current trading window.
- Reject incomplete trading windows.
- Preserve overnight history for indicator warm-up.
- Avoid synthetic gap filling.
- Avoid future-price leakage.

April 3 was historically excluded because only 45 minutes were available for the relevant window.

Expected current sample:

```text
258 trading sessions
249 overlapping ten-session evaluations per firm
747 evaluation starts across three firms
```

Formula:

```text
258 - 10 + 1 = 249
```

Adjacent evaluation starts share nine trading sessions. They are statistically dependent.

---

# 7. NQ contract specifications

Use ticks and points for trading strategy parameters.

| Specification | Value |
|---|---:|
| Tick size | 0.25 points |
| Ticks per point | 4 |
| Value per tick | $5 |
| Value per point | $20 |
| Commission per side | $2 |
| Round-trip commission | $4 |

### Common brackets

| Stop ticks | Target ticks | Stop points | Target points | Risk/reward |
|---:|---:|---:|---:|---:|
| 100 | 50 | 25 | 12.5 | 1:0.5 |
| 90 | 135 | 22.5 | 33.75 | 1:1.5 |
| 100 | 200 | 25 | 50 | 1:2 |
| 100 | 250 | 25 | 62.5 | 1:2.5 |
| 90 | 270 | 22.5 | 67.5 | 1:3 |

The initial studies used inverted or unfavorable reward-to-risk relationships. Retain those results for historical context.

All current studies use the corrected interpretation of risk/reward.

---

# 8. Exact trading strategy

## 8.1 Fair-price anchor

At 08:30 ET:

```rust
let anchor = bars[0].open;
```

Fair price remains fixed throughout the New York trading window.

VWAP is an additional qualification filter. It does not replace fair price.

## 8.2 Excursion identification

Track each price excursion away from fair price.

An excursion resets when:

- A candle touches fair price.
- A candle crosses fair price.
- Price changes sides relative to fair price.
- The trading window begins.

Recovered implementation pattern:

```rust
if i == 0
    || (b.low <= anchor && b.high >= anchor)
    || (b.close - anchor) * side <= 0.
{
    start = i;
    side = b.close - anchor;
    swing = None;
    displaced = false;
    continue;
}
```

When price is above fair price, look for short reversions.

When price is below fair price, look for long reversions.

---

## 8.3 Short reversion entry

1. Price moves above the 08:30 fair-price anchor.
2. Price forms a confirmed three-candle swing low above fair price.
3. The current excursion contains a qualifying bullish impulse candle.
4. A subsequent completed candle closes below the confirmed swing low.
5. The signal candle closes more than 15 points above rolling 60-minute VWAP.
6. Enter short at the next candle's opening price, applying one adverse tick of slippage.

The full profit target must fit between the modeled entry and fair price.

### Swing-low confirmation

```rust
let left = &bars[i - 2];
let mid = &bars[i - 1];
let right = &bars[i];

if mid.low < left.low
    && mid.low < right.low
    && mid.low > anchor
{
    swing = Some(mid.low);
}
```

The swing cannot be broken by the candle that confirms it.

Only a later completed candle may generate the BOS signal.

### Short BOS

```rust
let bos = current.close < confirmed_swing_low;
```

Short entry does not require the BOS candle itself to have a 75% body.

---

## 8.4 Long reversion entry

Mirror the short logic.

1. Price moves below fair price.
2. A confirmed swing high forms below fair price.
3. The current excursion contains a qualifying bearish impulse candle.
4. A subsequent completed candle closes above the confirmed swing high.
5. The signal close is more than 15 points below rolling 60-minute VWAP.
6. Enter long at the next candle's opening price with adverse slippage.

### Swing-high confirmation

```rust
if mid.high > left.high
    && mid.high > right.high
    && mid.high < anchor
{
    swing = Some(mid.high);
}
```

### Long BOS

```rust
let bos = current.close > confirmed_swing_high;
```

---

## 8.5 Swing consumption

Once a confirmed swing breaks, consume it.

```rust
if bos {
    swing = None;
}
```

If the associated indicator filter fails, wait for another valid swing and break.

Do not repeatedly attempt entry against the same broken swing.

---

# 9. The 75% candle body filter

This is a momentum qualification applied to the initial outward price movement.

The qualifying candle must occur during the active excursion before the BOS signal candle.

```text
Body percentage = absolute(close - open) / (high - low)
```

Require at least one candle where:

```text
Body percentage >= 0.75
```

The candle must move away from fair price.

| Reversion direction | Required impulse candle |
|---|---|
| Short | Bullish |
| Long | Bearish |

Recovered Rust implementation:

```rust
let qualifies = bars[start..i].iter().any(|v| {
    let size = outward_direction * (v.close - v.open);

    size > 0.
        && size >= 0.75 * (v.high - v.low)
});
```

Where:

```rust
let outward_direction = if short {
    1.0
} else {
    -1.0
};
```

Important details:

- Search from the current excursion's starting candle.
- Exclude the current BOS signal candle.
- Require positive directional body size.
- Do not impose an additional minimum candle size unless testing a separate study.
- One qualifying candle is sufficient.

The original purpose was to identify meaningful momentum before attempting a reversal, including opening impulses, economic releases and bull/bear flag structures.

---

# 10. Rolling 60-minute VWAP

## 10.1 Definition

Calculate rolling VWAP using the latest 60 available one-minute candles, including the completed signal candle.

Use typical price:

```text
Typical price = (High + Low + Close) / 3
```

Then:

```text
VWAP = Sum(Typical price × Volume) / Sum(Volume)
```

The rolling window advances one minute at a time.

It includes premarket history before 08:30 when necessary.

It does not reset at 08:30.

Example:

For a signal candle timestamped 09:45, use the 60 candles timestamped 08:46 through 09:45 inclusive.

The earliest possible entry is the following candle's open.

## 10.2 Distance filter

Short:

```rust
signal.close - rolling_vwap > 15.0
```

Long:

```rust
rolling_vwap - signal.close > 15.0
```

Use a strict greater-than comparison.

15 points equals 60 NQ ticks.

General implementation:

```rust
let side = (signal.close - anchor).signum();

let gap = side * (signal.close - vwap);

let qualifies = gap > 15.0;
```

The signal is evaluated using the completed signal candle.

Do not calculate eligibility using the following candle's closing price.

---

# 11. Entry and exit execution

## 11.1 Entry

Entry occurs at the opening of the candle immediately following the completed signal candle.

One adverse tick of modeled market slippage:

```rust
let d = direction.sign();

let fill = bars[i + 1].open + d * 0.25;
```

For long trades:

```text
Fill = opening price + 0.25
```

For short trades:

```text
Fill = opening price - 0.25
```

## 11.2 Stop and target

```rust
let stop = fill - d * stop_ticks as f64 * 0.25;

let target = fill + d * reward_ticks as f64 * 0.25;
```

For the current leading strategy:

```text
Stop = 22.5 points
Target = 67.5 points
```

## 11.3 Room-to-anchor requirement

Reject the trade if the complete target cannot be reached before or at fair price.

```rust
let reward = reward_ticks as f64 * 0.25;

if (anchor - fill) * d < reward {
    continue;
}
```

This requirement materially affects which entries qualify.

It must remain enabled when reproducing prior results.

## 11.4 Same-candle execution correction

This was an important issue discovered during the original research.

The earlier engine allowed an entry-minute stop while disallowing an entry-minute profit target.

The corrected market-order logic permits both.

Because the entry occurs at the candle open, subsequent prices within that candle are eligible for execution.

| Entry-minute event | Resolution |
|---|---|
| Stop reached | Stop executes |
| Target traded through | Target executes |
| Both reached | Stop executes first |
| Neither reached | Continue holding |

Use the existing corrected engine from GitHub `work`:

```rust
run_order_with_entry_target(...)
```

Pass:

```rust
entry_target = true
```

Retain the original conservative behavior for unrelated strategies that require it.

## 11.5 Target execution

A limit target requires one tick of penetration.

Long:

```rust
bar.high >= target + 0.25
```

Short:

```rust
bar.low <= target - 0.25
```

Fill at the target price.

No additional target slippage.

## 11.6 Stop execution

A stop activates when touched.

Normal fill applies one adverse tick.

```rust
exit_price = stop - direction.sign() * 0.25;
```

If the candle gaps beyond the stop, fill at the candle open, consistent with the existing PAL execution model.

## 11.7 Session exit

Close all remaining positions at the final available closing price of the trading window.

For the current New York study, the last candle begins at 10:59 ET.

All positions must be closed by 11:00 ET.

---

# 12. Prop firm evaluation model

The study uses three modeled evaluation accounts.

These are historical research assumptions. Verify current commercial terms separately before purchasing evaluations.

| Rule | Alpha Zero | TPT Classic | TradeDay Quick |
|---|---:|---:|---:|
| Profit target | $3,000 | $3,000 | $3,000 |
| Maximum drawdown | $2,000 | $2,000 | $2,000 |
| Minimum active days | 1 | 3 | 5 |
| Best-day limit | 100% | 50% | 30% |
| Trailing drawdown | EOD | EOD | Intraday |
| Evaluation purchase | $169 | $170 | $124 |
| Retry/reset | $149 | $99 | $124 |
| Activation | $0 | $130 | $0 |

Recommended configuration structure:

```yaml
sessions: 10
target: 3000
drawdown: 2000

firms:
  alpha_zero:
    days: 1
    best_pct: 100
    intraday: false
    fee: 169
    retry_usd: 149
    activation: 0

  tpt_classic:
    days: 3
    best_pct: 50
    intraday: false
    fee: 170
    retry_usd: 99
    activation: 130

  tradeday_quick:
    days: 5
    best_pct: 30
    intraday: true
    fee: 124
    retry_usd: 124
    activation: 0
```

Preserve compatibility with the existing Rust configuration types.

The `retry_usd` field name above is a recommended reconstruction. Verify the existing configuration structure before implementation.

---

# 13. Critical drawdown eligibility correction

The old simulation refused new trades when the remaining account drawdown was smaller than the proposed trade's full risk.

That is incorrect for this research objective.

The user explicitly authorized entering another trade whenever remaining drawdown is positive.

## Previous rule

The recovered `work` branch contains:

```rust
if !d.traded || balance - floor <= risk {
    continue;
}
```

## Corrected rule

```rust
if !d.traded || balance - floor <= 0.0 {
    continue;
}
```

A trader may enter a trade even when the stop loss exceeds the remaining cushion.

That trade could be profitable.

However, reaching the account drawdown boundary before the trade recovers must terminate the evaluation as a breach.

### Example

```text
Remaining drawdown = 77 points
Proposed risk = 90 points
```

The trade is eligible.

If the account loses its remaining 77 points, the evaluation breaches, regardless of where the original stop was placed.

Preserve the account-level breach logic.

Remove the full-risk eligibility restriction consistently from:

- `replay`
- `replay_windows`
- `replay_detail`
- Eligibility tests
- Blocked-trade reports
- Momentum studies
- Indicator studies
- Funding cost studies

Do not silently retain the prior threshold through another function parameter.

---

# 14. Evaluation replay logic

Start each evaluation independently.

```rust
let mut balance = 0.0;

let mut floor = -2000.0;

let mut best_day = 0.0;

let mut active_days = 0;
```

For every eligible trading day:

1. Count the session toward the ten-session deadline.
2. Check for a qualifying trade.
3. Permit the trade if remaining drawdown is positive.
4. Track intraday maximum and minimum equity.
5. Update intraday drawdown for applicable firms.
6. Check for an account breach.
7. Apply realized net profit or loss.
8. Update the best trading day.
9. Check profit target, minimum trading days and consistency.
10. End immediately on a pass or breach.

### Drawdown calculation

End-of-day trailing floor:

```rust
floor = floor.max(
    (balance - drawdown).min(0.0)
);
```

TradeDay intraday trailing:

```rust
floor = floor.max(
    (balance + day.peak - drawdown).min(0.0)
);
```

Breach:

```rust
if balance + day.low <= floor {
    return Outcome::Breach;
}
```

The existing implementation conservatively assumes the intraday peak occurs before the trough.

Retain this assumption for reproduction and disclose it in research notes.

### Pass condition

```rust
balance >= target
    && active_days >= firm.days
    && (
        firm.best_pct == 100
        || best_day * 100.0
            <= balance * firm.best_pct as f64
    )
```

Use the existing daily aggregation logic for historical multi-window studies.

### Possible outcomes

```rust
enum Outcome {
    Pass,
    Breach,
    Unresolved,
}
```

`Unresolved` means the ten-session deadline expired without a pass or breach.

For reporting, describe unresolved attempts as timeouts.

---

# 15. Pass rate definition

```text
Pass rate = Passed evaluations / Total evaluation starts
```

Every eligible rolling ten-session window is an evaluation attempt.

For example:

```text
Sessions 1–10
Sessions 2–11
Sessions 3–12
...
Sessions 249–258
```

Flat days count toward the deadline.

An attempt may pass before day ten.

Record the number of sessions required.

Do not require ten completed trading days after the pass criteria have already been achieved.

## Primary reporting

Always include the firm in the result presentation.

Preferred table:

| Strategy | Stop | Target | Alpha Zero | TPT Classic | TradeDay | Average |
|---|---:|---:|---:|---:|---:|---:|

Report trade win rate separately.

A high trade win rate does not necessarily result in a high evaluation pass probability.

---

# 16. Historical research decisions

## Development and validation split

The original momentum study used:

- First 172 sessions for development.
- Last 86 sessions for checking.

This split was retired at the user's request.

Use all 258 sessions as the primary historical research sample.

Do not describe the historical sample as independent validation.

The full year has been extensively inspected and optimized.

## Forward testing

The user defines forward testing as testing frozen rules against newly arriving market data.

Use the terms:

- Historical backtesting.
- Historical monthly reselection analysis.
- Live forward testing.

Do not present historical monthly reselection as live forward testing.

No live forward test has been completed.

---

# 17. Study 1 — Original 32 reversion variants

The original study compared four entry modes independently of prop firm rules.

Entry modes:

1. BOS only.
2. Displacement only.
3. Either signal.
4. Displacement followed by BOS.

Stops:

```text
80 ticks
100 ticks
```

Targets:

```text
50 ticks
60 ticks
75 ticks
80 ticks
```

Total:

```text
4 × 2 × 4 = 32 configurations
```

Existing results:

```text
results/jj_eval/databento/reversion_ranking.csv
```

## Entry-mode findings

| Entry mode | Average win rate | Best win rate |
|---|---:|---:|
| BOS only | **48.03%** | 55.69% |
| Displacement → BOS | 47.16% | **55.70%** |
| Either signal | 43.46% | 48.44% |
| Displacement only | 41.90% | 47.04% |

BOS was the strongest overall individual entry mode.

At identical 100/50 brackets:

| BOS | Displacement | Either | Sequence |
|---:|---:|---:|---:|
| 55.69% | 47.04% | 48.44% | 55.70% |

The 55.69% BOS result represented:

```text
255 trades
142 winning trades
```

Its approximate break-even win rate after costs was 67.42%.

The configuration risked twice the intended reward.

Preserve this study as historical evidence explaining why the project shifted toward larger profit targets.

### Historical example

The worked example from March 24, 2026 used:

```text
Fair price = 24,254.25
Variant = bos_100_50
```

The complete worked example and timing tables remain available in the findings document on GitHub's `work` branch.

Preserve them.

---

# 18. Study 2 — Corrected risk/reward

The user corrected the reward-to-risk interpretation.

Risking one unit to earn 1.5 units means:

```text
Stop = 100 ticks
Target = 150 ticks
```

Additional ratios explored:

```text
1:1.3
1:1.4
1:1.5
1:1.75
1:2
1:2.5
1:3
1:3.5
1:4
```

Retain the original ratio studies and differentiated execution models.

Historical results included:

| Ratio | Leading bracket | Win rate | 10-day pass rate |
|---|---:|---:|---:|
| 1:2 | 100/200 | 31.98% | 9.77% |

This result used the earlier 09:30 New York start and prior evaluation assumptions.

---

# 19. Study 3 — Entry time analysis

Earlier studies examined entries grouped by time of day.

The 09:40–09:59 window was particularly interesting due to its elevated trade win rates.

The original 100/50 BOS configuration achieved:

| Entry time | Trades | Wins | Win rate |
|---|---:|---:|---:|
| 09:40–09:44 | 31 | 19 | 61.29% |

Later studies distinguished between:

1. Grouping the original first qualifying trades by their fill time.
2. Rerunning the strategy with eligibility restricted to specific entry windows.

These are different experiments and must remain separately labeled.

Historical BOS 90/135 results for the restricted 09:40–09:59 window:

```text
Trade win rate = 47.66%
10-session pass rate = 0.40%
```

The earlier 20-session study produced different pass probabilities.

Preserve the full time-of-day tables from the existing findings document.

---

# 20. Study 4 — 08:30 versus 09:30 New York start

Both anchor and entry eligibility were changed when comparing these windows.

Historical BOS 100/200 results:

| Start | Trades | Win rate | Pass rate | Delayed-target pass |
|---|---:|---:|---:|---:|
| 08:30 | 233 | 36.48% | **14.46%** | 13.12% |
| 09:30 | 222 | 31.98% | 9.77% | 8.97% |

85 trades in the earlier window occurred before 09:30.

The 08:30 start was retained.

These figures precede the positive-drawdown eligibility correction.

---

# 21. Study 5 — International sessions

The user requested Asia and London studies before deciding to retire those windows.

| Session | Trading window |
|---|---|
| Asia | 18:00–19:30 fixed EST |
| London | 03:00–04:30 fixed EST |
| New York | 08:30–11:00 local ET |

Asia and London used fixed UTC−5 timing.

The international study allowed one trade per window and up to three trades per CME trading day.

Historical matched-sample results:

| Session | Best 1:1.5 pass | Best 1:2 pass |
|---|---:|---:|
| Asia | 0% | 0% |
| London | 3.54% | 1.52% |
| New York | **12.12%** | **16.16%** |
| Combined | 10.27% | 12.96% |

This study used 198 complete evaluation starts per firm.

At identical 100/200 brackets:

```text
Combined = 9.93%
New York = 16.16%
```

Decision:

**Retire London and Asia from current optimization.**

Continue with New York only.

Do not interpret the former three-trade allowance as three New York trades per day.

---

# 22. Study 6 — Momentum and impulse filters

Source files:

```text
configs/jj_momentum.yaml
src/bin/jj_momentum.rs
tools/jj_momentum_report.py
configs/jj_bls_0830.txt
```

The majority of the original source code is recoverable directly from GitHub `work`.

## Original configuration

```yaml
split: 172

stops:
  - 60
  - 80
  - 90
  - 100

ratios:
  - 1.5
  - 2
  - 2.5
  - 3
  - 3.5
  - 4

variants:
  control: [0]
  excursion: [25, 50, 75, 100]
  opening: [3, 5, 10]
  atr: [1.5, 2, 3]
  volume: [1.5, 2, 3]
  streak: [3, 4, 5]
  body: [0.6, 0.75, 0.9]
  flag: [3, 5, 7]
  news: [10, 20, 30]
  pivot: [3, 5, 7]
  exhaustion: [2, 3, 4]
  excursion_volume: [50, 75]
  opening_flag: [3, 5]
  atr_exhaustion: [2, 3]
```

Retire the `split` parameter for primary reporting.

## Study definitions

| Study | Qualification |
|---|---|
| Control | Unfiltered BOS |
| Excursion | Minimum distance away from anchor |
| Opening impulse | Opening move during first 3, 5 or 10 minutes |
| ATR | Excursion relative to historical ATR |
| Volume | Outward candle with elevated relative volume |
| Streak | Consecutive outward candles |
| Body | Outward candle body percentage |
| Bull/bear flag | Strong impulse and shallow consolidation |
| News | Frozen BLS release dates with opening impulse |
| Pivot | Alternative confirmation radius |
| Exhaustion | Shrinking consecutive outward candles |
| Excursion + volume | Combined distance and volume |
| Opening + flag | Opening impulse and flag |
| ATR + exhaustion | ATR excursion and shrinking candles |

Total:

```text
38 filter settings × 4 stops × 6 ratios
= 912 configurations
```

Use the existing GitHub implementation for exact ATR, relative volume, news and flag calculations.

### Original results before drawdown correction

| Setup | First 172 | Last 86 | Full 258 |
|---|---:|---:|---:|
| Plain BOS 100/200 | 9.41% | 26.84% | 14.46% |
| 75% body 100/200 | 12.27% | 26.84% | 16.33% |
| 75% body 90/270 | 25.97% | 10.82% | 20.35% |

These split-based scores are historical.

### Updated requirements

Recalculate the complete grid with:

- Positive remaining drawdown eligibility.
- Ten-session evaluations.
- Full 258-session sample.
- Separate results for each firm.
- No arbitrary primary development/validation division.

Write the updated results to:

```text
results/jj_positive/
```

Recommended outputs:

```text
dates.txt
signals.csv
scores.csv
comparison.csv
rankings.csv
summary.md
```

Preserve the original `results/jj_momentum/` results for historical comparison.

---

# 23. Updated full-year evaluation benchmarks

These are the most important reference results after the drawdown correction.

| Strategy | SL ticks | TP ticks | Alpha Zero | TPT Classic | TradeDay | Average |
|---|---:|---:|---:|---:|---:|---:|
| BOS + 75% body | 90 | 270 | 28.92% | 28.92% | 6.83% | 21.55% |
| BOS + 75% body | 100 | 200 | 16.87% | 16.87% | 16.06% | 16.60% |
| BOS + 75% body + CME VWAP >10 | 90 | 270 | 30.92% | 30.92% | 5.62% | 22.49% |
| BOS + 75% body + rolling VWAP >15 | 90 | 270 | **34.94%** | **34.94%** | 6.02% | **25.30%** |

The original full momentum ranking included additional rows that were not recoverable from the disconnected workspace. Regenerate the complete table from the 912-configuration sweep.

### Baseline 90/270 account outcomes

For Alpha Zero and TPT Classic independently:

```text
249 evaluation starts
72 passes
95 breaches
82 timeouts
```

```text
72 / 249 = 28.92%
```

Use these counts to validate the reconstructed account replay.

---

# 24. Study 7 — EMA, RSI and VWAP indicators

The subsequent indicator study evaluated **560 configurations**.

Create:

```text
configs/jj_indicators.yaml
src/bin/jj_indicators.rs
tools/jj_indicator_report.py
```

## Fixed brackets

```yaml
brackets:
  - [100, 200]
  - [90, 270]
  - [90, 135]
  - [100, 250]
```

Test each bracket:

- Without the 75% body condition.
- With the 75% body condition.

There were eight corresponding unfiltered controls.

## Indicator families

### EMA

Include:

```text
EMA 9
EMA 13
EMA 20
EMA 50
EMA 100
```

Test directional relationships, distance from price and relevant combinations.

### RSI

Include short and conventional lookback periods.

The recovered source referenced:

```text
rsi7_recent70
```

The confirmed results also included RSI 7 recent 60/40.

Study recent overbought and oversold conditions before the reversal signal.

### VWAP

Include:

- CME-session VWAP.
- 08:30 anchored VWAP.
- Distance from VWAP.
- Directional price stretch.
- Indicator combinations.

Recovered filter identifiers included:

```text
vwap0830_stretch0
vwapCME_stretch0
rsi7_recent70
```

**Recovery limitation:** The exact 70 original indicator masks were not fully captured. Recover them from any available local source or generated variant files. Otherwise reconstruct a documented equivalent study and clearly identify newly chosen settings.

Do not claim exact reproduction of unknown combinations solely because the resulting grid contains 560 configurations.

## Confirmed findings

All rows below include the 75% body condition.

| Filter | SL | TP | Alpha Zero | TPT Classic | TradeDay | Average |
|---|---:|---:|---:|---:|---:|---:|
| None | 90 | 270 | 28.92% | 28.92% | 6.83% | 21.55% |
| CME VWAP >10 points | 90 | 270 | **30.92%** | **30.92%** | 5.62% | **22.49%** |
| EMA 100 distance ≥10 points | 90 | 270 | 28.92% | 28.92% | 6.83% | 21.55% |
| RSI 7 recent 60/40 | 90 | 270 | 28.92% | 28.92% | 6.83% | 21.55% |
| None | 100 | 200 | 16.87% | 16.87% | 16.06% | 16.60% |

The initial VWAP research suggested distance from VWAP had additional explanatory value.

This motivated the expanded VWAP study.

---

# 25. Study 8 — Expanded VWAP research

This is the most recent and important indicator study.

The study tested **3,376 configurations**, including eight controls.

The exact grid can be reconstructed from the information below.

## 25.1 VWAP anchors

| Identifier | Definition |
|---|---|
| `CME` | VWAP since the beginning of the current CME session |
| `0830` | VWAP anchored at 08:30 ET |
| `0930` | VWAP anchored at 09:30 ET |
| `impulse` | VWAP since the latest fair-price excursion reset |
| `rolling30` | Rolling 30 one-minute candles |
| `rolling60` | Rolling 60 one-minute candles |

09:30 anchored VWAP is unavailable before 09:30.

The rolling calculations use premarket bars when required.

The experimental impulse VWAP resets when:

```rust
i == 0
    || (bar.low <= anchor && bar.high >= anchor)
    || (bar.close - anchor) * previous_side <= 0.0
```

---

## 25.2 Volume-weighted mean and standard deviation

Use the population standard deviation weighted by candle volume.

The original implementation used online weighted Welford updates.

Recovered implementation:

```rust
#[derive(Default)]
struct Moments {
    weight: f64,
    mean: f64,
    m2: f64,
}

impl Moments {
    fn update(&mut self, b: &Bar) -> (f64, f64) {
        let x = (b.high + b.low + b.close) / 3.0;
        let w = b.volume as f64;

        if w > 0.0 {
            self.weight += w;

            let delta = x - self.mean;

            self.mean += delta * w / self.weight;

            self.m2 += w * delta * (x - self.mean);
        }

        if self.weight == 0.0 {
            return (f64::NAN, f64::NAN);
        }

        (
            self.mean,
            (self.m2 / self.weight).max(0.0).sqrt(),
        )
    }
}
```

For rolling VWAP, reconstruct the moments from the exact rolling window or use a numerically equivalent implementation.

Do not include future bars.

### Unit-test benchmark

Given:

```text
Price 10, volume 1
Price 14, volume 3
```

Expected:

```text
VWAP = 13
Population variance = 3
Standard deviation = sqrt(3)
```

Adding a zero-volume candle must leave these values unchanged.

---

## 25.3 Signed distance

```rust
let side = (bar.close - anchor).signum();

let gap = side * (bar.close - vwap);
```

A positive gap means the signal price is stretched away from VWAP in the direction of the original excursion.

Standardized distance:

```rust
let z = if sigma > 0.0 {
    gap / sigma
} else {
    f64::NAN
};
```

---

## 25.4 Distance thresholds

Test each anchor at the following distances, measured in NQ points:

```rust
[
    0, 2, 5, 8, 10,
    12, 15, 20, 25, 30,
    40, 50, 60, 75, 100
]
```

Qualification:

```rust
gap > threshold
```

Naming convention:

```text
CME_gap10
0830_gap15
rolling60_gap15
rolling30_gap20
```

Total: 15 distance rules per anchor.

---

## 25.5 Standard deviation bands

Test:

```rust
[0.5, 1.0, 1.5, 2.0, 2.5, 3.0]
```

For each, evaluate three qualification methods.

### Beyond

```rust
z_current >= band
```

Example:

```text
rolling60_beyond0.5
```

### Return inside the band

```rust
age > 0
    && current_side == previous_side
    && previous_z >= band
    && current_z < band
```

### Fade inside the band

Require:

- Current signed gap remains positive.
- Current standardized gap is inside the band.
- At least one of the preceding ten eligible candles was beyond the band on the same side.

Equivalent logic:

```rust
gap(i) > 0.0
    && z(i) < band
    && (i - age[i].min(10)..i).any(|j| {
        side(j) == side(i) && z(j) >= band
    })
```

Total:

```text
6 bands × 3 methods = 18 rules per anchor
```

---

## 25.6 VWAP slope

Lookback periods:

```rust
[3, 5, 10, 15, 30]
```

Slope measured in points per minute.

```rust
let slope = side(i)
    * (vwap[i] - vwap[i - n])
    / n as f64;
```

Require sufficient anchor history.

For CME and rolling VWAP slope tests, the original implementation began slope eligibility after the corresponding number of elapsed New York study bars, even where underlying VWAP had premarket history.

Test these six conditions:

| Identifier | Condition |
|---|---|
| `inward` | Signed slope < 0 |
| `outward` | Signed slope > 0 |
| `flat` | Absolute slope ≤ 0.1 |
| `gap10flat` | Gap >10 and flat |
| `gap10inward` | Gap >10 and inward |
| `band1slow` | At least 1σ stretched and signed slope weakening |

Weakening slope:

```rust
z(i) >= 1.0
    && age[i] >= 2 * n
    && slope(i) < slope(i - n)
```

Total:

```text
5 lookbacks × 6 methods = 30 rules per anchor
```

---

## 25.7 VWAP crossover and reclaim

### Cross

```rust
age[i] > 0
    && gap(i) < 0.0
    && side(i)
        * (bars[i - 1].close - vwap[i - 1])
        >= 0.0
```

### Reclaim

```rust
gap(i) < 0.0
```

Both remain additional BOS qualifications.

Total: two methods per anchor.

---

## 25.8 Dual VWAP conditions

Require:

```text
CME_gap10
```

Combine with each of:

```text
0830
0930
impulse
rolling30
rolling60
```

For the second anchor, test:

```text
gap0
gap10
beyond1
flat10
inward5
```

Example:

```text
CME_gap10+rolling60_gap10
```

Total:

```text
5 secondary anchors × 5 conditions = 25 filters
```

---

## 25.9 Dynamic VWAP profit targets

These experiments used VWAP as a profit target.

Freeze the target at the signal candle's VWAP.

Round it to the nearest NQ tick.

```rust
let frozen_target =
    (vwap_at_signal * 4.0).round() / 4.0;
```

Calculate the available reward from the modeled next-open fill:

```rust
let points = (frozen_target - fill) * d;
```

Reject:

- Nonfinite target values.
- Targets in the wrong direction.
- Targets offering less than the required minimum reward.
- Targets beyond the original fair-price anchor.

Minimum reward studies:

```text
1R
2R
```

Recovered implementation pattern:

```rust
let reward = if let Some((levels, min_r)) = level {
    let points =
        ((levels[i] * 4.0).round() / 4.0 - fill) * d;

    if !points.is_finite()
        || points < min_r
            * policy.stop_ticks as f64
            * 0.25
    {
        continue;
    }

    points
} else {
    policy.reward_ticks as f64 * 0.25
};
```

Dynamic exits used:

```text
90-tick stop
100-tick stop
```

With and without the body filter.

Store target ticks as `0` in the raw variant configuration to designate a dynamic exit.

Display the target as `VWAP` in human-readable reports.

---

# 26. Exact VWAP grid count

| Component | Count |
|---|---:|
| Distance filters per anchor | 15 |
| Standard deviation rules per anchor | 18 |
| Slope rules per anchor | 30 |
| Cross/reclaim rules per anchor | 2 |
| Total fixed-target rules per anchor | 65 |
| Six anchors | 390 |
| Dual-anchor rules | 25 |
| Plain control | 1 |
| Total fixed-target masks | 416 |
| Four brackets × two body settings | 8 |
| Fixed-target configurations | 3,328 |
| Dynamic exits | 48 |
| **Total** | **3,376** |

Dynamic exit calculation:

```text
6 anchors × 2 minimum R requirements
× 2 stop sizes × 2 body settings
= 48
```

Assert the total programmatically.

---

# 27. Expanded VWAP results

## Most important full-year evaluation table

| Strategy | SL/TP ticks | Alpha Zero | TPT Classic | TradeDay | Mean |
|---|---:|---:|---:|---:|---:|
| Rolling 60 VWAP >15 + body | 90/270 | **34.94%** | **34.94%** | 6.02% | **25.30%** |
| Rolling 60 VWAP >15, no body | 90/270 | 32.93% | 32.93% | 5.22% | 23.69% |
| CME >10 + rolling 60 >10 + body | 90/270 | 31.73% | 31.73% | 5.22% | 22.89% |
| CME VWAP >10 + body | 90/270 | 30.92% | 30.92% | 5.62% | 22.49% |
| Rolling 60 VWAP >20 + body | 90/270 | 30.92% | 30.92% | 4.82% | 22.22% |
| CME outward slope 3 or 5 + body | 90/270 | 29.72% | 29.72% | 6.02% | 21.82% |
| Rolling 60 ≥0.5σ + body | 90/270 | 29.32% | 29.32% | 6.43% | 21.69% |
| BOS + body without VWAP | 90/270 | 28.92% | 28.92% | 6.83% | 21.55% |
| Impulse VWAP outward slope 10 + body | 100/200 | 20.08% | 20.08% | **19.28%** | 19.81% |

The leading configuration for Alpha Zero and TPT Classic differed from the leading TradeDay configuration.

TradeDay's intraday trailing drawdown and consistency requirements materially changed its results.

## Trade-level findings

| Configuration | Trades | Net winning trades |
|---|---:|---:|
| Rolling 60 >15 + body 90/270 | 197 | 34.52% |
| Rolling 60 >15 without body 90/270 | 198 | 33.33% |
| CME >10 + body 90/270 | 193 | 34.20% |
| Rolling 60 ≥0.5σ + body 90/270 | 193 | 32.64% |
| CME outward slope 3 + body 90/270 | 198 | 33.33% |
| Impulse outward slope 10 + body 100/200 | 229 | 37.55% |

Trade wins are determined using positive realized net P&L after costs.

## Sensitivity around the best distance

| Rolling 60 distance | Alpha Zero | TPT Classic | TradeDay | Mean |
|---|---:|---:|---:|---:|
| >10 points | 29.32% | 29.32% | 6.43% | 21.69% |
| >12 points | 29.32% | 29.32% | 6.43% | 21.69% |
| >15 points | **34.94%** | **34.94%** | 6.02% | **25.30%** |
| >20 points | 30.92% | 30.92% | 4.82% | 22.22% |

The 15-point threshold is a historical optimization candidate.

The deterioration at nearby thresholds suggests possible sensitivity to the historical sample.

## Other VWAP findings

The strongest dynamic VWAP exit observed by mean evaluation pass rate was:

```text
08:30 anchored VWAP
Minimum reward 1R
75% body filter
100-tick stop
```

| Alpha Zero | TPT Classic | TradeDay | Average |
|---:|---:|---:|---:|
| 14.06% | 10.84% | 1.20% | 8.70% |

The best recovered cross/reclaim example was:

```text
Impulse VWAP reclaim
75% body
90/270 ticks
```

| Alpha Zero | TPT Classic | TradeDay | Average |
|---:|---:|---:|---:|
| 16.87% | 16.87% | 4.82% | 12.85% |

Distance-based qualification was the strongest observed VWAP family for the full-year primary objective.

---

# 28. Exact winning variant regression benchmark

Previously generated variant:

```text
ID: 3158
Indicator: rolling60_gap15
Body75: true
Stop: 90
Target: 270
```

ID numbers depend on stable enumeration order. Match configurations by their parameters first.

The original runner used deterministic `BTreeMap` ordering, false body setting before true and the fixed bracket order listed previously.

### Expected evaluation records

| Firm | Starts | Passes | By day 5 | Breaches | Timeouts | Median days to pass |
|---|---:|---:|---:|---:|---:|---:|
| Alpha Zero | 249 | 87 | 33 | 76 | 86 | 6 |
| TPT Classic | 249 | 87 | 33 | 76 | 86 | 6 |
| TradeDay | 249 | 15 | 2 | 133 | 101 | 7 |

Expected pass rates:

```text
Alpha Zero = 87 / 249 = 34.94%

TPT Classic = 87 / 249 = 34.94%

TradeDay = 15 / 249 = 6.02%
```

### Expected unfiltered and previous VWAP benchmarks

```text
75% body 90/270:

Alpha Zero     72 / 249
TPT Classic    72 / 249
TradeDay       17 / 249
```

```text
75% body + CME VWAP >10, 90/270:

Alpha Zero     77 / 249
TPT Classic    77 / 249
TradeDay       14 / 249
```

Previously generated CME VWAP identifier:

```text
1262,CME_gap10,True,90,270
```

---

# 29. Historical monthly reselection analysis

The original reporting script performed a historical rolling parameter-selection experiment.

Preserve this as an optional robustness diagnostic.

The user does not consider it live forward testing.

## Method

For each firm independently:

1. Select a configuration using the preceding three calendar months.
2. Rank by total passes.
3. Break ties using passes within five sessions.
4. Prefer plain controls when otherwise tied.
5. Resolve remaining ties deterministically by indicator, body setting, stop and target.
6. Evaluate the selected configuration during the following calendar month.
7. Include only attempts whose complete ten-session windows are contained in the relevant period.

Selection months:

```text
January–March → April
February–April → May
March–May → June
...
September–November → December
```

This produced:

```text
110 evaluation starts per firm
330 evaluation starts across three firms
```

## Results

| Selection pool | Alpha Zero | TPT Classic | TradeDay | Mean |
|---|---:|---:|---:|---:|
| Controls | 24.55% | 24.55% | 10.00% | 19.70% |
| Controls + CME >10 | 28.18% | 28.18% | 10.00% | **22.12%** |
| Expanded VWAP grid | 25.45% | 30.91% | 8.18% | 21.52% |
| Distance only | 22.73% | 22.73% | 10.00% | 18.48% |
| Bands | 13.64% | 13.64% | 6.36% | 11.21% |
| Slope | 12.73% | 12.73% | 9.09% | 11.52% |
| Dynamic exits | 10.00% | 8.18% | 0.00% | 6.06% |

The expanded research pool did not improve historical monthly selection over the smaller CME VWAP pool.

This analysis evaluated a monthly parameter-selection method. It did not independently validate the fixed rolling 60-minute, 15-point configuration.

---

# 30. Cost to first funded account

The user requested a cost-to-acquisition calculation for:

```text
Alpha Futures Zero
Take Profit Trader Classic
```

Use the leading strategy:

```text
BOS
75% outward candle body
Rolling 60-minute VWAP distance >15 points
90-tick stop
270-tick target
10-session evaluation
```

## Expected cost results

| Firm | Purchase | Reset | Activation | Previous expected cost | Updated expected cost | 200-path average |
|---|---:|---:|---:|---:|---:|---:|
| Alpha Zero | $169 | $149 | $0 | $558 | **$466** | $513 |
| TPT Classic | $170 | $99 | $130 | $624 | **$555** | $594 |

Expected savings:

```text
Alpha Zero approximately $92
TPT Classic approximately $69
```

## Cost assumptions

- Purchase the initial evaluation.
- Pay the modeled reset fee following a breach.
- Purchase a new evaluation after a ten-session timeout.
- Pay the activation fee once upon success.
- Treat retries as independent draws from the observed historical frequencies.
- Exclude discounts, promotional pricing, subscriptions, renewals and funded payouts.

The ten-session abandonment decision is a research assumption. It is not necessarily a commercial requirement of the firms.

## Expected cost formula

Let:

```text
P = evaluation purchase
R = reset fee
A = activation fee

W = number of passes
B = number of breaches
T = number of timeouts
```

Then:

```text
Expected cost = P + A + (B × R + T × P) / W
```

For the latest strategy:

```text
W = 87
B = 76
T = 86
```

Alpha Zero:

```text
169 + (76 × 149 + 86 × 169) / 87

= $466.2183908045977
```

TPT Classic:

```text
170 + 130 + (76 × 99 + 86 × 170) / 87

= $554.528735632184
```

The analytical expectation is the primary cost estimate.

The finite simulation is an illustrative check.

---

# 31. Recoverable funding cost source code

Create:

```text
tools/jj_funding_cost.py
```

The following reconstructs the latest observed implementation.

```python
"""Paired resampling of ten-day outcomes until activation."""

import csv
import random

from pathlib import Path
from statistics import mean


root = (
    Path(__file__).resolve().parents[1]
    / "results/jj_vwap"
)

with (root / "firms.csv").open() as f:
    data = {
        r["firm"]: r
        for r in csv.DictReader(f)
        if r["indicator"] == "rolling60_gap15"
        and r["body75"] == "True"
        and r["stop"] == "90"
        and r["target"] == "270"
    }


paths = []

for firm, purchase, reset, activation in [
    ("alpha_zero", 169, 149, 0),
    ("tpt_classic", 170, 99, 130),
]:
    r = data[firm]

    passed, breached, total = (
        int(r[k])
        for k in ("passes", "breaches", "starts")
    )

    expired = total - passed - breached

    assert expired >= 0 and passed > 0

    rng = random.Random(2026)
    costs = []

    for i in range(200):
        resets = 0
        timeouts = 0

        while (draw := rng.randrange(total)) >= passed:
            if draw < passed + breached:
                resets += 1
            else:
                timeouts += 1

        cost = (
            purchase * (1 + timeouts)
            + reset * resets
            + activation
        )

        costs.append(cost)

        paths.append(
            (
                firm,
                i + 1,
                resets,
                timeouts,
                cost,
            )
        )

    exact = (
        purchase
        + activation
        + (
            breached * reset
            + expired * purchase
        ) / passed
    )

    print(firm, mean(costs), exact)


with (root / "funding_paths.csv").open(
    "w",
    newline="",
) as f:
    w = csv.writer(f)

    w.writerow(
        [
            "firm",
            "path",
            "resets",
            "timeouts",
            "cost_usd",
        ]
    )

    w.writerows(paths)
```

Expected output:

```text
alpha_zero 512.695 466.2183908045977

tpt_classic 593.575 554.528735632184
```

Expected CSV:

```text
400 simulated paths
401 lines including header
```

---

# 32. Rust implementation architecture

Reuse the existing DeepThrust PAL framework.

Avoid creating a second independent trade execution engine.

## Existing modules

```rust
use deepthrust::pal::{
    engine::*,
    types::{Bar, Market},
};
```

Use existing market specifications and fee models.

## Signal engine

The recovered original signal engine includes:

```rust
pub enum EntryRule {
    Bos,
    Displacement,
    Either,
    Sequence,
}
```

```rust
pub struct Policy {
    pub entry: EntryRule,
    pub stop_ticks: u32,
    pub reward_ticks: u32,
}
```

Retain compatibility with historical research.

### New shared function

The latest signal implementation introduced:

```rust
pub fn trade_to_level(
    bars: &[Bar],
    policy: Policy,
    entry_target: bool,
    radius: usize,
    mut qualify: impl FnMut(
        usize,
        usize,
        f64,
    ) -> bool,
    level: Option<(&[f64], f64)>,
) -> Option<Trade>
```

Parameters:

```text
bars           Trading-window bars
policy         Entry style and bracket
entry_target   Allow entry-minute target
radius         Pivot confirmation radius
qualify        Additional indicator qualification
level          Optional dynamic VWAP target and minimum R
```

Keep the original helper:

```rust
pub fn filtered_trade(
    bars: &[Bar],
    policy: Policy,
    entry_target: bool,
    radius: usize,
    qualify: impl FnMut(
        usize,
        usize,
        f64,
    ) -> bool,
) -> Option<Trade> {
    trade_to_level(
        bars,
        policy,
        entry_target,
        radius,
        qualify,
        None,
    )
}
```

The shared function must evaluate all indicator qualifications before opening the next-candle order.

### Qualification callback

The expanded indicator runner used:

```rust
let trade = trade_to_level(
    bars,
    policy,
    true,
    1,
    |start, i, d| {
        mask[kind][i]
            && (
                !body
                || bars[start..i].iter().any(|v| {
                    let size = d * (v.close - v.open);

                    size > 0.0
                        && size
                            >= 0.75
                                * (v.high - v.low)
                })
            )
    },
    level,
);
```

Here `d` supplied to the callback represents outward excursion direction.

The actual trade direction is the opposite.

---

# 33. Indicator runner architecture

Create:

```text
src/bin/jj_indicators.rs
```

Operational modes:

```bash
cargo run --bin jj_indicators

cargo run --bin jj_indicators -- --vwap
```

The first executes the original EMA, RSI and VWAP grid.

The second executes the expanded 3,376-configuration VWAP grid.

Use:

```rust
type Filters =
    std::collections::BTreeMap<String, Vec<bool>>;
```

Build indicator masks once per session.

Precompute masks and VWAP target levels before evaluating the bracket combinations.

This prevents unnecessarily recalculating the indicators for each configuration.

### Session loading

Recovered window selection:

```rust
let Some(k) = session.bars.iter().position(|v| {
    v.ts_utc
        .with_timezone(
            &chrono_tz::America::New_York
        )
        .num_seconds_from_midnight()
        == 30600
}) else {
    continue;
};
```

08:30 ET is 30,600 seconds after midnight.

```rust
let Some(bars) =
    session.bars.get(k..k + 150)
else {
    continue;
};
```

Validate consecutive timestamps:

```rust
if !bars.windows(2).all(|w| {
    w[1].ts_utc - w[0].ts_utc
        == chrono::Duration::minutes(1)
}) {
    continue;
}
```

The prior runner asserted:

```rust
assert!(k >= 100);

assert_eq!(days.len(), 258);
```

Use sufficient premarket data for indicator warm-up.

### Variant iteration order

Use deterministic ordering.

```rust
for kind in masks.keys() {
    for body in [false, true] {
        for &[stop, target] in &grid.brackets {
            // Evaluate.
        }
    }
}
```

Dynamic exits only use the bracket entries corresponding to:

```rust
(90, 270)
(100, 200)
```

The nominal target is replaced with the frozen VWAP level.

---

# 34. Output schemas

Produce the following for both:

```text
results/jj_indicators/
results/jj_vwap/
```

## variants.csv

```csv
id,indicator,body75,stop,target
```

## signals.csv

```csv
id,date,entry_minute,exit_minute,net,entry,exit
```

## attempts.csv

```csv
id,firm,start,end,outcome,days
```

## firms.csv

```csv
id,firm,starts,passes,by5,breaches,indicator,body75,stop,target,pct,median_days,retry_per_start
```

## full.csv

```csv
id,indicator,body75,stop,target,alpha_zero,tpt_classic,tradeday_quick,average,trades,win
```

Additional outputs:

```text
monthly.csv
walk_forward.csv
partition.csv
design.md
funding_paths.csv
```

The previous VWAP attempt file was approximately 126 MB.

Avoid checking oversized regenerable CSV files directly into GitHub. Preserve concise rankings, firm summaries, design notes and reproducibility instructions. Compress or otherwise archive large derived outputs when appropriate.

---

# 35. Reporting implementation

Create:

```text
tools/jj_indicator_report.py
```

Commands:

```bash
python tools/jj_indicator_report.py

python tools/jj_indicator_report.py --vwap
```

Use pandas and NumPy.

The following is the core recovered reporting approach.

```python
from pathlib import Path

import sys
import pandas as pd
import numpy as np


out = (
    Path(__file__).resolve().parents[1]
    / "results/jj_indicators"
)

vwap = "--vwap" in sys.argv

if vwap:
    out = out.with_name("jj_vwap")


v = pd.read_csv(
    out / "variants.csv"
).set_index("id")


a = pd.read_csv(
    out / "attempts.csv",
    dtype={
        "start": "category",
        "end": "category",
        "outcome": "category",
        "id": "int32",
        "days": "int8",
    },
)


s = pd.read_csv(out / "signals.csv")


a["passes"] = a.outcome.eq("Pass")

a["by5"] = (
    a.passes
    & a.days.le(5)
)

a["breaches"] = a.outcome.eq("Breach")

a["starts"] = 1

cols = [
    "starts",
    "passes",
    "by5",
    "breaches",
]


def score(frame):
    return (
        frame.groupby(["id", "firm"])[cols]
        .sum()
        .join(v, on="id")
        .reset_index()
    )


g = score(a)

assert g.starts.eq(249).all()

assert len(g) == 3 * len(v)


g["pct"] = 100 * g.passes / g.starts


g["median_days"] = (
    a[a.passes]
    .groupby(["id", "firm"])
    .days.median()
    .reindex(
        pd.MultiIndex.from_frame(
            g[["id", "firm"]]
        )
    )
    .values
)


g["retry_per_start"] = (
    g.breaches
    / g.starts
    * g.firm.map(
        {
            "alpha_zero": 149,
            "tpt_classic": 99,
            "tradeday_quick": 124,
        }
    )
)


g.round(3).to_csv(
    out / "firms.csv",
    index=False,
)


t = v.join(
    g.pivot(
        index="id",
        columns="firm",
        values="pct",
    )
)


firm_columns = [
    "alpha_zero",
    "tpt_classic",
    "tradeday_quick",
]


t["average"] = t[firm_columns].mean(axis=1)

t["trades"] = s.groupby("id").size()

t["win"] = (
    100
    * s.net.gt(0)
        .groupby(s.id)
        .mean()
)


t = t.sort_values(
    "average",
    ascending=False,
).round(2)


t.to_csv(out / "full.csv")

print(t.head(10).to_string())
```

### Required controls check

Match the eight plain indicator controls against the momentum study.

Construct matching variant names:

```python
key = (
    "body_0.75"
    if row.body75
    else "control_0"
) + f"_{row.stop}_{row.target}"
```

Compare:

```text
starts
passes
by5
breaches
```

These values must match between equivalent studies.

### Research diagnostics

Preserve the original reporting script's diagnostic calculations where available:

- Net points.
- Trend contribution.
- Estimated random contribution.
- Multiple-testing selection bias.
- Residual skill estimate.
- Sharpe ratio.
- Profit factor.
- Positive trade percentage.

These diagnostics are secondary to the evaluation objective.

---

# 36. Required automated tests

The last successful run reported:

```text
jj_eval       10 passed
jj_indicators  3 passed
jj_momentum    2 passed

Total         15 passed
```

Recreate or extend the tests.

## Signal tests

- A short requires a previously confirmed swing low.
- A long requires a previously confirmed swing high.
- The confirmation candle cannot also break its newly confirmed pivot.
- Touching fair price resets the excursion.
- A consumed swing cannot trigger multiple entries.
- The BOS candle must close before entering.
- Entry occurs at the following candle's open.
- The full target must fit before fair price.
- The 75% body filter excludes the signal candle.
- Body direction must be outward.

## Execution tests

- Entry-minute stop is possible.
- Entry-minute target is possible.
- Both levels in the same candle resolve stop first.
- Target requires one tick through.
- Gap-through stops fill at the modeled opening price.
- Slippage and commissions are applied correctly.
- No position survives the trading window.

## Account tests

- Positive remaining cushion permits entry.
- Remaining cushion smaller than the full stop permits entry.
- A zero-cushion account cannot continue.
- Account drawdown breach terminates the attempt.
- Intraday drawdown trails applicable peaks.
- End-of-day drawdown respects its update schedule.
- Best-day consistency is enforced.
- Minimum days are enforced.
- A flat session counts toward the deadline.
- An evaluation passes immediately once all criteria are satisfied.

## Indicator tests

- EMA recurrence.
- RSI rising sequence returns 100.
- RSI flat sequence returns 50.
- Weighted VWAP calculation.
- Weighted population standard deviation.
- Zero-volume handling.
- Anchor resets.
- No future information.

### Future-data invariance test

Create a synthetic candle series.

Calculate all masks.

Change candles after a cutoff to extreme price and volume values.

Recalculate.

Verify that every indicator value and qualification mask before the cutoff remains unchanged.

The prior implementation tested this for the full VWAP grid, including dynamic target levels.

---

# 37. Reproduction commands

Run from the DeepThrust repository root.

Prepare a Python environment containing:

```text
pandas
numpy
```

Use the existing Rust dependencies and lockfile.

```bash
cargo test --locked \
  --bin jj_eval \
  --bin jj_momentum \
  --bin jj_indicators
```

Run the corrected momentum study:

```bash
cargo run --locked --release \
  --bin jj_momentum

python tools/jj_momentum_report.py
```

Run the original indicator study:

```bash
cargo run --locked --release \
  --bin jj_indicators

python tools/jj_indicator_report.py
```

Run the expanded VWAP study:

```bash
cargo run --locked --release \
  --bin jj_indicators -- --vwap

python tools/jj_indicator_report.py --vwap
```

Run the funding cost study:

```bash
python tools/jj_funding_cost.py
```

Finish with:

```bash
git diff --check
git status --short
```

No Databento API call should be necessary when the original full-hours archive is available.

---

# 38. Regression acceptance checklist

The recovery is successful when the following benchmarks are reproduced or any differences are fully explained.

| Check | Expected |
|---|---:|
| Full-hours minute bars | 354,681 |
| Eligible New York sessions | 258 |
| Evaluation starts per firm | 249 |
| Original reversion configurations | 32 |
| Momentum configurations | 912 |
| Original indicator configurations | 560 |
| Expanded VWAP configurations | 3,376 |
| Plain BOS 100/200 historical trades | 233 |
| Plain BOS + body 90/270 Alpha passes | 72 |
| CME VWAP >10 Alpha passes | 77 |
| Rolling VWAP >15 Alpha passes | 87 |
| Rolling VWAP >15 TPT passes | 87 |
| Rolling VWAP >15 TradeDay passes | 15 |
| Winning configuration trades | 197 |
| Winning configuration trade win rate | 34.52% |
| Alpha Zero pass probability | 34.94% |
| TPT Classic pass probability | 34.94% |
| TradeDay pass probability | 6.02% |
| Equal-weight mean pass probability | 25.30% |
| Alpha Zero expected acquisition cost | $466.22 |
| TPT Classic expected acquisition cost | $554.53 |
| Funding simulation paths | 400 |
| Previously passing automated tests | 15 |

When results differ, investigate these causes first:

1. Incorrect timezone or daylight saving conversion.
2. Different underlying NQ data.
3. Different contract rollover methodology.
4. Missing premarket VWAP history.
5. Incorrect inclusion of the signal candle in the body filter.
6. Incorrect inclusion or exclusion of the signal candle in VWAP.
7. Using greater-than-or-equal instead of strict greater-than for VWAP distance.
8. Incorrect swing confirmation order.
9. Incorrect entry-minute target handling.
10. Incorrect target penetration assumptions.
11. Full-risk drawdown eligibility still enabled.
12. Different drawdown trailing behavior.
13. Different treatment of incomplete sessions.
14. Unintended development/validation division.
15. Different fees or slippage.

---

# 39. Documentation requirements

Update:

```text
docs/strategies/youtube/
futures_fair_price_reversal_and_continuation_findings.md
```

Preserve the older research sections recovered from GitHub `work`.

Place the current research summary at the beginning of the document.

Recommended order:

```markdown
# JJ Simon NQ Futures Fair-Price Reversion and Continuation Findings

## Current Best Configuration

## Full-Year 10-Day Evaluation Pass Rates

### Cost to First Funded Account

## Exact Entry and Exit Criteria

## Momentum Study — 912 Configurations

## Indicator Study — 560 Configurations

## VWAP Study — 3,376 Configurations

## Historical Monthly Reselection

## Historical Studies

## Reproduction Instructions

## Outstanding Research
```

Also update:

```text
docs/jj_eval_handoff.md
```

Keep the handoff short.

Include:

- Current winning configuration.
- Data requirements.
- Execution commands.
- Expected numerical results.
- Outstanding research.
- Warning that historical data has been extensively explored.

The user prefers concise, high-density documentation, particularly tables.

Avoid lengthy explanations when a table communicates the same result.

---

# 40. Future research

The completed research focused exclusively on **fair-price reversion**.

The fair-price continuation strategy remains unoptimized.

Do not silently combine continuation signals with the existing reversion research.

Future studies may include:

1. Fair-price continuation strategy.
2. Independent continuation entry logic.
3. Continuation-specific VWAP qualification.
4. Combined reversion and continuation regime selection.
5. Rolling VWAP distance sensitivity around 15 points.
6. Alternative rolling VWAP lengths.
7. Volatility-normalized VWAP distances.
8. Firm-specific optimization.
9. Funded-account payout simulation.
10. Live forward testing of frozen parameters.

These are future candidates. Complete recovery and regression verification before expanding the research.

---

# 41. Git recovery and completion

The original workspace failed before the 15 outstanding files were committed.

Commit progress incrementally during reconstruction.

Suggested commits:

```text
Recover JJ Simon historical reversion studies and execution logic
```

```text
Correct evaluation eligibility for positive remaining drawdown
```

```text
Reproduce full-year momentum evaluation rankings
```

```text
Add EMA RSI and VWAP indicator studies
```

```text
Add expanded 3376-configuration VWAP research
```

```text
Add funded account acquisition cost simulation
```

```text
Update JJ Simon findings and reproduction handoff
```

Before pushing:

- Verify tests.
- Verify regression results.
- Inspect staged changes.
- Exclude credentials.
- Exclude raw licensed Databento data from publication.
- Verify that the proposed history does not inadvertently publish private archives.
- Preserve all relevant derived results and documentation.

Synchronize the completed work with `origin/main` without force-pushing over unrelated changes.

Verify the resulting remote commit.

Report the final commit SHA and any outstanding reproduction discrepancies.

---

# 42. Final instructions to the local agent

Execute this recovery autonomously.

Start by inspecting GitHub's `work` branch. Much of the earlier research already exists there.

Prioritize restoring the latest positive-drawdown account model, the 912-configuration momentum study, the expanded VWAP study and the funding cost calculations.

The primary benchmark to reproduce is:

```text
NQ fair-price reversion
08:30–11:00 New York
One-minute candles
Break of structure
75% outward candle body
Rolling 60-minute VWAP distance >15 points
90-tick stop
270-tick target
Next candle open
Positive remaining drawdown eligibility
Ten-session evaluation

Alpha Zero       34.94%
TPT Classic      34.94%
TradeDay          6.02%

Alpha expected funding cost    $466.22
TPT expected funding cost      $554.53
```

Do not change the intended strategy to force matching historical results.

Document any differences between recovered source code, reconstructed source code and newly generated research.

Commit frequently so that another workspace interruption cannot cause the same amount of lost work.

**End of recovery document.**