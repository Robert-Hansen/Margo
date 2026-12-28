//! Says whose fault it is. Everything behind a bad stop is bad too, so the first one of them is
//! to blame. A stop that loses answers while everything behind it is fine only has better things
//! to do than to answer.
use super::{MIDDLE, ROUTER, Round, SERVER, STOPS, Way};

/// The rounds that count for what is said now. That is two minutes.
pub const RECENT: usize = 60;
/// Fewer rounds say nothing.
const ENOUGH: usize = 5;
/// After this many answers in a row are lost, nothing comes through.
const GONE: usize = 5;
/// This many answers, and this part of all, may get lost by chance.
const CHANCE: usize = 1;
const PART: f32 = 0.02;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bad {
    Slow,
    /// Some answers get lost.
    Lossy,
    /// Nothing comes back.
    Gone,
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Verdict {
    /// Not enough answers yet.
    #[default]
    Measuring,
    Fine,
    /// The programs that measure are not installed.
    Helpless,
    /// The computer has no network.
    Offline,
    /// The way to the router.
    Home(Bad),
    /// The provider, or the VPN.
    Middle(Bad),
    /// Behind the router, but nobody there answers who could say more.
    Outside(Bad),
    Server(Bad),
    /// The server never answered, though the way there is fine. Many never do.
    Silent,
    /// The name of the server is not known.
    Unknown,
}

impl Verdict {
    /// Whether both blame the same.
    pub fn like(self, other: Self) -> bool {
        std::mem::discriminant(&self) == std::mem::discriminant(&other)
    }
}

/// How one stop did lately.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub struct Part {
    /// In milliseconds, in the middle of all answers.
    pub took: Option<f32>,
    pub asked: usize,
    pub lost: usize,
    /// The last few did not come back.
    pub gone: bool,
}

impl Part {
    pub fn new(rounds: &[Round], stop: usize) -> Self {
        let all = rounds.iter().map(|r| r.took[stop]);
        let mut took: Vec<f32> = all.clone().flatten().collect();
        took.sort_by(f32::total_cmp);
        Self {
            took: took.get(took.len() / 2).copied(),
            asked: rounds.len(),
            lost: rounds.len() - took.len(),
            gone: rounds.len() >= GONE && all.rev().take(GONE).all(|t| t.is_none()),
        }
    }

    /// It never answered, so it says nothing about the way.
    pub fn mute(&self) -> bool {
        self.took.is_none()
    }

    /// Whether answers get lost.
    pub fn loses(&self) -> Option<Bad> {
        if self.gone {
            return Some(Bad::Gone);
        }
        let lossy = self.lost > CHANCE && self.lost as f32 >= self.asked as f32 * PART;
        lossy.then_some(Bad::Lossy)
    }
}

fn blame(stop: Option<usize>, bad: Bad) -> Verdict {
    match stop {
        Some(ROUTER) => Verdict::Home(bad),
        Some(MIDDLE) => Verdict::Middle(bad),
        Some(_) => Verdict::Server(bad),
        None => Verdict::Outside(bad),
    }
}

