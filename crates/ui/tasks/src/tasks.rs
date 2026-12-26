//! The task manager, spread over eight widgets: what is open, how it is doing and what it uses.
mod blocks;
pub mod draw;
mod focus;
mod list;
mod open;
pub mod reader;
mod samples;
mod share;
mod side;

pub use margo_ui_kit::tasks::*;
pub use reader::PAST;
pub use reader::watch;
pub use samples::*;

use super::*;
use draw::*;
use reader::App;
use reader::CPU;
use reader::DISK;
use reader::GPU;
use reader::Look;
use reader::MEMORY;
use reader::State;
use reader::Use;
use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, LazyLock, Mutex},
};

/// The smallest side of something to touch, in pixels of the display.
const TOUCH: f32 = 68.;
const NOTE: Duration = Duration::from_secs(5);
/// How long an app that hangs gets after a tap on Wait.
const PATIENCE: Duration = Duration::from_secs(30);

pub fn shows(kind: usize) -> bool {
    (LIST..=ICONS).contains(&kind)
}

/// What a finger last chose on a widget. It is not kept when Margo closes.
#[derive(Clone, Default)]
pub struct Choice {
    pub app: Option<String>,
    pub page: usize,
    pub choosing: bool,
    pub note: Option<(Instant, String)>,
}

static CHOICES: Mutex<Option<HashMap<u64, Choice>>> = Mutex::new(None);
pub static WAITING: Mutex<Vec<(String, Instant)>> = Mutex::new(Vec::new());

pub fn choice(id: u64) -> Choice {
    let all = CHOICES.lock().unwrap();
    all.as_ref()
        .and_then(|a| a.get(&id))
        .cloned()
        .unwrap_or_default()
}

fn choose(id: u64, change: impl FnOnce(&mut Choice)) {
    let mut all = CHOICES.lock().unwrap();
    change(all.get_or_insert_default().entry(id).or_default())
}

pub fn number(s: &Deck, id: u64) -> usize {
    s.work.config(id).map_or(0, |c| usize::from(c.1))
}

fn set_number(s: &Deck, id: u64, n: usize) {
    s.work.set(id, String::new(), n as u8);
    s.work.save();
}

pub fn draw(s: &Deck, item: layout::Widget, w: f32, h: f32, preview: bool) -> El {
    static SNAP: LazyLock<bool> = LazyLock::new(|| std::env::args().any(|a| a == "--snap"));
    let staged = preview || cfg!(any(test, feature = "testing")) || *SNAP;
    let look = filmed()
        .or_else(reader::look)
        .or_else(|| staged.then(sample));
    let Some(look) = look.filter(|l| !l.apps.is_empty()) else {
        return el().size(w, h).center().child(label(
            t!("tasks-looking"),
            (h * 0.1).min(24.),
            ink(0.84),
        ));
    };
    let v = View {
        s,
        look: &look,
        id: item.id,
        touch: !preview,
    };
    let base = match item.kind {
        LIST => [840., 340.],
        DETAILS if item.tall => [700., 620.],
        DETAILS => [1000., 350.],
        SHARE => [720., 290.],
        BLOCKS => [820., 350.],
        ICONS => [300., 225.],
        _ => [345., 335.],
    };
    let most = match item.kind {
        BUSIEST | ONE | HELP => 2.,
        LIST => 1.1,
        _ => 1.25,
    };
    let mut p = Pen::new(item, w, h, base, most);
    match item.kind {
        LIST => v.list(&mut p),
        DETAILS => v.details(&mut p),
        SHARE => v.share(&mut p),
        BLOCKS => v.blocks(&mut p),
        BUSIEST => v.busiest(&mut p),
        ONE => v.one(&mut p),
        HELP => v.help(&mut p),
        _ => v.icons(&mut p),
    }
    p.done()
}

struct View<'a> {
    s: &'a Deck,
    look: &'a Look,
    id: u64,
    /// Previews in the main window only show.
    touch: bool,
}

