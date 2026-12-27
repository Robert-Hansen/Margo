//! Made-up races, for the library, pictures and tests.
use super::*;

const TRACK: f32 = 5400.;

impl State {
    /// The seventh lap of a race, a little faster than the best one.
    pub fn sample() -> Self {
        let mut fastest = Trace::new(5);
        let mut trace = Trace::new(7);
        let (took, now, at) = (107_930, 72_406, 3600.);
        for i in 1..=108 {
            let place = i as f32 * 50.;
            fastest.add(place, (place / at * 72_690.) as u32);
            if place <= at {
                trace.add(place, (place / at * now as f32) as u32)
            }
        }
        fastest.took = took;
        let race = Race {
            session: 1,
            track: TRACK,
            laps: Some(15),
            others: true,
            lap: Lap {
                number: 7,
                last: 108_351,
                now,
                at,
                driven: 6. * TRACK + at,
                place: 4,
                cars: 18,
                ..Lap::default()
            },
            best: Some(took),
            speed: 187,
            gear: 4,
            revs: 10_240,
            most_revs: 13_000,
            heat: Some([92, 108, 88, 95]),
            wear: Some([29., 36., 22., 27.]),
            life: Some(11),
            fuel: Some(15.2),
            from: Some((26.2, 0.)),
            trace,
            fastest: Some(fastest),
        };
        Self {
            loaded: true,
            posed: true,
            race,
            ..Self::default()
        }
    }

    /// The first lap of a time trial. There is nothing to compare it with, and nobody else.
    pub fn first() -> Self {
        let mut s = Self::sample();
        let old = std::mem::take(&mut s.race);
        s.race = Race {
            session: 2,
            track: TRACK,
            lap: Lap {
                number: 1,
                last: 0,
                place: 1,
                cars: 1,
                ..old.lap
            },
            trace: old.trace,
            heat: Some([84, 86, 81, 82]),
            wear: Some([0.; WHEELS]),
            ..old
        };
        s.race.best = None;
        s.race.fastest = None;
        s.race.laps = None;
        s.race.others = false;
        s.race.life = None;
        s.race.from = None;
        s
    }

    /// Slower than before, with tyres that are fine.
    pub fn slower() -> Self {
        let mut s = Self::sample();
        let lap = Lap {
            now: 73_902,
            ..s.race.lap
        };
        s.race.trace = Trace::new(7);
        s.race.trace.add(lap.at, lap.now);
        s.race.lap = lap;
        s.race.best = Some(107_102);
        s.race.heat = Some([92, 96, 88, 91]);
        s
    }

    /// No game sends anything.
    pub fn waiting() -> Self {
        Self {
            loaded: true,
            posed: true,
            ..Self::default()
        }
    }

    /// Another program listens to the port.
    pub fn taken() -> Self {
        Self {
            failed: Some(Instant::now()),
            ..Self::waiting()
        }
    }
}
