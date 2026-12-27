# JJ Simon evaluation handoff

**Next step** — run one year of CME NQ minutes for Take Profit Trader Classic, TradeDay Quick Pay and Alpha Futures Zero. Only synthetic data has run. Seven tests passed and both input paths matched on 22 synthetic sessions.

**Blocker** — the last runtime lacked `DATABENTO_API_KEY`. Check presence without printing it. Use the updated published environment or apply it to the chat. Install dependencies from requirements-data.txt. Run from the DeepThrust root.

```sh
cargo test --bin jj_eval
python tools/fetch_jj_nq.py
cargo run --release --bin jj_eval -- --databento
```

The downloader stops on a positive quote. Obtain spending approval before specifying `--max-cost`. Keep vendor data private. Reuse the CSV and manifest if already downloaded.

Check coverage in `results/jj_eval/databento/`. Review signals.csv, attempts.csv and variants_comparison.csv. Rank by 20-session pass probability, then cost and time. Report missing dates and overlapping windows. Funded payout EV remains untested.

[Study plan](strategies/youtube/jj_simon_plan.md) · [Firm rules and fees](futures_prop_firms.md) · [Policies](../configs/jj_eval.yaml)
