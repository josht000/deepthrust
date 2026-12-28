# Topstep XFA Standard: can the first payout lead to a second?

**No tested policy produced a second payout.** On the same five historical starts, the one-NQ baseline retained the highest mean net cash at base costs (tied with the 90-point filter). The $900 reserve produced $5.49 more net per start than baseline under the $25 cost stress, but it did not prevent any breach or add a payout at that stress level.

[Net cash chart](net_cash.svg) | [Repeat-payout chart](repeat_payout.svg) | [All policy and cost rows](policies.csv) | [Per-start diagnostics](blocks.csv)

## What stopped each baseline account?

At base costs, within 50 sessions from evaluation purchase. Sessions after the first payment are measured on the funded clock. Cushion is the simulated balance left above the new $0 loss floor.

| Block | First cash | Cushion after payout | Sessions left at payout | Sessions until breach or cutoff | New qualifying days (5 required) | End |
|---:|---:|---:|---:|---:|---:|---|
| 1 | None | - | - | - | 3 before first payout | Breach |
| 2 | $439.20 | $488 | 29 | 4 | 0 | Breach |
| 3 | $1,265.40 | $1,406 | 25 | 11 | 2 | Breach |
| 4 | $852.30 | $947 | 1 | 1 | 1 | Time cutoff |
| 5 | $852.30 | $947 | 18 | 5 | 1 | Breach |

Three of the four paid accounts breached before a second payout. The fourth initially ran out of time. Giving each account 30 sessions from funding let block 4 accumulate three new qualifying days, but it breached in funded session 25, still short of five. Every baseline account eventually breached within that 30-session follow-up.

## Policy comparison

Cash is cumulative approved modeled payouts less evaluation and retry costs, averaged over all five starts. First payout, second payout, fee recovery and breaches are at base costs; the last column uses an extra $25 per NQ-equivalent round trip in the funded phase. The CSV also includes +$10 and full stressed counts. First/second payouts, fee recovery and cash were identical across the two horizons for each policy at base costs.

| Funded policy | First | Second | Recovered fees | Breached: 50 total / 30 funded | Net/start | Net/start at +$25 |
|---|---:|---:|---:|---:|---:|---:|
| 1 NQ, maximum eligible payout | 4/5 | 0/5 | 4/5 | 4/5 / 5/5 | +$453.84 | +$372.84 |
| Leave $900 | 4/5 | 0/5 | 4/5 | 4/5 / 5/5 | +$431.34 | +$378.33 |
| Leave $1,350 | 4/5 | 0/5 | 4/5 | 4/5 / 4/5 | +$308.58 | +$118.50 |
| 5 MNQ below $900 of cushion | 4/5 | 0/5 | 4/5 | 4/5 / 5/5 | +$357.90 | +$312.68 |
| 5 MNQ below $1,350 | 4/5 | 0/5 | 4/5 | 4/5 / 5/5 | +$350.25 | +$281.63 |
| Leave $900 + 5 MNQ below $1,350 | 3/5 | 0/5 | 2/5 | 4/5 / 4/5 | +$218.85 | +$131.10 |
| Skip premarket ranges >60 points | 0/5 | 0/5 | 0/5 | 1/5 / 2/5 | -$228.00 | -$228.00 |
| Skip premarket ranges >90 points | 4/5 | 0/5 | 4/5 | 3/5 / 5/5 | +$453.84 | +$372.84 |

The stricter filter preserved more accounts at the cutoff by trading less, but none paid. The looser filter delayed a breach past the 50-session cutoff without changing cash. Neither improved the outcome that matters.

## Design and reproduction

- All scenarios use the same five disjoint 50-session acquisition starts as the [bracket study](../jj_funded_brackets/summary.md), the original one-NQ 90/270 evaluation, and the same funded 90/150 bracket. The 30-funded-session view uses the same pass dates and fees with no repeat evaluations, and can continue into the next calendar block. It is a paired sensitivity check, not more independent samples.
- Reserve policies request the largest eligible amount that leaves the chosen cushion after the payout-induced loss-floor reset. Micros use five MNQ below the threshold measured before entry and return to one NQ at or above it. The volatility controls use the high-low range in the 30 completed minutes from 08:00 to 08:29 ET; incomplete windows are skipped. Only the funded trade is skipped, with no replacement signal. These are simulated payouts at the prior rule snapshot, not live brokerage returns.
- All five starts are DEV; no holdout or robust payout probability is available. [Raw signal diagnostics and same-window benchmark chart](../jj_funded_brackets/summary.md#trade-diagnostics-all-dev-before-account-overlays) remain the 90/150 control; their Sharpe of 1.73 and PF of 1.30 are not payout performance measures. With 5 starts it is not possible to validate selection on independent 50-session folds.

After generating the benchmark and private bracket paths using the [bracket study reproduce commands](../jj_funded_brackets/summary.md#reproduce), run:

```powershell
$py = 'C:\data\envs\trading_framework\Scripts\python.exe'
& $py -m unittest discover -s tests -p 'test_jj*.py'
& $py tools/jj_topstep_survival.py
```

[Policy configuration](../../configs/jj_topstep_survival.yaml) | [Input hashes](manifest.json)
