use deepthrust::pal::{
    engine::*,
    types::{Bar, Market},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Deserialize, Serialize, Debug)]
#[serde(rename_all = "snake_case")]
pub enum EntryRule {
    Bos,
    Displacement,
    Either,
    Sequence,
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug)]
pub struct Policy {
    pub entry: EntryRule,
    pub stop_ticks: u32,
    pub reward_ticks: u32,
}

pub fn first_trade(bars: &[Bar], policy: Policy) -> Option<Trade> {
    let anchor = bars.first()?.open;
    let mut swing = None;
    let mut displaced = false;
    let mut side = 0.;
    for (i, b) in bars.iter().enumerate() {
        if i == 0 || (b.low <= anchor && b.high >= anchor) || (b.close - anchor) * side <= 0. {
            side = b.close - anchor;
            swing = None;
            displaced = false;
            continue;
        }
        if i + 1 == bars.len() {
            break;
        }
        let a = &bars[i - 1];
        let short = side > 0.;
        let dir = if short {
            Direction::Short
        } else {
            Direction::Long
        };
        let d = dir.sign();
        let body = (b.close - b.open) * d;
        let prev = (a.open - a.close) * d;
        let disp = prev > 0.
            && body > prev
            && if short {
                b.close < a.low
            } else {
                b.close > a.high
            };
        let bos = swing.is_some_and(|x: f64| (b.close - x) * d > 0.);
        if bos {
            swing = None;
        }
        let enter = match policy.entry {
            EntryRule::Bos => bos,
            EntryRule::Displacement => disp,
            EntryRule::Either => bos || disp,
            EntryRule::Sequence => bos && displaced,
        };
        displaced |= disp;
        // Only a later close can break a newly confirmed pivot.
        if i >= 2 {
            let left = &bars[i - 2];
            if short && a.low < left.low && a.low < b.low && a.low > anchor {
                swing = Some(a.low);
            }
            if !short && a.high > left.high && a.high > b.high && a.high < anchor {
                swing = Some(a.high);
            }
        }
        if !enter {
            continue;
        }
        let fill = bars[i + 1].open + d * 0.25;
        let reward = policy.reward_ticks as f64 * 0.25;
        if (anchor - fill) * d < reward {
            continue;
        }
        let ctx: Vec<_> = (0..bars.len())
            .map(|j| BarCtx {
                session: 0,
                minute_global: j as u64,
                pre_roll: false,
                last_before_roll: false,
            })
            .collect();
        return Some(run_order(
            bars,
            &ctx,
            i,
            &OrderSpec {
                dir,
                entry: Entry::Market,
                stop: fill - d * 0.25 * policy.stop_ticks as f64,
                target: Target::Fixed(fill + d * reward),
                time_exit_minutes: 0,
                cancel_after_minutes: 0,
                size: 1.,
            },
            &CostModel::for_market(Market::Nq),
        ));
    }
    None
}