/// `slow` is how many milliseconds are too many.
pub fn judge(way: &Way, parts: &[Part; STOPS], slow: f32) -> Verdict {
    if way.link.is_none() {
        return Verdict::Offline;
    }
    let [router, middle, server] = parts;
    if router.asked < ENOUGH {
        return Verdict::Measuring;
    }
    let heard = |stop: usize| way.asked[stop] && !parts[stop].mute();
    if !heard(SERVER) {
        // What answered before and does not any more is to blame. Otherwise nobody can tell.
        let mut near = [ROUTER, MIDDLE].into_iter();
        let lost = near.find(|stop| heard(*stop) && parts[*stop].gone);
        return match lost {
            Some(stop) => blame(Some(stop), Bad::Gone),
            None if heard(MIDDLE) && way.asked[SERVER] => Verdict::Silent,
            None if heard(MIDDLE) => Verdict::Unknown,
            None if heard(ROUTER) || !way.asked[ROUTER] => Verdict::Outside(Bad::Gone),
            None => Verdict::Home(Bad::Gone),
        };
    }
    if let Some(bad) = server.loses() {
        // The first from which on everybody loses answers.
        let known = |stop: &usize| heard(*stop);
        let losing = |stop: &usize| parts[*stop].loses().is_some();
        let first = (0..STOPS).rev().filter(known).take_while(losing).last();
        let sure = first != Some(SERVER) || heard(MIDDLE);
        return blame(first.filter(|_| sure), bad);
    }
    let took = server.took.unwrap_or_default();
    if took <= slow {
        return Verdict::Fine;
    }
    // Who adds the most.
    let near = router.took.filter(|_| heard(ROUTER)).unwrap_or_default();
    let Some(far) = middle.took.filter(|_| heard(MIDDLE)) else {
        let home = near > took - near;
        return blame(home.then_some(ROUTER), Bad::Slow);
    };
    let adds = [near, far - near, took - far];
    let most = (0..STOPS).max_by(|a, b| adds[*a].total_cmp(&adds[*b]));
    blame(most, Bad::Slow)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Link;

    const WAY: Way = Way {
        link: Some(Link::Wifi),
        vpn: false,
        asked: [true; STOPS],
    };

    /// Rounds with this time, of which every `lost`th is lost. Zero loses none.
    fn part(took: f32, lost: usize) -> Part {
        let one = |i: usize| Round {
            at: i as i64 * 2,
            took: [(lost == 0 || !i.is_multiple_of(lost)).then_some(took); STOPS],
        };
        let all: Vec<Round> = (0..RECENT).map(one).collect();
        Part::new(&all, 0)
    }

    const NEVER: Part = Part {
        took: None,
        asked: RECENT,
        lost: RECENT,
        gone: true,
    };

    fn gone(took: f32) -> Part {
        Part {
            gone: true,
            lost: 6,
            ..part(took, 0)
        }
    }

    fn says(parts: [Part; STOPS]) -> Verdict {
        judge(&WAY, &parts, 100.)
    }

    #[test]
    fn a_part_counts_what_is_lost() {
        let p = part(9., 20);
        assert_eq!((p.took, p.asked, p.lost, p.gone), (Some(9.), 60, 3, false));
        assert_eq!(p.loses(), Some(Bad::Lossy));
        assert_eq!(part(9., 60).loses(), None);
        assert!(part(9., 1).mute());
    }

    #[test]
    fn all_is_well() {
        assert_eq!(
            says([part(1., 0), part(9., 0), part(30., 0)]),
            Verdict::Fine
        );
        // Routers and providers may be too busy to answer.
        assert_eq!(
            says([part(1., 3), part(9., 2), part(30., 0)]),
            Verdict::Fine
        );
        assert_eq!(says([NEVER, NEVER, part(30., 0)]), Verdict::Fine);
    }

    #[test]
    fn lost_answers_blame_the_first_of_them() {
        let lossy = Bad::Lossy;
        let all = [part(1., 10), part(9., 10), part(30., 10)];
        assert_eq!(says(all), Verdict::Home(lossy));
        let provider = [part(1., 0), part(9., 10), part(30., 10)];
        assert_eq!(says(provider), Verdict::Middle(lossy));
        let them = [part(1., 0), part(9., 0), part(30., 10)];
        assert_eq!(says(them), Verdict::Server(lossy));
        // The router is only busy, as the provider behind it is fine.
        let busy = [part(1., 10), part(9., 0), part(30., 10)];
        assert_eq!(says(busy), Verdict::Server(lossy));
        // The provider never answers, so it can be either of them.
        let either = [part(1., 0), NEVER, part(30., 10)];
        assert_eq!(says(either), Verdict::Outside(lossy));
        let home = [part(1., 10), NEVER, part(30., 10)];
        assert_eq!(says(home), Verdict::Home(lossy));
    }

    #[test]
    fn a_long_time_blames_who_adds_the_most() {
        let slow = Bad::Slow;
        let one = |a, b, c| says([part(a, 0), part(b, 0), part(c, 0)]);
        assert_eq!(one(1., 9., 148.), Verdict::Server(slow));
        assert_eq!(one(120., 130., 150.), Verdict::Home(slow));
        assert_eq!(one(2., 180., 200.), Verdict::Middle(slow));
        let hidden = |a| says([part(a, 0), NEVER, part(150., 0)]);
        assert_eq!(hidden(2.), Verdict::Outside(slow));
        assert_eq!(hidden(120.), Verdict::Home(slow));
    }

    #[test]
    fn nothing_comes_back() {
        let none = Bad::Gone;
        let near = || part(1., 0);
        assert_eq!(says([gone(1.), gone(9.), gone(30.)]), Verdict::Home(none));
        assert_eq!(says([near(), gone(9.), gone(30.)]), Verdict::Middle(none));
        assert_eq!(
            says([near(), part(9., 0), gone(30.)]),
            Verdict::Server(none)
        );
        assert_eq!(says([near(), part(9., 0), NEVER]), Verdict::Silent);
        assert_eq!(says([near(), NEVER, NEVER]), Verdict::Outside(none));
        assert_eq!(says([near(), gone(9.), NEVER]), Verdict::Middle(none));
        assert_eq!(says([NEVER; STOPS]), Verdict::Home(none));
    }

    #[test]
    fn some_things_are_not_known() {
        let nowhere = Way::default();
        assert_eq!(judge(&nowhere, &[NEVER; STOPS], 100.), Verdict::Offline);
        assert_eq!(says([Part::default(); STOPS]), Verdict::Measuring);
        let nameless = Way {
            asked: [true, true, false],
            ..WAY
        };
        let parts = [part(1., 0), part(9., 0), NEVER];
        assert_eq!(judge(&nameless, &parts, 100.), Verdict::Unknown);
        let lost = [part(1., 0), gone(9.), NEVER];
        assert_eq!(judge(&nameless, &lost, 100.), Verdict::Middle(Bad::Gone));
        // A computer behind nothing but a VPN has no router to ask.
        let hidden = Way {
            asked: [false, true, true],
            ..WAY
        };
        let outside = Verdict::Outside(Bad::Gone);
        assert_eq!(judge(&hidden, &[NEVER; STOPS], 100.), outside);
    }
}
