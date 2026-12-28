//! What other programs tell through the notifications of the system. All of it is private: it
//! stays in memory, and neither the log nor a file ever gets any of it.
#[cfg(not(windows))]
#[path = "none.rs"]
mod system;
#[cfg(windows)]
#[path = "windows.rs"]
mod system;

mod sample;
#[cfg(test)]
mod tests;

use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub type Shared = Arc<Mutex<Messages>>;

/// Nobody scrolls through more than this on a display.
pub const MOST: usize = 30;
/// Longer texts are cut. Windows itself allows about this much.
#[cfg(any(windows, test))]
const LONGEST: usize = 5_000;
/// Windows only tells packaged programs when something new came, so Margo looks.
const PAUSE: Duration = Duration::from_secs(3);
/// A second touch on the same place must not take away the next message, which nobody read.
pub const CALM: Duration = Duration::from_millis(600);
/// So long an opened message stays, although a new one came.
const READING: Duration = Duration::from_secs(30);
/// How long it is quiet after a touch.
const QUIET: i64 = 60 * 60;

/// Seconds since 1970, as all times here are.
pub fn now() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.unwrap_or_default().as_secs() as i64
}

/// Whether the system lets Margo read them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reach {
    /// Nobody asked so far.
    Unknown,
    Allowed,
    Refused,
    /// There is no way on this system.
    Missing,
}

impl Default for Reach {
    fn default() -> Self {
        if cfg!(windows) {
            Self::Unknown
        } else {
            Self::Missing
        }
    }
}

/// It has no `Debug`, so that it cannot end up in the log by accident.
#[derive(Clone)]
pub struct Message {
    pub id: u32,
    /// Who wrote it, or what it is about.
    pub from: String,
    pub app: String,
    pub text: String,
    pub at: i64,
    /// Opens the program. Empty when nothing can.
    pub opens: String,
    /// Nobody looked at it so far.
    pub fresh: bool,
    /// It came while it was quiet.
    hushed: bool,
}

#[derive(Default)]
pub struct Messages {
    pub reach: Reach,
    /// The newest first.
    all: Vec<Message>,
    /// Everything that the system has now, also what is done here already.
    known: HashSet<u32>,
    /// What each widget opened, and when.
    open: HashMap<u64, (u32, Instant)>,
    /// Until when it is quiet.
    quiet: Option<i64>,
    /// Whether they were read before. What was there already is not new.
    begun: bool,
    /// How often reading failed since it last worked.
    fails: u32,
    /// Somebody can see them now.
    seen: bool,
    /// Another page is in front of the widgets.
    covered: bool,
    follows: bool,
    done: Option<Instant>,
}

impl Messages {
    /// The last messages, the newest first.
    pub fn list(&self) -> &[Message] {
        &self.all[..self.all.len().min(MOST)]
    }

    pub fn fresh(&self) -> usize {
        self.list().iter().filter(|m| m.fresh).count()
    }

    /// Whether nobody read them so far.
    pub fn waits(&self) -> bool {
        !self.begun
    }

    /// Whether they cannot be read for longer than a moment.
    pub fn failing(&self) -> bool {
        self.fails >= 3
    }

    pub fn quiet(&self) -> Option<i64> {
        self.quiet
    }

    /// What this widget opened.
    pub fn opened(&self, widget: u64) -> Option<&Message> {
        let (id, _) = self.open.get(&widget)?;
        self.list().iter().find(|m| m.id == *id)
    }

    /// What comes up by itself: the newest message that did not come while it was quiet.
    pub fn newest(&self) -> Option<&Message> {
        self.list().iter().find(|m| !m.hushed)
    }

    pub fn open(&mut self, widget: u64, id: u32) {
        self.open.insert(widget, (id, Instant::now()));
        if let Some(m) = self.all.iter_mut().find(|m| m.id == id) {
            m.fresh = false
        }
    }

    pub fn close(&mut self, widget: u64) {
        self.open.remove(&widget);
    }

