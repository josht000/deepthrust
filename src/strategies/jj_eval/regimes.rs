use super::{account::Day, signals};
use deepthrust::pal::{
    engine::{Direction, Trade},
    types::Bar,
};

#[derive(Clone, Copy, serde::Deserialize)]
pub struct Continuation {
    pub range: usize,
    pub wait: usize,
}

pub fn features(bars: &[Bar], vwap: &[f64], i: usize, d: f64) -> [f64; 5] {
    if i < 20 {
        return [0.; 5];
    }
    let close = bars[i].close;
    let persistence = (i - 14..=i)
        .filter(|&j| (bars[j].close - vwap[j]) * d > 0.)
        .count() as f64
        / 15.;
    let noise: f64 = bars[i - 20..=i]
        .windows(2)
        .map(|w| (w[1].close - w[0].close).abs())
        .sum();
    let efficiency = if noise > 0. {
        (close - bars[i - 20].close) * d / noise
    } else {
        0.
    };
    let ema = |n| {
        let a = 2. / (n + 1.);
        bars[..=i]
            .iter()
            .fold(bars[0].open, |e, b| e + a * (b.close - e))
    };
    [
        (vwap[i] - vwap[i - 15]) * d,
        persistence,
        efficiency,
        (ema(9.) - ema(21.)) * d,
        (close - ema(9.)) * d,
    ]
}

pub fn continuation(
    bars: &[Bar],
    vwap: &[f64],
    cfg: Continuation,
    earliest_signal: usize,
    required_side: Option<f64>,
) -> Option<(Day, Trade)> {
    let range = bars.get(..cfg.range)?;
    let hi = range
        .iter()
        .map(|b| b.high)
        .fold(f64::NEG_INFINITY, f64::max);
    let lo = range.iter().map(|b| b.low).fold(f64::INFINITY, f64::min);
    for i in cfg.range.max(20).max(earliest_signal)..bars.len() - 1 {
        let (d, level, dir) = if bars[i].close > hi && bars[i - 1].close <= hi {
            (1., hi, Direction::Long)
        } else if bars[i].close < lo && bars[i - 1].close >= lo {
            (-1., lo, Direction::Short)
        } else {
            continue;
        };
        if required_side.is_some_and(|side| side != d) || (vwap[i] - vwap[i - 15]) * d <= 0. {
            continue;
        }
        for j in i + 1..=(i + cfg.wait).min(bars.len() - 2) {
            let b = &bars[j];
            if (b.close - level) * d < 0. {
                break;
            }
            let adverse = if d > 0. { b.low } else { b.high };
            if (adverse - level) * d <= 0.25
                && (b.close - level) * d > 0.
                && (vwap[j] - vwap[j - 15]) * d > 0.
            {
                let fill = bars[j + 1].open + 0.25 * d;
                let trade = signals::execute(bars, j, dir, fill, 90, 37.5, true);
                return Some((Day::from_trade(&trade, bars), trade));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trend_features_ignore_bars_after_signal() {
        let mut bars: Vec<_> = (0..30)
            .map(|i| Bar {
                ts_utc: chrono::DateTime::UNIX_EPOCH,
                open: f64::from(i),
                high: f64::from(i) + 1.,
                low: f64::from(i) - 1.,
                close: f64::from(i),
                volume: 1,
            })
            .collect();
        let mut vw: Vec<_> = (0..30).map(|i| f64::from(i) - 1.).collect();
        let before = features(&bars, &vw, 20, 1.);
        bars[21].close = -9999.;
        vw[22] = 9999.;
        assert_eq!(before, features(&bars, &vw, 20, 1.));
        assert_eq!(&before[..3], &[15., 1., 1.]);
    }
}
