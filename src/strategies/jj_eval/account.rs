use super::signals::Policy;
use deepthrust::pal::{
    engine::{ExitReason, Trade},
    types::Bar,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Deserialize, Serialize)]
pub struct Firm {
    pub days: usize,
    pub best_pct: u32,
    pub intraday: bool,
    pub fee: u32,
    pub activation: u32,
}
#[derive(Deserialize, Serialize)]
pub struct Config {
    pub sessions: usize,
    pub target: f64,
    pub drawdown: f64,
    pub firms: BTreeMap<String, Firm>,
    pub baseline: Policy,
    pub variants: BTreeMap<String, Policy>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Day {
    pub net: f64,
    pub peak: f64,
    pub low: f64,
    pub traded: bool,
}
impl Day {
    pub fn from_trade(t: &Trade, bars: &[Bar]) -> Self {
        let mut peak = t.pnl_usd.max(0.);
        let mut low = t.pnl_usd.min(0.);
        for (i, b) in bars
            .iter()
            .enumerate()
            .take(t.exit_bar + 1)
            .skip(t.entry_bar)
        {
            if i == t.exit_bar && t.reason == ExitReason::Stop {
                break;
            }
            let mark = |p: f64| (p - t.entry_px) * t.dir.sign() * 20. - 2.;
            if i != t.exit_bar || t.reason != ExitReason::Target {
                peak = peak.max(mark(b.high)).max(mark(b.low));
            }
            low = low.min(mark(b.low)).min(mark(b.high));
        }
        Self {
            peak,
            low,
            net: t.pnl_usd,
            traded: true,
        }
    }
}
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Outcome {
    Pass,
    Breach,
    Unresolved,
}
pub fn replay(c: &Config, f: &Firm, days: &[Day], risk: f64) -> (Outcome, usize) {
    let mut balance = 0.;
    let mut floor = -c.drawdown;
    let mut best = 0_f64;
    let mut trades = 0;
    for (i, d) in days.iter().enumerate() {
        if !d.traded || balance - floor <= risk {
            continue;
        }
        trades += 1;
        // Conservative peak before trough assumption for intraday trailing.
        if f.intraday {
            floor = floor.max((balance + d.peak - c.drawdown).min(0.));
        }
        if balance + d.low <= floor {
            return (Outcome::Breach, i + 1);
        }
        balance += d.net;
        best = best.max(d.net);
        floor = floor.max((balance - c.drawdown).min(0.));
        if balance >= c.target
            && trades >= f.days
            && (f.best_pct == 100 || best * 100. <= balance * f.best_pct as f64)
        {
            return (Outcome::Pass, i + 1);
        }
    }
    (Outcome::Unresolved, days.len())
}
