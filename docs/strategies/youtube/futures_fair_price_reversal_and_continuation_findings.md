# JJ Simon NQ futures fair-price reversal and continuation findings

## 0. Research Summary and Contents

[Best setups: annual performance and reinvestment](#best-setups)

- **Evaluation:** Keep one NQ at 90/270 ticks with the rolling 60-minute VWAP gap **above 15 points (60 ticks)**. Topstep No Activation Fee passed 87/249 overlapping 10-session starts at a modeled $271.90 per funded account.
- **Funded control:** Keep one NQ at 90/150 ticks. The annual Topstep replay netted $6,027.37 after evaluation costs; three of seven accounts paid twice, and all seven eventually breached.
- **Reinvestment:** $500 grew to $8,277.10 in spendable cash on the naive replay, but the portfolio peaked at three active accounts and ended at zero.
- **Trend filters:** The Kaufman efficiency-ratio veto is a candidate for fresh-data validation, not a replacement for the reversal control. It led the January comparison under the variable-cost assumption but beat the original reversal in only four of nine sensitivity scenarios.

| Evaluation and historical studies | Funded studies and cash |
|---|---|
| [1. Recovered New York VWAP candidate](#1-recovered-new-york-vwap-candidate) | [12. Funding rates and expected costs by firm](#12-funding-rates-and-expected-costs-by-firm) |
| [2. Archived full-stop eligibility momentum study](#2-archived-full-stop-eligibility-momentum-study) | [13. Funded withdrawals after fees](#13-funded-withdrawals-after-fees) |
| [3. Historical studies](#3-historical-studies) | [14. Funded brackets and second-payout tests](#14-funded-brackets-and-second-payout-tests) |
| [4. Three-window extension](#4-three-window-extension) | [15. Topstep annual repeat withdrawals](#15-topstep-annual-repeat-withdrawals) |
| [5. Earlier 09:30 evaluation benchmark](#5-earlier-0930-evaluation-benchmark) | [16. Reinvesting payouts from $500](#16-reinvesting-payouts-from-500) |
| [6. Reversion entry and trade win rate](#6-reversion-entry-and-trade-win-rate) | [17. Settlement, trend filters and continuation](#17-settlement-trend-filters-and-continuation) |
| [7. BOS criteria and trade examples](#7-bos-criteria-and-trade-examples) | [17.1. Settlement and replacement cash](#171-settlement-and-replacement-cash) |
| [8. Brackets for evaluation pass rates](#8-brackets-for-evaluation-pass-rates) | [17.2. Kaufman veto and hybrid rules](#172-kaufman-veto-and-hybrid-rules) |
| [9. Entry-time sensitivity](#9-entry-time-sensitivity) | [17.3. Cash comparison and next test](#173-cash-comparison-and-next-test) |
| [10. How the 20-session pass rate works](#10-how-the-20-session-pass-rate-works) | |
| [11. Ten-day target comparison](#11-ten-day-target-comparison) | |

**Subsections:**

- 1: [Funding costs](#11-funding-costs) / [Diagnostics](#12-research-diagnostics) / [Monthly reselection](#13-historical-monthly-reselection)
- 6: [Entry modes](#61-win-rate-by-entry-mode) / [Matched brackets](#62-comparing-identical-stops-and-targets) / [Observations](#63-key-observations)
- 7: [Short criteria](#71-short-reversion) / [Worked trade](#72-worked-short-trade-march-24-2026) / [Entry times](#73-when-bos-trades-entered) / [Win-rate caveat](#74-why-a-5569-win-rate-fell-short) / [Follow-ups](#75-follow-up-tests) / [Reproduction](#76-reproduction)
- 9: [Fill times](#91-original-first-entries-by-fill-time) / [Restricted windows](#92-replay-with-entries-restricted-to-each-window) / [Execution sensitivity](#93-execution-sensitivity-of-90135)
- 10: [Account checks](#101-account-checks-in-order) / [Unrestricted BOS](#102-unrestricted-bos-90135-with-entry-minute-targets) / [Worked attempt](#103-worked-attempt-starting-may-22-2026)
- 11: [Larger targets](#111-larger-targets-for-new-york-bos) / [Anchor timing](#112-0830-vs-0930-et-anchor-and-entry-start) / [Session results](#113-bos-only-pass-rates-across-sessions)
- 14: [Bracket sweep](#141-funded-only-bracket-sweep) / [Early repeat-payout tests](#142-why-the-early-topstep-tests-did-not-pay-twice)

## 1. Recovered New York VWAP candidate

The highest average full-year evaluation pass rate in the recovered VWAP grid comes from **BOS + a 75% outward candle body + rolling 60-minute VWAP distance strictly above 15 NQ points**, with a 90-tick stop and 270-tick target. This is a candidate for prospective testing, not an independently validated winner.

| 90/270 setup | Alpha Zero | TPT Classic | TradeDay Quick Pay | Mean | Trades | Net winners |
|---|---:|---:|---:|---:|---:|---:|
| BOS + body | 28.92% | 28.92% | 6.83% | 21.55% | 209 | 32.54% |
| BOS + body + CME VWAP >10 | 30.92% | 30.92% | 5.62% | 22.49% | 193 | 34.20% |
| BOS + body + rolling VWAP >15 | **34.94%** | **34.94%** | 6.02% | **25.30%** | 197 | 34.52% |

Anchor at the 08:30 ET open. Take the first qualifying break of a confirmed three-bar swing back toward the anchor. Search the active excursion for a positive outward body covering at least 75% of its candle range, excluding the BOS candle. Measure VWAP distance on that completed BOS candle using 60 bars including premarket; enter one NQ at the next open with adverse slippage. Require room to the anchor. Allow entry-minute exits, require one tick beyond target and fill the stop first on ties. Close by 11:00 ET.

Treat a trade as eligible whenever remaining drawdown is positive, even if its full stop exceeds the remaining cushion. Touching the account floor breaches the evaluation; the TradeDay model conservatively assumes each trade's peak precedes its trough. Count flat days toward the ten-session deadline. The VWAP candidate passed 87/249 starts for Alpha and TPT (33 by day five, 76 breaches, 86 timeouts, median six sessions) and 15/249 for TradeDay (2 by day five, 133 breaches, 101 timeouts, median seven).

### 1.1. Funding costs

| Firm | Initial fee | Breach reset | Activation | Expected acquisition cost | 200-path mean |
|---|---:|---:|---:|---:|---:|
| Alpha Zero | $169 | $149 | $0 | $466.22 | $512.695 |
| TPT Classic | $170 | $99 | $130 | $554.53 | $593.575 |

The model buys a new evaluation after a timeout, resets after a breach, and pays activation once. It treats retries as independent draws from overlapping historical outcomes. It excludes promotions, subscriptions and funded payouts.

### 1.2. Research diagnostics

| Rolling VWAP >15 (90/270) | Trades | Win rate | Profit factor | Sharpe | Net points | Trend | Random side | Bias | Residual skill | Skill % |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| First 172 sessions (historical DEV slice) | 129 | 34.11% | 1.45 | 2.19 | 859.95 | -896.75 | -25.8 | 1,702.83 | 53.87 | 6.26% |
| Last 86 sessions (reused check, not independent TEST) | 68 | 35.29% | 1.62 | 2.96 | 620.15 | -151.25 | -13.6 | 0.00 | 771.40 | 124.39% |

Net P&L is measured on the unscaled one-contract strategy, not the account after pass/breach. The inherited decomposition compares each trade with long exposure over the same fill-to-exit price path and displays a commission-only random-side baseline separately. Residual skill is net minus trend and the DEV selection-bias estimate; it can exceed 100% with negative trend. The Sharpe estimates above 2 are historical: signal calculations pass the future-data invariance test, but full-year variant selection still rules out treating the later period as out-of-sample.

### 1.3. Historical monthly reselection

Among seven pools, controls plus CME >10 led at 22.12% mean passes, compared with 21.52% for the expanded grid and 19.70% for controls. Each month selects per firm from the preceding three calendar months using only windows fully contained in the selection period. Scores use only ten-session windows fully contained in the following month (110 starts per firm across April-December). This measures a historical policy, not the future performance of the fixed rolling VWAP candidate.

[912 momentum variants](../../../results/jj_positive/comparison.csv) · [560 reconstructed indicator variants](../../../results/jj_indicators/full.csv) · [3,376 VWAP variants](../../../results/jj_vwap/full.csv) · [Monthly scores](../../../results/jj_vwap/walk_forward.csv) · [NQ benchmark figure](../../../results/jj_vwap/cumulative_log_returns.svg) · [Funding paths](../../../results/jj_vwap/funding_paths.csv)

**Reproduce:** [Offline commands and private input instructions](../../jj_eval_handoff.md#reproduce-offline). No API call or purchase is needed. Preserve the frozen candidate for a new-data test; do not retune on this year's results and call it a holdout.

## 2. Archived full-stop eligibility momentum study

Under the original eligibility rule, the plain BOS 100/200 benchmark produced 233 trades and 108 passes across 747 starts. The later 86 sessions passed 62/231 starts; the DEV-selected 75% body 90/270 strategy did not improve that archived check.

[Design](../../../results/jj_momentum/design.md) · [Firm results](../../../results/jj_momentum/firms.csv) · [Rankings](../../../results/jj_momentum/rankings.csv) · [Handoff](../../jj_eval_handoff.md)

## 3. Historical studies

The separate 09:30 opening-continuation study was negative: the DEV-selected variant passed 41/153 development starts and 0/67 later starts. That study is distinct from the funded 08:30-range breakout and retest in section 17. [Opening-continuation report](../../../results/jj_nq_open_continuation/summary.md).

[Research plan](jj_simon_plan.md) · [Source playbook](futures_fair_price_reversal_and_continuation_jj_simon.html) · [32-variant ranking](../../../results/jj_eval/databento/reversion_ranking.csv) · [Offline reproduction](../../jj_eval_handoff.md#reproduce-offline)

## 4. Three-window extension

**Sessions.** Each CME trading day starts with Asia (18:00–19:30 fixed EST the prior evening), then London (03:00–04:30 fixed EST), then New York (09:30–11:00 local ET). Fixed EST is UTC−5 year-round. During daylight saving time the first two starts are 19:00 and 04:00 on New York clocks. Each window resets fair price to its own open, takes at most one qualifying trade and closes positions by the end of minute 90. Carry equity and drawdown across windows, aggregate daily consistency and count each active date once. Stop after a pass or breach. The maximum is three trades per day for ten trading days.

The original archive contained only New York mornings. Full hours are now available. The figures below cover that window alone. Synthetic checks verified scheduling and account limits.

## 5. Earlier 09:30 evaluation benchmark

Stop on the first qualifying close of a trade. Count flat sessions toward the deadline. Retain the modeled drawdown, minimum active days and consistency rules. Each firm has 249 overlapping starts from 258 sessions. Earlier 20-session results below are historical.

The leading entry-minute model was unrestricted BOS with a 22.5-point stop and 33.75-point target (90/135 ticks). Alpha and TPT passed 22 starts each and TradeDay passed 21. The combined rate was 65/747 (8.70%). Successful attempts took 5–10 sessions, with a median of 8. Delayed targets yielded 50/747 (6.69%).

| BOS 90/135 entry time ET | Trade win rate | 10-day pass rate |
|---|---:|---:|
| 9:30–10:59 | 40.57% | 8.70% |
| 9:30–9:39 | 62.50% | 0.00% |
| 9:40–9:44 | 50.00% | 0.00% |
| 9:45–9:59 | 45.92% | 0.00% |
| 9:40–9:59 combined | 47.66% | 0.40% |
| 10:00–10:29 | 31.67% | 0.40% |
| 10:30–10:59 | 39.57% | 2.01% |

The original timing CSVs are archive artifacts; the headline results are retained here.

## 6. Reversion entry and trade win rate

**Break of structure (BOS) alone had the highest average win rate, 48.03%, and led six of eight matched comparisons.** Waiting for displacement before BOS produced the single highest win rate, 55.70%, just 0.01 percentage points ahead of BOS alone. All 32 variants lost money after modeled costs.

The study used 258 sessions of one-minute Databento NQ futures bars from December 26, 2025 through December 25, 2026. Each variant took at most one trade per session, using one NQ contract between 9:30 and 11:00 a.m. New York time. This comparison excludes prop firm rules, opening continuation and repeat reversion entries.

### 6.1. Win rate by entry mode

A win is a filled trade with positive net profit. Sessions without a trade are excluded. Each average gives equal weight to the eight stop and target combinations for that mode.

| Entry mode | Average win rate | Best win rate |
|---|---:|---:|
| BOS only | **48.03%** | 55.69% |
| Displacement → BOS | 47.16% | **55.70%** |
| Either signal, whichever comes first | 43.46% | 48.44% |
| Displacement only | 41.90% | 47.04% |

Displacement requires a reversal candle with a strictly larger body than the opposite-colored preceding candle. It must close below the preceding low for a short or above the preceding high for a long. The sequence requires displacement on an earlier candle of the same excursion. Simultaneous signals alone do not complete it.

### 6.2. Comparing identical stops and targets

Distances are in NQ ticks. Four ticks equal one index point. Bold marks the highest win rate in each row.

| Stop | Target | BOS | Displacement | Either | Displacement → BOS |
|---:|---:|---:|---:|---:|---:|
| 100 | 50 | 55.69% | 47.04% | 48.44% | **55.70%** |
| 100 | 60 | 52.16% | 45.06% | 46.88% | **52.74%** |
| 100 | 75 | **48.63%** | 42.29% | 43.75% | 47.86% |
| 100 | 80 | **47.64%** | 41.90% | 43.36% | 46.35% |
| 80 | 50 | **49.41%** | 43.08% | 44.14% | 48.95% |
| 80 | 60 | **46.27%** | 41.11% | 42.58% | 45.99% |
| 80 | 75 | **42.75%** | 37.55% | 39.45% | 40.60% |
| 80 | 80 | **41.73%** | 37.15% | 39.06% | 39.06% |

### 6.3. Key observations

- BOS led all four 80-tick stop comparisons and two of four 100-tick comparisons.
- Requiring displacement before BOS added little at the best setting. The sequence won 132 of 237 trades and BOS won 142 of 255.
- Taking whichever signal came first trailed BOS in every matched comparison.
- Every mode peaked with a 100-tick stop and 50-tick target. The larger loss per stop made that high win rate insufficient for profitability.

## 7. BOS criteria and trade examples

The 9:30 open sets fair price. The first qualifying signal determines the entry time. The simulator uses completed one-minute bars and no premarket swings.

### 7.1. Short reversion

1. Freeze the 9:30 a.m. opening price as fair price for the session.
2. Wait for a completed candle to close above fair price. The test requires no additional minimum excursion.
3. Identify the latest confirmed swing low above fair price. Its low must be strictly below the lows of both adjacent candles. Wait for the right neighbor to close.
4. Require a later candle to close strictly below that swing low. A wick through the level or a close exactly on it fails. No displacement or candle-color filter applies. The first closing break consumes the level.
5. Reject a break candle that touches fair price. Check that the modeled next-open fill still leaves at least the full fixed target distance to fair price. Skip the trade if there is too little room.
6. Sell at the next minute’s open with one tick of adverse slippage. Measure the fixed stop and target from the fill. Take no further trades that session.

For a **long reversion**, wait for a close below fair price, confirm a swing high below it, then require a later close above that high. Buy at the next open plus one tick if the target fits.

A return to fair price, including a wick touch, clears the swing and displacement history. The reset candle’s close sets the new side. Fair price remains fixed. The target may be reached before price returns to the anchor.

### 7.2. Worked short trade: March 24, 2026

Fair price was **24,254.25**. This example uses `bos_100_50`. Times label the start of each one-minute candle.

| Time (ET) | Low | Close | Interpretation |
|---|---:|---:|---|
| 9:30 | 24,227.00 | 24,263.75 | Establish fair price at the open |
| 9:31 | 24,242.75 | 24,313.00 | Cross fair price and close above it |
| 9:32 | 24,284.75 | 24,289.00 | Left neighbor |
| 9:33 | **24,272.25** | 24,286.75 | Potential swing low |
| 9:34 | 24,279.50 | 24,304.25 | Right neighbor confirms swing low |
| 9:35 | 24,257.25 | **24,272.00** | BOS confirmed one tick below the swing low |
| 9:36 | 24,237.75 | 24,248.25 | Enter short at the open with slippage |

The 9:36 open was 24,272.00. The simulated fill of **24,271.75** left 17.50 points to fair price, enough for the 12.50-point target. The stop was 24,296.75 and the target was 24,259.25. The simulator recorded a target exit at 9:37 for **+$246 net**.

The 9:36 low already crossed the target. The [execution engine](../../../src/pal/engine.rs) allows stops on the entry candle but defers target fills until a later candle, even for market orders at the open. This assumption may depress measured win rates. Its impact remains unquantified.

### 7.3. When BOS trades entered

The timing breakdown covers all 255 filled trades for `bos_100_50`. Three sessions had no entry. The earliest fill was **9:36**, the median was **9:55**, and the latest was **10:55** Eastern.

| Entry time (ET) | Trades | Wins | Win rate |
|---|---:|---:|---:|
| 9:30–9:39 | 13 | 5 | 38.46% |
| 9:40–9:44 | 31 | 19 | 61.29% |
| **9:45–9:59** | **99** | **62** | **62.63%** |
| 10:00–10:29 | 92 | 44 | 47.83% |
| 10:30–10:59 | 20 | 12 | 60.00% |
| **Total** | **255** | **142** | **55.69%** |

**9:40–9:59 stands out with 81 wins in 130 trades (62.31%).** Those trades still lost $5,015 net. This window emerged after reviewing the results. The table groups existing first entries by fill time. A strategy that ignores earlier signals and waits until 9:40 could take different trades and needs a separate test on fresh data.

### 7.4. Why a 55.69% win rate fell short

| Measure | BOS with 100-tick stop and 50-tick target |
|---|---:|
| Stop | 25 points |
| Target | 12.5 points |
| Net winner | +$246 |
| Net loser | −$509 |
| Break-even win rate | 67.42% |
| Observed win rate | 55.69% |
| Average net per trade | −$88.57 |
| Total net | −$22,585 |

### 7.5. Follow-up tests

First measure the impact of allowing entry-minute targets for market fills while retaining a stop-first assumption when both levels trade. Then compare predefined time windows, minimum excursions, three- versus five-candle swings, fair-price exits and equal stop and target distances. Test repeat entries with a three-loss lockout, simultaneous confirmation and BOS followed by displacement separately. Keep prop firm rules separate until the entry comparisons are complete.

### 7.6. Reproduction

See the [configuration](../../../configs/jj_eval.yaml), [signal logic](../../../src/strategies/jj_eval/signals.rs) and [offline reproduction commands](../../jj_eval_handoff.md#reproduce-offline). The archived version is at DeepThrust commit `f0d9539`; its trade records are not bundled here. The ranking labels the baseline as `bos_100_75`. For the timing table, filter filled `bos_100_50` rows and add `entry_minute` to 9:30 ET. The main figures include March 16 and April 10, 2026, which Databento flagged for degraded dataset quality.

## 8. Brackets for evaluation pass rates

**BOS with a 22.5-point stop and 33.75-point target (90/135 ticks)** led the tested grid in all three account models under both fill assumptions. NQ trades in 0.25-point increments. All pairs below list risk first and reward second, measured from fill before costs.

We reused Study 1's sessions and first-entry rules. The original simulator rejected targets larger than the stop. An isolated experiment allowed targets up to 1.5 times the stop. We compared the original 32 variants with four entry modes at nine stops from 5 to 25 points in 2.5-point steps and targets at 1.5 times risk. The original 32 account summaries reproduced exactly with delayed targets.

The primary measure is the fraction of 239 rolling 20-session starts reaching the evaluation target before breach. The table averages the three configured firm pass rates equally. Win rate counts positive trades before account restrictions. The original engine delays targets until after the entry minute. The alternative allows a market-open entry to hit target during that minute, still requiring a tick through target and resolving ambiguous bars stop first.

| BOS stop / target (points) | Ticks | Delayed win | Delayed pass | Entry-minute win | Entry-minute pass |
|---|---|---:|---:|---:|---:|
| 25 / 12.5 (old comparison) | 100 / 50 | 55.69% | 0.00% | 65.10% | 0.42% |
| 20 / 30 | 80 / 120 | 38.62% | 7.81% | 40.24% | 13.81% |
| **22.5 / 33.75** | **90 / 135** | **38.93%** | **12.83%** | **40.57%** | **15.48%** |
| 25 / 37.5 | 100 / 150 | 34.45% | 10.04% | 35.71% | 10.88% |

With entry-minute targets, the leading setting passed 38/239 starts each for Alpha Zero and TPT Classic and 35/239 for TradeDay Quick Pay. Median time among passes was 12 sessions for each firm. All other starts remained unresolved. The model skips trades when remaining drawdown cannot cover the stop and costs.

These are exploratory simulations. Adjacent starts share 19 sessions, the same sample was used for selection, and the configured firm rules are approximations. Passing the modeled evaluation does not establish funded activation or payout. Firm columns count passes.

## 9. Entry-time sensitivity

**Waiting for 9:40–9:59 ET improved the 90/135 BOS trade win rate from 40.57% to 47.66%, while evaluation passes fell from 15.48% to 10.46%.** The earlier 62.31% observation used the old 100/50 bracket and delayed targets.

### 9.1. Original first entries by fill time

Each cell shows wins/trades and win rate with entry-minute targets allowed. The five separate time bands partition the full session. The combined 9:40–9:59 row overlaps two bands. Column headings give stop/target in NQ ticks. The 100/50 column is the old control.

| Eastern entry | 100/50 | 80/120 | 90/135 | 100/150 |
|---|---:|---:|---:|---:|
| 9:30–10:59 | 166/255 (65.10%) | 99/246 (40.24%) | 99/244 (40.57%) | 85/238 (35.71%) |
| 9:30–9:39 | 9/13 (69.23%) | 5/8 (62.50%) | 5/8 (62.50%) | 1/5 (20.00%) |
| 9:40–9:44 | 22/31 (70.97%) | 10/19 (52.63%) | 9/18 (50.00%) | 6/17 (35.29%) |
| 9:45–9:59 | 70/99 (70.71%) | 42/91 (46.15%) | 41/85 (48.24%) | 37/80 (46.25%) |
| 10:00–10:29 | 53/92 (57.61%) | 30/98 (30.61%) | 31/100 (31.00%) | 29/100 (29.00%) |
| 10:30–10:59 | 12/20 (60.00%) | 12/30 (40.00%) | 13/33 (39.39%) | 12/36 (33.33%) |
| 9:40–9:59 | 92/130 (70.77%) | 52/110 (47.27%) | 50/103 (48.54%) | 43/97 (44.33%) |

### 9.2. Replay with entries restricted to each window

Each run tracks structure from 9:30 and takes the first eligible fill inside the specified window. A signal on the preceding minute can qualify. Earlier trades are skipped, and exits can run through 10:59. Each cell shows **trade win rate / evaluation pass rate** with trade count in parentheses. Pass rates average the three account models over 239 rolling starts each. All unrestricted results matched Study 2.

| Eastern entry | 100/50 control | 80/120 | 90/135 | 100/150 |
|---|---:|---:|---:|---:|
| 9:30–10:59 | 65.10% / 0.42% (255) | 40.24% / 13.81% (246) | 40.57% / 15.48% (244) | 35.71% / 10.88% (238) |
| 9:30–9:39 | 69.23% / 0.00% (13) | 62.50% / 0.00% (8) | 62.50% / 0.00% (8) | 20.00% / 0.00% (5) |
| 9:40–9:44 | 70.97% / 0.00% (31) | 52.63% / 0.00% (19) | 50.00% / 0.00% (18) | 35.29% / 0.00% (17) |
| 9:45–9:59 | 66.13% / 0.00% (124) | 44.23% / 2.93% (104) | 45.92% / 6.69% (98) | 43.96% / 7.11% (91) |
| 10:00–10:29 | 57.00% / 0.00% (207) | 31.52% / 0.00% (184) | 31.67% / 2.09% (180) | 32.16% / 1.67% (171) |
| 10:30–10:59 | 61.97% / 2.93% (213) | 39.79% / 7.11% (191) | 39.57% / 15.76% (187) | 39.89% / 9.21% (183) |
| 9:40–9:59 | 69.78% / 0.00% (139) | 46.49% / 7.53% (114) | 47.66% / 10.46% (107) | 44.00% / 8.79% (100) |

### 9.3. Execution sensitivity of 90/135

| Eastern entry | Entry-minute passes | Delayed passes |
|---|---:|---:|
| 9:30–10:59 | 15.48% | 12.83% |
| 9:30–9:39 | 0.00% | 0.00% |
| 9:40–9:44 | 0.00% | 0.00% |
| 9:45–9:59 | 6.69% | 5.44% |
| 10:00–10:29 | 2.09% | 2.09% |
| 10:30–10:59 | 15.76% | 10.32% |
| 9:40–9:59 | 10.46% | 9.21% |

The 10:30–10:59 replay led by 0.28 percentage points with entry-minute targets, just one additional passing start each at Alpha and TPT and none at TradeDay. Delaying targets reversed the ranking. Keep the unrestricted 90/135 rule as the benchmark. The 9:30–9:39 win rate rests on only eight trades. These overlapping starts and multiple comparisons on the same year provide exploratory evidence only.

The archived timing grid covered all 36 corrected variants and the old BOS control under both execution assumptions. Firm columns count passing starts.

## 10. How the 20-session pass rate works

For each strategy and firm, start a fresh simulated account on every session with 20 complete sessions available. Count every start once, including accounts that stop trading. With 258 sessions, there are 258 − 20 + 1 = 239 starts. The first covers sessions 1–20, the next 2–21, and the last 239–258. A pass ends that attempt immediately. Twenty sessions is the research horizon, not a verified firm deadline.

**Pass rate = passes ÷ (passes + breaches + unresolved starts).** The headline rate averages the three firm percentages equally. Trade win rate instead divides positive net trades by filled trades before account limits.

### 10.1. Account checks in order

1. Start at zero net points with a floor at −100 NQ points and a goal of +150 net points. These are one-contract equivalents of the configured account limits. Include commissions and simulated execution costs. Exclude purchase and activation fees.
2. Consider at most one eligible trade per session. For 90/135, skip when the remaining cushion is at most 22.95 points (22.5 stop + 0.25 stop slippage + 0.20 commissions). Skipped and flat days use time but do not count as traded days.
3. For intraday trailing, raise the floor using the trade’s modeled peak before checking its low. Touching or crossing the floor is a breach. Otherwise book the net exit and raise the floor to at least the new balance minus 100 points. The floor never falls or rises above zero.
4. Pass after an exit if the balance reaches 150 net points, enough days were traded and the best winning day meets the consistency rule. Otherwise continue until a breach or the end of session 20. Any remaining attempt is unresolved.

### 10.2. Unrestricted BOS 90/135 with entry-minute targets

| Model | Trailing floor | Minimum traded days | Best day as share of net gain | Pass | Breach | Unresolved | Pass rate |
|---|---|---:|---:|---:|---:|---:|---:|
| Alpha Zero | End of day | 1 | No cap | 38 | 0 | 201 | 15.90% |
| TPT Classic | End of day | 3 | ≤50% | 38 | 0 | 201 | 15.90% |
| TradeDay Quick Pay | Intraday | 5 | ≤30% | 35 | 0 | 204 | 14.64% |

The equal-weight result is 111 ÷ 717 = **15.48%**. Only 38 distinct start dates passed anywhere, with 35 passing all three models. Adjacent starts share 19 sessions. Median time to pass was 12 sessions among passes for each firm.

**Zero breaches needs context.** Once the cushion falls to 22.95 points or less, fixed sizing prevents further entries and the balance cannot recover. Replaying the end-of-day balances showed that 193 of 201 unresolved starts in each end-of-day model ended at or below this cutoff. The other eight retained room to trade. The intraday model requires separate peak tracking.

### 10.3. Worked attempt starting May 22, 2026

| Session | Date | Exit | Net NQ points | Cumulative net points |
|---:|---|---|---:|---:|
| 1 | May 22 | No trade | 0 | 0 |
| 2 | May 25 | No trade | 0 | 0 |
| 3 | May 26 | Study window close | +30.05 | 30.05 |
| 4 | May 27 | Target | +33.55 | 63.60 |
| 5 | May 28 | Target | +33.55 | 97.15 |
| 6 | May 29 | Target | +33.55 | 130.70 |
| 7 | June 1 | Target | +33.55 | 164.25 |

All three passed on session seven. Five active days qualified and the best day contributed 33.55 ÷ 164.25 = 20.43% of net gains. See the [account logic](../../../src/strategies/jj_eval/account.rs). Actual funding and payouts require separate checks.

## 11. Ten-day target comparison

Unrestricted BOS led with entry-minute targets. Four modes × nine stops × seven windows per ratio. All prior 1:1.5 rates reproduced under both fill assumptions.

| Risk/reward | 90-tick stop win / pass | Best stop / target (ticks) | Best pass |
|---|---:|---:|---:|
| 1:1.3 | 43.32% / 6.43% | 100 / 130 | 7.23% |
| 1:1.4 | 42.04% / 6.29% | 100 / 140 | 8.43% |
| 1:1.5 | 40.57% / 8.70% | 90 / 135 | 8.70% |

Keep 90/135 as the benchmark. Its lead over 100/140 was only two passes across 747 overlapping firm attempts.

### 11.1. Larger targets for New York BOS

| Risk/reward | 90-tick stop pass | Best ticks | Win | Pass | Delayed pass |
|---|---:|---:|---:|---:|---:|
| 1:1.5 | 8.70% | 90/135 | 40.57% | 8.70% | 6.69% |
| 1:1.75 | 5.76% | 100/175 | 33.48% | 8.70% | 7.50% |
| 1:2 | 8.84% | 100/200 | 31.98% | 9.77% | 8.97% |

All leaders used 9:30–10:59 ET. Half ticks rounded up (157.5 to 158). The 1:2 leader gained eight passes across 747 overlapping attempts versus 90/135.

### 11.2. 08:30 vs. 09:30 ET anchor and entry start

BOS 100/200 led both runs. One NQ, first qualifying trade only, 258 matched days, 249 overlapping 10-day starts per firm. April 3 had only 45 minutes and was excluded.

| Start | Trades | Win | Pass | Delayed pass |
|---|---:|---:|---:|---:|
| 8:30 | 233 | 36.48% | 14.46% | 13.12% |
| 9:30 | 222 | 31.98% | 9.77% | 8.97% |

85 early-run fills preceded 9:30. Both the anchor and eligibility changed. Full-year all-hours data are generated locally under `results/jj_eval/databento/global`.

### 11.3. BOS-only pass rates across sessions

Best stop/target in ticks per ratio, scanning 20–100 ticks in steps of 10. Same 198 complete overlapping starts per firm (594 total). Missing minutes exclude affected starts. New York uses 08:30–11:00 ET. Asia and London retain fixed EST windows. Combined accounts take at most one trade per window and three per day.

| Session | 1:1.5 | 1:2 |
|---|---:|---:|
| Asia | 0% | 0% |
| London | 3.54% (100/150) | 1.52% (90/180) |
| New York | 12.12% (100/150) | 16.16% (100/200) |
| Combined | 10.27% (90/135) | 12.96% (70/140) |

At identical 100/200 sizing, combined passed 9.93% versus New York 16.16%. The earlier New York 14.46% used 249 starts. Market fills at the open allow entry-minute targets one tick through, with stop priority. Four New York 100/200 targets filled on entry across 233 signals. [Archived results](../../../results/jj_eval/databento/global/bos_summary.csv). The recovered `jj_eval --databento bos-asia|bos-london|bos-ny|bos-all` modes now use positive-drawdown eligibility; the table reflects the older full-stop rule.

## 12. Funding rates and expected costs by firm

The firm replay held variant `3109` fixed: one NQ contract, 08:30–11:00 ET BOS reversion, a 75% outward-body filter, rolling 60-minute VWAP distance strictly above **15 points (60 ticks)**, and a 90/270-tick stop/target. All 197 trades regenerated from the private Databento file matched the recovered run. The replay covered all 33 rows in the firm inventory, expanded to 45 plan entries. It produced rates for 42 and cost estimates for 39; missing rules or prices were not treated as zero.

| Selected $50K evaluation plans | Funded within 10 sessions | Expected cost to first funded account |
|---|---:|---:|
| Topstep No Activation Fee | 34.94% (87/249) | $271.90 |
| Topstep Standard | 34.94% (87/249) | $289.24 |
| DayTraders.com EOD | 34.94% (87/249) | $291.21 |
| The Trading Pit Futures Prime | 28.51% (71/249) | $347.20 |
| FundedNext Futures Flex | 27.31% (68/249) | $406.27 |
| FTMO Futures Growth | 28.51% (71/249) | $406.63 |
| Alpha Futures Zero | 34.94% (87/249) | $466.22 |
| Take Profit Trader Classic | 34.94% (87/249) | $554.53 |
| TradeDay Quick Pay Intraday | 6.02% (15/249) | $2,058.40 |

Topstep matched Alpha Zero and TPT Classic on the 10-session pass rate, but its No Activation Fee plan had the lowest modeled cost. At 20 sessions, all three passed 114/239 starts (47.70%); modeled costs were $199.17 for Topstep No Activation Fee, $333.25 for Alpha Zero, and $411.67 for TPT Classic.

These are historical pass frequencies from overlapping starts on a year already used for strategy selection, not forecasts. Costs use standard prices and a fixed reset-or-repurchase policy, including applicable activation fees and excluding promotions. Funding means access to the first funded account, usually simulated, not a withdrawal. The 20-session comparison is a sensitivity check, not a common firm deadline.

[Full plan comparison and assumptions](../../../results/jj_firm_funding/summary.md) · [CSV](../../../results/jj_firm_funding/funding_comparison.csv) · [Firm inventory and reproduction commands](../../futures_prop_firms.md#table-3-jj-vwap-funding-replay)

## 13. Funded withdrawals after fees

The follow-up replayed the ten lowest-cost distinct firms for 50 sessions from initial evaluation purchase, carrying forward actual simulated fees and counting only modeled cash withdrawals. Topstep XFA Standard led the unchanged one-NQ baselines on the later slice (+$365.03 per start, 11/37 fee recoveries). Its DEV-selected Consistency policy paid nothing later. DayTraders.com EOD Pro was the strongest DEV-selected policy (+$305.81 per start, 9/37 fee recoveries); DEV kept its one-NQ baseline. All later median outcomes were negative. These are overlapping historical starts and simulated-funded rewards, not evidence of live brokerage equity.

[Full payout study, rules and reproduce commands](../../../results/jj_funded_payout/summary.md)

## 14. Funded brackets and second-payout tests

### 14.1. Funded-only bracket sweep

The one-NQ 90/270 evaluation was unchanged. Across five disjoint full-sample DEV blocks, 90/150 led the shared funded-bracket sweep at 19/40 firm-blocks paid versus 0/40 for 90/270 on the same starts. The common bracket averaged +$56.05 after fees, but -$6.55 at $25 extra cost per funded round trip. Topstep XFA Standard paid in 4/5 starts at 90/150 and averaged +$453.84 after fees. These are in-sample funded payout scenarios, not live equity or independent performance estimates.

[Full bracket sweep, block results and reproduction commands](../../../results/jj_funded_brackets/summary.md)

### 14.2. Why the early Topstep tests did not pay twice

In five starts, one NQ at 90/150 paid in four; two NQ paid in two. Leaving $900 or $1,350 after a payout, switching to five MNQ when the cushion was thin, or skipping wide premarket ranges produced no repeat payouts. Extending follow-up to 30 funded sessions resolved one early time cutoff, but that account then breached.

[Survival report and block breakdown](../../../results/jj_topstep_survival/summary.md) · [Net cash chart](../../../results/jj_topstep_survival/net_cash.svg) · [Repeat-payout chart](../../../results/jj_topstep_survival/repeat_payout.svg)

## 15. Topstep annual repeat withdrawals

On 254 available 2026 sessions, the original one-NQ funded entry and 90/150 bracket withdrew $7,167.37 and paid $1,140.00 in evaluation charges, netting $6,027.37. Three of seven funded accounts paid twice; all seven eventually breached. No retest, swing-stop or partial-exit variant passed the stressed annual cash guardrail. This is one development-year replay under fixed simulated Topstep rules, not an estimate of annual expected value.

[Annual tables, charts and reproduction commands](../../../results/jj_topstep_annual/summary.md)

![2026 Topstep cumulative external cash, with purchases, payouts and breaches marked](../../../results/jj_topstep_annual/annual_cash.svg)

## 16. Reinvesting payouts from $500

One evaluation ran at a time. Funded accounts shared the same NQ signals; payouts financed new attempts. The five-account and hypothetical 30-account targets produced identical results because neither was reached. Thirty simultaneous XFAs are not allowed at Topstep.

| Scenario, base execution | Peak active | Total funded | Active at year-end | Ending spendable cash | Pocketed |
|---|---:|---:|---:|---:|---:|
| Sequential control | 1 | 7 | 0 | $6,527.37 | $0 |
| Reinvest toward five or thirty | 3 | 11 | 0 | $8,277.10 | $0 |

Ending cash includes the initial $500; the reinvestment run added $7,777.10 after fees. No cash was pocketed under the target rule, but the ending cash was available. The bottleneck on this tape was passing evaluations before active accounts breached, not affording the next fee.

[Reinvestment report](../../../results/jj_topstep_compound/summary.md) · [Scenario table](../../../results/jj_topstep_compound/variants_comparison.csv)

![Spendable cash, active funded accounts and cash pocketed for the reinvestment replay](../../../results/jj_topstep_compound/compounding.svg)

## 17. Settlement, trend filters and continuation

### 17.1. Settlement and replacement cash

With the signal unchanged, the January ACH simulation at base execution netted **$6,724.17** when waiting for five accounts and **$4,181.92** when sweeping cash above $500 at settlement. The latter pocketed $4,656.92 but ended with only $25 for replacements. Settlement delay and fees affect spendable cash; a payout request itself cannot buy a new evaluation.

[Realism assumptions and full tables](../../../results/jj_topstep_regimes/summary.md) · [Settlement and cash chart](../../../results/jj_topstep_regimes/operations.svg)

### 17.2. Kaufman veto and hybrid rules

- **Kaufman efficiency-ratio veto (`er_25`):** Measure the signed 20-minute close-to-close move divided by the total absolute movement. If it is at least 0.25 against the proposed fade, skip the reversal and sit out. No momentum trade is taken.
- **Strict VWAP veto (`vwap_10_93`):** Skip the reversal when rolling-60 VWAP moves more than 10 points against the fade over 15 minutes and at least 14 of the last 15 closes are on the trend side of VWAP. The sit-out control takes no replacement.
- **Hybrid (`vwap_10_93+range_30_wait_10`):** Keep the original reversal on non-vetoed days. On a vetoed day, allow a later break of the first 30-minute range and a retest that holds within 10 minutes in the trend direction. The standalone continuation does not require a veto. No more than one funded trade per account per day; the evaluation stays fixed at 90/270.

[Filter and continuation parameters](../../../configs/jj_topstep_regimes.yaml) · [Paired replay CSV](../../../results/jj_topstep_regimes/paired_signals.csv)

### 17.3. Cash comparison and next test

January start; identical ACH settlement and $500 sweep rules for every row. Net cash is settled payouts minus evaluation fees, excluding internal simulated balances. Base execution includes the modeled $4 NQ round-turn fee (TopstepX publishes $3.78). The two extra-cost columns are simulated P&L haircuts, **not Topstep fees or measured slippage**. Variable stress adds $10 normally and $25 on mornings with a premarket range above 90 points; flat stress adds $25 to every funded round trip.

| Funded policy | Base net | Variable stress net | Flat stress net |
|---|---:|---:|---:|
| Original reversal | $4,181.92 | $3,637.05 | $5,222.10 |
| Kaufman veto | **$12,699.44** | **$11,809.57** | $3,929.00 |
| Strict VWAP veto, sit out | -$334.10 | -$408.35 | -$469.10 |
| Strict VWAP veto plus continuation | $8,291.86 | $5,260.79 | $2,330.43 |
| Standalone 30-minute range, 10-minute retest | $10,716.11 | $5,771.70 | $5,299.21 |

Kaufman beat the strict hybrid in all three January columns above and led the January variable-stress grid, but beat the reversal in only four of nine start/cost comparisons. The hybrid reached five active accounts in seven of nine and beat its matched sit-out control in all nine, but trailed the reversal under all three flat-stress runs. Standalone 30-minute/10-minute continuation beat the reversal in all nine cash scenarios, with only a 1.01 raw profit factor. These nine scenarios share one historical year. Freeze the original reversal as the control and validate the shortlisted signals on another year before promoting any of them.

![Net cash versus funded-account downtime for the January variable-cost scenario](../../../results/jj_topstep_regimes/strategy_grid.svg)


---------------------

## Best setups

<!-- jj-scorecard:start -->
**2022-2026 research leaders.** Combined runner earned the most trading P&L ($84,301). Combined fixed with payout-funded expansion produced the most median net cash across 11 firms ($24,946). Neither result is a forecast. All years have been examined; there is no fresh TEST.

### Fixed or runner?

Median net settled cash per firm, **fixed vs runner**, with the same $1,000 expansion budget. Sum each firm's five separate annual results before taking the median. These are not pooled accounts.

- **Reversal**: $4,275 vs -$3,227; fixed wins 11/11 firms.
- **Kaufman**: $3,645 vs -$1,625; fixed wins 11/11 firms.
- **Bull**: $6,051 vs -$583; fixed wins 10/11 firms.
- **Bear**: $10,010 vs $4,813; fixed wins 9/11 firms.
- **Breakout**: $9,017 vs $1,918; fixed wins 8/11 firms.
- **VWAP breakout**: $14,524 vs $1,355; fixed wins 9/11 firms.
- **Combined**: $24,946 vs $15,121; fixed wins 8/11 firms.
- **One-loss**: $22,574 vs $22,393; fixed wins 8/11 firms.

Fixed is the cross-firm default. The one-loss median gap is under 1%. For Topstep specifically, combined runner beat combined fixed ($57,037 vs $49,492), as did one-loss runner ($41,517 vs $38,698). For trading P&L alone runners won for bull, bear, unfiltered breakout, combined and one-loss. These choices depend on the objective and firm.

**VWAP breakout: favor fixed, not a replacement for combined fixed.** With the 15:55 cutoff, the entry filter raised five-year fixed P&L from $10,854 to $23,024 (688 vs 880 trades, PF 1.12 vs 1.04). It helped in four years, but only 2024 and 2026 were profitable. The 2026 Sharpe of 2.45 stands out: that development year contributed $19,698.50, leaving $3,325.86 over 2022-25. Filtered runners earned $21,614, below unfiltered runners ($22,089). Topstep net with expansion was $19,943 filtered fixed vs $14,918 filtered runner. Lucid and AquaFunded favored the filtered runner.

The original 11:00 cutoff reproduced 175 trades and $19,478.50 in 2026 (Sharpe 2.44). Its filtered fixed five-year total was $24,649 vs $10,874 without confirmation. This is a trading-only control; firm comparisons keep the later cutoff.

### Annual strategy results

One NQ, entries from 08:30 until before 11:00 ET. Hold until the normal exit or 15:55 ET, earlier on short days. Stops are 90 ticks. Fixed targets are 150 ticks. A runner exits at the next open after a close back through its directional rolling 60-minute VWAP band (0.5 standard deviations). No new entry while a position is open.

- **Reversal** fades an outward move after a structural break, a 75% outward body and a VWAP gap above 15 points. **Kaufman** skips reversals with outward efficiency of 0.25 or higher.
- **Bull fixed / Bull runner** buy continuation after a 10-minute rise and shallow flag. **Bear fixed / Bear runner** sell continuation after an efficient five-minute decline and flag. Both require at least 20 ticks of displacement.
- **Breakout** buys the next open after a 10-minute gain of at least 160 ticks with efficiency >= 0.40 and a confirmation close above the prior high and the close two bars earlier. **VWAP breakout** also requires that close above the 08:30 ET anchored VWAP plus 1.5 volume-weighted standard deviations. First eligible signal per day; no flag, slope or five-minute filter. The entry band is separate from the rolling runner exit.
- **Combined** takes reversals and flags sequentially. Only the flags switch exits; reversals stay fixed. **One-loss** stops the combined account for the morning after its first loss. No timed pause after wins. Longer holds can block later entries.
- Standalone reversal and Kaufman runners test the same directional band as momentum, not every possible trail. It often triggers immediately: 710/771 and 397/422 trades respectively ended on the bar after entry.

P&L is dollars after execution costs, before account rules. CAGR is the annualized change on a fresh $50,000 reference balance over each sampled date span, not return on evaluation fees. Sharpe uses daily P&L including flat sessions, annualized at 252. PF is gross winning trades divided by absolute losing trades after costs. Max DD is the largest daily closing equity decline in dollars. Fewer than 100 trades is limited evidence.

| Strategy | Year | Trades | Win % | P&L ($) | CAGR | Sharpe | PF | Max DD ($) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Bear fixed | 2022 | 118 | 44.1% | 8,524 | +17.2% | 1.29 | 1.28 | 6,528 |
| Bear fixed | 2023 | 122 | 36.1% | -3,866 | -7.8% | -0.61 | 0.89 | 8,104 |
| Bear fixed | 2024 | 83 | 37.3% | -724 | -1.4% | -0.13 | 0.97 | 9,402 |
| Bear fixed | 2025 | 89 | 38.2% | 139 | +0.3% | 0.02 | 1.01 | 6,362 |
| Bear fixed | 2026 | 114 | 47.4% | 12,769 | +26.2% | 1.96 | 1.46 | 2,753 |
| Bear runner | 2022 | 118 | 31.4% | 16,509 | +33.4% | 1.19 | 1.58 | 8,994 |
| Bear runner | 2023 | 122 | 29.5% | -8,046 | -16.3% | -1.42 | 0.67 | 13,259 |
| Bear runner | 2024 | 83 | 25.3% | -7,354 | -14.7% | -1.42 | 0.64 | 7,354 |
| Bear runner | 2025 | 89 | 29.2% | 23,379 | +46.9% | 1.29 | 2.12 | 5,854 |
| Bear runner | 2026 | 114 | 30.7% | 34,284 | +70.6% | 1.27 | 2.12 | 7,356 |
| Breakout fixed | 2022 | 184 | 36.4% | -3,681 | -7.4% | -0.46 | 0.93 | 7,373 |
| Breakout fixed | 2023 | 134 | 35.1% | -4,842 | -9.8% | -0.72 | 0.88 | 7,506 |
| Breakout fixed | 2024 | 153 | 43.1% | 9,427 | +18.9% | 1.26 | 1.24 | 3,691 |
| Breakout fixed | 2025 | 188 | 36.2% | -4,311 | -8.6% | -0.54 | 0.92 | 9,220 |
| Breakout fixed | 2026 | 221 | 43.4% | 14,260 | +29.3% | 1.59 | 1.25 | 5,848 |
| Breakout runner | 2022 | 184 | 27.2% | -9,666 | -19.5% | -0.99 | 0.81 | 10,888 |
| Breakout runner | 2023 | 134 | 31.3% | 1,533 | +3.1% | 0.16 | 1.05 | 7,875 |
| Breakout runner | 2024 | 153 | 34.0% | 4,937 | +9.9% | 0.54 | 1.13 | 7,008 |
| Breakout runner | 2025 | 188 | 28.7% | -1,191 | -2.4% | -0.12 | 0.97 | 8,199 |
| Breakout runner | 2026 | 221 | 30.3% | 26,475 | +54.5% | 1.35 | 1.44 | 9,357 |
| Bull fixed | 2022 | 84 | 42.9% | 4,217 | +8.5% | 0.77 | 1.19 | 4,174 |
| Bull fixed | 2023 | 95 | 40.0% | 2,616 | +5.3% | 0.45 | 1.10 | 4,356 |
| Bull fixed | 2024 | 109 | 32.1% | -7,442 | -14.9% | -1.25 | 0.78 | 14,451 |
| Bull fixed | 2025 | 106 | 34.9% | -4,046 | -8.1% | -0.68 | 0.87 | 6,478 |
| Bull fixed | 2026 | 114 | 46.5% | 11,564 | +23.7% | 1.78 | 1.41 | 4,527 |
| Bull runner | 2022 | 84 | 28.6% | -3,058 | -6.2% | -0.46 | 0.87 | 6,499 |
| Bull runner | 2023 | 95 | 31.6% | 391 | +0.8% | 0.06 | 1.02 | 4,923 |
| Bull runner | 2024 | 109 | 28.4% | 5,088 | +10.2% | 0.49 | 1.19 | 7,300 |
| Bull runner | 2025 | 106 | 32.1% | 7,124 | +14.3% | 0.68 | 1.28 | 4,778 |
| Bull runner | 2026 | 114 | 28.1% | 13,009 | +26.7% | 0.94 | 1.39 | 5,091 |
| Combined fixed | 2022 | 354 | 42.7% | 18,922 | +38.2% | 1.73 | 1.20 | 7,910 |
| Combined fixed | 2023 | 298 | 37.2% | -3,281 | -6.6% | -0.31 | 0.96 | 13,134 |
| Combined fixed | 2024 | 316 | 35.1% | -10,829 | -21.7% | -1.06 | 0.88 | 17,745 |
| Combined fixed | 2025 | 337 | 35.9% | -8,804 | -17.7% | -0.86 | 0.91 | 12,906 |
| Combined fixed | 2026 | 414 | 45.2% | 35,400 | +72.9% | 2.79 | 1.34 | 11,171 |
| Combined runner | 2022 | 331 | 35.0% | 19,934 | +40.3% | 1.20 | 1.23 | 8,981 |
| Combined runner | 2023 | 291 | 31.3% | -10,175 | -20.6% | -0.98 | 0.85 | 17,567 |
| Combined runner | 2024 | 301 | 30.2% | -5,278 | -10.6% | -0.41 | 0.93 | 11,984 |
| Combined runner | 2025 | 308 | 32.1% | 25,256 | +50.7% | 1.17 | 1.31 | 10,376 |
| Combined runner | 2026 | 372 | 34.4% | 54,564 | +112.7% | 1.75 | 1.53 | 8,100 |
| Kaufman fixed | 2022 | 88 | 42.0% | 4,212 | +8.5% | 0.75 | 1.18 | 5,505 |
| Kaufman fixed | 2023 | 57 | 35.1% | -2,050 | -4.1% | -0.47 | 0.88 | 5,726 |
| Kaufman fixed | 2024 | 74 | 39.2% | 995 | +2.0% | 0.19 | 1.05 | 4,013 |
| Kaufman fixed | 2025 | 89 | 39.3% | 1,344 | +2.7% | 0.24 | 1.05 | 4,129 |
| Kaufman fixed | 2026 | 114 | 43.9% | 7,949 | +16.3% | 1.23 | 1.27 | 4,814 |
| Kaufman runner | 2022 | 88 | 61.4% | 2,942 | +5.9% | 1.31 | 1.44 | 1,478 |
| Kaufman runner | 2023 | 57 | 43.9% | -1,035 | -2.1% | -1.02 | 0.70 | 1,421 |
| Kaufman runner | 2024 | 74 | 48.6% | 115 | +0.2% | 0.06 | 1.02 | 1,362 |
| Kaufman runner | 2025 | 89 | 47.2% | 1,209 | +2.4% | 0.56 | 1.18 | 1,400 |
| Kaufman runner | 2026 | 114 | 56.1% | 1,924 | +3.9% | 0.57 | 1.14 | 3,384 |
| One-loss fixed | 2022 | 266 | 43.2% | 15,915 | +32.2% | 1.64 | 1.23 | 6,533 |
| One-loss fixed | 2023 | 241 | 39.4% | 3,589 | +7.3% | 0.38 | 1.05 | 7,904 |
| One-loss fixed | 2024 | 237 | 35.4% | -7,211 | -14.4% | -0.80 | 0.90 | 16,586 |
| One-loss fixed | 2025 | 260 | 34.2% | -12,038 | -24.1% | -1.35 | 0.85 | 13,646 |
| One-loss fixed | 2026 | 321 | 48.0% | 38,302 | +78.9% | 3.41 | 1.50 | 6,589 |
| One-loss runner | 2022 | 239 | 35.1% | 20,512 | +41.5% | 1.33 | 1.34 | 7,799 |
| One-loss runner | 2023 | 226 | 33.2% | -5,364 | -10.8% | -0.60 | 0.89 | 13,755 |
| One-loss runner | 2024 | 217 | 28.6% | -8,775 | -17.6% | -0.95 | 0.84 | 12,224 |
| One-loss runner | 2025 | 228 | 31.1% | 4,633 | +9.3% | 0.42 | 1.08 | 7,324 |
| One-loss runner | 2026 | 265 | 35.8% | 53,438 | +110.4% | 1.83 | 1.77 | 6,902 |
| Reversal fixed | 2022 | 173 | 37.6% | -1,044 | -2.1% | -0.13 | 0.98 | 8,706 |
| Reversal fixed | 2023 | 107 | 36.4% | -2,094 | -4.2% | -0.35 | 0.93 | 6,174 |
| Reversal fixed | 2024 | 140 | 35.7% | -3,979 | -8.0% | -0.57 | 0.90 | 8,755 |
| Reversal fixed | 2025 | 154 | 37.0% | -1,967 | -3.9% | -0.27 | 0.96 | 7,489 |
| Reversal fixed | 2026 | 197 | 43.7% | 13,250 | +27.2% | 1.57 | 1.26 | 7,164 |
| Reversal runner | 2022 | 173 | 52.6% | 606 | +1.2% | 0.21 | 1.04 | 2,198 |
| Reversal runner | 2023 | 107 | 43.0% | -2,759 | -5.6% | -1.90 | 0.62 | 3,021 |
| Reversal runner | 2024 | 140 | 42.1% | -669 | -1.3% | -0.23 | 0.95 | 1,882 |
| Reversal runner | 2025 | 154 | 44.2% | -852 | -1.7% | -0.27 | 0.94 | 3,700 |
| Reversal runner | 2026 | 197 | 50.8% | -1,710 | -3.5% | -0.37 | 0.94 | 6,980 |
| VWAP breakout fixed | 2022 | 151 | 37.7% | -591 | -1.2% | -0.08 | 0.99 | 7,904 |
| VWAP breakout fixed | 2023 | 100 | 37.0% | -1,293 | -2.6% | -0.22 | 0.96 | 5,212 |
| VWAP breakout fixed | 2024 | 119 | 42.9% | 6,950 | +13.9% | 1.05 | 1.22 | 4,637 |
| VWAP breakout fixed | 2025 | 143 | 37.1% | -1,741 | -3.5% | -0.25 | 0.96 | 9,286 |
| VWAP breakout fixed | 2026 | 175 | 47.4% | 19,698 | +40.5% | 2.45 | 1.47 | 4,472 |
| VWAP breakout runner | 2022 | 151 | 25.8% | -8,636 | -17.4% | -0.89 | 0.82 | 11,353 |
| VWAP breakout runner | 2023 | 100 | 33.0% | 3,952 | +8.0% | 0.45 | 1.15 | 6,243 |
| VWAP breakout runner | 2024 | 119 | 35.3% | 2,975 | +6.0% | 0.36 | 1.09 | 10,145 |
| VWAP breakout runner | 2025 | 143 | 28.0% | -286 | -0.6% | -0.03 | 0.99 | 12,071 |
| VWAP breakout runner | 2026 | 175 | 27.4% | 23,609 | +48.5% | 1.26 | 1.44 | 9,345 |

Combined fixed and one-loss fixed exceeded 2 Sharpe in 2026; the bear runner exceeded 2 PF in 2025 and 2026. These unusually strong years do not establish repeatability. Combined fixed lost trading money in 2023, 2024 and 2025.

### Five firms with the highest net cash from funded-account growth

**Same rule for every firm, not a pooled portfolio.** Start each year with $1,000. Evaluate with the original 90/270 reversal and 11:00 close. Trade combined fixed when funded. Once settled cash reaches $2,000 while funded, reserve $1,000 for the first account and transfer $1,000 once to a separate evaluation budget. Both budgets pay their own replacements and trade the same signals when funded. No third account, borrowing or reuse of pending payouts.

Compared 16 setups with no expansion, $500 expansion and $1,000 expansion. Select the growth rule by median five-year net cash across all 11 firms, including failed expansions. Rank firms that reached two funded accounts by total net cash under that common rule. Dollar columns show settled cash after fees except the separate fees column. Solo is the same setup without expansion. Growth years and sessions count simultaneous funded accounts, not evaluations or replacements.

| Firm | 2022 | 2023 | 2024 | 2025 | 2026 | Net total | Solo total | Fees | Growth years | Sessions with two |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Topstep XFA Standard | 7,611 | -712 | -950 | 221 | 43,322 | **49,492** | 24,874 | 7,790 | 2/5 | 168 |
| The Trading Pit Futures Prime | 13,119 | -895 | -990 | -656 | 30,116 | **40,694** | 23,904 | 8,415 | 2/5 | 171 |
| FTMO Futures Growth | 17,755 | -952 | -922 | 24 | 21,592 | **37,497** | 23,826 | 7,882 | 2/5 | 191 |
| AquaFunded Flex Daily Loss | 10,273 | -553 | -889 | -542 | 26,798 | **35,087** | 22,280 | 9,906 | 2/5 | 116 |
| LucidFlex DLL On | 9,425 | -565 | -899 | -305 | 27,412 | **35,068** | 22,291 | 9,375 | 2/5 | 109 |

**The five leaders each grew to two funded accounts in only two years.** All five lost cash in 2023 and 2024. Topstep earned $43,322 of its $49,492 net in 2026. Totals sum independent annual starts, not continuous compounding. Assumed four business days and $30 per transfer; no credit for residual account profits. Modern rules are applied retrospectively. Verify simultaneous account, copy-trading, news and live-transition restrictions before relying on these scenarios.

Refresh from the momentum research worktree with `python tools/jj_best_setups.py --replay`. Omit `--replay` to render saved results. Annual partition diagnostics, breakout_trades.csv, breakout_1100.csv, exit_pairs.csv and all 2,640 firm scenarios are under `results/jj_simon_futures/jj_best_setups/` there.
<!-- jj-scorecard:end -->
