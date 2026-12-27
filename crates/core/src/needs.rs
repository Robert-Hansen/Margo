//! Which of the things that need somebody stands on the card now.
use std::{
    cell::{Cell, RefCell},
    time::{Duration, Instant},
};

/// A touch that was meant for what stood here before must not answer something new.
const CALM: Duration = Duration::from_millis(600);

#[derive(Default)]
pub struct Needs {
    /// What stands on the card, and since when.
    now: RefCell<Option<(String, Instant)>>,
    /// What waited the last time.
    known: RefCell<Vec<String>>,
    /// Somebody wants to see the next one.
    next: Cell<bool>,
}

impl Needs {
    /// Which of them is on the card. Each has a name, and says whether it goes before others.
    /// The one that is there stays until it is over, somebody goes on, or something loud comes.
    pub fn pick(&self, all: &[(&str, bool)]) -> Option<usize> {
        let mut now = self.now.borrow_mut();
        let known = self.known.replace(all.iter().map(|n| n.0.into()).collect());
        let next = self.next.replace(false);
        if all.is_empty() {
            *now = None;
            return None;
        }
        let here = now
            .as_ref()
            .and_then(|(id, _)| all.iter().position(|n| n.0 == id));
        let new = |n: &(&str, bool)| n.1 && !known.iter().any(|k| k == n.0);
        let pick = match (all.iter().position(new), here) {
            (Some(loud), _) => loud,
            (None, Some(i)) => (i + next as usize) % all.len(),
            (None, None) => 0,
        };
        let id = all[pick].0;
        if now.as_ref().is_none_or(|(old, _)| old != id) {
            *now = Some((id.into(), Instant::now()))
        }
        Some(pick)
    }

    pub fn next(&self) {
        self.next.set(true)
    }

    /// Whether the card was the same for long enough to be meant.
    pub fn calm(&self) -> bool {
        let now = self.now.borrow();
        now.as_ref()
            .is_none_or(|(_, since)| since.elapsed() >= CALM)
    }

    /// As if the card was there for a while.
    #[cfg(any(test, feature = "testing"))]
    pub fn settle(&self) {
        if let Some((_, since)) = &mut *self.now.borrow_mut() {
            *since -= CALM
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RAIN: (&str, bool) = ("rain", false);
    const POWER: (&str, bool) = ("power", false);
    const BELL: (&str, bool) = ("bell", true);

    #[test]
    fn what_is_there_stays_until_something_loud_comes() {
        let n = Needs::default();
        assert_eq!(n.pick(&[]), None);
        assert_eq!(n.pick(&[POWER]), Some(0));
        // It is not taken away while somebody reads it.
        assert_eq!(n.pick(&[RAIN, POWER]), Some(1));
        assert_eq!(n.pick(&[BELL, RAIN, POWER]), Some(0));
        assert_eq!(n.pick(&[RAIN, POWER]), Some(0));
    }

    #[test]
    fn somebody_goes_on_past_what_is_loud() {
        let n = Needs::default();
        let all = [BELL, RAIN];
        assert_eq!(n.pick(&all), Some(0));
        n.next();
        assert_eq!(n.pick(&all), Some(1));
        assert_eq!(n.pick(&all), Some(1));
        n.next();
        assert_eq!(n.pick(&all), Some(0));
    }

    #[test]
    fn a_touch_waits_after_every_change() {
        let n = Needs::default();
        n.pick(&[RAIN, POWER]);
        assert!(!n.calm());
        n.settle();
        assert!(n.calm());
        n.pick(&[RAIN]);
        assert!(n.calm());
        n.pick(&[POWER]);
        assert!(!n.calm());
    }
}
