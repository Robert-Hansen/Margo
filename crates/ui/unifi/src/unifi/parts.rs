//! What several UniFi widgets are made of.
use super::*;
use chrono::{DateTime, Local, TimeZone};
pub use sheet::*;

/// Below this height a widget shows only what matters most.
pub const SMALL: f32 = 430.;

/// A light that is on, or something that takes away power for a moment.
pub fn warm() -> Color {
    Color::srgb(0x6B4A00)
}

/// One line of a list, and what a touch opens.
pub type Line = sheet::Line<Open>;

impl std::ops::Deref for View<'_> {
    type Target = Sheet;

    fn deref(&self) -> &Sheet {
        &self.sheet
    }
}

impl View<'_> {
    pub fn open(&self) -> Option<&Open> {
        self.t.open.get(&self.item.id).filter(|_| !self.still)
    }

    /// Opens something in this widget, or closes what is open.
    pub fn go(&self, to: Option<Open>) -> impl Fn(&mut Deck) + 'static {
        let id = self.item.id;
        move |s| {
            act(s, |hub| {
                match &to {
                    Some(to) => hub.unifi.open.insert(id, to.clone()),
                    None => hub.unifi.open.remove(&id),
                };
                // The answer of the console should show up at once.
                hub.busy = Some(std::time::Instant::now())
            })
        }
    }

    /// The title of a widget, or what just happened. Returns where the text at its end begins.
    pub fn head(&self, p: &mut Pen, name: &str, end: &str, color: Color) -> f32 {
        self.marked(p, name, end, color, "")
    }

    /// The same, with a symbol before the words at the end.
    pub fn marked(
        &self,
        p: &mut Pen,
        name: &str,
        end: &str,
        color: Color,
        glyph: &'static str,
    ) -> f32 {
        let text = self.t.note.as_ref().map_or(name, |n| n.1.as_str());
        self.sheet.head(p, text, end, color, glyph)
    }

    /// What was open before: a page may lead to another one.
    fn before(&self) -> Option<Open> {
        match self.open()? {
            Open::Block(mac) => Some(Open::Device(mac.clone())),
            Open::Device(mac) if self.item.kind == kinds::UNIFI_PORTS => {
                self.t.talk(mac)?.port.map(Open::Port)
            }
            _ => None,
        }
    }

    /// The top of a page that a touch opened, with the way back.
    pub fn page(&self, p: &mut Pen, name: &str, about: &str, end: &str) {
        let about = self.t.note.as_ref().map_or(about, |n| n.1.as_str());
        self.sheet.page(p, name, about, end, self.go(self.before()))
    }

    /// The button at the bottom that asks Margo to tell something.
    pub fn tell(&self, p: &mut Pen, about: &str, name: &str) {
        let on = self.t.tells(about);
        let b = Button {
            glyph: if on { "check" } else { "bell" },
            name: if on { t!("unifi-will-tell") } else { name },
            fill: if on { blue() } else { ink(0.32) },
            key: "unifi-tell",
        };
        let about = about.to_owned();
        let area = [0., p.h - WIDE, p.w, WIDE];
        self.button(p, area, &b, move |s| {
            act(s, |hub| {
                hub.unifi.toggle_tell(&about);
                hub.keep_unifi()
            })
        })
    }

    /// Names with their values, as many as fit in between.
    /// One without a value still waits for it.
    pub fn facts(&self, p: &mut Pen, [top, bottom]: [f32; 2], all: &[(&str, String)]) {
        let most = ((bottom - top) / 44.).floor().max(0.) as usize;
        let all = &all[..all.len().min(most)];
        let step = ((bottom - top) / all.len().max(1) as f32).min(72.);
        let y = top + (bottom - top - step * all.len() as f32) / 2.;
        for (i, (name, value)) in all.iter().enumerate() {
            let y = y + i as f32 * step;
            let w = (pen::width(value, 34.) + 6.).min(p.w * 0.62);
            p.fit([4., y, p.w - w - 24., step], name, 30., dim());
            if value.is_empty() {
                self.wait(p, |p| p.bar([p.w - 84., y, 80., step], 34.));
                continue;
            }
            p.right([p.w - w - 4., y, w, step], value, 34., ink(1.))
        }
    }

    /// Lines from `top` on, in as many columns as fit. A finger scrolls to the rest.
    pub fn lines(&self, p: &mut Pen, top: f32, name: &str, all: &[Line]) {
        self.sheet
            .lines(p, top, name, all, |to| self.go(Some(to.clone())))
    }

    /// A picture of a camera or a ring, with a word below while there is none.
    pub fn picture(&self, p: &mut Pen, [x, y, w, h]: [f32; 4], id: &str, radius: f32) {
        let place = p.area(x, y, w, h).clip_rounded(radius * p.u);
        let size = (h * 0.3).min(72.);
        let at = [x + (w - size) / 2., y + (h - size) / 2.];
        if let Some(still) = self.t.stills.get(id) {
            let place = place.pixels_fit(still, rune::SurfaceFit::Fill);
            if !self.t.is_old(id) {
                return p.add(place);
            }
            // Pale, with a sign: what it shows may be over.
            p.add(place.opacity(0.35));
            return p.symbol(at, size, "camera", ink(0.8));
        }
        // A camera sends one soon. A ring from before has none.
        let comes = self.t.camera(id).is_some_and(|c| c.online);
        if comes && !self.t.blind.contains(id) {
            self.wait(p, |p| p.bone([x, y, w, h], radius))
        } else {
            p.add(place.fill(ink(0.24)))
        }
        p.symbol(at, size, "camera", ink(0.6))
    }

    /// A name on top of a picture, and what was noticed there.
    pub fn tag(p: &mut Pen, [x, bottom, most]: [f32; 3], name: &str, about: &str) {
        let first = pen::width(name, 28.) + 6.;
        let second = if about.is_empty() {
            0.
        } else {
            pen::width(about, 25.) + 18.
        };
        let whole = first + second + 36.;
        // The name is what counts.
        let (w, second) = if whole > most {
            ((first + 36.).min(most), 0.)
        } else {
            (whole, second)
        };
        let y = bottom - 56.;
        p.fill([x, y, w, 56.], 18., Color::srgb(0x101216).alpha(0.88));
        let area = [x + 18., y, (w - 32. - second).max(2.), 56.];
        let size = 28. * (area[2] / first).min(1.);
        p.plain(area, name, size, white(), pen::Side::Left);
        if second > 0. {
            let area = [x + w - second, y, second - 14., 56.];
            p.plain(area, about, 25., Color::srgb(0xC9CDD6), pen::Side::Left)
        }
    }
}

