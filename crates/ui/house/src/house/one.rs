//! One thing with all its buttons: heating with a dial, and blinds, doors and vacuums.
use super::*;
use rune::{LineCap, Shape, canvas};

/// The part of the circle that the dial takes, and where it begins, in degrees.
const SWEEP: f32 = 270.;
const START: f32 = 135.;

impl View<'_> {
    pub(super) fn one(&self, p: &mut Pen, t: &Thing) {
        let room = t.room.as_deref().unwrap_or_default();
        self.sheet.page(p, &t.name, room, "", self.go(None));
        match t.sort {
            Sort::Heat => self.heat(p, t),
            _ => self.acts(p, t),
        }
    }

    fn heat(&self, p: &mut Pen, t: &Thing) {
        const SIDE: f32 = 96.;
        let switch = ["on", "off"].into_iter().find(|act| {
            // Only the one that changes something.
            t.can(act) && t.on() == (*act == "off")
        });
        // Below the dial, unless there is too little room.
        let below = if switch.is_some() && p.h >= 400. {
            96.
        } else {
            0.
        };
        let top = 100.;
        let room = p.h - top - below;
        let d = room.min(p.w - 2. * (SIDE + 20.)).min(330.);
        let y = top + (room - SIDE) / 2.;
        if t.can("warm") && t.on() {
            for (warmer, x, glyph, name, key) in [
                (false, 0., "minus", t!("house-cooler"), "cooler"),
                (true, p.w - SIDE, "plus", t!("house-warmer"), "warmer"),
            ] {
                let button = Button {
                    glyph,
                    name,
                    fill: ink(0.27),
                    key,
                };
                let id = t.id.clone();
                let press = move |s: &mut Deck| order(s, |home| home.warm(&id, warmer));
                self.sheet.button(p, [x, y, SIDE, SIDE], &button, press)
            }
        }
        // In little room the way to turn it on stands where it gets warmer later.
        if below == 0. && !t.on() && switch == Some("on") {
            let area = [p.w - SIDE, y, SIDE, SIDE];
            self.does(p, area, t, "on", t!("common-on"))
        }
        let goal = if t.on() { t.goal.or(t.now) } else { None };
        let big = goal.map_or_else(|| state(t), degrees);
        let about = if self.home.failed(&t.id) {
            t!("house-failed").to_owned()
        } else {
            let now = t.now.map(degrees);
            now.map_or_else(String::new, |now| t!("house-now", temp = now))
        };
        let middle = top + room / 2.;
        let left = SIDE + 14.;
        let wide = p.w - 2. * left;
        if d >= 190. {
            let x = (p.w - d) / 2.;
            let (low, high) = (t.low.unwrap_or(7.), t.high.unwrap_or(35.));
            let part = goal.map_or(0., |g| (g - low) / (high - low).max(1.));
            dial(p, [x, middle - d / 2., d], part.clamp(0., 1.));
            let inner = d * 0.74;
            let x = (p.w - inner) / 2.;
            p.middle([x, middle - 56., inner, 76.], &big, 66., ink(1.));
            p.middle([x, middle + 20., inner, 40.], &about, 27., dim())
        } else {
            p.middle([left, middle - 50., wide, 64.], &big, 56., ink(1.));
            p.middle([left, middle + 14., wide, 36.], &about, 26., dim())
        }
        if let Some(act) = switch.filter(|_| below > 0.) {
            let name = if act == "on" {
                t!("house-turn-on")
            } else {
                t!("house-turn-off")
            };
            self.does(p, [0., p.h - 84., p.w, 84.], t, act, name)
        }
    }

    /// How it is, and a button for each thing that can be done.
    fn acts(&self, p: &mut Pen, t: &Thing) {
        const HIGH: f32 = 96.;
        let names = [
            ("open", t!("common-open")),
            ("stop", t!("common-stop")),
            ("close", t!("common-close")),
            ("start", t!("common-start")),
            ("dock", t!("house-dock")),
        ];
        let can: Vec<_> = names.into_iter().filter(|(act, _)| t.can(act)).collect();
        let bottom = p.h - if can.is_empty() { 0. } else { HIGH + 12. };
        let failed = self.home.failed(&t.id);
        let (big, color) = if failed {
            (t!("house-failed").to_owned(), red())
        } else {
            (state(t), ink(1.))
        };
        let high = bottom - 100.;
        let more = if t.code { t!("house-code") } else { "" };
        if more.is_empty() {
            p.middle([4., 100., p.w - 8., high], &big, 48., color)
        } else {
            let y = 100. + (high - 120.).max(0.) / 2.;
            p.middle([4., y, p.w - 8., 56.], &big, 44., color);
            p.middle([4., y + 58., p.w - 8., 64.], more, 27., dim())
        }
        let count = can.len().max(1) as f32;
        let w = (p.w - GAP * (count - 1.)) / count;
        for (i, (act, name)) in can.into_iter().enumerate() {
            let x = i as f32 * (w + GAP);
            self.does(p, [x, p.h - HIGH, w, HIGH], t, act, name)
        }
    }

    /// A button that does something. Before a door opens it asks.
    fn does(&self, p: &mut Pen, area: [f32; 4], t: &Thing, act: &'static str, name: &str) {
        let sure = t.asks(act) && self.home.sure(&t.id);
        let button = Button {
            glyph: "",
            name: if sure { t!("common-tap-again") } else { name },
            fill: if sure {
                Color::srgb(sheet::BROWN)
            } else {
                ink(0.27)
            },
            key: &format!("do-{act}"),
        };
        let id = t.id.clone();
        let press = move |s: &mut Deck| order(s, |home| home.act(&id, act));
        self.sheet.button(p, area, &button, press)
    }
}

/// A ring that is open below, and how much of it is full.
fn dial(p: &mut Pen, [x, y, d]: [f32; 3], part: f32) {
    let width = 20.;
    let r = (d - width) / 2.;
    let arc = |shape: Shape, part: f32, c: Color| {
        let points = (0..=60).map(|i| {
            let a = (START + SWEEP * part * i as f32 / 60.).to_radians();
            [(d / 2. + r * a.cos()) * p.u, (d / 2. + r * a.sin()) * p.u]
        });
        shape.stroke_with(
            points.collect::<Vec<_>>(),
            false,
            width * p.u,
            LineCap::Round,
            c,
        )
    };
    let mut shape = arc(Shape::new(), 1., ink(1.).alpha(0.18));
    if part > 0. {
        shape = arc(shape, part, blue())
    }
    let ring = canvas(shape).absolute(x * p.u, y * p.u);
    p.add(ring.size(d * p.u, d * p.u))
}
