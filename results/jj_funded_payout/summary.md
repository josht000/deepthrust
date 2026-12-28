# JJ VWAP: cash withdrawals from $50K funded accounts

**Investigate, not deploy.** DayTraders.com EOD Pro was the strongest DEV-selected policy in the later historical check: **9/37 starts recovered their fees**, averaging **+$305.81** per start. Topstep XFA Standard had the strongest unchanged baseline: **11/37** recovered their fees, averaging **+$365.03**, but its DEV-selected XFA Consistency policy paid nothing later. The median later start lost money for every firm and policy shown. Neither result establishes repeatable live-account income.

## Results

The rows are the ten distinct firms with the lowest modeled 10-session acquisition costs in the [prior study](../jj_firm_funding/summary.md). All funded paths start with zero accumulated profit. Dollar amounts are per initial evaluation start, including unsuccessful evaluations and funded accounts that never pay. The payout column counts starts with at least one modeled cash payout, not total requests; here every start with a payout also exceeded its acquisition fees.

| $50K plan | Prior cost to fund | Baseline later: paid / 37 | Baseline later: mean net | DEV-selected funded policy | Selected DEV mean net | Selected later: paid / 37 | Selected later: mean net | Selected later: +$25 cost stress |
|---|---:|---:|---:|---|---:|---:|---:|---:|
| Topstep XFA | $271.90 | 11 | +$365.03 | Consistency, risk-size 40% / keep $900 | +$1,071.59 | 0 | -$166.89 | -$166.89 |
| DayTraders.com EOD Pro | $291.21 | 9 | +$305.81 | Baseline | +$384.43 | 9 | +$305.81 | +$305.81 |
| The Trading Pit Futures Prime | $347.20 | 9 | +$188.85 | Risk-size 40% / keep $900 | +$473.74 | 9 | +$21.60 | -$93.45 |
| FundedNext Flex | $406.27 | 0 | -$228.12 | Five MNQ equivalents | +$340.66 | 13 | +$39.52 | +$6.30 |
| FTMO Futures Growth | $406.63 | 9 | +$201.54 | Risk-size 40% / keep $900 | +$600.59 | 0 | -$233.68 | -$233.68 |
| AquaFunded Flex Daily Loss | $445.39 | 9 | +$181.21 | Risk-size 40% / keep $900 | +$486.86 | 9 | -$6.95 | -$254.00 |
| LucidFlex DLL On | $450.41 | 9 | +$178.35 | Risk-size 40% / keep $900 | +$483.46 | 9 | -$9.81 | -$256.86 |
| Alpha Futures Zero (provisional) | $466.22 | 11 | +$185.00 | Risk-size 20% | +$421.61 | 0 | -$289.32 | -$289.32 |
| FuturesElite Prime (provisional) | $467.25 | 0 | -$310.89 | Five MNQ equivalents | +$45.28 | 0 | -$310.89 | -$310.89 |
| E8 Futures Signature | $486.55 | 11 | -$1.35 | Risk-size 20% | +$67.91 | 0 | -$298.65 | -$298.65 |

- DayTraders: 24.3% recovered fees; mean cash $486.49, mean fees $180.68, median net -$205. The median first payout among payers took 36 **funded** sessions. No modeled path made a second withdrawal later. The cost stress left the same paths at the $2,000 request cap.
- Topstep Standard: 29.7% recovered fees; mean cash $531.92, mean fees $166.89, median net -$95. There was one payout per payer; 36/37 funded paths closed on the loss rule at standard costs. At +$25 per NQ-equivalent round trip, average net was +$328.24. Standard is a preregistered control, not a new winner selected for deployment.
- FundedNext: the highest fee-recovery rate among DEV-selected policies (13/37, 35.1%), but only +$6.30 average net under the higher cost stress. Its 50-session acquisition-and-payout median was -$141.99.
- Seven of ten DEV selections had negative later mean net. The Trading Pit's small positive result disappeared under higher execution costs. No later path reached a modeled sim payout-count limit; the run cannot validate repeated withdrawals near those caps.

