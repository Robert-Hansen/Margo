//! Says where the internet is slow: at home, at the provider or at the other end.
mod hour;
mod samples;
mod settings;
#[cfg(test)]
mod tests;
mod way;

pub use samples::*;
pub use settings::settings;

use super::*;
use margo_ui_kit::lag::{Bad, Link, MIDDLE, Part, ROUTER, SERVER, STOPS, State, Verdict};
use pen::{Pen, fits};
use sheet::{dim, red};

/// Where the way gets room beside the words.
const WIDE: f32 = 900.;
/// From this height on it has room below them.
const HIGH: f32 = 440.;
/// Narrower than this, the names of the stops do not fit.
const NARROW: f32 = 480.;
/// Below this height there is no title and no choice.
const LOW: f32 = 300.;
const GAP: f32 = 36.;
const TITLE: f32 = 42.;
const LINE: f32 = 38.;

/// Look once a second, on the controller. `visible` says whether its window can be seen.
pub fn watch(s: &mut Deck, visible: bool) {
    if s.access.viewer || s.lag.lock().unwrap().posed {
        return;
    }
    let here = s.layouts.get(s.page);
    let here = here.is_some_and(|page| layout::seen(page).any(|r| r.kind == kinds::LAG));
    let seen = here && (visible || s.active && !s.strip.still());
    margo_ui_kit::lag::watch(&s.lag, seen, now())
}

fn now() -> i64 {
    themes::clock().timestamp()
}

/// Such as 148 ms.
fn time(took: f32) -> String {
    let count = if took < 1. {
        "<1".to_owned()
    } else {
        format!("{took:.0}")
    };
    t!("lag-ms", count = count)
}

/// The widget while it is drawn.
struct View<'a> {
    s: &'a Deck,
    state: &'a State,
    parts: [Part; STOPS],
    id: u64,
    now: i64,
    /// A picture of the widget, which nobody can touch.
    still: bool,
}

pub fn draw(s: &Deck, item: layout::Widget, w: f32, h: f32, preview: bool) -> El {
    let now = now();
    let state = s.lag.lock().unwrap();
    let sample;
    // In the library it shows what it is for, even before anything was measured.
    let state = if preview && item.id == 0 && state.verdict() == Verdict::Measuring {
        sample = State::sample(now);
        &sample
    } else {
        &*state
    };
    let v = View {
        s,
        state,
        parts: state.parts(now),
        id: item.id,
        now,
        still: preview || s.access.viewer,
    };
    let mut p = Pen::new(item, w, h, [300., 200.], 1.25);
    v.all(&mut p);
    p.done()
}

