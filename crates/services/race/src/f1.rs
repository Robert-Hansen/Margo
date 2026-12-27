//! What F1 25 sends, as EA describes it in "Data Output from F1 25" and in the one for its 2026
//! Season Pack. Numbers have their low bytes first, and there are no holes between them.
use crate::WHEELS;

const HEADER: usize = 29;

/// Where the two formats differ.
struct Format {
    cars: usize,
    /// How large one car is when it tells about speed and tyres, and about fuel.
    telemetry: usize,
    status: usize,
}

const FORMATS: [(u16, Format); 2] = [
    (
        2025,
        Format {
            cars: 22,
            telemetry: 60,
            status: 55,
        },
    ),
    (
        2026,
        Format {
            cars: 24,
            telemetry: 59,
            status: 59,
        },
    ),
];
const LAP: usize = 57;
const DAMAGE: usize = 46;
const HISTORY: usize = 1460;
const LAP_BEFORE: usize = 14;
const TYRES: usize = 231;
const SET: usize = 10;
/// The sessions with a number of laps, and the one without others.
const RACES: std::ops::RangeInclusive<u8> = 15..=17;
const TRIAL: u8 = 18;

/// Where the car is on its lap.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub struct Lap {
    pub number: u8,
    /// In milliseconds. Zero before there was one.
    pub last: u32,
    pub now: u32,
    /// In metres from the line. Below zero before the line was crossed.
    pub at: f32,
    pub driven: f32,
    pub place: u8,
    pub cars: u8,
    /// Cut a corner, so that it does not count.
    pub invalid: bool,
    pub garage: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum News {
    Session {
        /// None when it is not about a number of laps.
        laps: Option<u8>,
        /// Whether there are others.
        others: bool,
        /// How long the track is, in metres.
        track: u16,
    },
    Lap(Lap),
    Car {
        /// In kilometres an hour.
        speed: u16,
        /// -1 is reverse, 0 is neutral.
        gear: i8,
        revs: u16,
        /// In degrees Celsius, inside the tyre.
        heat: [u8; WHEELS],
    },
    Status {
        /// In kilograms.
        fuel: f32,
        most_revs: u16,
    },
    /// How much of each tyre is used up, in percent.
    Wear([f32; WHEELS]),
    /// The best lap of the session, in milliseconds.
    Best(u32),
    /// How many laps the tyres are good for.
    Life(u8),
}

/// A part of what arrived.
struct Bytes<'a>(&'a [u8]);

impl<'a> Bytes<'a> {
    fn get<const N: usize>(&self, at: usize) -> Option<[u8; N]> {
        self.0.get(at..at + N)?.try_into().ok()
    }

    fn byte(&self, at: usize) -> Option<u8> {
        self.0.get(at).copied()
    }

    fn short(&self, at: usize) -> Option<u16> {
        self.get(at).map(u16::from_le_bytes)
    }

    fn long(&self, at: usize) -> Option<u32> {
        self.get(at).map(u32::from_le_bytes)
    }

    /// None for what is no number, which nothing could be done with.
    fn float(&self, at: usize) -> Option<f32> {
        let value = self.get(at).map(f32::from_le_bytes);
        value.filter(|v| v.is_finite())
    }

    /// One of the cars, which all have this size.
    fn car(&self, size: usize, index: usize) -> Option<Bytes<'a>> {
        let start = HEADER + size * index;
        self.0.get(start..start + size).map(Bytes)
    }
}

/// The game has the rear wheels first.
fn wheels<T>([rl, rr, fl, fr]: [T; WHEELS]) -> [T; WHEELS] {
    [fl, fr, rl, rr]
}

