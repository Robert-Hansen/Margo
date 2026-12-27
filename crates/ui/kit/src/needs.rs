//! Something that needs somebody, and the card at the side of the display that shows it. The
//! widgets beside it can still be used.
use super::*;
use pen::Pen;
use sheet::{Button, dim, red};

type Act = Box<dyn Fn(&mut Deck)>;
type Draw = Box<dyn Fn(&Deck, &mut Pen, f32)>;

/// How wide and high the card is, in pixels of the display.
const SIZE: [f32; 2] = [860., 676.];
/// Below this width of the display it goes across.
const ACROSS: f32 = 1500.;
const EDGE: f32 = 22.;
const PAD: f32 = 30.;
const HEAD: f32 = 88.;
const HIGH: f32 = 112.;

/// A button of the card.
pub struct Key {
    id: &'static str,
    name: &'static str,
    /// What most people want.
    main: bool,
    act: Act,
}

pub struct Need {
    /// Tells it from all others that wait.
    pub id: String,
    /// It goes before what can wait.
    pub loud: bool,
    /// Something breaks if nobody comes.
    pub urgent: bool,
    pub glyph: &'static str,
    pub picture: Option<rune::Pixels>,
    pub title: String,
    pub about: String,
    pub keys: Vec<Key>,
    /// Draws all from a height on in its own way, with its own buttons.
    pub own: Option<Draw>,
}

impl Need {
    pub fn new(id: impl Into<String>, glyph: &'static str, [title, about]: [String; 2]) -> Self {
        Self {
            id: id.into(),
            loud: false,
            urgent: false,
            glyph,
            picture: None,
            title,
            about,
            keys: Vec::new(),
            own: None,
        }
    }

    /// What most people want to do.
    pub fn main(
        self,
        key: &'static str,
        name: &'static str,
        act: impl Fn(&mut Deck) + 'static,
    ) -> Self {
        self.key(key, name, true, act)
    }

    /// What takes it away.
    pub fn other(
        self,
        key: &'static str,
        name: &'static str,
        act: impl Fn(&mut Deck) + 'static,
    ) -> Self {
        self.key(key, name, false, act)
    }

    fn key(
        mut self,
        key: &'static str,
        name: &'static str,
        main: bool,
        act: impl Fn(&mut Deck) + 'static,
    ) -> Self {
        let act = Box::new(act);
        self.keys.push(Key {
            id: key,
            name,
            main,
            act,
        });
        self
    }
}

fn button(p: &mut Pen, area: [f32; 4], b: &Button, act: impl Fn(&mut Deck) + 'static) {
    let face = sheet::face(p, area, b)
        .key(b.key.to_owned())
        .hover(ink(0.6).alpha(0.14))
        .press(ink(0.6).alpha(0.3))
        .role("button")
        .label(b.name.to_owned())
        .cursor(rune::Cursor::Pointer)
        .on_press(move |s: &mut Deck, tx: &mut Tx| {
            if s.needs.calm() {
                act(s);
                tx.animated()
            }
        });
    p.add(face)
}

/// The card for one of these, if there is any.
pub fn show(s: &Deck, mut all: Vec<Need>, w: f32, h: f32) -> Option<El> {
    all.sort_by_key(|n| !n.loud);
    let names: Vec<_> = all.iter().map(|n| (n.id.as_str(), n.loud)).collect();
    let at = s.needs.pick(&names);
    if at.is_none_or(|at| all[at].own.is_none()) {
        // What an agent asks has to be read again when it comes back.
        s.agents.lock().unwrap().show(agents::CARD, None)
    }
    let (at, count) = (at?, all.len());
    Some(card(s, all.swap_remove(at), [at, count], w, h))
}

/// The card for a need, which is number `at` of `count`.
fn card(s: &Deck, need: Need, [at, count]: [usize; 2], w: f32, h: f32) -> El {
    let u = layout::unit(w, h).max(0.5);
    let (pw, ph) = (w / u, h / u);
    let across = pw < ACROSS;
    let cw = if across { pw - 2. * EDGE } else { SIZE[0] };
    let ch = SIZE[1].min(ph - 2. * EDGE);
    let x = if across || s.strip.left {
        EDGE
    } else {
        pw - cw - EDGE
    };
    // In the middle of a wide display, and at the top of a tall one.
    let y = if across { EDGE } else { (ph - ch) / 2. };
    let (edge, color) = if need.urgent {
        (5., red())
    } else {
        (2., ink(0.42))
    };
    let mut p = Pen::at(u, cw - 2. * PAD, ch - 2. * PAD);
    let key = format!("need-{}", need.id);
    inside(s, &mut p, need, [at, count]);
    let inside = p.done().absolute(PAD * u, PAD * u);
    el().key("need")
        .absolute(x * u, y * u)
        .size(cw * u, ch * u)
        .radius(40. * u)
        .fill(ink(0.18).alpha(1.))
        .border(edge * u, color)
        // What lies below gets no touch from here.
        .on_drag(|_: &mut Deck, _, _| {})
        .transition(rune::Transition::opacity())
        .child(flair::arrive(inside).key(key))
}

fn inside(s: &Deck, p: &mut Pen, need: Need, [at, count]: [usize; 2]) {
    let mut end = p.w;
    if count > 1 {
        let b = Button {
            glyph: "right",
            name: t!("common-next"),
            fill: ink(0.32),
            key: "need-next",
        };
        end -= HEAD;
        button(p, [end, 0., HEAD, HEAD], &b, |s| s.needs.next());
        let text = t!("needs-count", at = at + 1, count = count);
        let room = pen::width(&text, 30.) + 8.;
        end -= room + 20.;
        p.right([end, 0., room, HEAD], &text, 30., dim())
    }
    let color = if need.urgent { red() } else { pen::amber() };
    p.fill([0., 0., HEAD, HEAD], 26., pen::solid(color).alpha(0.2));
    p.symbol([18., 18.], HEAD - 36., need.glyph, color);
    if let Some(own) = &need.own {
        let x = HEAD + 22.;
        let room = end - x - 12.;
        p.fit([x, 0., room, 50.], &need.title, 38., ink(1.));
        p.fit([x, 50., room, 38.], &need.about, 28., dim());
        return own(s, p, HEAD + 18.);
    }
    let bottom = p.h - HIGH;
    let mut y = HEAD + 24.;
    y += p.lines([0., y, p.w, 70.], &need.title, 56., ink(1.), 2) + 10.;
    y += p.lines([0., y, p.w, 46.], &need.about, 34., dim(), 4) + 16.;
    if let Some(picture) = &need.picture {
        // As much of it as there is room for.
        let high = (bottom - y - 20.).max(0.);
        let wide = (high * 16. / 9.).min(p.w);
        let place = p.area(0., y, wide, high).clip_rounded(24. * p.u);
        p.add(place.pixels_fit(picture, rune::SurfaceFit::Fill))
    }
    let each = (p.w + 16.) / need.keys.len().max(1) as f32 - 16.;
    for (i, key) in need.keys.into_iter().enumerate() {
        let b = Button {
            glyph: "",
            name: key.name,
            fill: if key.main { blue() } else { ink(0.34) },
            key: key.id,
        };
        let area = [i as f32 * (each + 16.), bottom, each, HIGH];
        button(p, area, &b, key.act)
    }
}