## Design and evidence

- Frozen signal `3109`: one entry per session, 08:30-11:00 ET BOS reversion, 75% outward-body filter, rolling-60-minute VWAP deviation above 15 points (60 ticks), 90/270-tick bracket. The baseline funds and trades one NQ and requests the largest permitted payout when eligible. Funded overlays change only size and cash left above the loss floor. Risk-sizing uses the pre-trade cushion and bracket loss, never today's realized excursion.
- Each cohort starts with a paid evaluation and lasts 50 sessions total. The inherited 10-session evaluation reset-or-repurchase rule runs forward until first pass or insufficient time for another full attempt. The funded account starts on the next session and ends at failure, the documented sim request limit, or the cohort end. No funded resets, replacement funded accounts, or terminal cash-out. Actual simulated entry fees and resets are debited; the old expected-cost number ranks the roster but is not subtracted again.
- All 121 plan/policy combinations (11 paths including two Topstep XFA paths, each with 11 policies) were scored on DEV through 2026-08-26. Highest mean cash net of fees won per firm, with declared-order ties. Only baseline and frozen picks ran on 2026-08-27 through 2026-12-24. One full cohort never crosses a partition boundary; adjacent cohorts overlap by 49 sessions. Five useful independent forward DEV folds are not available at this horizon. The year was already used to select the signal, and the later slice yields just 37 highly overlapping starts. Treat all payout rankings as exploratory, with insufficient independent evidence.
- Cash is an eligible gross request times the payout split, assumed approved; unwithdrawn simulated balance never counts as cash. End-of-session processing approximates same-day approval; DayTraders requires eight prior completed qualifying days. Payout fees, taxes, onboarding delays, review denials, geographic restrictions, and individual exceptions are not priced. Extra costs of $0/$10/$25 per NQ-equivalent round trip apply to the funded phase only; MNQ uses the NQ price path with scaled tick value and $1.50 round-trip cost per micro vs $4 per mini. Actual MNQ fills and platform commissions are unverified. For short-hold gates, every entry-bar winner is conservatively treated as sub-10 seconds; the bars cannot resolve seconds. That gate is used for payout eligibility, not to reconstruct compliance adjustments or manual reviews.
- Alpha is provisional because the historical USD red-folder news calendar could not be verified. FuturesElite is provisional because the post-third-payout cap and exact lock were not verified (assume lock at start, stop after third payout; its 40% test is against the **requested dollars**, not cycle profit). Lucid uses the prior DLL-on $1,200 assumption and EOD requests, not its optional intraday request path; verify the checkout price/limit. Topstep excludes the optional DLL/cap add-on; published Tier 1 opening blackouts at 08:30 end before the earliest frozen entry at 08:36. Some operational rules and approval decisions cannot be reconstructed from OHLCV.
- The replay stops at **sim-funded** cash rewards, which can be paid in real dollars. It does not estimate live brokerage equity. Topstep, DayTraders, FTMO, Alpha and Lucid use discretionary live reviews; FundedNext may invite traders earlier and ends the sim account after five payouts. For example, Topstep's uncapped live withdrawals are not interchangeable with its XFA caps, and Lucid reaching a fifth payout is not a guaranteed live invitation. No discretionary transfer, reserve, or live proceeds are counted. This is an offline study, not execution automation.

### Frozen entry-signal diagnostics

These are the recovered signal diagnostics, not Sharpe ratios of irregular payouts. The diagnostic unit for trend, random-pick, skill and bias is NQ points. [Cumulative signal and same-window NQ benchmark](cumulative_log_returns.svg).

| Partition | Trend | Random pick | Skill | Bias | Skill % | Sharpe | PF | Trades | Win rate |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| DEV | -896.75 | -25.80 | 53.87 | 1,702.83 | 6.26% | 2.19 | 1.45 | 129 | 34.11% |
| Later historical | -151.25 | -13.60 | 771.40 | 0.00 | 124.39% | 2.96 | 1.62 | 68 | 35.29% |

