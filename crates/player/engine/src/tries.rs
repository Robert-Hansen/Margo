//! How often a connection is tried: soon at first, and seldom once it seems to be away.
use std::time::Duration;

/// Someone who starts OBS or Discord a little later than Margo still gets connected.
const WAITS: [Duration; 5] = [
    Duration::from_secs(5),
    Duration::from_secs(15),
    Duration::from_secs(30),
    Duration::from_mins(1),
    Duration::from_mins(2),
];

/// How long to wait once those are over. The service may be back hours later.
const SELDOM: Duration = Duration::from_mins(5);

pub struct Tries {
    waits: &'static [Duration],
    used: usize,
}

impl Default for Tries {
    fn default() -> Self {
        Self::new(&WAITS)
    }
}

impl Tries {
    pub fn new(waits: &'static [Duration]) -> Self {
        Self { waits, used: 0 }
    }

    /// How long to wait after a failure, and whether it is time to say that nobody answers.
    pub fn failed(&mut self) -> (Duration, bool) {
        let wait = self.waits.get(self.used).copied();
        self.used += usize::from(wait.is_some());
        (wait.unwrap_or(SELDOM), wait.is_none())
    }

    /// It worked, or the person asked for it.
    pub fn reset(&mut self) {
        self.used = 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_goes_on_seldom_until_it_is_reset() {
        let mut tries = Tries::default();
        for wait in WAITS {
            assert_eq!(tries.failed(), (wait, false));
        }
        assert_eq!([tries.failed(), tries.failed()], [(SELDOM, true); 2]);
        tries.reset();
        assert_eq!(tries.failed(), (WAITS[0], false));
    }
}
