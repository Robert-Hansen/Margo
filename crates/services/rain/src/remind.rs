//! The reminder before it rains. It stays when Margo closes.
use super::*;
use margo_platform::profiles;
use serde::{Deserialize, Serialize};

const FILE: &str = "rain-reminder.json";
/// How long before the rain Margo tells, and how long when it is closer than that.
const EARLY: i64 = 10 * MINUTE;
const LATE: i64 = 5 * MINUTE;
/// So long after the start nobody was there to tell it.
const MISSED: i64 = 3 * MINUTE;
/// How long after the start the card stays when nobody closes it.
pub const STAYS: i64 = 10 * MINUTE;

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Reminder {
    /// When the rain begins, once that is known.
    pub start: Option<i64>,
    /// How many seconds before that Margo tells.
    early: i64,
}

impl Reminder {
    /// None when it rains already, or so soon that everybody just read it.
    pub fn new(story: &Story, now: i64) -> Option<Self> {
        let early = match story.change.map(|at| at - now) {
            _ if story.wet => return None,
            Some(..=LATE) => return None,
            Some(left) if left <= EARLY + MINUTE => LATE,
            _ => EARLY,
        };
        Some(Self {
            start: story.change,
            early,
        })
    }

    /// When Margo tells.
    pub fn at(&self) -> Option<i64> {
        self.start.map(|start| start - self.early)
    }

    /// Goes by a new forecast.
    pub fn follow(&mut self, story: &Story, now: i64) {
        self.start = if story.wet { Some(now) } else { story.change }
    }

    /// Whether the rain came while the computer slept or Margo was closed.
    pub fn missed(&self, now: i64) -> bool {
        self.start.is_some_and(|start| start + MISSED <= now)
    }

    pub fn due(&self, now: i64) -> bool {
        self.at().is_some_and(|at| at <= now)
    }
}

/// What Margo tells.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Told {
    pub start: i64,
    pub snow: bool,
    pub place: String,
    /// It began before Margo could tell.
    pub missed: bool,
}

pub fn load() -> Option<Reminder> {
    let stored = profiles::stored();
    stored.then(|| profiles::json(0, FILE)).flatten().flatten()
}

pub fn save(reminder: Option<&Reminder>) {
    if !profiles::stored() {
        return;
    }
    let text = serde_json::to_vec(&reminder).unwrap_or_default();
    if profiles::write(0, FILE, &text).is_err() {
        margo_log::warning("weather", "The reminder for rain could not be saved")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reminder_is_still_there_after_a_restart() {
        let folder = std::env::temp_dir().join(format!("margo-rain-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        profiles::ROOT.with(|root| root.set(folder.clone()).unwrap());
        assert_eq!(load(), None);
        let now = 1_798_393_500;
        let mut before = State::sample(now);
        before.toggle(now);
        let mut after = State::default();
        // Nothing is due yet, and nobody has a forecast.
        assert_eq!(after.remind(now + 60), None);
        assert_eq!(after.reminder(), before.reminder());
        assert_eq!(after.reminder().unwrap().at(), Some(now + 900));
        assert!(!after.remind(now + 900).unwrap().missed);
        assert_eq!(load(), None);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
