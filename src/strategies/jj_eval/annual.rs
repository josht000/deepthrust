use super::{account::Day, signals};
use deepthrust::pal::{
    engine::{ExitReason, Trade},
    types::Bar,
};

#[derive(Clone, Copy, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Variant {
    Control,
    Retest { wait: usize, tolerance: u32 },
    Swing { max_stop: u32, buffer: u32 },
    MicroControl,
    Partial { micros: u32, first_target: u32 },
}

fn retest(
    bars: &[Bar],
    signal: usize,
    level: f64,
    d: f64,
    wait: usize,
    tolerance: u32,
) -> Option<usize> {
    let anchor = bars[0].open;
    for i in signal + 1..=(signal + wait).min(bars.len() - 2) {
        let b = &bars[i];
        let near = if d > 0. { b.low } else { b.high };
        let favorable = if d > 0. { b.high } else { b.low };
        if (favorable - anchor) * d >= 0. {
            break;
        }
        if (near - level) * d <= tolerance as f64 * 0.25 && (b.close - level) * d > 0. {
            return Some(i);
        }
    }
    None
}

pub fn simulate(
    bars: &[Bar],
    setup: Option<&(Trade, Option<f64>)>,
    variant: Variant,
) -> Option<(Day, Trade, f64)> {
    let (base, broken) = setup?;
    let signal = base.entry_bar - 1;
    let d = base.dir.sign();
    let mut trade = signals::rebracket(bars, base, 90, 150);
    let mut path = match variant {
        Variant::Retest { wait, tolerance } => {
            let i = retest(bars, signal, (*broken)?, d, wait, tolerance)?;
            let fill = bars[i + 1].open + d * 0.25;
            if (bars[0].open - fill) * d < 37.5 {
                return None;
            }
            trade = signals::execute(bars, i, base.dir, fill, 90, 37.5, true);
            Day::from_trade(&trade, bars)
        }
        Variant::Swing { max_stop, buffer } => {
            let extreme = |i: usize| if d > 0. { bars[i].low } else { bars[i].high };
            let i = (signal.saturating_sub(20).max(1)..signal)
                .rev()
                .find(|&i| {
                    (extreme(i) - extreme(i - 1)) * d < 0. && (extreme(i) - extreme(i + 1)) * d < 0.
                })?;
            let ticks = (base.entry_px - extreme(i)) * d * 4. + buffer as f64;
            if ticks <= 0. || ticks > max_stop as f64 {
                return None;
            }
            trade = signals::rebracket(bars, base, ticks as u32, 150);
            Day::from_trade(&trade, bars)
        }
        Variant::Partial {
            micros,
            first_target,
        } => {
            let first = signals::rebracket(bars, base, 90, first_target);
            if first.reason != ExitReason::Target {
                Day::from_trade(&trade, bars)
            } else {
                let f = micros as f64 / 10.;
                let entry = first.entry_px;
                let mut path = Day::from_trade(&first, bars);
                let mark = |px: f64| (px - entry) * d * 20.;
                let locked = f * mark(first.exit_px);
                let stop = entry;
                let target = entry + 37.5 * d;
                // The runner's replacement stop is active from the next minute.
                let mut exit = bars.last()?.close;
                let mut end = bars.len() - 1;
                let already_target =
                    trade.reason == ExitReason::Target && trade.exit_bar == first.exit_bar;
                for (i, b) in bars
                    .iter()
                    .enumerate()
                    .skip(first.exit_bar + 1)
                    .take(if already_target { 0 } else { bars.len() })
                {
                    let (bad, good) = if d > 0. {
                        (b.low, b.high)
                    } else {
                        (b.high, b.low)
                    };
                    if (bad - stop) * d <= 0. {
                        exit = if (b.open - stop) * d < 0. {
                            b.open
                        } else {
                            stop - 0.25 * d
                        };
                        end = i;
                        break;
                    }
                    path.low = path.low.min(locked + (1. - f) * mark(bad) - 4.);
                    if (good - target) * d >= 0.25 {
                        exit = target;
                        end = i;
                        break;
                    }
                    path.peak = path.peak.max(locked + (1. - f) * mark(good) - 4.);
                }
                if already_target {
                    exit = target;
                    end = first.exit_bar;
                }
                path.net = locked + (1. - f) * mark(exit) - 4.;
                path.low = path.low.min(path.net);
                path.peak = path.peak.max(path.net);
                trade.exit_bar = end;
                trade.exit_px = entry + d * (locked + (1. - f) * mark(exit)) / 20.;
                path
            }
        }
        _ => Day::from_trade(&trade, bars),
    };
    if matches!(variant, Variant::MicroControl | Variant::Partial { .. }) {
        // Ten MNQ match the NQ price exposure, with $15 modeled round trip.
        path.net -= 11.;
        path.low -= 11.;
        path.peak -= 11.;
    }
    Some((path, trade, broken.unwrap_or_default()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retest_uses_later_confirmed_bars_and_stops_if_anchor_trades() {
        let bar = |open, low, high, close| Bar {
            ts_utc: chrono::DateTime::UNIX_EPOCH,
            open,
            low,
            high,
            close,
            volume: 1,
        };
        let mut bars = [
            bar(110., 110., 110., 110.),
            bar(100., 99., 101., 101.),
            bar(102., 101., 105., 103.),
            bar(103., 100., 104., 102.),
            bar(102., 101., 104., 103.),
        ];
        assert_eq!(retest(&bars, 1, 100., 1., 1, 0), None);
        assert_eq!(retest(&bars, 1, 100., 1., 2, 0), Some(3));
        assert_eq!(retest(&bars, 1, 100., 1., 2, 4), Some(2));
        bars[2].high = 110.;
        assert_eq!(retest(&bars, 1, 100., 1., 2, 0), None);
    }
}
