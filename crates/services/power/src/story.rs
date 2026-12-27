//! What the price means, in words.
use super::{Day, HOUR, Slot, Zone, average, clock, day};
use margo_platform::t;

/// So far around the middle a price is usual, as a part of the way from the lowest to the highest.
const USUAL: f64 = 0.15;
/// Smaller differences than this part of the price are none.
const FLAT: f64 = 0.05;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Level {
    Below,
    Cheap,
    Usual,
    High,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Story {
    /// None while all prices are the same.
    pub level: Option<Level>,
    /// When that changes, and whether it gets cheaper then.
    pub next: Option<(i64, bool)>,
}

/// Compares the price now with all of the day and what is known after it.
pub fn story(slots: &[Slot], now: i64) -> Option<Story> {
    let price = slots.iter().find(|s| s.at <= now && s.until > now)?.price;
    let long = |s: &Slot| (s.until - s.at) as f64;
    let all: f64 = slots.iter().map(|s| s.price * long(s)).sum();
    let middle = all / slots.iter().map(long).sum::<f64>();
    let least = slots.iter().map(|s| s.price).fold(f64::MAX, f64::min);
    let most = slots.iter().map(|s| s.price).fold(f64::MIN, f64::max);
    let way = most - least;
    if way <= FLAT * most.abs().max(least.abs()) {
        return Some(Story {
            level: None,
            next: None,
        });
    }
    let level = |price: f64| match price {
        ..0. => Level::Below,
        p if p < middle - way * USUAL => Level::Cheap,
        p if p > middle + way * USUAL => Level::High,
        _ => Level::Usual,
    };
    let here = level(price);
    let end = slots.last()?.until;
    // A change counts when it lasts for an hour, and not when one step stands out.
    let next = slots
        .iter()
        .filter(|s| s.at > now && level(s.price) != here)
        .find_map(|s| {
            let then = level(average(slots, s.at, end.min(s.at + HOUR))?);
            (then != here).then_some((s.at, then < here))
        });
    Some(Story {
        level: Some(here),
        next,
    })
}

impl Story {
    /// Such as "Expensive. It gets cheaper after 21:00."
    pub fn line(&self, now: i64, zone: Zone) -> String {
        let level = match self.level {
            None => return t!("power-flat").into(),
            Some(Level::Below) => "below",
            Some(Level::Cheap) => "cheap",
            Some(Level::Usual) => "usual",
            Some(Level::High) => "high",
        };
        let (at, turn) = match self.next {
            Some((at, true)) => (at, "cheaper"),
            Some((at, false)) => (at, "dearer"),
            None => (now, "none"),
        };
        let time = clock(at, zone);
        let line = if day(at, now, zone) == Day::Tomorrow {
            t!("power-level-far", level = level, turn = turn, time = time)
        } else {
            t!("power-level", level = level, turn = turn, time = time)
        };
        // Nothing follows the space when the price stays as it is.
        line.trim_end().into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::best::tests::every;
    use crate::time::tests::tz;

    fn line(minutes: i64, prices: &[f64], hour: i64) -> String {
        let now = hour * HOUR;
        let story = story(&every(minutes, prices), now).unwrap();
        story.line(now, Some(tz("UTC")))
    }

    #[test]
    fn expensive_until_the_evening() {
        let day = [2.9, 3.3, 3.6, 3.2, 2.2, 1.9, 1.2, 1.1];
        assert_eq!(line(60, &day, 0), "Expensive. It gets cheaper after 04:00.");
        assert_eq!(line(60, &day, 4), "As usual. It gets cheaper after 05:00.");
        assert_eq!(line(60, &day, 5), "Cheap.");
    }

    #[test]
    fn one_step_that_stands_out_is_no_change() {
        // A cheap quarter in an expensive hour.
        let day = [
            3., 3., 1., 3., 3., 3., 3., 3., 1., 1., 1., 1., 1., 1., 1., 1.,
        ];
        assert_eq!(line(15, &day, 0), "Expensive. It gets cheaper after 02:00.");
    }

    #[test]
    fn below_zero() {
        let day = [-0.2, -0.1, 0.1, 0.9, 1.];
        let said = "Below zero. It gets more expensive after 02:00.";
        assert_eq!(line(60, &day, 0), said);
    }

    #[test]
    fn one_price_for_the_whole_day() {
        for price in [1.5, 0., -0.5] {
            assert_eq!(line(60, &[price; 8], 2), "The price stays the same.")
        }
    }

    #[test]
    fn far_changes_are_tomorrow() {
        let mut day = [1.; 40];
        day[30..].fill(4.);
        let said = "Cheap. It gets more expensive after 06:00 tomorrow.";
        assert_eq!(line(60, &day, 14), said);
    }

    #[test]
    fn nothing_is_said_without_a_price() {
        assert_eq!(story(&every(60, &[1., 2.]), 2 * HOUR), None);
        assert_eq!(story(&[], 0), None);
    }
}
