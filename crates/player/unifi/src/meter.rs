//! Speeds from what a console counted. Its own speeds are late and miss most of a short burst.

/// Consoles count again every 20 seconds. Less than this between two looks says little.
const LEAST: i64 = 8;
/// Without a change for this long nothing goes on.
const STILL: i64 = 45;

/// Bytes that were counted, one sum for each direction.
#[derive(Default)]
pub struct Meter {
    last: Option<(i64, [f64; 2])>,
    speed: Option<[f64; 2]>,
}

impl Meter {
    /// Takes what was counted at a moment, in seconds. Returns megabits a second, once known.
    pub fn read(&mut self, at: i64, sums: [f64; 2]) -> Option<[f64; 2]> {
        let Some((before, old)) = self.last else {
            self.last = Some((at, sums));
            return None;
        };
        if sums[0] < old[0] || sums[1] < old[1] {
            // It started again.
            *self = Self {
                last: Some((at, sums)),
                speed: None,
            };
            return None;
        }
        let long = at - before;
        if sums == old {
            if long >= STILL {
                self.speed = Some([0.; 2])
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
        assert_eq!(m.read(185, [75e6, 5e6]), Some([0., 0.]));
        assert_eq!(m.read(200, [1., 1.]), None);
    }
}
