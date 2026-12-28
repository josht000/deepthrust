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

#[cfg(test)]
pub fn first_trade(bars: &[Bar], policy: Policy) -> Option<Trade> {
    trade_with_fill(bars, policy, false)
}
pub fn trade_with_fill(bars: &[Bar], policy: Policy, entry_target: bool) -> Option<Trade> {
    filtered_trade(bars, policy, entry_target, 1, |_, _, _| true)
}

pub fn filtered_trade(
    bars: &[Bar],
    policy: Policy,
    entry_target: bool,
    radius: usize,
    qualify: impl FnMut(usize, usize, f64) -> bool,
) -> Option<Trade> {
    qualified_trade(bars, policy, entry_target, radius, None, qualify)
}

pub fn qualified_trade(
    bars: &[Bar],
    policy: Policy,
    entry_target: bool,
    radius: usize,
    target_levels: Option<(&[f64], f64)>,
    qualify: impl FnMut(usize, usize, f64) -> bool,
) -> Option<Trade> {
    qualified_setup(bars, policy, entry_target, radius, target_levels, qualify)
        .map(|(trade, _)| trade)
}

pub fn qualified_setup(
    bars: &[Bar],
    policy: Policy,
    entry_target: bool,
    radius: usize,
    target_levels: Option<(&[f64], f64)>,
    mut qualify: impl FnMut(usize, usize, f64) -> bool,
) -> Option<(Trade, Option<f64>)> {
    let mut start = 0;
    let anchor = bars.first()?.open;
    let mut swing = None;
    let mut displaced = false;
    let mut side = 0.;
    for (i, b) in bars.iter().enumerate() {
        if i == 0 || (b.low <= anchor && b.high >= anchor) || (b.close - anchor) * side <= 0. {
            start = i;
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
        let broken = swing.filter(|x: &f64| (b.close - x) * d > 0.);
        let bos = broken.is_some();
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
        if i >= 2 * radius {
            let mid = i - radius;
            let pivot = &bars[mid];
            let mut neighbors = (i - 2 * radius..=i).filter(|&k| k != mid);
            if short && pivot.low > anchor && neighbors.all(|k| pivot.low < bars[k].low) {
                swing = Some(pivot.low);
            } else if !short && pivot.high < anchor && neighbors.all(|k| pivot.high > bars[k].high)
            {
                swing = Some(pivot.high);
            }
        }
        if !enter || !qualify(start, i, -d) {
            continue;
        }
        let fill = bars[i + 1].open + d * 0.25;
        let reward = if let Some((levels, min_r)) = target_levels {
            let reward = ((levels[i] * 4.).round() / 4. - fill) * d;
            if !reward.is_finite()
                || reward <= 0.
                || reward < min_r * policy.stop_ticks as f64 * 0.25
            {
                continue;
            }
            reward
        } else {
            policy.reward_ticks as f64 * 0.25
        };
        if (anchor - fill) * d < reward {
            continue;
        }
        return Some((
            execute(bars, i, dir, fill, policy.stop_ticks, reward, entry_target),
            broken,
        ));
    }
    None
}

pub fn rebracket(bars: &[Bar], trade: &Trade, stop_ticks: u32, target_ticks: u32) -> Trade {
    execute(
        bars,
        trade.entry_bar - 1,
        trade.dir,
        trade.entry_px,
        stop_ticks,
        target_ticks as f64 * 0.25,
        true,
    )
}

pub(super) fn execute(
    bars: &[Bar],
    signal: usize,
    dir: Direction,
    fill: f64,
    stop_ticks: u32,
    reward: f64,
    entry_target: bool,
) -> Trade {
    let d = dir.sign();
    let ctx: Vec<_> = (0..bars.len())
        .map(|j| BarCtx {
            session: 0,
            minute_global: j as u64,
            pre_roll: false,
            last_before_roll: false,
        })
        .collect();
    run_order_with_entry_target(
        bars,
        &ctx,
        signal,
        &OrderSpec {
            dir,
            entry: Entry::Market,
            stop: fill - d * 0.25 * stop_ticks as f64,
            target: Target::Fixed(fill + d * reward),
            time_exit_minutes: 0,
            cancel_after_minutes: 0,
            size: 1.,
        },
        &CostModel::for_market(Market::Nq),
        entry_target,
    )
}
