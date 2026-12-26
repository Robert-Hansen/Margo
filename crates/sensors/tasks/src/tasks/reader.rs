//! Which apps are open, how they are doing and what they use. It looks every two seconds, and
//! only while a widget on the open screen shows it.
#[cfg(not(windows))]
pub mod posix;
#[cfg(windows)]
pub mod win;

pub use system::close;
pub use system::front;
pub use system::fronts;
pub use system::gentle;
pub use system::gentles;
pub use system::graphics;
pub use system::hangs;
pub use system::installed;

use super::*;
#[cfg(not(windows))]
use posix as system;
use std::{
    collections::{HashMap, VecDeque},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};
#[cfg(windows)]
use win as system;

pub const EVERY: Duration = Duration::from_secs(2);
/// One minute of the past.
pub const PAST: usize = 31;
pub const CPU: usize = 0;
pub const GPU: usize = 1;
pub const MEMORY: usize = 2;
pub const DISK: usize = 3;
/// Percent of the processor, percent of the graphics card, GB and MB per second.
pub type Use = [f32; 4];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Running,
    Minimized,
    /// It runs without a window.
    Background,
    Hung,
}

#[derive(Clone)]
pub struct App {
    /// The file name of the program, which is the same on every computer.
    pub key: String,
    pub name: String,
    pub icon: Option<rune::Pixels>,
    /// A file with the icon, where the system has one.
    pub picture: Option<std::path::PathBuf>,
    /// Its place in the list of colours.
    pub color: usize,
    pub state: State,
    pub hung: Option<Instant>,
    /// Seconds since it was started.
    pub open: u64,
    pub uses: Use,
    /// The same without short peaks, for an order that stays calm.
    pub calm: Use,
    pub past: VecDeque<Use>,
    /// The processes of the program itself, with their start.
    pub ids: Vec<(u32, i64)>,
    pub windows: Vec<isize>,
    pub mine: bool,
    pub gentle: bool,
}

#[derive(Clone, Default)]
pub struct Look {
    pub apps: Vec<App>,
    pub all: Use,
    /// What the apps leave over: Windows and small helpers.
    pub rest: Use,
    /// Memory in this computer, in GB.
    pub room: f32,
}

pub static LOOK: Mutex<Option<Arc<Look>>> = Mutex::new(None);
/// When a widget last wanted to know, and whether something is looking.
pub static WANTED: AtomicU64 = AtomicU64::new(0);
pub static BUSY: Mutex<bool> = Mutex::new(false);
/// The processes that got less power, with their start. Windows tells it by itself.
#[cfg(not(windows))]
pub static GENTLE: Mutex<Vec<(u32, i64)>> = Mutex::new(Vec::new());

/// Milliseconds since the first question.
pub fn clock() -> u64 {
    static START: std::sync::LazyLock<Instant> = std::sync::LazyLock::new(Instant::now);
    START.elapsed().as_millis() as u64
}

/// Whether to look again. The thread ends a few seconds after the last widget is gone.
pub fn wanted() -> bool {
    let mut busy = BUSY.lock().unwrap();
    *busy = clock().saturating_sub(WANTED.load(Ordering::Relaxed)) < 8000;
    *busy
}

pub fn look() -> Option<Arc<Look>> {
    LOOK.lock().unwrap().clone()
}

/// An icon in memory, or a file with it.
pub type Icon = (Option<rune::Pixels>, Option<std::path::PathBuf>);

/// Looks until no widget wants to know any more.
pub fn run() {
    let mut source = system::Source::open();
    // The first look only has something to compare with after a moment.
    let mut rest = Duration::from_millis(600);
    while wanted() {
        if let Some(look) = source.next() {
            *LOOK.lock().unwrap() = Some(Arc::new(look));
        }
        std::thread::sleep(rest);
        rest = EVERY;
    }
    // A new thread may have started in the meantime.
    if !*BUSY.lock().unwrap() {
        *LOOK.lock().unwrap() = None;
    }
}

/// The last minute with `uses` added, and a calm version of it.
pub fn follow(old: Option<&App>, uses: Use) -> (VecDeque<Use>, Use) {
    let mut past = old.map_or_default(|o| o.past.clone());
    past.push_back(uses);
    // One more than shows, for the line that is just moving out.
    if past.len() > PAST + 1 {
        past.pop_front();
    }
    let mut calm = uses;
    if let Some(old) = old {
        for (c, o) in calm.iter_mut().zip(old.calm) {
            *c = o + (*c - o) * 0.3
        }
    }
    (past, calm)
}

/// The colour that the fewest apps have.
pub fn free_color(taken: impl Iterator<Item = usize> + Clone) -> usize {
    (0..COLORS.len())
        .min_by_key(|c| taken.clone().filter(|t| t == c).count())
        .unwrap_or(0)
}

impl Look {
    /// Works out what the apps leave over, and puts them in the order of their names.
    pub fn finish(&mut self) {
        self.rest = self.all;
        for a in &self.apps {
            for (rest, u) in self.rest.iter_mut().zip(a.uses) {
                *rest = (*rest - u).max(0.)
            }
        }
        self.apps.sort_by(|a, b| a.name.cmp(&b.name));
    }
}

#[cfg(any(test, feature = "testing"))]
#[expect(clippy::print_stdout, reason = "a test shows the times")]
pub fn try_it(rounds: usize) -> Look {
    let mut source = system::Source::open();
    let mut look = Look::default();
    for i in 0..rounds {
        let start = Instant::now();
        if let Some(next) = source.next() {
            look = next
        }
        println!("look {i}: {:?}", start.elapsed());
        std::thread::sleep(Duration::from_secs(1));
    }
    look
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "reads the apps of this computer"]
    fn reads_this_computer() {
        let look = try_it(4);
        println!("all {:?} rest {:?} of {}", look.all, look.rest, look.room);
        for a in &look.apps {
            println!(
                "{:28} {:26} {:?} {:.1?} icon {} open {} s, {} processes",
                a.name,
                a.key,
                a.state,
                a.uses,
                a.icon.is_some(),
                a.open,
                a.ids.len()
            )
        }
        assert!(!look.apps.is_empty() && look.all[CPU] > 0.);
    }
}
