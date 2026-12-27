# JJ Simon NQ studies | Draft v0.2

[Source playbook](futures_fair_price_reversal_and_continuation_jj_simon.html) · [Video](https://www.youtube.com/watch?v=KHEQ5g55dQ4)

Plan two independent paper studies. The first asks whether a confirmed opening break follows through. The second asks whether a reversal signal after an excursion predicts a return to the open. Run both on the same eligible dates, with separate positions and results. A reversion never requires a continuation trade. Do not add their returns together.

## 1. Session-open continuation

**Source (03:00–05:01).** Follow the opening minute only when its direction agrees with the inverted prior 6–12 hour move and breaks prior structure. Use a static 25-point stop and 38-point target. Above 25 points of opening movement, double both distances and halve size.

**Proposed baseline** for `jj_nq_open_continuation`

1. Before 09:30 New York time, compare the 09:29 close with the 03:30 open. A decline gives long bias, a rise gives short bias. Skip ties. Freeze the highest high and lowest low of 09:25–09:29.
2. At 09:31 evaluate only the completed 09:30 bar. Long requires bullish body, long bias and close strictly above the frozen high. Short requires bearish body, short bias and close strictly below the low. Skip dojis, touches and wick-only breaks. No second chance.
3. Measure high minus low. At or below 25 points use two NQ contracts with 25/38 brackets measured from fill. Above 25 use one with 50/76. This proposed integer sizing holds gross stop risk at $1,000 in either case before gaps and costs. Report per unit of initial risk (R) as well.
4. Compare 6 versus 12 hours, prior range lengths and range versus body sizing in named variants. Track how often each filter removes a trade and whether the wide-bar group behaves differently.

**Acceptance case.** With falling overnight prices and a prior high of 20,010, a bullish close at 20,010 fails. At 20,010.25 it qualifies. A 100-tick range keeps two contracts, 101 ticks switches to one. Mirror for shorts.

## 2. Fair-price reversion

**Transcript check** (KHEQ5g55dQ4.json, 05:01–07:02, 53:40–56:42 and 1:08:46–1:09:47). JJ distinguishes the initial move away from fair price from a displacement candle back toward it. He accepts either displacement or break of structure (BOS) as an entry. His chart explanation describes a wick lower than its two neighbors, one before and one after. This corrects the playbook's two per side. Mirror for highs. He gives no universal minimum excursion.

**Requested BOS-only baseline** for `jj_nq_fair_price_reversion`

1. **Require an excursion first.** Freeze the 09:30 open as A. Proposed minimum is one completed minute closing at least one tick away. Record maximum distance and test larger minimums separately. Above A seek shorts, below A seek longs. Reset on a return to A, including a wick touch on a later bar. Require a fresh excursion before another setup. Skip a confirmation bar that already touches A. Test inverted bias separately.
2. **Confirm structure.** Use session bars only. A swing low has a strictly lower low than both adjacent bars. A swing high has a strictly higher high than both. Confirm only after the right bar closes. Reject ties. Compare the five-bar pivot separately.
3. **Wait for the break.** After the excursion, short on the first later one-minute close below the latest confirmed swing low while still above A. Mirror for longs above a swing high while below A. Consume the level on its first closing break. A wick through or close exactly on the level fails. Enter next minute at the modeled market fill.
4. **Comparison entries.** Test displacement alone and JJ's either-trigger rule with the same excursion requirement. For bearish displacement require a green previous bar, a red current bar with strictly larger absolute body and a close below the previous low. Reverse for bullish displacement. Full body containment and engulfing multiple candles are extra filters. Record both flags, issue one order and allow one position. Cancel if the next open is at or through A or modeled entry slippage removes the remaining reward. Use two NQ, a fixed 25-point stop and target A. Compare displacement alone, structure alone, and stops of 37.5, 50 and 75 points. Compare stop variants in R and disclose dollar exposure.
5. Require a fresh signal on a bar after exit. Increment the streak on net losses, reset on nonnegative exits, lock after loss three until the next session. Never move A. No layering, trailing or break-even edits.

**Acceptance cases.** A = 20,000. After an upward excursion, lows of 20,030, 20,025 and 20,028 confirm a swing low only after bar three closes. A later close at 20,025 fails. A close at 20,024.75 with low 20,023 qualifies even without displacement. A subsequent open below A cancels. Separately, a green bar from 20,030 to 20,032 with low 20,028 followed by a red bar from 20,032 to 20,027.75 qualifies for displacement. Without a swing break the baseline stays flat. Test the mirrored short, premature swing use, duplicate triggers and loss sequences L-L-W-L versus L-L-L.

## Build and validation order

1. **Verify inputs.** Check the linked video against the playbook before coding. Inventory actual NQ minute files against the manifest, rolls and exchange calendar. The checkout contains only the manifest under `data/futures/raw/`. Use guarded reads in `src/pal/store.rs` and timestamp conversion in `src/pal/sessions.rs`. Check bar-open labels, DST, holidays, duplicate minutes and contract continuity. Log gaps and exclude incomplete windows from paired analysis. Never forward-fill a missing signal or fill bar.
2. **Prove execution on synthetic bars.** Reuse `src/pal/engine.rs` where compatible. Verify 0.25-point ticks, $20 per point, next-open market fills, one adverse tick on markets and stops, gap-through stops, limit targets requiring one tick through, and stop first on ambiguous bars. Start with PAL's $2 per side per contract, verify all-in fees and stress two and four ticks. Proposed time exit is the 10:59 bar close. No entries at or after 11:00. Test entry-bar exits and verify that changing future bars cannot change earlier signals.
3. **Implement continuation first**, then add the reversion state machine. Give each its own `src/strategies/<name>/`, `configs/<name>.yaml` and `results/<name>/`. Confirm runner support for minute fills and single-instrument partition controls before registration. Save input timestamps, levels, trigger flags, skip reasons, size, fills, costs, streak and exit reason. Reconcile hand-worked examples against the ledger.
4. **Freeze before evaluation.** Register 30–100 named overlays per study within the repository budget, log every trial and respect PAL's sealed windows. Select on chronological DEV folds by net mean R per eligible session including zeros, with fold stability and cost sensitivity shown. Freeze before one TEST report. Use matched random entries with the same session, side, sizing and exit constraints. For continuation randomize side at the fixed open entry time and report the unconditional first-candle rule separately.
5. **Report separately** for DEV and TEST. Include trend, random baseline, skill, bias, skill %, Sharpe, profit factor, trades, win rate, net dollars and R, drawdown, streaks, adverse/favorable excursions, time to target, skipped setups and session-bootstrap intervals. Plot cumulative log returns against QQQ using a declared capital base. Prospectively log 50–100 unchanged paper signals per selected setup.

Defer scheduled releases, shock-driven anchors, other sessions and prop-account payout simulations to independent studies. They require timestamped event inputs, objective anchor rules or dated firm terms. Keep the live demo's discretionary edits out of both baselines.
