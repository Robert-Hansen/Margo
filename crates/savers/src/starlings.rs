//! A flock turns in the evening sky, then gathers and spells the time.
use super::*;
use std::{cell::RefCell, rc::Rc};

const BIRDS: usize = 1900;
/// Seconds between two times that they gather.
const ROUND: f64 = 30.;
const DARK: u32 = 0x1B1428;

const HAND: Hand = Hand {
    down: 0.2,
    across: 0.185,
    gap: 0.11,
    wide: 1.05,
    round: true,
};

struct Bird {
    /// Its place in the flock, -1 to 1 along, up and across.
    place: [f32; 3],
    late: f32,
    beat: f32,
    speed: f64,
    size: f32,
}

fn birds() -> Vec<Bird> {
    let mut dice = Dice(4242);
    let mut all: Vec<_> = (0..BIRDS)
        .map(|_| Bird {
            // More of them in the middle.
            place: std::array::from_fn(|_| (dice.next() + dice.next() + dice.next() - 1.5) / 1.5),
            late: dice.next(),
            beat: TAU * dice.next(),
            speed: 9. + 5. * f64::from(dice.next()),
            size: 0.8 + 0.5 * dice.next(),
        })
        .collect();
    // Those on the left spell the first digits.
    all.sort_by(|a, b| a.place[0].total_cmp(&b.place[0]));
    all
}

/// A place inside the digits for each bird, from left to right.
fn seats(now: &str, room: f32) -> Vec<[f32; 2]> {
    let time = time(now, HAND, 190., room);
    let Some([left, top, right, low]) = time.bounds() else {
        return vec![[0.; 2]; BIRDS];
    };
    let mut dice = Dice(99);
    let mut spots = |gap: f32| {
        let mut list = Vec::new();
        let (rows, columns) = ((low - top) / (gap * 0.87), (right - left) / gap);
        for j in 0..=rows as usize {
            for i in 0..=columns as usize {
                let x = left + (i as f32 + (j % 2) as f32 / 2.) * gap;
                let y = top + (j as f32 + 0.5) * gap * 0.87;
                if time.contains([x, y]) {
                    let near = |v: f32, by: f32| v + 1.8 * (by - 0.5);
                    list.push([near(x, dice.next()), near(y, dice.next())])
                }
            }
        }
        list
    };
    // A coarse look tells how close they have to sit, so that there is room for all.
    let gap = 6. * (spots(6.).len() as f32 / BIRDS as f32).sqrt();
    let mut spots = spots(gap * 0.99);
    if spots.is_empty() {
        spots.push([0.; 2])
    }
    spots.sort_by(|a, b| a[0].total_cmp(&b[0]));
    (0..BIRDS).map(|i| spots[i * spots.len() / BIRDS]).collect()
}

/// The flock with its places for this time, which stay the same for a minute.
type Flock = Rc<Vec<(Bird, [f32; 2])>>;

fn flock(now: &str, room: f32) -> Flock {
    type Kept = Vec<((String, f32), Flock)>;
    thread_local! {
        static KEPT: RefCell<Kept> = const { RefCell::new(Vec::new()) };
    }
    KEPT.with_borrow_mut(|kept| {
        let key = (now.to_owned(), room);
        if let Some((_, flock)) = kept.iter().find(|(k, _)| *k == key) {
            return flock.clone();
        }
        let flock: Flock = Rc::new(birds().into_iter().zip(seats(now, room)).collect());
        if kept.len() > 3 {
            kept.clear()
        }
        kept.push((key, flock.clone()));
        flock
    })
}

/// How close birds are to their places in the digits, `p` seconds into a round.
fn gathered(p: f32, late: f32) -> f32 {
    if p < 21. {
        ease((p - 2.6 * late) / 3.4)
    } else {
        1. - ease((p - 21. - 2.2 * late) / 3.2)
    }
}

