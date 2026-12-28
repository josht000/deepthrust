# JJ Simon NQ open continuation: first historical study

**Verdict: do not promote.** The DEV-selected `hours12_body` had no 20-session passes in the later partition and lost $10,636 before account rules. The baseline passed 5/67 starts and lost $9,582. The first-candle control passed 14/67 but also lost money ungated.

| Variant | DEV 20-day passes | Historical TEST 20-day passes | DEV net / max DD | TEST net / max DD |
|---|---:|---:|---:|---:|
| Baseline | 20/153 (13.07%) | 5/67 (7.46%) | $2,589 / 16.09% | -$9,582 / 19.16% |
| DEV selection: `hours12_body` | 41/153 (26.80%) | 0/67 | $6,449 / 19.37% | -$10,636 / 21.27% |
| First-candle control (not eligible for selection) | 32/153 (20.92%) | 14/67 (20.90%) | -$7,905 / 59.42% | -$2,793 / 21.20% |

| Variant / slice | Trades | Win % | PF | Sharpe | Trend $ | Matched random side $ | Bias $ | Residual skill $ | Skill % |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Baseline DEV | 44 | 43.18 | 1.10 | 0.38 | -2,535 | 2,551.50 | 17,139 | Insufficient evidence | — |
| Baseline TEST | 22 | 22.73 | 0.44 | -3.10 | 510 | -2,104.50 | 0 | Insufficient evidence | — |
| Frozen DEV | 56 | 44.64 | 1.21 | 0.83 | -4,545 | 2,669.00 | 19,743 | Insufficient evidence | — |
| Frozen TEST | 18 | 16.67 | 0.30 | -3.96 | 520 | -3,058.50 | 0 | Insufficient evidence | — |
| Control DEV | 171 | 38.60 | 0.93 | -0.60 | -5,065 | 8,910.00 | 33,368 | -36,208 | — |
| Control TEST | 85 | 38.82 | 0.95 | -0.42 | -5,935 | -2,723.00 | 0 | 3,142 (DECAYED sign reversal) | — |

The control's residual flips from negative to positive but remains net-negative and trails its TEST matched random side by $70. Trend is a same-size long over the realized entry-to-exit price path. Random side averages separately executed long and short P&L at the same signal time, size and bracket distances. Residual skill is net minus trend and the DEV multiple-trial bias estimate. Suppress residual skill below 100 DEV / 30 TEST trades, and skill percentage when net or residual is not positive.

## Protocol

- Private continuous NQ Databento snapshot; 172 DEV sessions (2025-12-26–2026-08-26) and 86 historical TEST sessions (2026-08-27–2026-12-24). April 3 had no 09:30 bar. No synthetic fills or PAL sealed reads. The later dates were used by earlier JJ research, so this is not a fresh holdout.
- Baseline: use the inverse of the 03:30-open to 09:29-close move and require a strict closing breakout of the previous five-minute range at 09:31. Trade at the 09:31 open after slippage. Use 25/38-point brackets and two NQ on a range of 25 points or less; otherwise 50/76 and one NQ. Flatten on the 10:59 close. The 12-hour overlay uses the preceding evening's 21:30 ET open; swing overlays use the latest unbroken strict three-bar pivot in the same CME session.
- Freeze one of 31 registered policies by mean 20-session pass rate across five chronological DEV blocks, then full DEV rate, median days, baseline preference and name. There is no model fitting and no cross-boundary evaluation. Baseline fold rates were 0%, 0%, 6.67%, 20%, 0% (mean 5.33%); `hours12_body` had 0%, 37.50%, 6.67%, 53.33%, 40% (mean 27.50%). TEST was opened for baseline, frozen variant and control only.
- Account replay is illustrative: target +$3,000, static floor -$2,000, and reject entries when modeled normal stop cost reaches remaining headroom. All reported 20-session attempts either passed or timed out; zero observed breaches under this guard does not imply low trade risk. Window starts overlap. The 5-, 10- and 20-session tables use their own complete-start cohorts.
- Baseline's wide group supplied 44/44 DEV and 21/22 TEST trades, so narrow-range results are not informative. TEST stayed net-negative under the 1/2/4-tick cost stress for all three reported policies. Daily P&L block intervals, filter counts, R, excursion and holding diagnostics are in the generated tables. The cumulative log figure uses the same-window unlevered NQ benchmark and $50,000 strategy equity, not QQQ.

[Reproduce](../../docs/strategies/youtube/jj_simon_plan.md#1-session-open-continuation) · [DEV leaderboard](variants_comparison.csv) · [TEST diagnostics](test_partition.csv) · [Benchmark chart](cumulative_log_returns.svg)
