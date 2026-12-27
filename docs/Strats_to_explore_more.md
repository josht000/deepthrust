# Strats to explore more

## General Considerstions

- Adding a technical indicator such as HMM, 200 EMA for regime filtering if not already done. 
- Add volume indicators for confirmation such as Volumatic Vidya or Volumatic Trend from Tradingview. 
- For intraday strats, test different time frames, 1/3/5/15/30 min, 1 hour, 4 hour and daily timeframes. 
- Trade mangement: For those strats that are held for a long time, consider trailing stops of various lengths and Adding to winners with a perodic .5R if the trade is going well. Cutting losers quickly.
- Add these: BTC/USD, ETH/USD, SOL, five coins never used for tuning (BNB, XRP, DOGE, ADA, LINK), GLD, silver, EURUSD, USDJPY, NDX, SLV, DOW.
- Report metrics from specific symbols separately as well as in aggregate as a portfolio 
- For technical (especially price action) strats with fixed profit targets try trailing stops, support zones, and other varible profit target methods. See [fn detect_sweep](file:///c%3A/data/trading/deepthrust/src/pal/setups.rs#L578)
- Do a K-fold 5x study to balance out the time (length) discrepancy between our current dev and test sets and report average of this study.
- if at all possible test a short biased strategy by flipping the entry and exit signals and combine the long+short returns into one strategy. Since you'll never hold the same asset long and short simulateously this makes sense. 

## Strategies 

- **S063 VIX MA Cross**
    * Strong trend following - good sharp drawdown rejection
- **S103 Yield Curve 10y v 2y** 
    * Outperforms SPY on raw returns but some variations have high DD. Technically unvalidated because it might have enough edge in all markets to beat benchmarks like SPY consistently.
    * Add one or two loss-control conditions. make them answer a specific question—which losses do they avoid, and what gains do they sacrifice?
- **s059_insider_cluster**
    * Very high PF on test and dev
    * Max draw down >40%
    * CAGR test >80%
    * SEC filing rules changed to force insiders to report in 2023, prior it was voluntary. So might just need one big DEV batch of data for that time and forward. 

-----------------------------------------------------------

- **PAL_Sweep_Reclaim**
    * on NQ 1Hr, best all rounder strategy, very low max DD with CAGR >36% but only on the close of wich is tricky to implement quickly enough. 
- **g095_ssa_trend**
    * high cagr on test with -19% max dd on test - especially tv20 variant. 
- **PAL short_chart15 5m ES/NQ futures**
    * Sweep and reclaim: variant short_chart15
- **PAL filt_ny ES/NQ futures**
    * Sweep and reclaim. CAGR: 22.4% / 12.6%
- **PAL chart15m**
    * sweep and reclaim. CAGR: 31.8% / 23.1%
- **PAL chart1h_t15m**
    * sweep and reclaim. CAGR: 34.6% / 24.9%
- **PAL chart1h**
    * sweep and reclaim. CAGR: 37.9% / 49.4%

## Summary from https://www.youtube.com/watch?v=S4lSxfH_wbg - Top 5 Volume Indicators on TradingView (Tested With UT Bot Alerts)

Volume tells you something price can't: whether anyone is actually behind the move. I took UT Bot Alerts (QuantNomad), one of the most popular buy/sell indicators on TradingView, and gave it a partner: five volume indicators, one at a time, each one deciding which UT Bot signals to take. Bitcoin, Ethereum, Solana, five coins never used for tuning (BNB, XRP, DOGE, ADA, LINK), gold, EURUSD, the S&P 500 and the Nasdaq 100, on the 15 minute, 1 hour, 4 hour and daily charts: 1,056 backtests, 2.6 million trades, fees and spread included.

On the 4 hour chart UT Bot alone broke even (profit factor 1.02). The ranking is the average 4h profit factor on 2021–2024 (where each rule was picked), 2025–2026 and the unseen coins:

* #5 Volume Flow Indicator [LazyBear] — 1.01 · 1.13 · 1.06
* #4 Money Flow Profile [LuxAlgo] — 1.08 · 1.15 · 1.12
* #3 Volume SuperTrend AI [Zeiierman] — 1.16 · 1.13 · 1.13
* #2 Volumatic Trend [ChartPrime] — 1.22 · 1.17 · 1.15
* #1 Volumatic VIDYA [BigBeluga] — 1.21 · 1.26 · 1.12

Best stack: UT Bot + 200 EMA + Volumatic VIDYA, 1.33 on 2025–2026. Where it doesn't work: 15m and 1h (fees), EURUSD 4h (spread), and the daily chart was mixed.

### Lessons learned:
- Combine a decently fast signal with at least a break even profit on some time frame with a regime filter (200 EMA), and a confirmation volume indicator. 
- This stacking of several small "experts" creates a robust system. keeps you from getting stopped out in choppy markets and giving back all profit. Still not a very high hit rate BUT these are TREND FOLLOWERS so we are required to ride the winners for longer, cut losers quickly. 
- 
