//! Made-up prices, for the library, pictures and tests.
use super::*;

/// From five in the afternoon on, hour by hour.
const DAY: [f64; 31] = [
    2.9, 3.35, 3.6, 3.2, 2.7, 2.3, 1.95, 1.6, 1.35, 1.2, 1.1, 1.05, 1.15, 1.4, 1.9, 2.6, 2.95, 2.5,
    2.0, 1.65, 1.45, 1.4, 1.55, 1.9, 2.5, 3.1, 3.3, 2.9, 2.4, 2.0, 1.7,
];

impl State {
    /// An evening in Denmark, with everything in the price.
    pub fn sample(now: i64) -> Self {
        let mut s = Self::sampled(now, HOUR, &DAY);
        s.kept.fees = Fees {
            currency: "DKK".into(),
            add: 0.8,
            tax: 25.,
        };
        // The prices above are what people pay, so the fees come off again.
        for slot in s.known.iter_mut().flat_map(|(_, slots)| slots) {
            slot.price = slot.price / 1.25 - 0.8
        }
        s
    }

    /// Market prices from the full hour on, each for so many seconds.
    pub fn sampled(now: i64, step: i64, prices: &[f64]) -> Self {
        Self::priced("DK2", now, step, prices)
    }

    /// The same in another area.
    pub fn priced(id: &str, now: i64, step: i64, prices: &[f64]) -> Self {
        let start = now - now.rem_euclid(HOUR);
        let one = |(i, price): (usize, &f64)| Slot {
            at: start + i as i64 * step,
            until: start + (i as i64 + 1) * step,
            price: *price,
        };
        let slots = prices.iter().enumerate().map(one).collect();
        let mut s = Self::soon();
        s.kept.choice = Choice::Area(id.into());
        s.known = area(id).map(|area| (area, slots));
        s
    }

    /// Nobody answers.
    pub fn silent() -> Self {
        Self {
            fails: 1,
            ..Self::soon()
        }
    }

    /// The first answer is on its way.
    pub fn soon() -> Self {
        Self {
            place: Some(("Copenhagen".into(), 55.6759, 12.5655)),
            loaded: true,
            ..Self::default()
        }
    }

    /// Where Margo finds no prices.
    pub fn outside() -> Self {
        let place: Place = ("Vancouver".into(), 49.2497, -123.1193);
        let mut s = Self::soon();
        s.kept.zone = Some((place.clone(), "America/Vancouver".into()));
        s.place = Some(place);
        s
    }

    /// The same place, once somebody typed what they pay.
    pub fn typed() -> Self {
        let mut s = Self::outside();
        s.kept.choice = Choice::Own;
        s.kept.own = Own {
            currency: None,
            usual: Some(0.142),
            cheap: Some(0.092),
            from: 23 * 60,
            to: 7 * 60,
        };
        s
    }
}
