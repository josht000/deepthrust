1. https://www.youtube.com/watch?v=rnk-u1Wcn2A&list=LL&index=9
    - "Beat the Market: An Effective Intraday Momentum Strategy for S&P500 ETF (SPY)", Swiss Finance Institute Research Paper 24-97, 2024. Test on Nasdaq 100, SPY fails during current regime.
2. https://www.youtube.com/watch?v=KHEQ5g55dQ4
    - Futures Fair-Value reclaim 
    - Futures continuation.
    - [Source playbook](futures_fair_price_reversal_and_continuation_jj_simon.html), [research plan](jj_simon_plan.md), and [recovered evaluation findings](futures_fair_price_reversal_and_continuation_findings.md)
3. https://www.youtube.com/watch?v=tSTd_kvNFGw&list=LL&index=6 

    Most popular TradingView indicators (buy/sell signals, line crosses, oscillators and chart tools) on Bitcoin, Ethereum, Solana, gold, EURUSD, USDJPY, the S&P 500 and the Nasdaq 100. Default settings, rebuilt from their own source code, no repainting, on the 1 hour, 4 hour and daily charts, with fees, spread and slippage included: 523,145 signals and 1,119,071 simulated trades.

    Then I raced every indicator against 60 coin-flip traders using the same markets, stop, trend filter and number of trades. Only 14 beat the coin by a real margin (15%+), in both halves of the data, on at least 3 of 4 markets, and on the 4 hour chart too. Here are the best 10.

    🏆 The top 10 (daily chart, 200 EMA trend filter, 1.5 ATR stop, exit on the opposite signal; profit factor after costs vs the coin flip):
    - #10 Optimized Trend Tracker [KivancOzbilgic] · PF 1.57 (coin 1.31)
    - #9 Williams Alligator · PF 1.61 (coin 1.34)
    - #8 Nadaraya-Watson Rational Quadratic Kernel [jdehorty] · PF 1.42 (coin 1.18)
    - #7 Chandelier Exit [everget] · PF 1.66 (coin 1.36)
    - #6 Hull Suite [InSilico] · PF 1.61 (coin 1.31)
    - #5 Ultimate RSI [LuxAlgo] · PF 1.50 (coin 1.21)
    - #4 Zero-Lag MA Trend Levels [ChartPrime] · PF 1.76 (coin 1.37)
    - #3 EMA 9 / 21 Cross · PF 1.78 (coin 1.33)
    - #2 AlphaTrend [KivancOzbilgic] · PF 2.03 (coin 1.44)
    - #1 Donchian Channels · PF 2.11 (coin 1.46)

    What the test showed:
    • On the 1 hour chart almost nothing worked after costs. The daily chart was best.
    • The 200 EMA filter did a lot of the work: even random entries made money with it on the daily chart.
    • The profits came mostly from longs (typical PF about 2 for longs, 1.1 for shorts in the top 10).
    • Every top-10 indicator lost more trades than it won (win rates 30–36%). The edge came from letting winners run.
    • The simplest tools won: Donchian Channels and two EMAs beat every machine-learning indicator in the test.