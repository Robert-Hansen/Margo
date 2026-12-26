//! The page before anything was added. The logos of the services pass by, and now and then one
//! of them hops.
use super::*;
use std::sync::Mutex;
use themes::motion;

const LOGO: f32 = 56.;
/// From one logo to the next.
const STEP: f32 = LOGO + 24.;
/// How far all services reach.
const ROUND: f32 = STEP * ALL.len() as f32;
/// Seconds until a round has passed.
const PERIOD: f64 = 36.;
const SIZE: [f32; 2] = [600., 100.];
/// Enough logos to fill the row when it is one round on its way.
const COUNT: usize = ((SIZE[0] + ROUND) / STEP) as usize + 1;
/// Every service hops once in this time, which makes 7 to 15 seconds between two hops.
const TURN: f64 = 11.;

/// How far the row went to the left. It starts again after a round, where it looks the same.
fn drift(t: f64) -> f32 {
    ((t / PERIOD).rem_euclid(1.) * f64::from(ROUND)) as f32
}

/// How high a service is above the row: a hop, and a small one after it.
fn hop(service: usize, t: f64) -> f32 {
    let turn = (t / TURN).floor();
    let number = turn as u32 * ALL.len() as u32 + service as u32;
    let since = t - turn * TURN - f64::from(motion::chance(number)) * 4.;
    let arc = |from: f64, long: f64, high: f64| {
        let x = (since - from) / long;
        if (0. ..=1.).contains(&x) {
            high * 4. * x * (1. - x)
        } else {
            0.
        }
    };
    (arc(0., 0.55, 9.) + arc(0.55, 0.35, 3.)) as f32
}

/// The time of the row. It stands while the cursor is over it.
struct Clock {
    /// When it last went on, and how much had passed by then.
    since: f64,
    passed: f64,
    held: bool,
}

impl Clock {
    fn at(&self, now: f64) -> f64 {
        self.passed + if self.held { 0. } else { now - self.since }
    }

    fn hold(&mut self, held: bool, now: f64) {
        if held != self.held {
            self.passed = self.at(now);
            self.since = now;
            self.held = held
        }
    }
}

static CLOCK: Mutex<Clock> = Mutex::new(Clock {
    since: 0.,
    passed: 0.,
    held: false,
});

fn time() -> f64 {
    CLOCK.lock().unwrap().at(motion::seconds())
}

fn passing(w: f32) -> El {
    let logo = |i: usize| {
        el().absolute(i as f32 * STEP, 0.)
            .child(tile(ALL[i % ALL.len()], LOGO))
    };
    let mut line = el()
        .key("passing-line")
        .absolute(0., 22.)
        .size(ROUND + SIZE[0], LOGO);
    let mut clock = None;
    if motion::lively() {
        let hops: Vec<_> = (0..ALL.len())
            .map(|i| motion::travel(0xC0 + i as u64, move |_| [0., -hop(i, time()), 0., 0.]).0)
            .collect();
        let (all, beat) = motion::travel(0xBF, |_| [-drift(time()), 0., 0., 0.]);
        line = line
            .live_offset(&all.place)
            .children((0..COUNT).map(|i| logo(i).live_offset(&hops[i % ALL.len()].place)));
        // One clock keeps all of them going, and none while the row stands.
        clock = (!CLOCK.lock().unwrap().held).then(|| beat.key("passing-clock"))
    } else {
        line = line.children((0..COUNT).map(logo))
    }
    el().key("passing")
        .size(SIZE[0].min(w), SIZE[1])
        .clip_rounded(0.)
        .mask_fade_x(0.24, 0.24)
        .on_hover_change(|_: &mut Deck, over, _| {
            CLOCK.lock().unwrap().hold(over, motion::seconds())
        })
        .child(line)
        .children(clock)
        .a11y_hidden()
}

pub fn page(s: &Deck, w: f32, k: &Kit) -> El {
    let title = rune::text(t!("connections-empty"))
        .font(rune::TextStyle::new(20., 600.))
        .color(ui(0.98));
    // Line by line, as each stands in the middle.
    let lines = work::wrapped(t!("connections-empty-help"), 60, 4);
    let help = col().items_center().gap(3.);
    col()
        .w(w)
        .min_h(0.)
        .grow(1.)
        .center()
        .child(passing(w))
        .child(title.mt(28.))
        .child(help.children(lines.into_iter().map(muted)).mt(8.))
        .children((!s.access.viewer).then(|| add_button(k).mt(8.)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_row_has_no_seam() {
        assert_eq!(drift(0.), drift(PERIOD));
        // The last logo still covers the end of the row.
        assert!(COUNT as f32 * STEP >= SIZE[0] + ROUND);
        for i in 0..(PERIOD as usize * 60 * 2) {
            let t = i as f64 / 60.;
            let step = (drift(t + 1. / 60.) - drift(t)).rem_euclid(ROUND);
            assert!(step < 0.3, "{step} at {t}");
        }
    }

    #[test]
    fn hops_are_small_and_rare() {
        let mut pauses = Vec::new();
        for service in 0..ALL.len() {
            let (mut busy, mut was, mut last) = (0, 0., None);
            let count = 600 * 60;
            for i in 0..count {
                let t = i as f64 / 60.;
                let high = hop(service, t);
                assert!((0. ..=9.).contains(&high), "{high}");
                busy += usize::from(high > 0.);
                if high > 0. && last.is_none_or(|l| t - l > 1.) {
                    pauses.extend(last.map(|l| t - l));
                }
                if high > 0. {
                    last = Some(t)
                }
                // It leaves the row gently enough for the eye.
                assert!((high - was).abs() < 1.5, "{was} to {high}");
                was = high
            }
            assert!(busy * 100 < count * 15, "{busy}");
        }
        // Without the hop itself, which takes 0.9 seconds.
        assert!(pauses.iter().all(|p| (6. ..15.).contains(p)), "{pauses:?}");
        let short = pauses.iter().filter(|p| **p < 10.).count();
        assert!(short > 20 && short < pauses.len() - 20);
    }

    #[test]
    fn the_clock_stands_under_the_cursor() {
        let mut clock = Clock {
            since: 0.,
            passed: 0.,
            held: false,
        };
        clock.hold(true, 5.);
        assert_eq!(clock.at(9.), 5.);
        clock.hold(false, 9.);
        assert_eq!(clock.at(10.), 6.);
    }
}