/// Which session it is about, and what is new. None for everything that Margo has no use for.
pub fn read(data: &[u8]) -> Option<(u64, News)> {
    let all = Bytes(data);
    let year = all.short(0)?;
    let (_, format) = FORMATS.iter().find(|(known, _)| *known == year)?;
    let session = all.get(7).map(u64::from_le_bytes)?;
    let me = all.byte(27)? as usize;
    // What has another size is of a version that nobody has seen yet.
    let sized = |one: usize, more: usize| data.len() == HEADER + one * format.cars + more;
    let mine = |size: usize| all.byte(HEADER) == Some(me as u8) && data.len() == size;
    let car = |size: usize| all.car(size, me).filter(|_| me < format.cars);
    let news = match all.byte(6)? {
        1 => {
            let kind = all.byte(35)?;
            let laps = all.byte(32)?;
            News::Session {
                laps: (RACES.contains(&kind) && laps > 0).then_some(laps),
                others: kind != TRIAL,
                track: all.short(33)?,
            }
        }
        2 if sized(LAP, 2) => {
            let car = car(LAP)?;
            let there = |i: &usize| {
                let result = all.car(LAP, *i).and_then(|car| car.byte(45));
                result.is_some_and(|result| result > 1)
            };
            News::Lap(Lap {
                last: car.long(0)?,
                now: car.long(4)?,
                at: car.float(20)?,
                driven: car.float(24)?,
                place: car.byte(32)?,
                number: car.byte(33)?,
                invalid: car.byte(37)? != 0,
                garage: car.byte(44)? == 0,
                cars: (0..format.cars).filter(there).count() as u8,
            })
        }
        6 if sized(format.telemetry, 3) => {
            let car = car(format.telemetry)?;
            News::Car {
                speed: car.short(0)?,
                gear: car.byte(15)? as i8,
                revs: car.short(16)?,
                heat: wheels(car.get(34)?),
            }
        }
        7 if sized(format.status, 0) => {
            let car = car(format.status)?;
            News::Status {
                fuel: car.float(5)?,
                most_revs: car.short(17)?,
            }
        }
        10 if sized(DAMAGE, 0) => {
            let car = car(DAMAGE)?;
            let [rl, rr, fl, fr] = [0, 4, 8, 12].map(|at| car.float(at));
            News::Wear(wheels([rl?, rr?, fl?, fr?]))
        }
        11 if mine(HISTORY) => {
            // They are counted from one. Zero says that there is none.
            let best = (all.byte(HEADER + 3)? as usize).checked_sub(1)?;
            let took = all.long(HEADER + 7 + best * LAP_BEFORE)?;
            News::Best(Some(took).filter(|took| *took > 0)?)
        }
        12 if mine(TYRES) => {
            let fitted = all.byte(TYRES - 1)? as usize;
            let sets = (TYRES - HEADER - 2) / SET;
            let at = Some(fitted).filter(|fitted| *fitted < sets)?;
            News::Life(all.byte(HEADER + 1 + at * SET + 5)?)
        }
        _ => return None,
    };
    Some((session, news))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Something of the game, with the player in the fourth car.
    fn packet(year: u16, kind: u8, size: usize, parts: &[(usize, &[u8])]) -> Vec<u8> {
        let mut data = vec![0; size];
        data[..2].copy_from_slice(&year.to_le_bytes());
        data[6] = kind;
        data[7..15].copy_from_slice(&77u64.to_le_bytes());
        data[27] = 3;
        for (at, bytes) in parts {
            data[*at..at + bytes.len()].copy_from_slice(bytes)
        }
        data
    }

    #[test]
    fn sizes_are_those_of_the_description() {
        let sizes = FORMATS.map(|(_, f)| {
            [
                HEADER + LAP * f.cars + 2,
                HEADER + f.telemetry * f.cars + 3,
                HEADER + f.status * f.cars,
                HEADER + DAMAGE * f.cars,
            ]
        });
        assert_eq!(sizes, [[1285, 1352, 1239, 1041], [1399, 1448, 1445, 1133]]);
    }

    #[test]
    fn speed_and_tyres_in_both_formats() {
        for (year, size, one) in [(2025, 1352, 60), (2026, 1448, 59)] {
            let at = HEADER + 3 * one;
            let (speed, revs) = (187u16.to_le_bytes(), 7240u16.to_le_bytes());
            let parts: [(usize, &[u8]); 4] = [
                (at, &speed),
                (at + 15, &[4]),
                (at + 16, &revs),
                (at + 34, &[88, 95, 92, 104]),
            ];
            let mut data = packet(year, 6, size, &parts);
            let car = News::Car {
                speed: 187,
                gear: 4,
                revs: 7240,
                heat: [92, 104, 88, 95],
            };
            assert_eq!(read(&data), Some((77, car)));
            // Cut off, or of a year that is not known.
            assert_eq!(read(&data[..size - 1]), None);
            data[0] = 0;
            assert_eq!(read(&data), None);
        }
    }

    #[test]
    fn a_lap_and_the_cars_in_it() {
        let car = HEADER + 3 * LAP;
        let other = HEADER + 9 * LAP;
        let (last, now) = (108_351u32.to_le_bytes(), 72_406u32.to_le_bytes());
        let at = 3100f32.to_le_bytes();
        let parts: [(usize, &[u8]); 6] = [
            (car, &last),
            (car + 4, &now),
            (car + 20, &at),
            (car + 32, &[4, 7]),
            (car + 44, &[4, 2]),
            (other + 45, &[7]),
        ];
        let Some((77, News::Lap(lap))) = read(&packet(2025, 2, 1285, &parts)) else {
            panic!("no lap")
        };
        assert_eq!((lap.last, lap.now, lap.at), (108_351, 72_406, 3100.));
        assert_eq!((lap.place, lap.number, lap.cars), (4, 7, 2));
        assert!(!lap.invalid && !lap.garage);
    }

    #[test]
    fn only_a_race_has_a_number_of_laps() {
        let of = |kind| {
            let track = 5400u16.to_le_bytes();
            let parts: [(usize, &[u8]); 3] = [(32, &[15]), (33, &track), (35, &[kind])];
            read(&packet(2026, 1, 926, &parts)).unwrap().1
        };
        let session = |laps, others| News::Session {
            laps,
            others,
            track: 5400,
        };
        assert_eq!(of(15), session(Some(15), true));
        assert_eq!(of(5), session(None, true));
        assert_eq!(of(18), session(None, false));
    }

    #[test]
    fn best_lap_and_life_of_the_tyres_are_those_of_the_player() {
        let took = 107_930u32.to_le_bytes();
        let lap = HEADER + 7 + 4 * LAP_BEFORE;
        let best = |car| {
            packet(
                2025,
                11,
                HISTORY,
                &[(HEADER, &[car, 7, 1, 5]), (lap, &took)],
            )
        };
        assert_eq!(read(&best(3)), Some((77, News::Best(107_930))));
        assert_eq!(read(&best(4)), None);
        let set = HEADER + 1 + 2 * SET;
        let life = |fitted| {
            let parts: [(usize, &[u8]); 3] = [(HEADER, &[3]), (set + 5, &[11]), (230, &[fitted])];
            read(&packet(2025, 12, TYRES, &parts))
        };
        assert_eq!(life(2), Some((77, News::Life(11))));
        assert_eq!(life(255), None);
    }

    #[test]
    fn fuel_and_wear() {
        let car = HEADER + 3 * 59;
        let (fuel, revs) = (31.5f32.to_le_bytes(), 13_000u16.to_le_bytes());
        let parts: [(usize, &[u8]); 2] = [(car + 5, &fuel), (car + 17, &revs)];
        let status = News::Status {
            fuel: 31.5,
            most_revs: 13_000,
        };
        assert_eq!(read(&packet(2026, 7, 1445, &parts)), Some((77, status)));
        let car = HEADER + 3 * DAMAGE;
        let wear = [22f32, 27., 29., 36.].map(f32::to_le_bytes).concat();
        let data = packet(2025, 10, 1041, &[(car, &wear)]);
        assert_eq!(read(&data), Some((77, News::Wear([29., 36., 22., 27.]))));
        let broken = packet(2025, 10, 1041, &[(car, &f32::NAN.to_le_bytes())]);
        assert_eq!(read(&broken), None);
    }

    #[test]
    fn rubbish_does_no_harm() {
        for size in (0..=HISTORY).chain([HEADER + 1]) {
            for kind in 0..17 {
                let mut data = vec![255; size];
                for (at, byte) in [(0, 233), (1, 7), (6, kind), (27, kind * 15)] {
                    if at < size {
                        data[at] = byte
                    }
                }
                read(&data);
            }
        }
    }
}
