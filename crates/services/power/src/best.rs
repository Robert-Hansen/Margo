//! When to start something so that it costs least.
use super::HOUR;

/// Nobody waits longer than this to start something.
const WAIT: i64 = 24 * HOUR;

/// One price and how long it counts.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Slot {
    pub at: i64,
    pub until: i64,
    /// Of one kWh, in the main unit of the currency.
    pub price: f64,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Best {
    pub at: i64,
    pub until: i64,
    /// How much less one kWh costs then than now.
    pub less: f64,
}

/// What one kWh costs between two moments. None when a price between them is not known.
pub fn average(slots: &[Slot], from: i64, to: i64) -> Option<f64> {
    let mut at = from;
    let mut all = 0.;
    for slot in slots.iter().filter(|s| s.until > from && s.at < to) {
        if slot.at > at {
            return None;
        }
        let end = slot.until.min(to);
        all += slot.price * (end - at) as f64;
        at = end
    }
    (at >= to && to > from).then(|| all / (to - from) as f64)
}

/// The best start of something that runs for so many seconds: now, or when a price begins.
/// None when the prices end before it could.
pub fn cheapest(slots: &[Slot], long: i64, now: i64) -> Option<Best> {
    let first = average(slots, now, now + long)?;
    let starts = slots.iter().map(|s| s.at);
    let starts = starts.filter(|at| (now + 1..=now + WAIT).contains(at));
    let costs = starts.filter_map(|at| Some((at, average(slots, at, at + long)?)));
    // Of two that cost the same, the sooner one.
    let (at, cost) = costs.fold((now, first), |best, next| {
        if next.1 < best.1 - 1e-9 { next } else { best }
    });
    Some(Best {
        at,
        until: at + long,
        less: first - cost,
    })
}

/// The cheapest price from now on.
pub fn lowest(slots: &[Slot], now: i64) -> Option<Slot> {
    let mut all = slots.iter().filter(|s| s.until > now);
    let first = *all.next()?;
    Some(all.fold(
        first,
        |best, s| if s.price < best.price { *s } else { best },
    ))
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Prices that follow each other from zero on, each for so many minutes.
    pub fn every(minutes: i64, prices: &[f64]) -> Vec<Slot> {
        let step = minutes * 60;
        let one = |(i, price): (usize, &f64)| Slot {
            at: i as i64 * step,
            until: (i as i64 + 1) * step,
            price: *price,
        };
        prices.iter().enumerate().map(one).collect()
    }

    /// The best start in minutes.
    fn start(slots: &[Slot], minutes: i64, now: i64) -> Option<i64> {
        cheapest(slots, minutes * 60, now * 60).map(|b| b.at / 60)
    }

    #[test]
    fn the_cheapest_time_is_found_in_every_step() {
        for step in [15, 30, 60] {
            let slots = every(step, &[3., 4., 2., 1., 1., 5.]);
            assert_eq!(start(&slots, step * 2, 0), Some(step * 3));
            assert_eq!(start(&slots, step * 3, 0), Some(step * 2));
        }
    }

    #[test]
    fn it_counts_all_of_the_time_and_not_only_its_start() {
        // The lowest hour stands between two expensive ones.
        let slots = every(60, &[5., 9., 1., 9., 3., 3., 3.]);
        assert_eq!(start(&slots, 60, 0), Some(120));
        assert_eq!(start(&slots, 180, 0), Some(240));
        // An hour and a half takes half of the next price.
        let best = cheapest(&slots, 90 * 60, 0).unwrap();
        assert_eq!(best.at, 4 * HOUR);
        assert!((best.less - (9.5 / 1.5 - 3.)).abs() < 1e-9);
    }

    #[test]
    fn now_can_be_best() {
        let slots = every(60, &[1., 2., 3., 1.]);
        // In the middle of an hour.
        assert_eq!(start(&slots, 30, 10), Some(10));
        // The same price later is no reason to wait.
        let best = cheapest(&slots, HOUR, 0).unwrap();
        assert_eq!((best.at, best.less), (0, 0.));
    }

    #[test]
    fn prices_below_zero() {
        let slots = every(15, &[0.2, -0.1, -0.4, -0.3, 0.1]);
        let best = cheapest(&slots, 1800, 0).unwrap();
        assert_eq!(best.at, 1800);
        assert!((best.less - 0.4).abs() < 1e-9);
        assert_eq!(lowest(&slots, 0).unwrap().price, -0.4);
        // What is over does not count.
        assert_eq!(lowest(&slots, 2700).unwrap().price, -0.3);
    }

    #[test]
    fn it_ends_before_the_prices_do() {
        let slots = every(60, &[3., 2., 1.]);
        assert_eq!(start(&slots, 120, 0), Some(60));
        assert_eq!(start(&slots, 180, 0), Some(0));
        assert_eq!(start(&slots, 240, 0), None);
        assert_eq!(start(&slots, 60, 180), None);
    }

    #[test]
    fn a_hole_is_not_cheap() {
        let mut slots = every(60, &[3., 2., 1., 1., 2.5, 2.]);
        slots.remove(2);
        assert_eq!(average(&slots, HOUR, 3 * HOUR), None);
        assert_eq!(start(&slots, 60, 0), Some(180));
        assert_eq!(start(&slots, 120, 0), Some(180));
    }

    #[test]
    fn nobody_waits_longer_than_a_day() {
        let mut prices = [2.; 30];
        prices[27] = 0.;
        prices[20] = 1.;
        assert_eq!(start(&every(60, &prices), 60, 0), Some(20 * 60));
    }
}