/// The value of one kind of use, with its unit.
pub fn amount(what: usize, v: f32) -> String {
    match what {
        CPU | GPU => format!("{}%", v.round()),
        MEMORY if v < 0.95 => format!("{} MB", (v * 1024. / 10.).round() * 10.),
        MEMORY => format!("{} GB", decimal(v, 1)),
        _ if v < 0.05 => "0 MB/s".into(),
        _ if v < 9.95 => format!("{} MB/s", decimal(v, 1)),
        _ => format!("{} MB/s", v.round()),
    }
}

fn title(what: usize) -> &'static str {
    ["CPU", "GPU", t!("tasks-memory"), t!("tasks-disk")][what]
}

/// The kinds of use that this system tells about each app.
fn kinds() -> impl Iterator<Item = usize> {
    [CPU, GPU, MEMORY, DISK]
        .into_iter()
        .filter(|&k| k != GPU || reader::graphics())
}

fn megabits(bytes: f64) -> f32 {
    (bytes * 8. / 1e6) as f32
}

fn speed(v: f32) -> String {
    if v < 9.95 {
        format!("{} Mb/s", decimal(v, 1))
    } else {
        format!("{} Mb/s", v.round())
    }
}

fn state_name(state: State) -> &'static str {
    match state {
        State::Running => t!("folder-running"),
        State::Minimized => t!("tasks-minimized"),
        State::Background => t!("tasks-background"),
        State::Hung => t!("widgets-stuck"),
    }
}

/// How long something takes, in the two largest units.
pub fn time(seconds: u64) -> String {
    let (m, h, d) = (seconds / 60, seconds / 3600, seconds / 86400);
    match (d, h, m) {
        (0, 0, 0) => t!("tasks-under-minute").into(),
        (0, 0, _) => t!("common-minutes-short", count = m),
        (0, _, _) => t!("common-hours-minutes", hours = h, minutes = m % 60),
        _ => t!("common-days-hours-long", days = d, hours = h % 24),
    }
}

fn slot(name: &str) -> usize {
    use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};

    BuildHasherDefault::<DefaultHasher>::default().hash_one(name) as usize
}

/// The apps with the most first. Small changes do not swap two of them.
pub fn ranked(apps: &[App], what: usize) -> Vec<&App> {
    let step = [1., 1., 0.1, 0.2][what];
    let mut list: Vec<_> = apps.iter().collect();
    list.sort_by_key(|a| {
        (
            std::cmp::Reverse((a.calm[what] / step).round() as i64),
            a.name.to_lowercase(),
        )
    });
    list
}

impl View<'_> {
    pub fn tap(&self, el: El, p: &Pen, key: String, act: impl Fn(&mut Deck) + 'static) -> El {
        if self.touch {
            gesture(el, p.u, act).key(key)
        } else {
            el
        }
    }

    pub fn find(&self, key: Option<&str>) -> Option<&App> {
        self.look.apps.iter().find(|a| Some(a.key.as_str()) == key)
    }

    /// The name under which a part of this widget is remembered.
    pub fn part(&self, name: impl std::fmt::Display) -> String {
        format!("{}-{name}", self.id)
    }

    /// Tells one look from the next.
    pub fn look(&self) -> usize {
        std::ptr::from_ref(self.look) as usize
    }

    /// A value that rolls to the next one. `name` stays the same for the same value.
    pub fn value(
        &self,
        p: &mut Pen,
        name: impl std::fmt::Display,
        area: [f32; 4],
        text: &str,
        size: f32,
        c: Color,
        side: Side,
    ) {
        let size = size * (area[2] / width(text, size).max(1.)).min(1.);
        let slot = slot(&name.to_string());
        let id = if self.touch { self.id } else { 0 };
        let value = updates::value(self.s, id, slot, text.into(), size * p.u, c);
        p.place(area, side, value)
    }

    pub fn network(&self) -> Option<[f32; 2]> {
        self.s.data.rates.map(|r| r.map(megabits))
    }
}

fn tell(id: u64, text: &str) {
    choose(id, |c| c.note = Some((Instant::now(), text.into())))
}

fn refuse(id: u64) {
    let system = if cfg!(windows) {
        "Windows"
    } else {
        t!("tasks-the-system")
    };
    tell(id, &t!("tasks-not-allowed", system = system))
}

