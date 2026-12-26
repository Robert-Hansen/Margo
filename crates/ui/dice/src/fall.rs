//! How things fall: gravity, hops that get lower, and spin that each hit takes away.
use super::*;

/// Hops on the floor. Each one takes `spring` times as long as the one before.
pub struct Hops {
    /// How long the first one takes, in seconds.
    pub first: f32,
    pub spring: f32,
    pub count: i32,
}

impl Hops {
    pub fn secs(&self) -> f32 {
        self.first * (1. - self.spring.powi(self.count)) / (1. - self.spring)
    }

    /// How high it is, where the first hop reaches 1, and which part of its turning is left.
    pub fn at(&self, mut t: f32) -> (f32, f32) {
        // Gravity makes a hop of half the time a quarter as high. The speed of the turning
        // falls with each hit too, so that such a hop also turns a quarter as far.
        let share = |i: i32| self.spring.powi(2 * i);
        let all: f32 = (0..self.count).map(share).sum();
        for i in 0..self.count {
            let secs = self.first * self.spring.powi(i);
            if t < secs {
                let q = t / secs;
                let later: f32 = (i + 1..self.count).map(share).sum();
                let left = (later + share(i) * (1. - q)) / all;
                return (4. * q * (1. - q) * share(i), left);
            }
            t -= secs
        }
        (0., 0.)
    }
}

/// How far a flat thing leans while it rattles around its rim, `q` from 0 to 1 after it
/// landed. As with a real coin the rattle gets quicker while it gets lower.
pub fn rattle(q: f32) -> Point {
    let lean = 0.3 * (1. - q).powi(2);
    let (sin, cos) = (TAU * (2. * q + 3. * q * q)).sin_cos();
    [lean * sin, lean * cos]
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOPS: Hops = Hops {
        first: 0.6,
        spring: 0.5,
        count: 4,
    };

    #[test]
    fn hops_get_lower_and_end_on_the_floor() {
        let tops = [0.3, 0.75, 0.975].map(|t| HOPS.at(t).0);
        for (top, expected) in tops.into_iter().zip([1., 0.25, 0.0625]) {
            assert!((top - expected).abs() < 0.001, "{tops:?}")
        }
        assert_eq!(HOPS.at(HOPS.secs() + 0.001), (0., 0.));
    }

    #[test]
    fn turning_never_jumps_or_goes_back() {
        let mut before = HOPS.at(0.).1;
        assert!((before - 1.).abs() < 0.001);
        for i in 0..=120 {
            let left = HOPS.at(i as f32 / 100.).1;
            assert!((0. ..0.03).contains(&(before - left)));
            before = left
        }
        assert_eq!(before, 0.);
    }

    #[test]
    fn a_rattle_ends_flat() {
        assert!(rattle(1.).iter().all(|v| v.abs() < 0.0001));
    }
}
