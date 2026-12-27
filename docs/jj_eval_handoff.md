# JJ Simon evaluation handoff

Start with [the decision and three reproduction commands](strategies/youtube/futures_fair_price_reversal_and_continuation_findings.md#current-decision--new-york-bos-only). Use the repository root. Keep licensed data private. The study runs without Databento access.

- Inputs in `results/jj_eval/databento/global/` include the original DBN, 354,681 one-minute bars and SHA-256 manifest. The archived 08:30 signals under `results/jj_eval/early/0830open/` verify the benchmark.
- `configs/jj_momentum.yaml` defines the sweep. `configs/jj_bos.yaml` defines the three modeled accounts. The BLS release dates are frozen in `configs/jj_bls_0830.txt`.
- Select on the first 172 sessions by 10-day passes, then five-day passes, then variant name. Check the final 86 separately. Adjacent starts share nine days. Firm rules are assumptions. Funded payouts remain untested.
- [Summary](../results/jj_momentum/summary.md) and [shortlist](../results/jj_momentum/shortlist.csv) are the quickest review. The output directory contains the full signals and firm scores.

## Historical runs only

The older 09:30 and international studies use different settings. Run them in a disposable checkout to protect archived outputs. For the historical Python drivers in `results/jj_eval/early` and `ratio`, build a separate checkout of `f0d9539` with `early/early.patch` applied from the archive. Set `JJ_ARCHIVE_BIN` to the absolute path of that checkout’s compiled jj_eval binary. Run each driver from its own directory with JJ_EARLY unset. This is unnecessary for the current momentum study.