/// Divides an area by weights, the largest first, into blocks that are close to squares.
pub fn tiles([x, y, w, h]: [f32; 4], weights: &[f32]) -> Vec<[f32; 4]> {
    let total: f32 = weights.iter().sum();
    let mut result = Vec::with_capacity(weights.len());
    let (mut x, mut y, mut w, mut h) = (x, y, w, h);
    let per = w * h / total.max(1e-6);
    let mut from = 0;
    while from < weights.len() {
        let short = w.min(h).max(1e-3);
        // The least square block of a row that holds these weights.
        let worst = |row: &[f32]| {
            let sum: f32 = row.iter().sum::<f32>() * per;
            let deep = sum / short;
            row.iter()
                .map(|v| {
                    let long = v * per / deep.max(1e-6);
                    (long / deep).max(deep / long.max(1e-6))
                })
                .fold(0., f32::max)
        };
        let mut to = from + 1;
        while to < weights.len() && worst(&weights[from..=to]) <= worst(&weights[from..to]) {
            to += 1
        }
        let sum: f32 = weights[from..to].iter().sum::<f32>() * per;
        let deep = sum / short;
        let mut at = 0.;
        for v in &weights[from..to] {
            let long = v * per / deep.max(1e-6);
            result.push(if w >= h {
                [x, y + at, deep, long]
            } else {
                [x + at, y, long, deep]
            });
            at += long
        }
        if w >= h {
            x += deep;
            w -= deep
        } else {
            y += deep;
            h -= deep
        }
        from = to
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_have_units() {
        assert_eq!(amount(CPU, 31.4), "31%");
        assert_eq!(amount(MEMORY, 6.42), "6.4 GB");
        assert_eq!(amount(MEMORY, 0.5), "510 MB");
        assert_eq!(amount(DISK, 0.01), "0 MB/s");
        assert_eq!(amount(DISK, 38.2), "38 MB/s");
        assert_eq!(time(8040), "2 h 14 min");
        assert_eq!(time(90000), "1 day 1 h");
        assert_eq!(moment(40), "40 seconds");
    }

    #[test]
    fn blocks_fill_the_area_by_weight() {
        let weights = [6.4, 6.2, 4.8, 3.1, 1.7, 0.9, 0.6];
        let all = tiles([20., 16., 900., 300.], &weights);
        let total: f32 = weights.iter().sum();
        for (t, v) in all.iter().zip(weights) {
            assert!((t[2] * t[3] - 270_000. * v / total).abs() < 5.);
            assert!(t[0] > 19.9 && t[1] > 15.9);
            assert!(t[0] + t[2] < 920.1 && t[1] + t[3] < 316.1);
            assert!(t[2] / t[3] < 5. && t[3] / t[2] < 5., "{t:?}");
        }
        assert_eq!(tiles([0., 0., 10., 10.], &[]).len(), 0);
    }

    #[test]
    fn small_changes_keep_the_order() {
        let mut apps = sample().apps.clone();
        apps[0].calm[CPU] = 2.1;
        apps[2].calm[CPU] = 2.2;
        let names: Vec<_> = ranked(&apps, CPU).iter().map(|a| a.name.clone()).collect();
        let place = |n: &str| names.iter().position(|v| v == n);
        assert!(place("Blender") < place("Chrome"));
    }

    #[test]
    fn heat_keeps_text_readable_in_every_theme() {
        let s = init();
        for theme in testing::every_theme().map(Some).chain([None]) {
            themes::trying(theme, || {
                // Some themes give each widget a colour of its own.
                for i in 0..6 {
                    themes::on_widget(layout::sized(LIST, 20, 8), i, || {
                        let (text, back) = (solid(ink(1.)), solid(ink(0.17)));
                        for v in [0.05, 0.5, 1.] {
                            let c = themes::contrast(solid(heat(&s, v)), text);
                            assert!(c >= 4.4, "{theme:?} {i} {v}: {c}")
                        }
                        for (name, c) in [("amber", amber()), ("second", second(&s))] {
                            let c = themes::contrast(c, back);
                            assert!(c >= 2.9, "{theme:?} {i} {name}: {c}")
                        }
                    })
                }
            })
        }
    }
}
