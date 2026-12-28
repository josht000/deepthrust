# JJ Simon NQ | From evaluation to payout · Draft v0.3

**Current scope:** The historical 08:30 New York reversion remains a separate [study](futures_fair_price_reversal_and_continuation_findings.md). This plan also tracks a standalone [09:30 open continuation study](#1-session-open-continuation); do not combine the two without chronological account replay.

[Source playbook](futures_fair_price_reversal_and_continuation_jj_simon.html) · [Video](https://www.youtube.com/watch?v=KHEQ5g55dQ4)

**Research question.** Which entries get an evaluation through its profit and loss limits quickly and affordably, and which entries convert a funded account into the most cash actually received? Test switching rules at promotion against keeping the same rules throughout. All results will be simulated.

| Stage | Starting hypothesis | Primary measure |
|---|---|---|
| Evaluation | Frequent displacement entries, smaller targets, optional first-candle continuation | Probability of passing within a fixed window before breach |
| Funded | More selective swing breaks, larger targets when fair price is far enough away | Mean net cash received per activated account over a fixed horizon |
| Full cycle | Switch at activation | Mean net cash per initial evaluation purchase, failures included |

JJ describes favoring displacement for evaluations and BOS for funded accounts around [09:02](https://www.youtube.com/watch?v=KHEQ5g55dQ4&t=542s). At [39 minutes](https://www.youtube.com/watch?v=KHEQ5g55dQ4&t=2340s) he describes taking both on different accounts. These are hypotheses to test. The lower and higher reward targets below are proposed experiments. Win rate and equity curves help explain outcomes. Neither selects the winner.

**Keep two questions separate.** First replay each entry in isolation on identical dates. Then feed timestamped signals into one account at a time with its actual remaining loss allowance. A reversion can occur even if continuation never qualified. Combined results must come from chronological replay.

**Historical multi-session experiment.** Each CME trading day starts with Asia (18:00–19:30 fixed EST the prior evening), then London (03:00–04:30 fixed EST), then New York (09:30–11:00 local ET). Fixed EST is UTC−5 year-round. During daylight saving time the first two starts are 19:00 and 04:00 on New York clocks. Each window resets fair price to its own open, takes at most one qualifying trade and closes positions by the end of minute 90. Carry equity and drawdown across windows, aggregate daily consistency and count each active date once. Stop after a pass or breach. The maximum is three trades per day for ten trading days.

## 1. Session-open continuation

**Implemented:** `jj_nq_open_continuation` is the standalone 09:30–11:00 New York study. The runner uses the plan's five-minute range and strict opening close, not discretionary intrabar entries. It uses the plan's illustrative static-floor account; actual firm and funded-account replay remain out of scope. The same-window NQ benchmark is used because an intraday QQQ series is not available in the local study data.

**Implementation results:** [Study report](../../../results/jj_nq_open_continuation/summary.md). The baseline passed 20/153 DEV and 5/67 historical TEST starts at 20 sessions. The DEV-selected 12-hour/body-sizing variant passed 41/153 DEV and 0/67 TEST. Neither reaches the minimum trade count. Do not promote on this evidence.

**Reproduce** from the repository root in PowerShell. Skip import if this checkout already has the verified full-hours conversion. The runner refuses to overwrite an existing DEV or TEST ledger; reproduce in a clean worktree.

```powershell
$py = "C:\data\envs\trading_framework\Scripts\python.exe"
$dbn = "C:\data\trading\deepthrust\data\NQ\full.dbn\full.dbn"
& $py tools/import_jj_nq.py $dbn
cargo test --locked --release --bin jj_nq_open_continuation
cargo run --locked --release --bin jj_nq_open_continuation -- --dev
& $py tools/jj_continuation_report.py dev
cargo run --locked --release --bin jj_nq_open_continuation -- --test
& $py tools/jj_continuation_report.py test
& $py tools/update_all_trade_metrics.py
```

**Source (03:00–05:01).** Follow the opening minute only when its direction agrees with the inverted prior 6–12 hour move and breaks prior structure. Use a static 25-point stop and 38-point target. Above 25 points of opening movement, double both distances and halve size.

**Proposed baseline** for `jj_nq_open_continuation`

1. Before 09:30 New York time, compare the 09:29 close with the 03:30 open. A decline gives long bias, a rise gives short bias. Skip ties. Freeze the highest high and lowest low of 09:25–09:29.
2. At 09:31 evaluate only the completed 09:30 bar. Long requires bullish body, long bias and close strictly above the frozen high. Short requires bearish body, short bias and close strictly below the low. Skip dojis, touches and wick-only breaks. No second chance.
3. Measure high minus low. At or below 25 points use two NQ contracts with 25/38 brackets measured from fill. Above 25 use one with 50/76. This proposed integer sizing holds gross stop risk at $1,000 in either case before gaps and costs. Report per unit of initial risk (R) as well.
4. Compare 6 versus 12 hours, prior range lengths and range versus body sizing in named variants. Track how often each filter removes a trade and whether the wide-bar group behaves differently.

**Opening break vs reversion BOS.** The five-minute range is our proxy for JJ's unspecified preceding structure. Also test the last unbroken three-bar swing confirmed before the open. Freeze both references before the first candle. Neither opening rule requires an opposite-colored prior candle. Cancel unfilled signals at the session boundary and flatten remaining positions on the final minute close.

**Acceptance case.** With falling overnight prices and a prior high of 20,010, a bullish close at 20,010 fails. At 20,010.25 it qualifies. A 100-tick range keeps two contracts, 101 ticks switches to one. Mirror for shorts.

## 2. Fair-price reversion

**Transcript check** (KHEQ5g55dQ4.json, 05:01–07:02, 53:40–56:42 and 1:08:46–1:09:47). JJ distinguishes the initial move away from fair price from a displacement candle back toward it. He accepts either displacement or break of structure (BOS) as an entry. His chart explanation describes a wick lower than its two neighbors, one before and one after. This corrects the playbook's two per side. Mirror for highs. He gives no universal minimum excursion.

### Reading the two signals

An **excursion** is the initial move away from the session open. A **displacement candle** in this setup signals a move back toward it. Record both maximum distance reached before entry and distance remaining at fill. Only the latter is available reward to the anchor.

| Test on completed one-minute bars | Displacement candle | Break of structure (BOS) |
|---|---|---|
| Reference | Immediately preceding bar | Latest confirmed, unbroken swing |
| Long below fair price | Green after red, larger body, close above prior high | Close above swing high |
| Short above fair price | Red after green, larger body, close below prior low | Close below swing low |
| Body test | Body size (absolute difference between open and close) must strictly increase. Exclude dojis | No color or body-size requirement |
| Earliest confirmation | Close of the reversing bar | A close after the pivot's right neighbor has closed |

**Example with fair price at 80** (illustrative prices). Each row is one minute.

| Bar | Open | High | Low | Close | What is known at the close |
|---|---:|---:|---:|---:|---|
| 1 | 100 | 110 | 95 | 105 | Above fair price |
| 2 | 105 | 106 | 90 | 96 | Possible swing low |
| 3 | 96 | 112 | 94 | 110 | 90 confirmed because 95 and 94 are higher |
| 4 | 110 | 120 | 108 | 118 | Green body of 8 |
| 5 | 118 | 119 | 100 | 102 | Red body of 16 closes below 108. Displacement only |
| 6 | 102 | 104 | 93 | 95 | Still above 90 |
| 7 | 95 | 97 | 85 | 88 | Close below 90 confirms BOS despite two red bars |

At the signal closes, 22 points remain at bar 5 and only 8 at bar 7. A later confirmation can leave too little room for a large target. Recalculate at the next open after slippage. Either signal can occur alone, first or on the same bar.

### Reversion mechanics

**Requested BOS-only baseline** for `jj_nq_fair_price_reversion`

1. **Require an excursion first.** Freeze the 09:30 open as A. Proposed minimum is one completed minute closing at least one tick away. Record maximum distance and test larger minimums separately. Above A seek shorts, below A seek longs. Reset on a return to A, including a wick touch on a later bar. Require a fresh excursion before another setup. Skip a confirmation bar that already touches A. Test inverted bias separately.
2. **Confirm structure.** Use session bars only. A swing low has a strictly lower low than both adjacent bars. A swing high has a strictly higher high than both. Confirm only after the right bar closes. Reject ties. Compare the five-bar pivot separately.
3. **Wait for the break.** After the excursion, short on the first later one-minute close below the latest confirmed swing low while still above A. Mirror for longs above a swing high while below A. Consume the level on its first closing break. A wick through or close exactly on the level fails. Enter next minute at the modeled market fill.
4. **Comparison entries.** Test displacement alone and JJ's either-trigger rule with the same excursion requirement. For bearish displacement require a green previous bar, a red current bar with strictly larger absolute body and a close below the previous low. Reverse for bullish displacement. Full body containment and engulfing multiple candles are extra filters. Record both flags, issue one order and allow one position. Cancel if the next open is at or through A or modeled entry slippage removes the remaining reward. For the isolated reference trade use two NQ, a fixed 25-point stop and target A. Compare displacement alone, structure alone, and stops of 37.5, 50 and 75 points. Compare stop variants in R and disclose dollar exposure.
5. Require a fresh signal on a bar after exit. Increment the streak on net losses, reset on nonnegative exits, lock after loss three until the next session. Never move A. No layering, trailing or break-even edits.

**Acceptance cases.** A = 20,000. After an upward excursion, lows of 20,030, 20,025 and 20,028 confirm a swing low only after bar three closes. A later close at 20,025 fails. A close at 20,024.75 with low 20,023 qualifies even without displacement. A subsequent open below A cancels. Separately, a green bar from 20,030 to 20,032 with low 20,028 followed by a red bar from 20,032 to 20,027.75 qualifies for displacement. Without a swing break the baseline stays flat. Test the mirrored short, premature swing use, duplicate triggers and loss sequences L-L-W-L versus L-L-L.

## 3. Account rules and cash flows

**Illustrative evaluation.** Start at zero net simulated profit. Pass at +$3,000 realized after costs while flat. Fail immediately when marked equity touches −$2,000, including unrealized losses. Begin with a static floor and no other restrictions for this control. These figures describe a 1.5 to 1 account target relative to the loss allowance. They do not determine any trade's reward multiple. Evaluation gains generate zero cash and disappear on promotion.

**Replay in order.** Debit the purchase fee, trade until pass, breach or expiry, then close that attempt. On a pass, apply the activation delay and fee. Start the funded rules with a fresh balance on the next eligible session. Track simulated funded and live accounts separately when their terms differ. A breach ends that account. A reset or repurchase starts a separately charged attempt. Never reuse a past winning session after promotion.

**Before scoring an actual plan**, archive the firm's dated terms for each stage. Capture fees, deadlines, day boundaries, daily loss lockouts, static or trailing drawdown, when the high-water mark updates and stops trailing, contract caps, minimum days, consistency, news restrictions, copying limits and allowed trading hours. For payouts capture qualifying days, safety buffer, minimum withdrawal, split, caps, approval delay and how withdrawals change the floor. Missing terms block firm-specific conclusions.

**Cash ledger.** At each eligible request date, request the maximum permitted amount that preserves the required buffer as the starting policy. Debit withdrawals from simulated equity according to the rules. Credit only cash paid after the split. Track pending approvals separately. Subtract purchase, reset, subscription, data, activation and withdrawal fees once. Trading costs already reduce simulated equity. Never count a remaining account balance as cash.

## 4. Experiments and selection

**Entry choices.** Compare opening continuation alone, displacement alone, BOS alone, first of either, displacement followed by a later BOS during the same excursion, and both on the same bar. Reset sequence memory on an anchor touch or session end. Then test adding the opening trade to each shortlisted reversion policy. One position per account. Ignore signals during an open trade and require a new confirmation after exit. Log both flags on simultaneous triggers and submit one order.

**Proposed trade settings.** Define 1R as gross entry-to-stop risk. Keep JJ's original opening brackets and the reversion target at fair price as controls. Test the following fixed targets separately, with the same stop and dollar budget across comparisons.

| Stage | Target per 1R risk | Key comparison |
|---|---|---|
| Evaluation | 0.5R, 0.75R, 1R, 1.5R | Do extra wins offset more trades, fees and exposure to the loss floor? |
| Funded | 1R, 1.5R, 2R, 3R | Do larger wins survive payout caps, waiting periods and breaches? |

For fixed-target reversions skip if the target would cross fair price. Count those skips. At a 25-point stop a 2R target requires 50 points still available. A 0.5R target needs about 66.7% wins to break even before costs on pure bracket exits. Measure pass rates directly.

**Size independently of target.** Test $250, $500 and $1,000 gross risk budgets. Divide by stop points times dollars per point and round contracts down. NQ is $20 per point and MNQ $2. Use MNQ only with verified fills and fees. At 25 points one NQ risks $500, so skip a $250 NQ budget. Recompute size on a doubled stop. Enforce contract caps and skip if estimated loss including costs and slippage reaches the remaining daily or total allowance. Gaps can still breach it.

**Proposed scoring protocol**

1. Start one virtual evaluation on every eligible date with a full observation window. Compare pass rates by 5, 10 and 20 trading days, ranking by day 20 unless firm expiry is earlier. Show breach and unresolved rates, median days among passes, total fees per pass and trades per attempt. Break ties by lower cost then faster pass.
2. Compare funded policies on identical activation dates over 60 trading days, including accounts paying zero. Rank by mean receipts net of funded costs. Report median, probability and time to first payment, failure before payment, repeat payouts and worst decile.
3. Replay shortlisted pairs over 90 trading days from purchase (20-day evaluation cutoff for the illustrative control, then track funded cash through day 90), including failures and delays. Compare switching with evaluation rules throughout, funded rules throughout and JJ's original brackets. Select by net cash per purchase. Separately test retries under the same fixed fee budget and calendar horizon. Report net cash per month, probability of losing money and maximum out-of-pocket spend.
4. Treat overlapping start dates as correlated. Resample contiguous calendar blocks and compare paired differences. Exclude starts that cross DEV/TEST boundaries or lack follow-up. Keep no-trade days. Stress fees, fill assumptions and static versus end-of-day and intraday trailing floors separately.

**Account tests before optimization.** Verify that +$3,000 evaluation profit credits $0 cash, a floor touch before recovery fails, a daily lock persists across sessions, a trailing floor never falls unless terms explicitly reset it, and a withdrawal reduces available equity. For ambiguous intrabar ordering use finer replay or score breach first and flag the case.

## 5. Build and validation order

1. **Verify inputs.** Check the linked video against the playbook before coding. Inventory actual NQ minute files against the manifest, rolls and exchange calendar. The checkout contains only the manifest under `data/futures/raw/`. Use guarded reads in `src/pal/store.rs` and timestamp conversion in `src/pal/sessions.rs`. Check bar-open labels, DST, holidays, duplicate minutes and contract continuity. Log gaps and exclude incomplete windows from paired analysis. Never forward-fill a missing signal or fill bar.
2. **Prove execution on synthetic bars.** Reuse `src/pal/engine.rs` where compatible. Verify 0.25-point ticks, $20 per point, next-open market fills, one adverse tick on markets and stops, gap-through stops, limit targets requiring one tick through, and stop first on ambiguous bars. Start with PAL's $2 per side per contract, verify all-in fees and stress two and four ticks. Proposed time exit is the 10:59 bar close. No entries at or after 11:00. Test entry-bar exits and verify that changing future bars cannot change earlier signals.
3. **Implement continuation first**, then add the reversion state machine. Give each its own `src/strategies/<name>/`, `configs/<name>.yaml` and `results/<name>/`. Confirm runner support for minute fills and single-instrument partition controls before registration. Save input timestamps, levels, trigger flags, skip reasons, size, fills, costs, streak and exit reason. Reconcile hand-worked examples against the ledger.
4. **Freeze before evaluation.** Register 30–100 named overlays per study within the repository budget, log every trial and respect PAL's sealed windows. Use a staged shortlist within that budget, counting combined policies and parameter trials. Select on chronological DEV folds using section 4 and show fold stability. Freeze before one TEST report. Use matched random entries with the same session, side, sizing and exit constraints. For continuation randomize side at the fixed open entry time and report the unconditional first-candle rule separately.
5. **Report separately** for DEV and TEST. Include trend, random baseline, skill, bias, skill %, Sharpe, profit factor, trades, win rate, net dollars and R, drawdown, streaks, adverse/favorable excursions, time to target, skipped setups and session-bootstrap intervals. Plot cumulative log returns against QQQ using a declared capital base. Prospectively log 50–100 unchanged paper signals per selected setup.

Defer scheduled releases and shock-driven anchors until timestamped event inputs and objective anchor rules are available. Keep the live demo's discretionary edits out of both baselines.

## Phase 1 implementation | Conservative evaluation screen

See the [handoff](../../jj_eval_handoff.md) for commands. The [runner](../../../src/bin/jj_eval.rs) tests [32 policies](../../../configs/jj_eval.yaml) for each of three [$50K plans](../../futures_prop_firms.md). Override the two-contract reference sizing above with a single NQ contract. Take at most one reversion per New York session, 09:30–11:00, flattening on the last bar. The opening continuation implementation is separate from this legacy screen.

| Plan | Minimum traded days | Best day | Trailing floor | Purchase + activation |
|---|---|---|---|---|
| Take Profit Trader Classic | 3 | 50% | EOD | $170 + $130 |
| TradeDay Quick Pay intraday | 5 | 30% | Intraday | $124 + $0 |
| Alpha Futures Zero | 1 | None | EOD | $169 + $0 |

Each attempt targets $3,000 net with $2,000 trailing drawdown locking at starting balance. Baseline uses BOS with 25 points risk and 18.75 points reward. Compare BOS, displacement, either and displacement followed by later BOS with stops of 20 or 25 points and targets of 12.5, 15, 18.75 or 20 points. Require room to the anchor at the modeled fill.

PAL fills at next open with one adverse tick, charges $2 per side and permits stops but no targets on the entry bar. Later ambiguous brackets stop first. A normal baseline target earns $371 and a nongap stop costs $509. Nine straight target hits clear the threshold. With 20 normal bracket outcomes, 15 wins and five losses net $3,020.

Rank by rolling 10-session pass rate, then lower cost per pass and shorter median time. Count flat sessions and unresolved attempts. Track passes by days 5 and 10. Cost per pass equals purchase fee divided by pass fraction plus activation, blank at zero passes. This is the break-even average cash receipt per activated account before renewals, resets and other fees. Full EV requires funded payout paths.

Skip trades when remaining headroom is at most the normal stopped loss. Accounts can stall until the horizon. Assume intraday peak precedes trough, excluding stop bar range and target bar favorable extreme. Tick replay is needed for exact ordering. Alpha's $1,000 daily guard exceeds normal single-trade risk. Verify gap liquidations and discretionary rules. Exclude windows containing incomplete mornings or PAL roll blackouts. Audit entirely missing dates separately. Overlapping starts are dependent.

The default runner uses PAL discovery only after `cargo run --release --bin pal -- ingest --market nq` with validated raw inputs. Databento mode uses separate volume-ranked contracts and rejects intramorning switches. Its calendar can overlap original test dates, so keep this exploratory sample separate. Signal minutes start at zero. Signals are candidates before account limits. Each run appends 96 records to results/trial_registry.jsonl.
