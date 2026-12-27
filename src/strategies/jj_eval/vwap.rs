use deepthrust::pal::types::Bar;
use std::collections::BTreeMap;

pub type Filters = BTreeMap<String, Vec<bool>>;
pub const ANCHORS: [&str; 6] = ["CME", "0830", "0930", "impulse", "rolling30", "rolling60"];

#[derive(Default)]
struct Moments {
    weight: f64,
    mean: f64,
    m2: f64,
}

impl Moments {
    fn update(&mut self, bar: &Bar) -> (f64, f64) {
        let x = (bar.high + bar.low + bar.close) / 3.;
        let w = bar.volume as f64;
        if w > 0. {
            self.weight += w;
            let delta = x - self.mean;
            self.mean += delta * w / self.weight;
            self.m2 += w * delta * (x - self.mean);
        }
        if self.weight == 0. {
            (f64::NAN, f64::NAN)
        } else {
            (self.mean, (self.m2 / self.weight).max(0.).sqrt())
        }
    }
}

pub struct Series {
    pub mean: Vec<f64>,
    sigma: Vec<f64>,
    age: Vec<usize>,
}

fn anchored(bars: &[Bar], start: usize, first: usize, reset: impl Fn(usize) -> bool) -> Series {
    let mut moments = Moments::default();
    let mut origin = first;
    let mut series = Series {
        mean: vec![],
        sigma: vec![],
        age: vec![],
    };
    for (j, bar) in bars.iter().enumerate() {
        if j >= first && reset(j) {
            moments = Moments::default();
            origin = j;
        }
        let (mean, sigma) = if j >= first {
            moments.update(bar)
        } else {
            (f64::NAN, f64::NAN)
        };
        if j >= start {
            series.mean.push(mean);
            series.sigma.push(sigma);
            series.age.push(j - origin.min(j).max(start));
        }
    }
    series
}

fn rolling(bars: &[Bar], start: usize, n: usize) -> Series {
    let (mean, sigma) = (start..bars.len())
        .map(|j| {
            let Some(a) = (j + 1).checked_sub(n) else {
                return (f64::NAN, f64::NAN);
            };
            let mut moments = Moments::default();
            bars[a..=j]
                .iter()
                .map(|b| moments.update(b))
                .last()
                .unwrap()
        })
        .unzip();
    Series {
        mean,
        sigma,
        age: (0..bars.len() - start).collect(),
    }
}

pub fn levels(bars: &[Bar], start: usize) -> BTreeMap<&'static str, Series> {
    let anchor = bars[start].open;
    let mut side = 0.;
    let resets: Vec<_> = bars[start..]
        .iter()
        .map(|bar| {
            let reset =
                (bar.low <= anchor && bar.high >= anchor) || (bar.close - anchor) * side <= 0.;
            if reset {
                side = bar.close - anchor;
            }
            reset
        })
        .collect();
    BTreeMap::from([
        ("CME", anchored(bars, start, 0, |_| false)),
        ("0830", anchored(bars, start, start, |_| false)),
        ("0930", anchored(bars, start, start + 60, |_| false)),
        (
            "impulse",
            anchored(bars, start, start, |j| resets[j - start]),
        ),
        ("rolling30", rolling(bars, start, 30)),
        ("rolling60", rolling(bars, start, 60)),
    ])
}

pub fn gap_mask(bars: &[Bar], series: &Series, threshold: f64) -> Vec<bool> {
    let anchor = bars[0].open;
    bars.iter()
        .zip(&series.mean)
        .map(|(b, v)| (b.close - anchor).signum() * (b.close - v) > threshold)
        .collect()
}

