mod chart;
mod counters;
mod days;
mod fluid;
mod load;
mod machine;
mod water;

pub use margo_ui_charts::instruments::*;

use super::*;

pub fn start_daily(s: &mut Deck, id: u64) {
    s.sessions.0.lock().unwrap().entry(id).or_default().day = today();
    remember(s)
}

/// A widget of this module, with the sizes and colors that all of them share.
struct Part<'a> {
    s: &'a Deck,
    kind: usize,
    id: u64,
    mode: u8,
    /// The first of the choices that the mode holds.
    n: usize,
    face: u8,
    preview: bool,
    width: f32,
    height: f32,
    u: f32,
    c: rune::Color,
    white: rune::Color,
    muted: rune::Color,
}

impl Part<'_> {
    fn card(&self) -> El {
        col().center().gap(13. * self.u)
    }

    fn head(&self, name: &str) -> El {
        label(name, 21. * self.u, self.c)
    }

    fn main(&self, v: String) -> El {
        updates::value(self.s, self.id, 0, v, 50. * self.u, self.white)
    }

    fn note(&self, v: String) -> El {
        label(v, 19. * self.u, self.muted)
    }

    fn progress(&self, fraction: f32) -> themes::Glide {
        let key = ("meter", self.kind, self.id, self.n);
        charts::motion::glide(self.s, key, fraction.clamp(0., 1.))
    }

    fn meter(&self, fraction: f32) -> El {
        let Part { s, width, u, .. } = *self;
        let fraction = self.progress(fraction);
        if self.face == 2 {
            return faces::segments(s, width, 36. * u, &fraction);
        }
        el().size(width, 16. * u)
            .radius(8. * u)
            .fill(ink(0.36))
            .child(
                fraction.rect(el().radius(8. * u).fill(charts::accent(s)), move |v| {
                    [0., 0., width * v[0], 16. * u]
                }),
            )
    }

    fn state(&self) -> Session {
        let all = self.s.sessions.0.lock().unwrap();
        all.get(&self.id).cloned().unwrap_or_default()
    }

    /// A button that changes what the widget counts.
    fn action(&self, key: &str, face: El, update: fn(&mut Session, usize)) -> El {
        self.touch(key, face.radius(15. * self.u), update)
    }

    /// Changes what the widget counts when `face` is touched.
    fn touch(&self, key: &str, face: El, update: impl Fn(&mut Session, usize) + 'static) -> El {
        let Part {
            kind,
            id,
            mode,
            n,
            u,
            ..
        } = *self;
        if self.preview {
            return face;
        }
        gesture(face.key(format!("action-{id}-{key}")), u, move |s| {
            let added = {
                let mut values = s.sessions.0.lock().unwrap();
                let v = values.entry(id).or_default();
                if kind == kinds::WATER && drinks::is_daily(mode) {
                    v.reset_if_due(today());
                }
                let before = v.glasses;
                update(v, n);
                if kind == kinds::TEMPO {
                    v.tempo = v.bpm([2, 4, 8][n]);
                }
                v.glasses as f32 - before as f32
            };
            if added != 0. && s.chart_settings.speed != charts::motion::Speed::Off {
                dice::Rolls::start(s, id, fluid::secs(drinks::drink(mode)), added)
            }
            remember(s);
        })
    }

    fn button(&self, name: &str, w: f32) -> El {
        let u = self.u;
        el().size(w * u, sheet::TOUCH * u)
            .center()
            .radius(16. * u)
            .fill(ink(0.33))
            .child(label(name, 22. * u, self.white))
    }
}

pub fn draw(s: &Deck, item: layout::Widget, w: f32, h: f32, preview: bool) -> El {
    let layout::Widget {
        kind,
        mode,
        id,
        face,
        ..
    } = item;
    let (width, height) = (w * 0.94, h * 0.94);
    let low = matches!(
        kind,
        kinds::RESOURCES | kinds::TEMPERATURE | kinds::SCOREBOARD | kinds::TEMPO | kinds::REST
    );
    let p = Part {
        s,
        kind,
        id,
        mode,
        n: (mode % 3) as usize,
        face,
        preview,
        width,
        height,
        u: (width / 326.).min(height / if low { 228. } else { 250. }),
        c: tint(s),
        white: ink(0.99),
        muted: ink(0.76),
    };
    let draw = match kind {
        kinds::DRIVES => machine::drives,
        kinds::NETWORK => machine::network,
        kinds::BATTERY => machine::battery,
        kinds::THREADS => load::threads,
        kinds::RESOURCES => load::resources,
        kinds::ACTIVITY => chart::activity,
        kinds::TEMPERATURE => days::temperature,
        kinds::WEEK => days::week,
        kinds::BINARY_CLOCK => days::binary_clock,
        kinds::SCOREBOARD => counters::scoreboard,
        kinds::WATER => water::water,
        kinds::TEMPO => counters::tempo,
        kinds::REST => counters::rest,
        _ => return el(),
    };
    draw(&p)
}
