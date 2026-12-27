//! When the car was where on a lap, so that two laps can be compared at every place.

/// With more metres than this without news, a lap says too little.
const HOLE: f32 = 300.;

#[derive(Clone, Default, Debug)]
pub struct Trace {
    pub lap: u8,
    /// How long the whole lap took, in milliseconds. Zero while it is driven.
    pub took: u32,
    /// Metres from the line and milliseconds since then. Both only grow.
    points: Vec<(f32, u32)>,
}

impl Trace {
    pub fn new(lap: u8) -> Self {
        Self {
            lap,
            ..Self::default()
        }
    }

    pub fn add(&mut self, at: f32, now: u32) {
        // The game can go back in time, and then this part is driven again.
        while self.points.last().is_some_and(|p| p.0 >= at || p.1 >= now) {
            self.points.pop();
        }
        if at >= 0. {
            self.points.push((at, now))
        }
    }

    /// Whether all of the lap was seen.
    pub fn whole(&self, track: f32) -> bool {
        let places = || self.points.iter().map(|p| p.0);
        let before = [0.].into_iter().chain(places());
        let after = places().chain([track]);
        !self.points.is_empty() && before.zip(after).all(|(a, b)| b - a < HOLE)
    }

    /// When the car was at this place.
    fn when(&self, at: f32) -> Option<f32> {
        let next = self.points.partition_point(|p| p.0 < at);
        let after = self.points.get(next)?;
        let before = next.checked_sub(1).map_or((0., 0), |i| self.points[i]);
        let part = (at - before.0) / (after.0 - before.0).max(0.01);
        Some(before.1 as f32 + (after.1 - before.1) as f32 * part.clamp(0., 1.))
    }

    /// How many milliseconds behind the other lap this one is. Less than zero is faster.
    pub fn behind(&self, other: &Self) -> Option<f32> {
        let (at, now) = *self.points.last()?;
        Some(now as f32 - other.when(at)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A lap at this speed, in metres each second.
    fn lap(speed: f32, to: f32) -> Trace {
        let mut t = Trace::new(1);
        let mut at = 5.;
        while at < to {
            t.add(at, (at / speed * 1000.) as u32);
            at += 10.
        }
        t
    }

    #[test]
    fn a_faster_lap_is_ahead() {
        let (slow, fast) = (lap(50., 5000.), lap(51., 2500.));
        let ahead = fast.behind(&slow).unwrap();
        // 2495 metres at 51 instead of 50 metres each second.
        assert!((ahead + 978.).abs() < 5., "{ahead}");
        assert_eq!(slow.behind(&fast), None);
        assert_eq!(Trace::new(1).behind(&slow), None);
    }

    #[test]
    fn going_back_in_time_drives_it_again() {
        let mut t = lap(50., 3000.);
        t.add(1000., 20_000);
        t.add(1010., 20_100);
        assert_eq!(t.when(1010.), Some(20_100.));
        assert_eq!(t.when(1500.), None);
    }

    #[test]
    fn a_lap_with_holes_is_not_whole() {
        assert!(lap(50., 5000.).whole(5000.));
        assert!(!lap(50., 4000.).whole(5000.));
        assert!(!Trace::new(1).whole(200.));
        let mut late = Trace::new(1);
        late.add(2000., 40_000);
        assert!(!late.whole(2100.));
    }
}
