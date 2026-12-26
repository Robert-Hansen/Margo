//! How often a connection is tried before it waits for the person.
use std::time::Duration;

/// Someone who starts OBS or Discord a little later than Margo still gets connected.
const WAITS: [Duration; 5] = [
    Duration::from_secs(5),
    Duration::from_secs(15),
    Duration::from_secs(30),
    Duration::from_mins(1),
    Duration::from_mins(2),
];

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

    /// How long to wait after a failure. None means that it is time to give up.
    pub fn failed(&mut self) -> Option<Duration> {
        let wait = self.waits.get(self.used).copied();
        self.used += usize::from(wait.is_some());
        wait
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
    fn it_gives_up_until_it_is_reset() {
        let mut tries = Tries::default();
        for wait in WAITS {
            assert_eq!(tries.failed(), Some(wait));
        }
        assert_eq!((tries.failed(), tries.failed()), (None, None));
        tries.reset();
        assert_eq!(tries.failed(), Some(WAITS[0]));
    }
}
