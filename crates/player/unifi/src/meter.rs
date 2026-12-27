//! Speeds from what a console counted. Its own speeds are late and miss most of a short burst.

/// How often consoles count again.
const PACE: i64 = 20;
/// Less than this between two looks says little.
const LEAST: i64 = 8;
/// Without a change for this long nothing goes on. Without a look for this long what was counted
/// before says nothing about now.
const STILL: i64 = 45;

/// Bytes that were counted, one sum for each direction.
#[derive(Default)]
pub struct Meter {
    last: Option<(i64, [f64; 2])>,
    /// When somebody looked last.
    seen: i64,
    speed: Option<[f64; 2]>,
}

impl Meter {
    /// Takes what was counted at a moment, in seconds. Returns megabits a second, once known.
    pub fn read(&mut self, at: i64, sums: [f64; 2]) -> Option<[f64; 2]> {
        let gap = at - self.seen;
        self.seen = at;
        // Smaller sums mean that it started again.
        let goes_on = |old: &[f64; 2]| gap < STILL && sums[0] >= old[0] && sums[1] >= old[1];
        let Some((before, old)) = self.last.filter(|(_, old)| goes_on(old)) else {
            self.last = Some((at, sums));
            self.speed = None;
            return None;
        };
        let long = at - before;
        if sums == old {
            if long >= STILL {
                self.speed = Some([0.; 2]);
                // What comes next is counted from the last look, not from when it fell silent.
                self.last = Some((at - PACE, sums))
            }
        } else if long >= LEAST {
            let speed = |i: usize| (sums[i] - old[i]) * 8. / 1e6 / long as f64;
            self.speed = Some([speed(0), speed(1)]);
            self.last = Some((at, sums))
        }
        self.speed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_burst_is_spread_over_its_time() {
        let mut m = Meter::default();
        assert_eq!(m.read(100, [0., 0.]), None);
        assert_eq!(m.read(105, [0., 0.]), None);
        assert_eq!(m.read(120, [50e6, 5e6]), Some([20., 2.]));
        // The console did not count again so far.
        assert_eq!(m.read(125, [50e6, 5e6]), Some([20., 2.]));
        // A look too soon waits for the next one, and loses nothing.
        assert_eq!(m.read(122, [51e6, 5e6]), Some([20., 2.]));
        assert_eq!(m.read(140, [75e6, 5e6]), Some([10., 0.]));
        // It started again.
        assert_eq!(m.read(160, [1., 1.]), None);
    }

    #[test]
    fn a_silence_does_not_make_the_next_burst_slow() {
        let mut m = Meter::default();
        m.read(0, [0., 0.]);
        for at in 1..60 {
            m.read(at * 10, [0., 0.]);
        }
        assert_eq!(m.read(590, [0., 0.]), Some([0., 0.]));
        let [down, _] = m.read(600, [100e6, 0.]).unwrap();
        assert!(down >= 800. / STILL as f64 && down <= 800. / PACE as f64);
    }

    #[test]
    fn what_was_counted_long_ago_does_not_count() {
        let mut m = Meter::default();
        m.read(0, [0., 0.]);
        m.read(20, [50e6, 0.]);
        // The mean of hours is not the speed of now.
        assert_eq!(m.read(9_000, [9e9, 0.]), None);
        assert_eq!(m.read(9_020, [9.05e9, 0.]), Some([20., 0.]));
    }
}