Both signal Sharpes exceed 2 and the later reported skill percentage exceeds 10%. The recovered causal tests ensure future bars do not change indicator masks or targets and the regenerated path matches the earlier ledger. This does not undo full-year selection or establish fresh test performance.

## Rule snapshot and reproduction

Rules checked 2026-12-27, applied as a purchase-now scenario to the historical path (not a history of rule changes):

- [Topstep payout policy](https://help.topstep.com/en/articles/8284233-topstep-payout-policy), [scaling](https://help.topstep.com/en/articles/8284223-what-is-the-scaling-plan), [live call-up](https://help.topstep.com/en/articles/13747178-live-funded-account-call-up-and-call-down-process); [DayTraders EOD payouts](https://daytraders.com/help/articles/17684739-eod-payouts), [EOD Pro](https://daytraders.com/help/articles/17684736-eod-pro-account), [daily pause](https://daytraders.com/help/articles/17684742-eod-daily-loss-limit).
- [The Trading Pit Futures Prime](https://www.thetradingpit.com/futures) uses the current $2,000 cap, not $2,500 for grandfathered plans. [FundedNext Flex](https://helpfutures.fundednext.com/en/articles/18732222-fundednext-futures-flex), [payouts](https://helpfutures.fundednext.com/en/articles/17242064-how-can-i-withdraw-my-performance-reward), [MLL](https://helpfutures.fundednext.com/en/articles/17230292-daily-loss-limit-and-maximum-loss-limit-at-fundednext-futures).
- [FTMO Growth](https://ftmo.com/en/futures/trading-objectives-and-rules/?plan=growth&size=50), [Dec. 22 funded rule change](https://ftmo.com/en/futures/blog/trading-updates/futures-trading-update-23-dec-2026/) supersedes stale four-day eligibility language; [AquaFunded Flex Daily Loss](https://www.aquafunded.com/help/futures/models/flex-daily-loss), [rewards](https://www.aquafunded.com/help/rewards/rewards-futures).
- [Lucid payouts](https://support.lucidtrading.com/en/articles/12945796-lucidflex-payouts), [drawdown](https://support.lucidtrading.com/en/articles/12945815-lucidflex-drawdown), [live review](https://support.lucidtrading.com/en/articles/16558826-new-live-structure); [Alpha Zero](https://help.alpha-futures.com/en/articles/11771813-zero-account-overview), [payouts](https://help.alpha-futures.com/en/articles/9492051-payout-policy), [news restrictions](https://help.alpha-futures.com/en/articles/9492063-news-trading-policy).
- [FuturesElite Prime payouts](https://faq.futureselite.com/en/articles/17584395-prime-funded-stage-and-payouts), [loss limits](https://faq.futureselite.com/en/articles/17584380-prime-drawdown-and-daily-loss-limit); [E8 Signature](https://helpfutures.e8markets.com/en/articles/11755943-e8-signature), [payout caps](https://helpfutures.e8markets.com/en/articles/11940573-payout-caps-and-buffers-for-e8-signature-explained).

From the repository root, use a fresh output directory or worktree for a new DEV selection (the runner refuses to retune once `comparison.csv` exists). Do **not** rerun the prior funding report over the tracked acquisition ranking when reproducing this study:

```powershell
$py = 'C:\data\envs\trading_framework\Scripts\python.exe'
& $py tools/import_jj_nq.py '<private path to full.dbn>'
cargo run --locked --release --bin jj_indicators -- --funding-path
& $py -m unittest discover -s tests -p test_jj_funded_payout.py
& $py tools/jj_funded_payout.py dev
& $py tools/jj_funded_payout.py report
```

[Plan rules and variants](../../configs/jj_funded_payout.yaml) · [DEV grid](variants_comparison.csv) · [Frozen choices and input hashes](selection.json) · [Baseline, selected policies and cost stress](comparison.csv) · [Signal diagnostics](signal_partition.csv). The raw DBN and daily trade path remain local.