pub fn local(at: i64) -> DateTime<Local> {
    Local
        .timestamp_opt(at, 0)
        .single()
        .unwrap_or_else(|| DateTime::UNIX_EPOCH.into())
}

/// A moment in few words: today only its time, and longer ago its day.
pub fn when(at: i64) -> String {
    let (then, now) = (local(at), Local::now());
    let time = then.format("%H:%M");
    let days = (now.date_naive() - then.date_naive()).num_days();
    match days {
        ..=0 => time.to_string(),
        1 => t!("unifi-yesterday", time = time.to_string()),
        2..7 => {
            // It starts a line, and not every language writes days with a capital.
            let day = then.written("%A");
            let mut letters = day.chars();
            let first = letters.next().into_iter().flat_map(char::to_uppercase);
            format!("{}{} {time}", first.collect::<String>(), letters.as_str())
        }
        _ => then.written(t!("dates-day-month-short")),
    }
}

pub fn percent(v: f32) -> String {
    format!("{} %", v.round())
}

/// What somebody or something is called.
pub fn called(c: &Client) -> &str {
    if c.name.is_empty() {
        t!("unifi-unknown")
    } else {
        &c.name
    }
}

/// An icon that fits the name of a device, as far as the name tells.
pub fn looks(name: &str) -> &'static str {
    let name = name.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| name.contains(w));
    if has(&["phone", "telefon", "pixel", "galaxy", "mobil"]) {
        "phone"
    } else if has(&["camera", "kamera", "doorbell"]) {
        "camera"
    } else if has(&["speaker", "sonos", "højttaler", "homepod"]) {
        "speaker"
    } else {
        "monitor"
    }
}
