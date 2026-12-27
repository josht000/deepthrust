# New York BOS · 10-day evaluations

**Keep 100/200 ticks.** The best early setup lost its advantage on the last 86 days. At a fixed 100/200, none of the filters selected on the first 172 sessions beat plain BOS on the later dates.

| Setup | Stop/target ticks | First 172 | Last 86 | Full year |
|---|---:|---:|---:|---:|
| Existing BOS | 100/200 | 9.41% | **26.84%** | 14.46% |
| Outward candle body ≥75% of range | 100/200 | 12.27% | **26.84%** | 16.33% |
| Same body filter, development winner | 90/270 | **25.97%** | 10.82% | 20.35% |
| No filter | 90/270 | 23.93% | 10.82% | 19.01% |
| Failed three-bar flag | 100/250 | 12.07% | 14.29% | 12.85% |

### Later period · passes per 77 starts

| Setup | Alpha | TPT | TradeDay | By day five, pooled |
|---|---:|---:|---:|---:|
| BOS 100/200 | 21 | 21 | 20 | 21/231 |
| Body 75% 100/200 | 21 | 21 | 20 | 21/231 |
| Body 75% 90/270 | 12 | 12 | 1 | 8/231 |

The 270-tick target can create a 67.3-point net best day. TradeDay’s modeled 30% rule then requires at least 224.34 net points to pass, above the nominal 150.

912 configurations including controls and equivalent settings. One NQ, first trade per day, 08:30–11:00 ET. Last period starts August 27, 2026. Rolling starts overlap and these dates have been explored before. Each period excludes starts crossing its boundary. The news test covers scheduled [BLS releases](https://www.bls.gov/schedule/2026/home.htm) only. The 8:30 archive excludes April 3 and includes two vendor-flagged dates.

[Design](design.md) · [Ranking](rankings.csv) · [Firm results and fees](firms.csv) · [Trade statistics](partition.csv) · [All scores](scores.csv)

Partition diagnostics use net NQ points, annualized daily Sharpe including flat days, same-fill long trend and expected random direction at those fills less commissions. Development bias uses the expected maximum of 912 noise trials as a conservative proxy. Later and full samples show no haircut. Skill is net points less trend and bias. These trade diagnostics do not rank accounts.

Run `cargo run --bin jj_momentum` then `python tools/jj_momentum_report.py` from DeepThrust. The verification step uses the archived 8:30 run.
