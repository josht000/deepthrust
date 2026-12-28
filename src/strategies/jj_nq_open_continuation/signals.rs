use chrono::Duration;
use deepthrust::pal::{
    engine::{
        BarCtx, CostModel, Direction, Entry, ExitReason, OrderSpec, Target, Trade,
        run_order_with_entry_target,
    },
    types::{Bar, Market},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Structure {
    Range,
    Swing,
    None,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Sizing {
    Range,
    Body,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
pub struct Policy {
    pub bias_hours: i64,
    pub range_minutes: usize,
    pub structure: Structure,
    pub sizing_measure: Sizing,
    pub stop_points: f64,
    pub target_points: f64,
    pub wide_points: f64,
    pub contracts: u32,
}

#[derive(Default)]
pub struct Signal {
    pub status: &'static str,
    pub prior_move: Option<f64>,
    pub level: Option<f64>,
    pub dir: Option<Direction>,
    pub wide: bool,
}

fn swing(bars: &[Bar], dir: Direction) -> Option<f64> {
    let mut level: Option<f64> = None;
    let d = dir.sign();
    let price = |b: &Bar| if d > 0. { b.high } else { b.low };
    for (i, bar) in bars.iter().enumerate() {
        if level.is_some_and(|v| d * (bar.close - v) > 0.) {
            level = None;
        }
        if i >= 2 && bars[i].ts_utc - bars[i - 2].ts_utc == Duration::minutes(2) {
            let middle = price(&bars[i - 1]);
            if d * (middle - price(bar)) > 0. && d * (middle - price(&bars[i - 2])) > 0. {
                level = Some(middle);
            }
        }
    }
    level
}

pub fn signal(bars: &[Bar], k: usize, p: Policy) -> Signal {
    let mut s = Signal {
        status: "missing_history",
        ..Signal::default()
    };
    let b = &bars[k];
    let prev = &bars[k - 1];
    let body = b.close - b.open;
    s.wide = match p.sizing_measure {
        Sizing::Range => b.high - b.low,
        Sizing::Body => body.abs(),
    } > p.wide_points;
    if p.bias_hours > 0 {
        let ts = b.ts_utc - Duration::hours(p.bias_hours);
        let Ok(j) = bars[..k].binary_search_by_key(&ts, |v| v.ts_utc) else {
            return s;
        };
        s.prior_move = Some(prev.close - bars[j].open);
    }
    let dir = if body > 0. {
        Direction::Long
    } else if body < 0. {
        Direction::Short
    } else {
        s.status = "doji";
        return s;
    };
    s.level = match p.structure {
        Structure::Range => {
            let Some(start) = k.checked_sub(p.range_minutes) else {
                return s;
            };
            if b.ts_utc - bars[start].ts_utc != Duration::minutes(p.range_minutes as i64) {
                return s;
            }
            Some(
                bars[start..k]
                    .iter()
                    .map(|v| if body > 0. { v.high } else { v.low })
                    .reduce(if body > 0. { f64::max } else { f64::min })
                    .unwrap(),
            )
        }
        Structure::Swing => swing(&bars[..k], dir),
        Structure::None => None,
    };
    if s.prior_move.is_some_and(|m| m * body >= 0.) {
        s.status = "bias";
    } else if !matches!(p.structure, Structure::None)
        && !s.level.is_some_and(|level| (b.close - level) * body > 0.)
    {
        s.status = "structure";
    } else {
        s.status = "trade";
        s.dir = Some(dir);
    }
    s
}

pub fn execute(bars: &[Bar], p: Policy, dir: Direction, wide: bool) -> (Trade, u32, f64, f64, f64) {
    let costs = CostModel::for_market(Market::Nq);
    let factor = if wide { 2. } else { 1. };
    let size = if wide { p.contracts / 2 } else { p.contracts };
    let fill = bars[1].open + dir.sign() * costs.tick_size;
    let spec = OrderSpec {
        dir,
        entry: Entry::Market,
        stop: fill - dir.sign() * p.stop_points * factor,
        target: Target::Fixed(fill + dir.sign() * p.target_points * factor),
        size: size.into(),
        time_exit_minutes: 0,
        cancel_after_minutes: 0,
    };
    let ctx: Vec<_> = (0..bars.len())
        .map(|i| BarCtx {
            session: 0,
            minute_global: i as u64,
            pre_roll: false,
            last_before_roll: false,
        })
        .collect();
    let trade = run_order_with_entry_target(bars, &ctx, 0, &spec, &costs, true);
    let fee = 2. * costs.commission_per_side * f64::from(size);
    let mark = |px| (px - trade.entry_px) * dir.sign() * 20. * f64::from(size) - fee;
    let (mut low, mut high) = (trade.pnl_usd.min(0.), trade.pnl_usd.max(0.));
    for (i, b) in bars
        .iter()
        .enumerate()
        .take(trade.exit_bar + 1)
        .skip(trade.entry_bar)
    {
        if i == trade.exit_bar && trade.reason == ExitReason::Stop {
            break;
        }
        low = low.min(mark(if dir.sign() > 0. { b.low } else { b.high }));
        if i != trade.exit_bar || trade.reason != ExitReason::Target {
            high = high.max(mark(if dir.sign() > 0. { b.high } else { b.low }));
        }
    }
    (trade, size, fee, low, high)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture(sign: f64) -> (Vec<Bar>, Policy) {
        let k = 360;
        let bars = (0..k + 4)
            .map(|i| {
                let x = |p| 20_000. + sign * p;
                let open = x(if i == 0 {
                    20.
                } else if i >= k + 1 {
                    11.
                } else {
                    0.
                });
                let close = x(if i == k {
                    10.
                } else if i == 0 {
                    20.
                } else if i >= k + 1 {
                    11.
                } else {
                    0.
                });
                let hi = x(if i == k {
                    12.
                } else if i == 0 {
                    22.
                } else if i >= k + 1 {
                    13.
                } else {
                    10.
                });
                let lo = x(if i == k {
                    -13.
                } else if i == 0 {
                    18.
                } else if i >= k + 1 {
                    10.
                } else {
                    -2.
                });
                Bar {
                    ts_utc: chrono::DateTime::UNIX_EPOCH + Duration::minutes(i as i64),
                    open,
                    high: hi.max(lo),
                    low: hi.min(lo),
                    close,
                    volume: 1,
                }
            })
            .collect();
        let p = Policy {
            bias_hours: 6,
            range_minutes: 5,
            structure: Structure::Range,
            sizing_measure: Sizing::Range,
            stop_points: 25.,
            target_points: 38.,
            wide_points: 25.,
            contracts: 2,
        };
        (bars, p)
    }
    #[test]
    fn strict_break_mirror_and_next_open_sizing() {
        for d in [1., -1.] {
            let (mut bars, p) = fixture(d);
            assert_eq!(signal(&bars, 360, p).status, "structure");
            bars[360].close += 0.25 * d;
            let s = signal(&bars, 360, p);
            assert_eq!(s.dir.unwrap().sign(), d);
            assert!(!s.wide);
            let (t, n, fee, _, _) = execute(&bars[360..], p, s.dir.unwrap(), s.wide);
            assert_eq!(
                (t.entry_bar, t.entry_px, n, fee),
                (1, 20000. + 11.25 * d, 2, 8.)
            );
            if d > 0. {
                bars[360].high += 0.25;
            } else {
                bars[360].low -= 0.25;
            }
            let s = signal(&bars, 360, p);
            assert!(s.wide);
            assert_eq!(execute(&bars[360..], p, s.dir.unwrap(), s.wide).1, 1);
        }
    }
    #[test]
    fn later_bars_cannot_rescue_or_change_opening_signal() {
        let (mut b, p) = fixture(1.);
        let before = signal(&b, 360, p);
        b[361].open += 10000.;
        b[362].close -= 10000.;
        let after = signal(&b, 360, p);
        assert_eq!(
            (before.status, before.level, before.prior_move),
            (after.status, after.level, after.prior_move)
        );
    }
    #[test]
    fn swing_requires_confirmation_and_is_consumed_by_close() {
        let (mut bars, _) = fixture(1.);
        bars[357].high = 20_011.;
        assert_eq!(swing(&bars[356..358], Direction::Long), None);
        bars[359].high = 20_012.;
        assert_eq!(swing(&bars[356..360], Direction::Long), Some(20_011.));
        bars[359].close = 20_011.25;
        assert_eq!(swing(&bars[356..360], Direction::Long), None);
    }
}