impl View<'_> {
    fn all(&self, p: &mut Pen) {
        let (w, h) = (p.w, p.h);
        if self.state.verdict() == Verdict::Measuring {
            return p.waiting(!self.still, |p| {
                let words = if w < WIDE { w } else { w * 0.32 };
                p.bar([4., 0., words * 0.5, TITLE], 34.);
                p.bar([4., TITLE + 6., words * 0.8, 70.], 64.);
                p.bar([4., TITLE + 84., words * 0.9, LINE], 28.);
                if w >= WIDE {
                    p.bone([words + GAP, 0., w - words - GAP, h], 28.)
                }
            });
        }
        if w >= WIDE {
            let left = (w * 0.32).min(560.);
            let x = left + GAP;
            self.words(p, [4., 0., left - 4., h]);
            return self.right(p, [x, 0., w - x - 4., h]);
        }
        if h < HIGH || w < NARROW {
            return self.words(p, [4., 0., w - 8., h]);
        }
        let top = (h * 0.5).max(220.);
        self.words(p, [4., 0., w - 8., top]);
        self.right(p, [4., top + 16., w - 8., h - top - 16.])
    }

    /// Whose fault it is, and what is wrong.
    fn words(&self, p: &mut Pen, [x, y, w, h]: [f32; 4]) {
        let mut top = y;
        if h >= LOW {
            p.fit([x, y, w, TITLE], t!("widgets-lag"), 30., dim());
            top += TITLE + 4.
        }
        let verdict = self.state.verdict();
        let title = title(verdict, self.state.way().vpn);
        let size = (h * 0.24).clamp(46., 78.);
        let size = fits(title, size, w, 1, p.u);
        let color = match verdict {
            Verdict::Fine => tint(self.s),
            _ => ink(1.),
        };
        p.fit([x, top, w, size * 1.2], title, size, color);
        top += size * 1.2 + 6.;
        let mut end = y + h;
        if let Some(since) = self.state.since().filter(|_| h >= LOW) {
            let at = chrono::DateTime::from_timestamp(since, 0).unwrap_or_default();
            let at = at.with_timezone(&chrono::Local).format("%H:%M").to_string();
            end -= LINE;
            p.fit([x, end, w, LINE], &t!("lag-since", time = at), 26., dim());
            end -= 6.
        }
        let text = self.about();
        let lines = (((end - top) / 33.).floor().max(1.) as usize).min(6);
        let size = fits(&text, 31., w, lines, p.u);
        p.lines([x, top, w, 34.], &text, size, ink(1.), lines);
    }

    /// The name of the server, or of the internet as a whole.
    fn server(&self) -> String {
        match self.state.kept().server.as_str() {
            "" => t!("lag-internet").into(),
            name => name.into(),
        }
    }

    fn about(&self) -> String {
        let way = self.state.way();
        let lost = |stop: usize| {
            let part = &self.parts[stop];
            (part.lost, part.asked)
        };
        let bad = |bad: Bad, stop: usize| {
            let slow = self.parts[stop].took >= Some(self.state.kept().slow as f32);
            match bad {
                Bad::Slow => "slow",
                Bad::Lossy if slow => "both",
                Bad::Lossy => "lossy",
                Bad::Gone => "gone",
            }
        };
        let vpn = if way.vpn { "vpn" } else { "provider" };
        match self.state.verdict() {
            Verdict::Measuring => String::new(),
            Verdict::Fine => t!("lag-fine-about").into(),
            Verdict::Helpless => t!("lag-helpless-about").into(),
            Verdict::Offline => t!("lag-offline-about").into(),
            Verdict::Home(why) => {
                let link = match way.link {
                    Some(Link::Wifi) => "wifi",
                    Some(Link::Cable) => "cable",
                    _ => "network",
                };
                let (lost, asked) = lost(ROUTER);
                let bad = bad(why, ROUTER);
                t!(
                    "lag-home-about",
                    link = link,
                    bad = bad,
                    lost = lost,
                    asked = asked
                )
            }
            Verdict::Middle(why) => {
                let (lost, asked) = lost(MIDDLE);
                let bad = bad(why, MIDDLE);
                t!(
                    "lag-middle-about",
                    middle = vpn,
                    bad = bad,
                    lost = lost,
                    asked = asked
                )
            }
            Verdict::Outside(why) => t!("lag-outside-about", bad = bad(why, SERVER), middle = vpn),
            Verdict::Server(why) => {
                let (lost, asked) = lost(SERVER);
                let bad = bad(why, SERVER);
                t!(
                    "lag-server-about",
                    server = self.server(),
                    bad = bad,
                    lost = lost,
                    asked = asked
                )
            }
            Verdict::Silent => t!("lag-silent-about", server = self.server()),
            Verdict::Unknown => t!("lag-unknown-about", server = self.server()),
        }
    }

    /// The way or the last hour, below the choice between them.
    fn right(&self, p: &mut Pen, [x, y, w, h]: [f32; 4]) {
        let high = 84.;
        if h < LOW {
            return self.way(p, [x, y, w, h]);
        }
        let hour = self.state.hour;
        let bw = ((w - 12.) / 2.).min(240.);
        let names = [t!("common-now"), t!("lag-hour")];
        for (i, name) in names.into_iter().enumerate() {
            let on = hour == (i == 1);
            let fill = if on { tint(self.s) } else { ink(0.32) };
            let color = if on { pen::over(fill) } else { ink(1.) };
            let left = x + w - (2 - i) as f32 * bw - (1 - i) as f32 * 12.;
            let mut inside = Pen::part(p, bw, high);
            inside.middle([10., 0., bw - 20., high], name, 28., color);
            let face = p
                .area(left, y, bw, high)
                .radius(24. * p.u)
                .fill(fill)
                .label(name.to_owned())
                .child(inside.done());
            p.add(if self.still {
                face
            } else {
                let touch = move |s: &mut Deck| s.lag.lock().unwrap().hour = i == 1;
                gesture(face, p.u, touch).key(format!("lag-{i}-{}", self.id))
            })
        }
        let room = w - 2. * bw - 12. - GAP;
        let title = if hour {
            t!("lag-hour-title").to_owned()
        } else {
            t!("lag-way-title", server = self.server())
        };
        if room > 200. {
            let size = fits(&title, 32., room, 2, p.u);
            p.lines([x, y + 4., room, 40.], &title, size, ink(1.), 2);
        }
        let area = [x, y + high + 14., w, h - high - 14.];
        if hour {
            self.hour(p, area)
        } else {
            self.way(p, area)
        }
    }
}

pub fn title(verdict: Verdict, vpn: bool) -> &'static str {
    match verdict {
        Verdict::Measuring => t!("common-loading"),
        Verdict::Fine => t!("lag-fine"),
        Verdict::Helpless => t!("lag-helpless"),
        Verdict::Offline => t!("lag-offline"),
        Verdict::Home(_) => t!("lag-home"),
        Verdict::Middle(_) if vpn => t!("lag-vpn"),
        Verdict::Middle(_) => t!("lag-provider"),
        Verdict::Outside(_) => t!("lag-outside"),
        Verdict::Server(_) => t!("lag-server"),
        Verdict::Silent => t!("lag-silent"),
        Verdict::Unknown => t!("lag-unknown"),
    }
}
