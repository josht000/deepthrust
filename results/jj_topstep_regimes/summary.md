# Topstep: payout timing, trend vetoes and continuation

**Investigate the 30-minute continuation; do not promote a strategy from this tape.** A 30-minute breakout with up to 10 minutes for a retest beat the reversal-only cash result in all nine paired start/cost scenarios. But its raw profit factor was only 1.01. A selective hybrid reached five active XFAs in seven of nine scenarios and beat its own sit-out control in all nine; it lost to plain reversal under every flat-$25 scenario. The start dates overlap and do not constitute independent evidence.

[Cash policy chart](operations.svg) | [Strategy cash vs. downtime](strategy_grid.svg) | [Signal/benchmark chart](cumulative_log_returns.svg) | [All 567 scenarios](variants_comparison.csv) | [Paired signal effects](paired_signals.csv). The full `cash_events.csv` ledger is generated locally by the reproduction command.

## 1. Cash mechanics, signal unchanged

January 2 start, $500 initial cash; volatile-fill stress adds $10 per funded round trip normally and $25 when the preceding 30-bar premarket range exceeds 90 NQ points. Net cash is pocketed plus ending spendable cash minus the initial $500; it excludes unsettled payouts and all internal account balances.

| Payout / cash policy | Peak active | Repeat-paying accounts | No-active sessions | Net cash | Pocketed | Ending cash |
|---|---:|---:|---:|---:|---:|---:|
| Naive, wait for five | 3 | 3 | 105 | $7,009.85 | $0 | $7,509.85 |
| Aeropay, wait | 3 | 3 | 104 | $6,213.80 | $0 | $6,713.80 |
| ACH, wait | 3 | 3 | 104 | $5,913.80 | $0 | $6,413.80 |
| Wire, wait | 3 | 3 | 107 | $6,008.80 | $0 | $6,508.80 |
| ACH, sweep above $500 on receipt | 2 | 2 | 147 | $3,637.05 | $4,112.05 | $25.00 |

The last policy keeps $500 **only at a payout receipt**, if enough cash exists; later evaluation fees may spend it. It was blocked from buying for 85 sessions and canceled one evaluation for lack of cash in this run. Wait-until-five did not pay out personally, but left more cash to fund replacements. Early cash extraction is a trade-off, not free money.

## 2-3. Funded signals with identical ACH and reserve rules

January 2 start. The hybrid and its sit-out parent use rolling-60 VWAP moving **more than 10 points** in the direction against the fade over 15 minutes, with at least 93% of the last 15 closes on that same side of VWAP. Continuation entries in the hybrid must occur after the skipped reversal's decision, in the opposing direction, and only on its vetoed days. All evaluated strategies use at most one funded trade per day.

| Funded path | Net, base | Net, volatile | Net, flat +$25 | Peak active, volatile | Ending active, volatile | Repeat-paying, volatile | Zero-active sessions, volatile |
|---|---:|---:|---:|---:|---:|---:|---:|
| Original reversal | $4,181.92 | $3,637.05 | $5,222.10 | 2 | 0 | 2 | 147 |
| ER 0.25 veto | $12,699.44 | $11,809.57 | $3,929.00 | 4 | 0 | 4 | 61 |
| Strict VWAP veto, sit out | -$334.10 | -$408.35 | -$469.10 | 4 | 3 | 0 | 10 |
| Strict VWAP veto + 30m/10m continuation | $8,291.86 | $5,260.79 | $2,330.43 | 5 | 3 | 1 | 5 |
| Standalone 30m/5m continuation | $13,020.57 | $7,270.94 | $2,120.62 | 2 | 0 | 2 | 75 |
| Standalone 30m/10m continuation | $10,716.11 | $5,771.70 | $5,299.21 | 2 | 1 | 3 | 85 |

The strict hybrid's paired improvement over sitting out ranged from **$2,750.25 to $8,625.96**. The sit-out path simply kept accounts open without producing much usable cash. The ER veto was the strongest highlighted January volatile outcome, but beat the unchanged reversal in only **4/9** scenarios. Standalone 30m/10m beat the reversal by **$77.11 to $6,629.19** without scaling to five, and all four continuation control variants share the same underlying year. The 60-minute ranges were below reversal in the primary volatile scenario. Changing costs can change breach and retry timing; a larger cash total at higher costs does not imply better fills are harmful.

## Design and diagnostics

- Fixed evaluation: one NQ, original 90/270 signal and rules. Funded trades use one NQ, 90/150, unchanged documented Topstep Standard payout gates. One evaluation at a time; no more than five active XFAs; max five no-DLL purchases per month (current snapshot applied as a scenario across the historical year). The existing credit and 30-calendar-day billing rules remain. The realistic runners apply a 30-calendar-day inactivity cutoff; workload, live call-ups, compliance holds, copier disconnections, taxes and payout denials are not modeled.
- [Topstep payout policy](https://help.topstep.com/en/articles/8284233-topstep-payout-policy), [price and reset schedule](https://help.topstep.com/en/articles/14289835-topstep-pricing-and-payment-questions), [XFA rules](https://help.topstep.com/en/articles/8284215-express-funded-account-parameters). Use representative approval-plus-transfer assumptions of 2, 4 and 9 US business days and fees of $0/$30/$30, not promises or user eligibility assumptions. Internal funds are deducted at request; money is available to buy evaluations only on settlement. US federal holidays proxy bank holidays. If a funded account breaches while a payout is in transit, it is assumed to settle normally, absent a conduct violation.
- Nine directional VWAP vetoes (three slopes by three persistence thresholds), three signed Kaufman efficiency-ratio vetoes (20 completed bars), and three EMA alignment vetoes (9 versus 21 with price beyond fast EMA). See [TradingView's KAMA/ER definition](https://www.tradingview.com/support/solutions/43000773012-kaufman-s-adaptive-moving-average-kama/). These use transparent formulas rather than a borrowed Pine script or a claim of TradingView parity. No same-day future bars enter a veto; early signals with less than 20 minutes of history are kept.
- Four standalone continuation paths use the first 30 or 60 completed minutes from 08:30 ET, enter on the next bar after a breakout and successful retest within 5 or 10 bars, and require signed rolling VWAP slope at both breakout and retest. Hybrids pair all nine VWAP vetoes with all four continuation paths. 56 funded variants including control, seven operation policies, three start dates and three cost assumptions. All are from the reused 2026 DEV tape through December 24; cash settles through December 31. No TEST or valid independent annual folds.
- [Full DEV diagnostics](partition.csv) include trend, random-pick reference, skill, selection bias, Sharpe, profit factor, count and win rate. Original reversal: Sharpe 1.53, PF 1.25, 197 trades, 43.15% wins. Standalone 30m/10m: Sharpe 0.08, PF 1.01, 198 trades, 38.38% wins. Strict hybrid: Sharpe 1.71, PF 1.67, only 50 trades. One veto exceeded PF 2 (10-point VWAP/80% persistence: 2.13), but had 20 trades, insufficient evidence. None had Sharpe above 2. The original funded path matches the prior annual ledger and the trend-input mutation test passed.

## Reproduce

After generating the private baseline paths from the [annual study](../jj_topstep_annual/summary.md#reproduce):

```powershell
cargo run --locked --release --bin jj_indicators -- --topstep-regimes
& 'C:\data\envs\trading_framework\Scripts\python.exe' tools/jj_topstep_regimes.py
```

Do not publish raw input or `daily_paths.csv`. [Input hashes](manifest.json).
