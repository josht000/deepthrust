# JJ VWAP: funded-only stop and target sweep

**Investigate 90/150 as the shared bracket.** Across eight non-provisional firms and five 50-session blocks, 19/40 firm-blocks paid and 18/40 covered their evaluation fees, compared with 0/40 for 90/270 on these same block starts. Average net cash was +$56.05 per start at modeled costs, +$13.96 at $10 extra per funded round trip, and -$6.55 at $25 extra. This is a DEV result, not a forecast: there are only five distinct market blocks behind the 40 observations.

## Best bracket by payout frequency

All prices are ticks. Rates use all five starts, including any block that did not reach funding. Ties on payouts break by fee-recovery count, then average net cash, then config order. No alternate entry, position size, payout reserve or request policy was optimized in this phase. Topstep's two fixed XFA payout tracks use the same evaluation path and are reported separately.

| $50K funded plan | Funded blocks | Stop / target | Any payout | Fees recovered | Mean net / start | Mean net at +$25 |
|---|---:|---:|---:|---:|---:|---:|
| Topstep XFA Standard | 5/5 | 90 / 150 | 4/5 | 4/5 | +$453.84 | +$372.84 |
| Topstep XFA Consistency | 5/5 | 90 / 120 | 4/5 | 4/5 | +$410.73 | +$202.20 |
| DayTraders.com EOD Pro | 5/5 | 60 / 270 | 1/5 | 1/5 | +$155.00 | +$155.00 |
| The Trading Pit Futures Prime | 4/5 | 90 / 150 | 3/5 | 3/5 | +$143.52 | +$85.52 |
| FundedNext Flex | 5/5 | 120 / 150 | 2/5 | 2/5 | +$5.34 | -$35.04 |
| FTMO Futures Growth | 4/5 | 105 / 60 | 3/5 | 3/5 | +$94.01 | -$31.45 |
| AquaFunded Flex Daily Loss | 4/5 | 90 / 150 | 3/5 | 3/5 | +$108.48 | +$79.14 |
| LucidFlex DLL On | 4/5 | 90 / 150 | 3/5 | 3/5 | +$146.36 | +$119.27 |
| Alpha Futures Zero (provisional) | 5/5 | 90 / 120 | 4/5 | 3/5 | +$261.46 | +$48.43 |
| FuturesElite Prime (provisional) | 5/5 | 60 / 150 | 1/5 | 1/5 | -$27.60 | -$387.60 |
| E8 Futures Signature | 5/5 | 90 / 150 | 3/5 | 2/5 | -$119.20 | -$219.20 |

The shared bracket uses eight firms, excludes provisional Alpha and FuturesElite, and counts only Standard for Topstep. The same 90/150 bracket paid 0, 4, 7, 2 and 6 of eight firms in successive blocks. The highest raw win rate was **65.61%** at 120/60, but it paid only 11/40 firm-blocks and averaged **-$182.33** after fees. Higher trade win rate alone was not a reliable payout objective.

| 50-session block | First session | Last session | Shared 90/150 payouts | Mean net across 8 firms |
|---:|---|---|---:|---:|
| 1 | 2025-12-26 | 2026-03-06 | 0/8 | -$123.18 |
| 2 | 2026-03-09 | 2026-05-18 | 4/8 | +$122.61 |
| 3 | 2026-05-19 | 2026-07-27 | 7/8 | +$501.39 |
| 4 | 2026-07-28 | 2026-10-05 | 2/8 | -$428.60 |
| 5 | 2026-10-06 | 2026-12-14 | 6/8 | +$208.00 |

## Execution and limits

- Five consecutive, non-overlapping 50-session blocks start on the first available session. The last eight sessions, Dec. 15-24, are too short to form another block. All 250 scored sessions are DEV, with no held-out result or claim of out-of-sample improvement. Each plan has just five starts; firm results within a block share the same NQ tape. There is insufficient independent evidence to estimate real funding probabilities. Prior rolling-start payout rates are not comparable to these five fixed start dates.
- Each block starts with one NQ, the original 90/270 bracket, and the corresponding firm's original evaluation rules and fee/reset schedule. The 50-session clock starts at evaluation purchase; the 10-session reset-or-repurchase policy is unchanged. Only the post-pass tail uses the alternate bracket, with 12-44 funded sessions available in blocks that pass. End-of-block residual simulated balance does not count as cash.
- The first signal is frozen by the original 90/270 entry screen, including the 270-tick room-to-anchor gate. A closer funded target does **not** unlock earlier or additional entries. All 36 brackets preserve the same session, entry bar and price; the bracket control exactly matches the prior daily ledger. The sweep tested six stops (45, 60, 75, 90, 105, 120) against six targets (60, 90, 120, 150, 210, 270). Closer targets can bank more qualifying days but reduce win size; wider stops can avoid early exits but deepen losses.
- Funded size stays at one NQ. The [prior payout rule snapshot](../jj_funded_payout/summary.md#rule-snapshot-and-reproduction) and maximum eligible request policy are unchanged. Alpha's red-folder calendar and FuturesElite's later cap/lock remain provisional. One-minute fills, short-hold approximations and simulated approval assumptions remain. No brokerage equity or discretionary live advancement is modeled.

### Trade diagnostics (all DEV, before account overlays)

Trend, random pick, bias and skill are in NQ points, using the established JJ diagnostic. The random-pick entry uses the prior fee-only point baseline; skill % is undefined for negative adjusted skill. The control's Sharpe is above 2; so are 60/270, 90/210 and 105/270. No profit factor exceeds 2. The causal indicator tests passed and the baseline path matched the old ledger; the same sample was used for selection.

| Variant | Trend | Random pick | Skill | Bias | Skill % | Sharpe | PF | Trades | Win |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 90/270 | -1,048.00 | -37.80 | 1,278.64 | 1,252.56 | 86.21% | 2.55 | 1.53 | 189 | 34.92% |
| 90/150 | -228.75 | -37.80 | 52.76 | 880.44 | 7.49% | 1.73 | 1.30 | 189 | 43.92% |
| 90/120 | -289.75 | -37.80 | -95.01 | 776.21 | n/a | 1.09 | 1.17 | 189 | 47.09% |

[Cumulative log returns against the same-window NQ benchmark](cumulative_log_returns.svg) · [All 396 plan/bracket trials and cost sensitivity](variants_comparison.csv) · [Selected brackets and controls](selected.csv) · [Per-block outcomes](blocks.csv) · [Shared bracket rankings](common_brackets.csv) · [Input and code hashes](manifest.json).

## Reproduce

```powershell
$py = 'C:\data\envs\trading_framework\Scripts\python.exe'
& $py tools/import_jj_nq.py '<private path to full.dbn>'
cargo run --locked --release --bin jj_indicators -- --funding-path
cargo run --locked --release --bin jj_indicators -- --funded-brackets
& $py tools/jj_funded_brackets.py
```

Keep generated trade paths and the raw Databento input local.