pub fn draw(page: Page, now: &str) -> Vec<El> {
    let Page { wide, high, .. } = page;
    let ground = high - 22.;
    let colors = [
        (0., 0x453A63),
        (0.45, 0x8E5C78),
        (0.8, 0xD98666),
        (1., 0xF0B070),
    ];
    let evening = page.soft("starlings", colors, |_, y| y / (high - 30.));
    let land = page.still(|pen| {
        pen.fill(disc(wide * 0.79, high - 42., 46.), hex(0xFBE0A8));
        let land = |y: f32, bumps: &dyn Fn(f32) -> f32| {
            let mut points = vec![[wide, high], [0., high]];
            let steps = (wide / 16.).ceil() as usize;
            points.extend((0..=steps).map(|k| {
                let x = (k as f32 * 16.).min(wide);
                [x, y + bumps(x)]
            }));
            points
        };
        let hills = land(high - 51., &|x| 4. * (x / 90.).sin() + 3. * (x / 37.).sin());
        pen.fill(hills, hex(0x5B4260));
        pen.fill(land(ground, &|x| 4. * (x / 60.).sin()), hex(DARK))
    });
    let mut dice = Dice(7);
    let reeds: Vec<[f32; 3]> = (0..(wide / 6.) as usize)
        .map(|_| {
            let (x, long) = (dice.next() * wide, dice.next());
            [x, 16. + 56. * long * long, dice.next()]
        })
        .collect();
    let flock = flock(now, wide * 0.86);
    // They gather by the clock, so the minute never ends while they spell it.
    let behind = if motion::on() && motion::moment().is_none() {
        clock().timestamp_millis() as f64 / 1000. - motion::seconds()
    } else {
        0.
    };
    // How far the flock goes, on a display that is wider or higher than usual.
    let (across, up) = (wide / 1280., (high / 360.).min(2.6));
    let life = page.moving(14., move |pen, t| {
        for (x, y, long) in [
            (0.14, 98., 340.),
            (0.48, 76., 280.),
            (0.67, 114., 420.),
            (0.05, 68., 210.),
        ] {
            let x = wide * x + 30. * spin(t, 1. / 40., 0.);
            let cloud = plate(x, high - y, long, 5., 2.5);
            pen.fill(cloud, hex(0xF7C98F).alpha(0.34))
        }
        let clock = t + behind;
        let (p, round) = (clock.rem_euclid(ROUND) as f32, (clock / ROUND).floor());
        let middle = [
            wide / 2. + 0.045 * wide * spin(round, 1.7, 0.),
            high * 0.44 + 0.02 * high * spin(round, 2.3, 0.),
        ];
        let c = hex(DARK);
        for (bird, seat) in flock.iter() {
            let [u, v, w] = bird.place;
            let e = gathered(p, bird.late);
            let mut x = middle[0] + seat[0] + 1.3 * spin(t, 1.7, bird.beat);
            let mut y = middle[1] + seat[1] + 1.3 * spin(t, 1.4, bird.beat + 1.57);
            if e < 1. {
                let s = t - f64::from(0.9 * bird.late + 0.35 * u);
                let (sin, cos) = ((s * 0.42) % std::f64::consts::TAU).sin_cos();
                let along = u * cos as f32 - w * sin as f32;
                let loose = 215. * across.max(0.62) * (1. + 0.42 * spin(s, 0.61, 2.4 * v));
                let tall = 92. * (1. + 0.55 * spin(s, 0.8, 3.2 * along));
                let fx = wide / 2.
                    + across * (310. * spin(s, 0.23, 0.) + 90. * spin(s, 0.57, 0.))
                    + along * loose;
                let fy = high * 0.395
                    + up * (46. * spin(s, 0.39, 0.) + v * tall)
                    + along * 66. * spin(s, 0.47, 0.);
                // On the way they swing out a little.
                let arc = 34. * (PI * e).sin();
                x = fx + (x - fx) * e + arc * bird.beat.sin();
                y = fy + (y - fy) * e - 0.7 * arc
            }
            let flap = 2.1 * bird.size * spin(t, bird.speed, bird.beat);
            let wing = 3.1 * bird.size;
            pen.dash([x - wing, y - flap], [x, y], 1.9, c);
            pen.dash([x, y], [x + wing, y - flap], 1.9, c)
        }
        for &[x, long, own] in &reeds {
            let low = high - 14.;
            let lean = long * (0.05 + 0.09 * spin(t, 0.7, x / 130. + own));
            let stem = [
                [x, low],
                [x + lean * 0.12, low - long * 0.42],
                [x + lean * 0.45, low - long * 0.76],
                [x + lean, low - long],
            ];
            pen.line(stem, 2., c);
            if own > 0.72 && long > 24. {
                pen.dash(stem[3], [x + lean * 0.8, low - long + 11.], 5., c)
            }
        }
    });
    vec![evening, land, life]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn birds_sit_in_the_digits() {
        let time = time("20:48", HAND, 190., 1100.);
        let seats = seats("20:48", 1100.);
        let inside = seats.iter().filter(|p| time.contains(**p)).count();
        assert!(inside > BIRDS * 9 / 10, "{inside}");
        // Nearly each has a place for itself.
        let mut own = seats;
        own.dedup();
        assert!(own.len() > BIRDS * 9 / 10, "{}", own.len());
    }

    #[test]
    fn the_minute_ends_while_they_fly() {
        for late in [0., 0.5, 1.] {
            assert_eq!(gathered(0., late), 0.);
            assert_eq!(gathered(29.9, late), 0.);
            assert_eq!(gathered(14., late), 1.);
        }
    }
}