    /// Takes a message off the list, and off that of the system.
    pub fn finish(&mut self, id: u32) {
        if self.done.is_some_and(|at| at.elapsed() < CALM) {
            return;
        }
        self.done = Some(Instant::now());
        self.all.retain(|m| m.id != id);
        self.open.retain(|_, (open, _)| *open != id);
        if !cfg!(any(test, feature = "testing")) {
            std::thread::spawn(move || system::remove(id));
        }
    }

    /// For an hour, new messages only join the list.
    pub fn hush(&mut self) {
        self.quiet = Some(now() + QUIET)
    }

    pub fn tell(&mut self) {
        self.quiet = None;
        for m in &mut self.all {
            m.hushed = false
        }
    }

    /// Says whether another page hides the widgets.
    pub fn cover(&mut self, covered: bool) {
        self.covered = covered
    }

    fn wanted(&self) -> bool {
        self.seen && !self.covered
    }

    /// Takes in which messages the system has now, and those that were not known so far.
    fn take(&mut self, now: HashSet<u32>, new: Vec<Message>) {
        self.all.retain(|m| now.contains(&m.id));
        self.known = now;
        let quiet = self.quiet.is_some();
        let begun = std::mem::replace(&mut self.begun, true);
        if begun && !quiet && !new.is_empty() {
            // The new one comes up, unless somebody reads another one right now.
            self.open.retain(|_, (_, at)| at.elapsed() < READING)
        }
        self.all.extend(new.into_iter().map(|mut m| {
            m.fresh = begun;
            m.hushed = quiet;
            m
        }));
        self.all.sort_by_key(|m| (-m.at, std::cmp::Reverse(m.id)));
        let all = &self.all;
        self.open
            .retain(|_, (id, _)| all.iter().any(|m| m.id == *id))
    }

    /// Forgets all of them.
    fn forget(&mut self) {
        *self = Self {
            covered: self.covered,
            follows: self.follows,
            ..Self::default()
        }
    }
}

/// Reads the messages while somebody sees them, and forgets them once nobody wants them.
/// Runs once a second.
pub fn follow(shared: &Shared, on: bool, seen: bool) {
    let mut m = shared.lock().unwrap();
    if !on {
        return m.forget();
    }
    m.seen = seen;
    if m.quiet.is_some_and(|until| until <= now()) {
        m.tell()
    }
    let testing = cfg!(any(test, feature = "testing"));
    if m.wanted() && !m.follows && m.reach != Reach::Missing && !testing {
        m.follows = true;
        let shared = shared.clone();
        std::thread::spawn(move || look(&shared));
    }
}

fn look(shared: &Shared) {
    loop {
        let known = {
            let mut m = shared.lock().unwrap();
            if !m.wanted() {
                m.follows = false;
                return;
            }
            m.known.clone()
        };
        let read = system::read(&known);
        {
            let mut m = shared.lock().unwrap();
            // It was turned off meanwhile, or off and on again, and then nothing is known.
            if m.seen && m.known == known {
                match read {
                    Ok((now, new)) => {
                        m.reach = Reach::Allowed;
                        m.fails = 0;
                        m.take(now, new)
                    }
                    // The next look may work.
                    Err(Reach::Unknown) => m.fails = m.fails.saturating_add(1),
                    Err(reach) => {
                        m.forget();
                        m.seen = true;
                        m.reach = reach
                    }
                }
            }
        }
        std::thread::sleep(PAUSE)
    }
}

/// A message from the lines of a notification, of which the first one is its title.
#[cfg(any(windows, test))]
fn message(id: u32, app: String, lines: &[String], at: i64, opens: String) -> Option<Message> {
    let mut lines = lines.iter().map(|l| l.trim()).filter(|l| !l.is_empty());
    let first = lines.next()?.to_owned();
    let rest = lines.collect::<Vec<_>>().join("\n");
    // Without a title, the program is all that is known of who wrote it.
    let (from, text) = if rest.is_empty() && !app.is_empty() {
        (app.clone(), first)
    } else {
        (first, rest)
    };
    let cut = |text: String| text.chars().take(LONGEST).collect();
    Some(Message {
        id,
        from: cut(from),
        app,
        text: cut(text),
        at,
        opens,
        fresh: false,
        hushed: false,
    })
}
