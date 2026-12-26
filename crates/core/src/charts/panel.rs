pub use margo_layout::panel::*;

use super::*;
use layout::Widget;
use std::{
    collections::{HashMap, VecDeque},
    sync::Arc,
};

pub const PERIODS: [usize; 3] = [15, 30, 60];
// One aligned frame per tick, shared by every panel and output window.
#[derive(Clone, Default)]
pub struct History(pub VecDeque<Arc<HashMap<String, f32>>>);

impl History {
    pub fn push(&mut self, sensors: Vec<devices::Sensor>) {
        if self.0.len() >= 60 {
            self.0.pop_front();
        }
        self.0.push_back(Arc::new(
            sensors
                .into_iter()
                .filter_map(|m| Some((m.key, m.value.filter(|v| v.is_finite())?)))
                .collect(),
        ));
    }

    pub fn series(&self, key: &str, period: usize) -> Vec<Option<f32>> {
        self.0
            .iter()
            .skip(self.0.len().saturating_sub(period))
            .map(|frame| frame.get(key).copied())
            .collect()
    }
}

pub fn restore_layouts(layouts: &mut layout::Layouts, work: &work::Work) {
    for r in layouts
        .iter_mut()
        .flatten()
        .filter(|r| kinds::is_chart(r.kind) && r.face == 0)
    {
        let saved = work.config(r.id);
        if r.kind == kinds::CUSTOM_CHART || saved.as_ref().is_some_and(|(_, flag)| *flag == 1) {
            let config = Config::from_saved(*r, saved);
            r.face = config.face();
            // The minima never exceed the smallest old chart. Migrating a
            // packed screen can therefore only shrink a rectangle in place.
            r.constrain();
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Config {
    // The widget look owns these settings, including in exported layouts.
    #[serde(skip)]
    pub look: studio::Look,
    #[serde(default)]
    pub rules: Vec<thresholds::Rule>,
    pub keys: [String; 2],
    /// Names of the user's own for the sensors.
    #[serde(default)]
    pub labels: [String; 2],
    pub view: usize,
    pub period: usize,
    pub compare: bool,
}

impl Config {
    pub fn face(&self) -> u8 {
        1 + 2 * self.view as u8 + self.compare as u8
    }

    pub fn load(s: &Deck, r: Widget) -> Self {
        let mut c = Self::from_saved(r, s.work.config(r.id));
        c.look = r.look;
        if let Some((view, compare)) = decode_face(r.face) {
            c.view = view;
            c.compare = compare;
        }
        c
    }

    pub fn from_saved(r: Widget, saved: Option<(String, u8)>) -> Self {
        if r.id != 0
            && let Some((json, _)) = saved
            && let Ok(c) = serde_json::from_str::<Self>(&json)
            && c.view < VIEWS.len()
            && c.period < PERIODS.len()
        {
            return c;
        }
        let n = r.mode as usize % 3;
        let keys = match r.kind {
            kinds::RESOURCE_TRENDS | kinds::LOAD_CORRELATION => {
                [["cpu", "ram"], ["cpu", "gpu-load"], ["ram", "gpu-load"]][n]
            }
            kinds::TRAFFIC | kinds::TRAFFIC_SPLIT | kinds::SPEED_PEAKS => {
                if r.kind == kinds::SPEED_PEAKS && n == 1 {
                    ["Upload", "Download"]
                } else {
                    ["Download", "Upload"]
                }
            }
            kinds::ACTIVITY | kinds::LOAD_TIMELINE..=kinds::LOAD_HISTOGRAM => {
                [["cpu", "ram", "gpu-load"][n], ["ram", "cpu", "cpu"][n]]
            }
            kinds::MEMORY_SPLIT => ["used", "free"],
            kinds::GPU_HEAT => ["gpu-temp", "gpu-load"],
            kinds::TEMPERATURE => ["weather-temp", "weather-wind"],
            kinds::MIXER_LEVELS => ["default-output", "default-input"],
            _ => ["cpu", "ram"],
        };
        Self {
            look: Default::default(),
            rules: Vec::new(),
            keys: keys.map(String::from),
            labels: Default::default(),
            view: match r.kind {
                kinds::RESOURCES
                | kinds::DRIVE_COMPARISON
                | kinds::TOP_THREADS
                | kinds::TRAFFIC_SPLIT
                | kinds::THERMAL
                | kinds::MIXER_LEVELS => 1,
                kinds::THREADS | kinds::LOAD_TIMELINE => 2,
                kinds::LOAD_RANGE | kinds::SPEED_PEAKS => 3,
                kinds::THREAD_SPREAD | kinds::LOAD_HISTOGRAM => 4,
                kinds::LOAD_CORRELATION => 5,
                _ => 0,
            },
            period: if matches!(
                r.kind,
                kinds::TRAFFIC | kinds::TRAFFIC_SPLIT | kinds::GPU_HEAT
            ) {
                2 - n
            } else {
                2
            },
            compare: matches!(
                r.kind,
                kinds::RESOURCES
                    | kinds::RESOURCE_TRENDS
                    | kinds::TRAFFIC
                    | kinds::LOAD_CORRELATION
                    | kinds::MEMORY_SPLIT
                    | kinds::TRAFFIC_SPLIT
                    | kinds::MIXER_LEVELS
            ) || (r.kind == kinds::SPEED_PEAKS && n == 2),
        }
    }

    pub fn preview_series(&self, s: &Deck, sensors: &[devices::Sensor]) -> [Series; 2] {
        std::array::from_fn(|j| self.series(s, sensors, j))
    }

    pub fn series(&self, s: &Deck, sensors: &[devices::Sensor], slot: usize) -> Series {
        let mut v = Series::new(s, sensors, &self.keys[slot], PERIODS[self.period]);
        if !self.labels[slot].is_empty() {
            v.name.clone_from(&self.labels[slot])
        }
        v.bands = thresholds::Bands::new(&self.rules, slot, &v.key, v.low, v.high);
        if self.look.show_guides(slot) {
            v.guides = v.bands.guides().collect();
        }
        v.show_arrows = self.look.show_arrows(slot);
        v.target = self.look.targets[slot];
        v.has_thresholds = !v.bands.empty();
        if v.target == thresholds::Target::Number {
            v.bands = Default::default();
        }
        v.alert =
            thresholds::active_value(&self.rules, slot, &v.key, v.data.last().copied().flatten())
                .cloned();
        v
    }

    pub fn count(&self) -> usize {
        if self.compare || self.view == 5 { 2 } else { 1 }
    }
}

pub fn labels(s: &Deck, r: Widget) -> [String; devices::MAX_SENSORS] {
    let [a, b] = Config::load(s, r).labels;
    [a, b, String::new(), String::new()]
}

pub struct Series {
    pub has_thresholds: bool,
    pub guides: Vec<(f32, Color)>,
    pub show_arrows: bool,
    pub target: thresholds::Target,
    pub bands: thresholds::Bands,
    pub alert: Option<thresholds::Rule>,
    pub key: String,
    pub name: String,
    pub unit: &'static str,
    pub data: Vec<Option<f32>>,
    pub low: f32,
    pub high: f32,
}

pub fn number(v: f32) -> String {
    match v.abs() {
        x if x >= 1e6 => format!("{}M", decimal(v / 1e6, 1)),
        x if x >= 1e4 => format!("{}k", decimal(v / 1e3, 1)),
        x if x >= 100. || v.fract() == 0. => format!("{v:.0}"),
        x if x < 1. => decimal(v, 2),
        _ => decimal(v, 1),
    }
}

impl Series {
    pub fn new(s: &Deck, sensors: &[devices::Sensor], key: &str, period: usize) -> Self {
        let sensor = sensors.iter().find(|m| m.key == key);
        let mut data = s.activity.sensors.series(key, period);
        if data.is_empty() {
            data.push(sensor.and_then(|m| m.value).filter(|v| v.is_finite()))
        }
        let low = data.iter().flatten().copied().fold(0., f32::min);
        let unit = sensor.map_or("", |m| m.unit);
        let high = data
            .iter()
            .flatten()
            .copied()
            .fold(if unit == "%" { 100. } else { 0. }, f32::max);
        Self {
            has_thresholds: false,
            guides: Vec::new(),
            show_arrows: true,
            target: Default::default(),
            bands: Default::default(),
            alert: None,
            key: key.to_owned(),
            name: sensor.map_or_else(|| key.to_string(), |m| m.short.clone()),
            unit,
            data,
            low,
            high: if high > low { high } else { low + 1. },
        }
    }

    pub fn norm(&self, x: f32) -> f32 {
        (x - self.low) / (self.high - self.low)
    }

    pub fn color(&self, value_only: bool) -> Option<Color> {
        if !value_only && self.target == thresholds::Target::Graphic {
            return None;
        }
        self.alert.as_ref().map(thresholds::Rule::color)
    }

    pub fn marked(&self, label: &str) -> String {
        thresholds::marked(label, self.alert.as_ref(), self.show_arrows)
    }

    pub fn text(&self, content: &str, w: f32, size: f32, default: Color, value_only: bool) -> El {
        let text = self.marked(content);
        let el = label(&text, fit(&text, w, size), default);
        if let Some(c) = self.color(value_only) {
            el.color(c)
        } else {
            el
        }
    }

    pub fn reading(&self) -> String {
        self.data.last().copied().flatten().map_or_else(
            || t!("common-unavailable").into(),
            |v| format!("{} {}", number(v), self.unit),
        )
    }

    pub fn paired_points(&self, b: &Self) -> Vec<[f32; 2]> {
        self.data
            .iter()
            .zip(&b.data)
            .filter_map(|(&x, &y)| Some([100. * self.norm(x?), 100. * b.norm(y?)]))
            .collect()
    }

    pub fn bins(&self, histogram: bool, period: usize) -> [Option<f32>; 10] {
        let mut sums = [0.; 10];
        let mut counts = [0; 10];
        for (i, v) in self.data.iter().enumerate() {
            if let Some(x) = v {
                let b = if histogram {
                    ((self.norm(*x) * 10.) as usize).min(9)
                } else {
                    (period - self.data.len() + i) * 10 / period
                };
                sums[b] += self.norm(*x);
                counts[b] += 1;
            }
        }
        let total = counts.iter().sum::<usize>().max(1) as f32;
        std::array::from_fn(|i| {
            if histogram {
                Some(counts[i] as f32 / total)
            } else if counts[i] > 0 {
                Some(sums[i] / counts[i] as f32)
            } else {
                None
            }
        })
    }
}

pub fn fit(text: &str, w: f32, size: f32) -> f32 {
    size.min(w / (text.chars().count().max(1) as f32 * 0.62))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_preserves_missing_readings_and_expires_old_frames() {
        let mut h = History::default();
        for i in 0..65 {
            h.push(vec![devices::Sensor {
                key: "test".into(),
                name: "Test".into(),
                short: "Test".into(),
                unit: "%",
                max: 100.,
                value: Some(if i == 63 { f32::NAN } else { i as f32 }),
            }]);
        }
        h.push(Vec::new());
        assert_eq!(h.0.len(), 60);
        assert_eq!(h.series("test", 4), [Some(62.), None, Some(64.), None]);
    }
}
