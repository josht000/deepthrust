# Topstep XFA: calendar-year repeat payouts

**Keep the original funded structure as the research control.** Across the available 2026 tape (254 sessions, January 2 through December 24), it withdrew **$7,167.37** and paid **$1,140.00** in evaluation charges, for **+$6,027.37** net. Three of seven funded accounts paid twice, generating $3,318.97 in second payouts. All seven ultimately breached. None of the conservative alternatives matched the control's annual net cash under stressed costs.

[Annual cash path](annual_cash.svg) | [Full grid chart](grid.svg) | [Per-account results](accounts.csv) | [Cash events](cash_events.csv)

## Annual comparison

Each family changes one part of the funded structure. The partial-exit comparison uses the 10-MNQ full-exit control to isolate the exit change from micro commissions. The table shows the top-ranked trial from each family; see the [full grid](variants_comparison.csv) and [ranking](ranking.csv) for all 16 trials.

| Funded policy | Funded | Breached before / after first payout | Total payouts | Accounts paying twice or more, base / stress | Repeat cash, base | Eval fees, base | Annual net, base | Annual net, +$25/trade |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Original: 1 NQ, 90/150 | 7 | 2 / 5 | 8 | 3 / 3 | $3,318.97 | $1,140 | +$6,027.37 | +$6,630.37 |
| 10 MNQ, full exit | 7 | 2 / 5 | 8 | 3 / 2 | $3,106.12 | $1,140 | +$5,581.87 | +$4,782.06 |
| Retest within 3 bars, exact touch | 4 | 2 / 2 | 3 | 1 / 0 | $555.52 | $1,045 | +$595.47 | -$196.30 |
| Swing stop: max 90 ticks, 6-tick buffer | 2 | 0 / 1 | 1 | 0 / 0 | $0 | $190 | +$521.00 | +$218.50 |
| Partial: 4 MNQ at 100 ticks, 6 runners | 8 | 2 / 5 | 7 | 1 / 1 | $2,391.75 | $1,235 | +$3,713.20 | +$2,979.26 |

The control bought eight evaluations, paid for three resets and one renewal, and ended in evaluation. Its peak-to-trough drawdown in realized external cash was $475, not the drawdown inside any one trading account. Higher simulated costs moved breach and re-entry dates, so the stressed control had a different sequence of accounts and trades. The higher realized stressed total does **not** mean higher costs improve profitability.

### What each change did

- **Retest:** Wait 3, 6 or 10 completed minutes for price to revisit the broken pivot (0 or 4 ticks of tolerance) and close on the breakout side. Enter next open; cancel if the anchor trades before confirmation or if the funded target no longer fits. No replacement signal. All six raw retest paths had profit factor below 1; the top-ranked one made one repeat payout at base costs and none under stress.
- **Swing stop:** Keep the original entry and target. Set the stop beyond the most recent confirmed one-bar adverse swing in the preceding 20 bars, with a 2- or 6-tick buffer. Skip if the required stop exceeds 60 or 90 ticks ($300 or $450 nominal risk before costs). This isolates structural stop placement from the retest entry. The top-ranked swing variant only had 14 eligible trades on the entire signal path. Its last funded account remained open, but it never produced repeat cash.
- **Partial exit:** Keep the original entry and 90-tick initial stop on 10 MNQ; exit 4 or 6 micros at 75 or 100 ticks. The rest aim for 150 ticks, with a stop at the entry price active from the next minute after taking the partial. Stop wins ambiguous same-minute stop/target ties; the runner can reach its target on the first-target bar if the original stop was not hit. Gap fills and replaced-stop slippage can still lose money. NQ prices proxy MNQ fills; modeled micro commissions are $15 per 10-lot round trip vs $4 for one NQ. Full-path win rate rose from 43.15% to 47.72% in the best partial trial, but repeat cash and annual net fell.

## Replay assumptions

- One account at a time. The one-NQ 90/270 evaluation signal and existing Topstep No Activation Fee rule snapshot were unchanged. The prior artificial 10-session attempt cutoff is removed. A new evaluation starts no earlier than the session after funded breach. No funded reactivation or concurrent copies. The **$2,500 gross-fee budget** was fixed before the run and was non-binding.
- The carried-forward $95 purchase/reset price is a study assumption, not a checkout quote. Rebills occur every 30 calendar days and bank a reset credit; resets move the next rebill 30 days from reset. Apply an available credit first or pay for a reset at the next session after evaluation breach. Stop at budget exhaustion. [Topstep billing](https://help.topstep.com/en/articles/8284121-trading-combine-subscriptions) and [reset rules](https://help.topstep.com/en/articles/8284128-what-is-a-reset).
- After funding, assume next-session activation, simulated approval of the maximum eligible Standard request and the same five $150 qualifying days, 50% balance rule, $2,000 gross request cap and 90% split as the previous studies. No arbitrary funded cutoff, live call-up, tax, or cash credit for an open simulated balance. Trading ends at the last available full strategy session, December 24; billing is modeled through December 31. No trading data are invented for the missing calendar tail.
- The exhaustive grid tests all configured variants at base and +$25 funded NQ-equivalent round-trip costs. Rank first by passing the stressed cash guardrail (at least baseline), then by base repeat-account count, stressed repeat-account count, stressed net and base net. This is one development year, not annual EV. There is no held-out test or enough data for independent annual walk-forward folds. Freeze the control for a separate-year validation rather than tuning the losers further on this tape.

### DEV signal diagnostics before account rules

See [partition.csv](partition.csv) for all variants and [cumulative log returns](cumulative_log_returns.svg) against the same-window NQ benchmark. These are signal diagnostics, not payout Sharpe ratios. Trend, random pick, skill and bias are in NQ points; skill is withheld for insufficient trade counts.

| Policy | Trend | Random pick | Skill | Bias | Skill % | Sharpe | PF | Trades | Win |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Original | -228.75 | -39.40 | 118.20 | 751.90 | 18.43% | 1.53 | 1.25 | 197 | 43.15% |
| 10 MNQ full exit | -228.75 | -39.40 | 10.16 | 751.59 | 1.91% | 1.27 | 1.21 | 197 | 43.15% |
| Retest 3/0 | -294.50 | -18.20 | n/a | 492.53 | n/a | -0.80 | 0.84 | 91 | 34.07% |
| Swing 90/6 | 16.50 | -2.80 | n/a | 188.76 | n/a | 0.01 | 1.01 | 14 | 35.71% |
| Partial 4/100 | -157.05 | -39.40 | -356.95 | 654.90 | n/a | 0.39 | 1.06 | 197 | 47.72% |

## Reproduce

```powershell
$py = 'C:\data\envs\trading_framework\Scripts\python.exe'
& $py tools/import_jj_nq.py '<private path to full.dbn>'
cargo run --locked --release --bin jj_indicators -- --funding-path
cargo run --locked --release --bin jj_indicators -- --topstep-annual
& $py tools/jj_topstep_annual.py
```

[Grid config](../../configs/jj_topstep_annual.yaml) | [Input hashes](manifest.json). Keep the raw data and generated daily paths local.
