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
    #[serde(default)]
    pub retry_usd: Option<u32>,
    pub activation: u32,
}
impl Firm {
    pub fn expected_cost(&self, starts: usize, passes: usize, breaches: usize) -> Option<f64> {
        (passes > 0).then(|| {
            let retry = self.retry_usd.unwrap_or(self.fee) as f64;
            let timeouts = starts - passes - breaches;
            self.fee as f64
                + self.activation as f64
                + (breaches as f64 * retry + timeouts as f64 * self.fee as f64) / passes as f64
        })
    }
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
#[cfg(test)]
pub fn replay(c: &Config, f: &Firm, days: &[Day]) -> (Outcome, usize) {
    let grouped: Vec<_> = days.iter().map(|d| vec![*d]).collect();
    replay_windows(c, f, &grouped)
}

pub fn replay_windows(c: &Config, f: &Firm, days: &[Vec<Day>]) -> (Outcome, usize) {
    let mut balance = 0.;
    let mut floor = -c.drawdown;
    let mut best = 0_f64;
    let mut active_days = 0;
    for (i, blocks) in days.iter().enumerate() {
        let opening = balance;
        let mut active = false;
        for d in blocks.iter().take(3) {
            if !d.traded || balance - floor <= 0. {
                continue;
            }
            if !active {
                active_days += 1;
                active = true;
            }
            // Conservative peak before trough assumption for intraday trailing.
            if f.intraday {
                floor = floor.max((balance + d.peak - c.drawdown).min(0.));
            }
            if balance + d.low <= floor {
                return (Outcome::Breach, i + 1);
            }
            balance += d.net;
            if f.intraday {
                floor = floor.max((balance - c.drawdown).min(0.));
            }
            if balance >= c.target
                && active_days >= f.days
                && (f.best_pct == 100
                    || best.max(balance - opening) * 100. <= balance * f.best_pct as f64)
            {
                return (Outcome::Pass, i + 1);
            }
        }
        best = best.max(balance - opening);
        floor = floor.max((balance - c.drawdown).min(0.));
    }
    (Outcome::Unresolved, days.len())
}
