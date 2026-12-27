# JJ Simon evaluation handoff

[Findings](strategies/youtube/futures_fair_price_reversal_and_continuation_findings.md) | [Research plan](strategies/youtube/jj_simon_plan.md)

## Reproduce offline

From the DeepThrust root in PowerShell, use the privately retained DBN. The Python dependencies are already pinned in `requirements-data.txt`. Do not use the fetch tool or include the DBN, converted OHLCV, or archives containing either in Git.

```powershell
$py = "C:\data\envs\trading_framework\Scripts\python.exe"
$dbn = "C:\data\trading\deepthrust\data\NQ\full.dbn\full.dbn"
& $py tools/import_jj_nq.py $dbn
cargo test --locked --release --bin jj_eval --bin jj_momentum --bin jj_indicators
cargo run --locked --release --bin jj_momentum
& $py tools/jj_momentum_report.py
cargo run --locked --release --bin jj_indicators
& $py tools/jj_indicator_report.py
cargo run --locked --release --bin jj_indicators -- --vwap
& $py tools/jj_indicator_report.py --vwap
& $py tools/jj_funding_cost.py
```

The importer refuses existing CSVs/manifests; skip the import after a successful run. The converted file matches the archived SHA-256 `c11cc6097b21faf40cbb186e6e7ab1017e90bd85e4e4a158d5c333e2d511c609` and contains 354,681 bars. The study uses 258 complete 08:30-11:00 ET sessions from 2025-12-26 through 2026-12-24. Each firm has 249 historical starts; adjacent starts share nine sessions.

To regenerate the earlier 32-variant **trade ranking** on the legacy 09:30 window (not the old full-risk account scores):

```powershell
& $py tools/import_jj_nq.py $dbn --ny-morning --output-dir results/jj_eval/databento
cargo run --locked --release --bin jj_eval -- --databento
& $py tools/rank_jj_reversion.py
```

## Outputs and provenance

- `results/jj_positive/`: 912-configuration rerun. Dates and trades match the archived momentum sweep; account outcomes change under positive remaining drawdown.
- `results/jj_indicators/`: the 560-configuration replacement for the partially specified EMA/RSI/VWAP grid. Preserved rows include the eight controls and the named CME, EMA 100 and RSI 7 checks. The unspecified masks are not exact originals.
- `results/jj_vwap/`: 3,376 configurations. Match by parameters rather than archived numeric IDs. The winning configuration is `3109` here vs `3158` in the handoff. The eight controls match the momentum runner; the leading VWAP attempt statistics, trade counts, seven monthly selection summaries, and 400 funding paths reproduce the handoff checks.
- `results/jj_momentum/` and the earlier tables in `results/jj_eval/`: archived, not overwritten. To use the historical full-risk runners or early/ratio drivers, extract the needed files from `144477e`/`f0d9539` into a disposable local checkout; do not merge those archive commits. They contain licensed source data.
- Regenerable ledgers (`signals.csv`, `attempts.csv`), private inputs and the trial registry stay local. Each study writes its rankings, partition diagnostics and cumulative log-return figure under its own results directory.

The full year was used historically for selection. The first 172 and last 86 sessions are retained only as descriptive slices; neither the later slice nor historical monthly reselection is a fresh holdout. Firm pricing and rules are modeled historical assumptions. No funded payout or live forward testing has been completed.
