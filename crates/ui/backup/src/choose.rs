//! Profiles and screens as pictures, with ticks.
use super::*;
use rune::{LineCap, Shape, canvas};

/// A profile here or in a file.
pub struct Group<'a> {
    pub key: String,
    pub name: &'a str,
    pub used: bool,
    pub broken: bool,
    pub deck: Option<&'a Deck>,
}

impl Group<'_> {
    pub fn screens(&self) -> usize {
        self.deck.map_or(0, |d| d.layouts.len())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Empty,
    Some,
    All,
}

fn tick(mark: Mark) -> El {
    let face = el().size(18., 18.).center().radius(5.).border(
        1.5,
        if mark == Mark::Empty {
            ui(0.6)
        } else {
            brand()
        },
    );
    let line = |points: Vec<[f32; 2]>, color| {
        canvas(Shape::new().stroke_with(points, false, 2., LineCap::Round, color)).size(12., 12.)
    };
    match mark {
        Mark::Empty => face,
        Mark::Some => face.child(line(vec![[2.5, 6.], [9.5, 6.]], brand())),
        Mark::All => face
            .fill(brand())
            .child(line(vec![[2.5, 6.2], [5., 8.7], [9.5, 3.5]], ink(0.17))),
    }
}

/// Something with a tick that is pressed as a whole.
fn ticked(el: El, name: &str, mark: Mark) -> El {
    el.role("checkbox")
        .label(name.to_owned())
        .checked(mark == Mark::All)
        .focusable(true)
        .clickable()
}

fn picture(g: &Group, page: usize, w: f32, place: &str) -> El {
    let h = (w * 720. / 2560.).round();
    let face = el().size(w, h).clip_rounded(6.);
    match g.deck {
        Some(deck) => face.child(layout::thumbnail(
            deck,
            page,
            w,
            h,
            &format!("{place}-{}", g.key),
        )),
        None => face.fill(ui(0.38)),
    }
}

fn frame(picture: El, on: bool) -> El {
    el().radius(8.)
        .border(2., if on { brand() } else { ui(0.38) })
        .px(2.)
        .py(2.)
        .child(if on { picture } else { picture.opacity(0.45) })
}

fn columns(w: f32, least: f32, most: usize, gap: f32) -> (usize, f32) {
    let n = (((w + gap) / (least + gap)) as usize).clamp(1, most);
    (n, ((w - gap * (n - 1) as f32) / n as f32).floor())
}

fn grid(gap: f32, items: Vec<El>) -> El {
    row().w_full().flex_wrap().gap(gap).children(items)
}

/// How many screens a profile has, and what else there is to say about it.
fn about(g: &Group) -> String {
    if g.broken {
        return t!("backup-unreadable").into();
    }
    if g.deck.is_none() {
        return String::new();
    }
    let screens = t!("themes-screens", count = g.screens());
    if g.used {
        t!("backup-in-use", text = screens)
    } else {
        screens
    }
}

/// A card for each profile. With ticks they can be chosen.
pub fn cards(
    groups: &[Group],
    w: f32,
    ticks: Option<(&BTreeSet<usize>, fn(&mut Deck, usize))>,
) -> El {
    let (_, wide) = columns(w, 190., 3, 10.);
    let small = ((wide - 24. - 6.) / 2.).floor();
    let card = |(i, g): (usize, &Group)| {
        let n = g.screens();
        let shown = if n > 4 { 3 } else { n };
        let place = if ticks.is_some() { "card-in" } else { "card" };
        let mut all: Vec<_> = (0..shown).map(|p| picture(g, p, small, place)).collect();
        if n > shown {
            all.push(
                el().size(small, (small * 720. / 2560.).round())
                    .center()
                    .radius(6.)
                    .fill(ui(0.38))
                    .child(muted(format!("+{}", n - shown)).color(ui(0.9))),
            )
        }
        let on = ticks.is_none_or(|(chosen, _)| chosen.contains(&i));
        let pictures = grid(6., all);
        let mark = ticks.map(|_| tick(if on { Mark::All } else { Mark::Empty }));
        let name = row()
            .w_full()
            .gap(8.)
            .children(mark)
            .child(body(g.name).min_w(0.).shrink().wrap());
        let color = if g.broken {
            notices::Level::Error.color()
        } else {
            ui(0.76)
        };
        let face = col()
            .key(format!("backup-profile-{}", g.key))
            .w(wide)
            .px(12.)
            .py(10.)
            .gap(6.)
            .radius(12.)
            .fill(ui(0.34))
            .border(
                if ticks.is_some() && on { 2. } else { 1. },
                if ticks.is_some() && on {
                    brand()
                } else {
                    ui(0.38)
                },
            )
            .child(if on { pictures } else { pictures.opacity(0.45) })
            .child(name.mt(2.))
            .child(muted(about(g)).color(color).w_full().wrap());
        match ticks {
            Some((_, press)) => ticked(face, g.name, if on { Mark::All } else { Mark::Empty })
                .on_press(move |s: &mut Deck| press(s, i)),
            None => face,
        }
    };
    grid(10., groups.iter().enumerate().map(card).collect())
}

