//! Limits of a value, and the colors past them.
pub use margo_themes_base::thresholds::*;

use super::*;
use rune_kit::Hsv;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Rule {
    pub slot: usize,
    pub key: String,
    pub below: bool,
    pub value: f32,
    pub rgb: [u8; 3],
}

impl Rule {
    pub fn color(&self) -> Color {
        Hsv::from_srgb8(self.rgb).to_color()
    }

    pub fn arrow(&self) -> &'static str {
        if self.below { "↓" } else { "↑" }
    }

    pub fn applies(&self, slot: usize, key: &str) -> bool {
        self.slot == slot && self.key == key
    }
}

// Thresholds are mapped into the same coordinates as the animated plot.
// Keep boundaries outside the visible range so they cannot trigger at a clamped endpoint.
#[derive(Clone, Default)]
pub struct Bands {
    pub low: Vec<(f32, Color)>,
    pub high: Vec<(f32, Color)>,
}

impl Bands {
    pub fn new(rules: &[Rule], slot: usize, key: &str, min: f32, max: f32) -> Self {
        let mut bands = Self::default();
        for r in rules.iter().filter(|r| r.applies(slot, key)) {
            let dest = if r.below {
                &mut bands.low
            } else {
                &mut bands.high
            };
            dest.push(((r.value - min) / (max - min), r.color()));
        }
        for list in [&mut bands.low, &mut bands.high] {
            list.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
        bands
    }

    pub fn guides(&self) -> impl Iterator<Item = (f32, Color)> + '_ {
        self.low
            .iter()
            .chain(&self.high)
            .copied()
            .filter(|(x, _)| (0.0..=1.0).contains(x))
    }

    pub fn empty(&self) -> bool {
        self.low.is_empty() && self.high.is_empty()
    }

    pub fn low_color(&self, x: f32) -> Option<Color> {
        self.low
            .get(self.low.partition_point(|(limit, _)| *limit < x))
            .map(|&(_, c)| c)
    }

    pub fn at(&self, x: f32) -> Option<Color> {
        self.low_color(x).or_else(|| {
            self.high[..self.high.partition_point(|(limit, _)| *limit <= x)]
                .last()
                .map(|&(_, c)| c)
        })
    }

    // Return fractional spans in drawing order, including for descending lines.
    pub fn spans(&self, from: f32, to: f32, base: Color) -> Vec<(f32, f32, Color)> {
        let mut cuts = vec![0.];
        if from != to {
            for list in [&self.low, &self.high] {
                let first = list.partition_point(|(x, _)| *x <= from.min(to));
                for &(x, _) in &list[first..] {
                    if x >= from.max(to) {
                        break;
                    }
                    cuts.push((x - from) / (to - from));
                }
            }
        }
        if to < from {
            cuts[1..].reverse()
        }
        cuts.push(1.);
        cuts.windows(2)
            .map(|p| {
                let x = from + (to - from) * f32::midpoint(p[0], p[1]);
                (p[0], p[1], self.at(x).unwrap_or(base))
            })
            .collect()
    }
}

pub fn active_value<'a>(
    rules: &'a [Rule],
    slot: usize,
    key: &str,
    value: Option<f32>,
) -> Option<&'a Rule> {
    let value = value.filter(|v| v.is_finite())?;
    rules
        .iter()
        .filter(|r| {
            r.applies(slot, key)
                && if r.below {
                    value <= r.value
                } else {
                    value >= r.value
                }
        })
        .min_by(|a, b| (a.value - value).abs().total_cmp(&(b.value - value).abs()))
}

#[derive(Default)]
pub struct Editor {
    pub slot: Option<usize>,
    pub editing: Option<usize>,
    pub below: bool,
    pub input: rune::TextEdit,
    pub rgb: [u8; 3],
    pub error: &'static str,
}

pub fn marked(label: &str, alert: Option<&Rule>, show: bool) -> String {
    match alert {
        Some(rule) if show => format!("{} {label}", rule.arrow()),
        _ => label.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threshold_spans_follow_history_in_both_directions() {
        let make = |value, below, rgb| Rule {
            slot: 0,
            key: "temp".into(),
            value,
            below,
            rgb,
        };
        let rules = [
            make(60., false, [255, 0, 0]),
            make(0., true, [0, 100, 255]),
            make(40., false, [255, 150, 0]),
        ];
        let b = Bands::new(&rules, 0, "temp", -20., 60.);
        let base = ink(1.);
        let (cold, warm, hot) = (rules[1].color(), rules[2].color(), rules[0].color());
        assert_eq!(
            b.spans(0., 1., base),
            vec![(0., 0.25, cold), (0.25, 0.75, base), (0.75, 1., warm)]
        );
        assert_eq!(
            b.spans(1., 0., base),
            vec![(0., 0.25, warm), (0.25, 0.75, base), (0.75, 1., cold)]
        );
        assert_eq!(b.at(1.), Some(hot));
        assert_eq!(b.at(0.25), Some(cold));
        assert_eq!(b.spans(0.75, 0.75, base), vec![(0., 1., warm)]);
        assert_eq!(b.at(0.5), None);
        assert!(Bands::new(&rules, 1, "temp", 0., 1.).empty());
        assert!(Bands::new(&rules, 0, "other", 0., 1.).empty());
        let normal = Bands::new(&rules, 0, "temp", 10., 30.);
        assert_eq!(normal.at(0.), None);
        assert_eq!(normal.at(1.), None);
    }
}