pub fn expanded(
    bars: &[Bar],
    series: &BTreeMap<&str, Series>,
    points: &[f64],
    bands: &[f64],
    slopes: &[usize],
) -> Filters {
    let mut result = BTreeMap::from([("control".into(), vec![true; bars.len()])]);
    let indices = 0..bars.len();
    let side: Vec<_> = bars
        .iter()
        .map(|b| (b.close - bars[0].open).signum())
        .collect();
    for (&name, s) in series {
        let gap: Vec<_> = indices
            .clone()
            .map(|i| side[i] * (bars[i].close - s.mean[i]))
            .collect();
        let z: Vec<_> = indices
            .clone()
            .map(|i| {
                if s.sigma[i] > 0. {
                    gap[i] / s.sigma[i]
                } else {
                    f64::NAN
                }
            })
            .collect();
        let mut insert = |label: String, values| result.insert(format!("{name}_{label}"), values);
        for &p in points {
            insert(format!("gap{p}"), gap_mask(bars, s, p));
        }
        for &b in bands {
            insert(format!("beyond{b}"), z.iter().map(|v| *v >= b).collect());
            insert(
                format!("inside{b}"),
                indices
                    .clone()
                    .map(|i| s.age[i] > 0 && side[i] == side[i - 1] && z[i - 1] >= b && z[i] < b)
                    .collect(),
            );
            insert(
                format!("fade{b}"),
                indices
                    .clone()
                    .map(|i| {
                        gap[i] > 0.
                            && z[i] < b
                            && (i - s.age[i].min(10)..i).any(|j| side[i] == side[j] && z[j] >= b)
                    })
                    .collect(),
            );
        }
        for &n in slopes {
            let slope = |i| side[i] * (s.mean[i] - s.mean[i - n]) / n as f64;
            for rule in [
                "inward",
                "outward",
                "flat",
                "gap10flat",
                "gap10inward",
                "band1slow",
            ] {
                insert(
                    format!("{rule}{n}"),
                    indices
                        .clone()
                        .map(|i| {
                            if s.age[i] < n {
                                return false;
                            }
                            let v: f64 = slope(i);
                            match rule {
                                "inward" => v < 0.,
                                "outward" => v > 0.,
                                "flat" => v.abs() <= 0.1,
                                "gap10flat" => gap[i] > 10. && v.abs() <= 0.1,
                                "gap10inward" => gap[i] > 10. && v < 0.,
                                _ => z[i] >= 1. && s.age[i] >= 2 * n && v < slope(i - n),
                            }
                        })
                        .collect(),
                );
            }
        }
        insert(
            "cross".into(),
            indices
                .clone()
                .map(|i| {
                    s.age[i] > 0
                        && gap[i] < 0.
                        && side[i] * (bars[i - 1].close - s.mean[i - 1]) >= 0.
                })
                .collect(),
        );
        insert("reclaim".into(), gap.iter().map(|v| *v < 0.).collect());
    }
    for name in ANCHORS.into_iter().filter(|&name| name != "CME") {
        for rule in ["gap0", "gap10", "beyond1", "flat10", "inward5"] {
            let key = format!("{name}_{rule}");
            let mask = result["CME_gap10"]
                .iter()
                .zip(&result[&key])
                .map(|(a, b)| *a && *b)
                .collect();
            result.insert(format!("CME_gap10+{key}"), mask);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bar(price: f64, volume: u64) -> Bar {
        Bar {
            ts_utc: chrono::DateTime::UNIX_EPOCH,
            open: price,
            high: price,
            low: price,
            close: price,
            volume,
        }
    }

    #[test]
    fn weighted_population_moments_ignore_zero_volume() {
        let mut m = Moments::default();
        m.update(&bar(10., 1));
        assert_eq!(m.update(&bar(14., 3)), (13., 3_f64.sqrt()));
        assert_eq!(m.update(&bar(100., 0)), (13., 3_f64.sqrt()));
    }

    #[test]
    fn causal_rolling_with_premarket_and_signal_bar() {
        let mut bars = vec![bar(10., 1); 100];
        bars[60] = bar(70., 1);
        let a = levels(&bars, 60);
        bars[61] = bar(900., 99);
        let b = levels(&bars, 60);
        assert!((a["rolling60"].mean[0] - 11.).abs() < 1e-12);
        assert_eq!(a["rolling60"].mean[0], b["rolling60"].mean[0]);
        assert!(b["0930"].mean[0].is_nan());
        assert_eq!(b["impulse"].mean[0], 70.);
    }
}