/// The screens of the only profile.
pub fn large(g: &Group, w: f32) -> El {
    let (_, wide) = columns(w, 190., 3, 12.);
    let deck = g.deck;
    let screen = |p: usize| {
        let name = deck.map(|d| display_name(d, p)).unwrap_or_default();
        let open = deck.is_some_and(|d| d.page == p);
        col()
            .key(format!("backup-screen-{p}"))
            .w(wide)
            .gap(6.)
            .child(picture(g, p, wide, "large"))
            .child(
                row()
                    .w_full()
                    .gap(8.)
                    .child(body(name).min_w(0.).grow(1.).shrink().wrap())
                    .children(open.then(|| muted(t!("backup-open-now")))),
            )
    };
    grid(12., (0..g.screens()).map(screen).collect())
}

/// How many are chosen, and two buttons for all of them.
pub fn counter(
    k: &Kit,
    place: &str,
    (count, total): (usize, usize),
    all: fn(&mut Deck),
    none: fn(&mut Deck),
) -> El {
    let quiet = |key, name| button(k, &format!("{place}-{key}"), name, ButtonVariant::Neutral);
    row()
        .w_full()
        .flex_wrap()
        .center_y()
        .gap(8.)
        .child(muted(t!("backup-chosen", chosen = count, count = total)).grow(1.))
        .child(quiet("all", t!("backup-choose-all")).on_press(all))
        .child(quiet("none", t!("common-clear")).on_press(none))
}

/// Every screen with a tick. Profiles have one too when there are several.
/// `place` keeps the page and the window over it apart.
pub fn screens(
    place: &str,
    groups: &[Group],
    w: f32,
    chosen: &BTreeSet<(usize, usize)>,
    press: fn(&mut Deck, usize, Option<usize>),
) -> El {
    let (_, wide) = columns(w, 120., 5, 12.);
    let mut list = col().w_full().gap(10.);
    for (i, g) in groups.iter().enumerate() {
        let n = g.screens();
        if groups.len() > 1 {
            let have = chosen.iter().filter(|c| c.0 == i).count();
            let mark = match have {
                0 => Mark::Empty,
                _ if have == n => Mark::All,
                _ => Mark::Some,
            };
            let part = if g.broken {
                about(g)
            } else {
                let part = t!("backup-part", chosen = have, count = n);
                if g.used {
                    t!("backup-in-use", text = part)
                } else {
                    part
                }
            };
            let head = row()
                .key(format!("{place}-group-{i}"))
                .w_full()
                .min_h(32.)
                .gap(9.)
                .center_y()
                .radius(8.)
                .child(tick(mark))
                .child(body(g.name).min_w(0.).shrink().wrap())
                .child(muted(part.clone()));
            list = list.child(if n == 0 {
                head
            } else {
                ticked(head, &format!("{}, {part}", g.name), mark)
                    .on_press(move |s: &mut Deck| press(s, i, None))
            })
        }
        let screen = |p: usize| {
            let on = chosen.contains(&(i, p));
            let mark = if on { Mark::All } else { Mark::Empty };
            let name = g.deck.map(|d| display_name(d, p)).unwrap_or_default();
            let open = g.used && g.deck.is_some_and(|d| d.page == p);
            let words = col()
                .min_w(0.)
                .grow(1.)
                .shrink()
                .child(body(name.clone()).w_full().wrap())
                .children(open.then(|| muted(t!("backup-open-now")).w_full().wrap()));
            let face = col()
                .key(format!("{place}-tick-{i}-{p}"))
                .w(wide)
                .gap(6.)
                .radius(8.)
                .child(frame(picture(g, p, wide - 8., "tick"), on))
                .child(row().w_full().gap(8.).child(tick(mark)).child(words));
            ticked(face, &name, mark).on_press(move |s: &mut Deck| press(s, i, Some(p)))
        };
        list = list.child(grid(12., (0..n).map(screen).collect()))
    }
    list
}
