//! The window with all widgets: their groups, a card for each, and where the chosen one goes.
use super::*;

const NAV: f32 = 216.;
const PAD: f32 = 32.;

/// A place for the chosen widget, and the screen as it is afterwards.
pub struct Spot {
    pub place: Place,
    pub list: Vec<Widget>,
    pub at: usize,
}

/// The open screen with a widget of this kind in place of another. None if it does not go there.
pub fn instead(s: &Deck, i: usize, kind: usize) -> Option<Vec<Widget>> {
    let mut list = s.layouts[s.page].clone();
    let r = list.get_mut(i)?;
    *r = Widget {
        kind,
        id: 0,
        style: 0,
        mode: u8::from(kinds::is_sensors(kind)),
        spacing: 0,
        animation: 0,
        face: u8::from(kind == kinds::CUSTOM_CHART),
        ..*r
    };
    r.constrain();
    (r.legal() && sound(&list)).then_some(list)
}

/// Where the chosen widget can go, the best place first.
pub fn spots(s: &Deck) -> Vec<Spot> {
    let choice = &s.edit.choice;
    let r = sizes(choice.kind, s.tall)[choice.size];
    let on = |p: usize| room(s, p, r).map(|list| (list.len() - 1, list));
    let mut all = Vec::new();
    if let Some((at, list)) = on(s.page) {
        all.push(Spot {
            place: Place::Here,
            list,
            at,
        })
    }
    let mut others = (0..s.layouts.len()).filter(|&p| p != s.page);
    if let Some((p, (at, list))) = others.find_map(|p| Some((p, on(p)?))) {
        all.push(Spot {
            place: Place::Screen(p),
            list,
            at,
        })
    }
    let wanted = match choice.place {
        Place::Instead(i) => Some(i),
        _ => None,
    };
    // The same widget again is seldom what somebody wants.
    let (same, other): (Vec<_>, Vec<_>) =
        (0..s.layouts[s.page].len()).partition(|&i| s.layouts[s.page][i].kind == choice.kind);
    let mut any = wanted.into_iter().chain(other).chain(same);
    if let Some((i, list)) = any.find_map(|i| Some((i, instead(s, i, choice.kind)?))) {
        all.push(Spot {
            place: Place::Instead(i),
            list,
            at: i,
        })
    }
    if let Place::Beside(i) = choice.place
        && let Some((list, at)) = share(s, i, choice.kind)
    {
        all.push(Spot {
            place: Place::Beside(i),
            list,
            at,
        })
    }
    all.push(Spot {
        place: Place::New,
        list: vec![r],
        at: 0,
    });
    all
}

/// The one of these that was chosen.
pub fn chosen(s: &Deck, all: &[Spot]) -> usize {
    let same =
        |v: &Spot| std::mem::discriminant(&v.place) == std::mem::discriminant(&s.edit.choice.place);
    all.iter().position(same).unwrap_or(0)
}

/// Put the chosen widget where it was meant to go.
pub fn place_choice(s: &mut Deck) {
    let mut all = spots(s);
    let spot = all.swap_remove(chosen(s, &all));
    match spot.place {
        Place::Screen(p) => select_page(s, p),
        Place::New => add_screen(s),
        Place::Here | Place::Instead(_) | Place::Beside(_) => {}
    }
    commit(s, spot.list, spot.at);
    prefs::close(s)
}

fn group_line(s: &Deck, i: usize) -> El {
    let on = i == s.edit.category && !library::searching(s);
    let name = library::title(i);
    controls::navigation(row().w_full().h(38.).px(12.).center_y(), on)
        .key(format!("group-{i}"))
        .role("button")
        .label(name)
        .a11y_selected(on)
        .child(body(name).shrink().min_w(0.).truncate_fade())
        .on_press(move |s: &mut Deck| library::show(s, i))
}

/// One tag. More than one can be on.
fn tag(i: usize, on: bool) -> El {
    chip(library::title(i), on)
        .role("checkbox")
        .key(format!("tag-{i}"))
        .on_press(move |s: &mut Deck| library::toggle(s, i))
}

/// The tags above the cards, unless there is nothing to choose.
fn tags(s: &Deck, list: &[usize]) -> Option<El> {
    let all = library::tags(s, list);
    let chips = all.iter().map(|&i| tag(i, s.edit.tags.contains(&i)));
    let line = row().w_full().flex_wrap().gap(6.).mb(14.);
    (!all.is_empty()).then(|| line.children(chips))
}

fn cards_of(s: &Deck, w: f32, k: &Kit) -> El {
    let list = library::tagged(s);
    let tags = tags(s, &list);
    let cards = cards(s, &list, w, k);
    col().w(w).grow(1.).min_h(0.).children(tags).child(cards)
}

fn cards(s: &Deck, list: &[usize], w: f32, k: &Kit) -> El {
    if list.is_empty() {
        let searching = library::searching(s);
        let clear = searching.then(|| {
            row().child(controls::action(k, t!("common-clear-search"), |s| {
                s.search = rune::TextEdit::new("")
            }))
        });
        let text = if searching {
            t!("widgets-no-match")
        } else {
            t!("widgets-fits-none")
        };
        return col()
            .w(w)
            .grow(1.)
            .gap(12.)
            .child(muted(text).w_full().wrap())
            .children(clear);
    }
    grid_of(s, list, w, false).key(format!(
        "library-grid-{}-{:?}-{}",
        s.edit.category, s.edit.tags, s.search.text
    ))
}

/// A small screen with the widget on it, for one of the places.
fn mini(s: &Deck, spot: &Spot) -> El {
    let (w, h) = (92., 26.);
    let page = match spot.place {
        Place::Here | Place::Instead(_) | Place::Beside(_) => s.page,
        Place::Screen(p) => p,
        Place::New => {
            return el()
                .size(w, h)
                .center()
                .radius(5.)
                .border(1.5, ui(0.55))
                .child(icons::symbol("plus", 14., ui(0.76)));
        }
    };
    let picture = el()
        .size(w, h)
        .clip_rounded(5.)
        .child(thumbnail(s, page, w, h, "spot"));
    if s.tall {
        return picture;
    }
    let [x, y, width, height] = spot.list[spot.at].pixels(w, h);
    let mark = el().absolute(x, y).size(width, height).radius(2.).inert();
    picture.child(
        if matches!(spot.place, Place::Instead(_) | Place::Beside(_)) {
            mark.border(1.5, ink(1.))
        } else {
            mark.fill(brand())
        },
    )
}

/// Which part of the screen the widget would get.
fn part(r: Widget) -> &'static str {
    if r.tall {
        return t!("editor-room");
    }
    match (2 * r.x + r.w) * 3 / (2 * COLS) {
        0 => t!("editor-room-left"),
        1 => t!("editor-room-middle"),
        _ => t!("editor-room-right"),
    }
}

fn option(s: &Deck, spot: &Spot, on: bool) -> El {
    let (key, title, help) = match spot.place {
        Place::Here => (
            "place-here",
            t!("editor-on-screen", screen = display_name(s, s.page)),
            part(spot.list[spot.at]),
        ),
        Place::Screen(p) => (
            "place-screen",
            t!("editor-on-screen", screen = display_name(s, p)),
            part(spot.list[spot.at]),
        ),
        Place::Instead(i) => {
            let widget = name(s.layouts[s.page][i].kind);
            let title = if on {
                t!("editor-in-place-of", widget = widget)
            } else {
                t!("editor-in-place").into()
            };
            ("place-instead", title, t!("editor-in-place-help"))
        }
        Place::Beside(i) => {
            let widget = name(s.layouts[s.page][i].kind);
            let title = t!("stacks-with", widget = widget);
            ("place-beside", title, t!("stacks-with-help"))
        }
        Place::New => (
            "place-new",
            t!("editor-on-new").into(),
            t!("editor-on-new-help"),
        ),
    };
    let place = spot.place;
    row()
        .w_full()
        .min_h(52.)
        .px(11.)
        .py(8.)
        .gap(12.)
        .center_y()
        .radius(12.)
        .border(1.5, if on { controls::mark() } else { ui(0.4) })
        .hover(controls::mark().alpha(0.05))
        .press(controls::mark().alpha(0.1))
        .clickable()
        .focusable(true)
        .key(key)
        .role("radio")
        .label(title.clone())
        .a11y_selected(on)
        .child(mini(s, spot))
        .child(
            col()
                .gap(1.)
                .min_w(0.)
                .shrink()
                .child(body(title).wrap())
                .child(muted(help).wrap()),
        )
        .on_press(move |s: &mut Deck| s.edit.choice.place = place)
}

/// The widgets on the open screen that the chosen one can replace.
fn which(s: &Deck, now: usize) -> El {
    let mut list = row().w_full().flex_wrap().gap(6.);
    for (i, r) in s.layouts[s.page].iter().enumerate() {
        if instead(s, i, s.edit.choice.kind).is_some() {
            list = list.child(
                chip(name(r.kind), i == now)
                    .key(format!("instead-{i}"))
                    .on_press(move |s: &mut Deck| s.edit.choice.place = Place::Instead(i)),
            )
        }
    }
    list
}

/// What the chosen widget belongs to. A press shows everything like it.
fn belongs(kind: usize) -> El {
    let chips = library::of(kind).map(|i| {
        chip(library::title(i), false)
            .role("button")
            .key(format!("like-{i}"))
            .on_press(move |s: &mut Deck| library::show(s, i))
    });
    row().w_full().flex_wrap().gap(6.).children(chips)
}

fn details(s: &Deck, w: f32, k: &Kit) -> El {
    let kind = s.edit.choice.kind;
    let all = spots(s);
    let now = chosen(s, &all);
    let r = sizes(kind, s.tall)[s.edit.choice.size];
    let h = w * 0.545;
    // The widget at its own shape, as large as fits.
    let [pw, ph] = r.size();
    let scale = ((w - 24.) / pw).min((h - 24.) / ph);
    let (pw, ph, long) = (pw * scale, ph * scale, 2560. * scale);
    let face = studio::scoped(s, || widget_face(s, r, 100 + kind, pw, ph, long, true).0);
    let mut pane = col()
        .w(w)
        .child(
            el().size(w, h)
                .center()
                .radius(13.)
                .clip_rounded(13.)
                .fill(ink(0.1))
                .child(el().size(pw, ph).center().child(face.inert())),
        )
        .child(
            text(name(kind))
                .font(TextStyle::new(18., 600.))
                .color(ui(0.98))
                .mt(14.)
                .mb(4.),
        )
        .child(muted(language::text(DETAILS[kind])).w_full().wrap())
        .child(belongs(kind).mt(10.))
        .child(
            controls::segments(
                &[t!("common-small"), t!("common-normal"), t!("common-large")],
                Some(s.edit.choice.size),
            )
            .width(Some(w))
            .on_pick(|s: &mut Deck, i: usize, _: &mut Tx| s.edit.choice.size = i)
            .build(k)
            .clickable()
            .mt(12.)
            .key("library-size"),
        );
    let free = all[0].place == Place::Here;
    if free && !matches!(all[now].place, Place::Instead(_) | Place::Beside(_)) {
        let (cols, rows) = grid(r.tall);
        pane = pane
            .child(
                footprint(r, w, brand(), ink(0.08), 7.)
                    .key("library-footprint")
                    .border(1.5, ui(0.5))
                    .mt(12.),
            )
            .child(
                muted(t!(
                    "editor-share-of-display",
                    w = percent(r.w, cols),
                    h = percent(r.h, rows)
                ))
                .w_full()
                .wrap()
                .mt(12.),
            )
    } else {
        let lead = if free {
            body(t!("editor-put-it"))
        } else {
            let text = t!("editor-no-room", screen = display_name(s, s.page));
            body(text).color(oklcha(0.8, 0.13, 70., 1.))
        };
        pane = pane.child(lead.w_full().wrap().mt(14.));
        for (i, spot) in all.iter().enumerate() {
            pane = pane.child(option(s, spot, i == now).mt(8.));
            if let Place::Instead(at) = spot.place
                && i == now
            {
                pane = pane.child(which(s, at).mt(8.))
            }
        }
    }
    let title = match all[now].place {
        Place::Here => t!("editor-add-to", screen = display_name(s, s.page)),
        Place::Screen(p) => t!("editor-add-to", screen = display_name(s, p)),
        Place::Instead(i) => t!("editor-replace", widget = name(s.layouts[s.page][i].kind)),
        Place::Beside(_) => t!("stacks-add").into(),
        Place::New => t!("editor-add-to-new").into(),
    };
    // The button stays in view while the rest scrolls.
    col()
        .w(w)
        .h_full()
        .min_h(0.)
        .child(
            pane.grow(1.)
                .min_h(0.)
                .key("library-details")
                .scroll(rune::ScrollSpec::default()),
        )
        .child(
            controls::button(title)
                .control_size(rune_kit::ControlSize::Large)
                .variant(ButtonVariant::Contrast)
                .on_press(place_choice)
                .build(k)
                .clickable()
                .w(w)
                .my(14.)
                .key("library-add"),
        )
}

pub fn window(s: &Deck, k: &Kit, ww: f32, hh: f32, layer: &mut Vec<El>) {
    if s.panel != WIDGETS {
        return;
    }
    let (w, h) = ((ww - 48.).min(1120.), (hh - 48.).min(740.));
    let inner = w - NAV - 2. * PAD;
    let side = if inner > 720. { 276. } else { 232. };
    let left = inner - side - PAD;
    let title = if library::searching(s) {
        t!("prefs-search-results")
    } else {
        library::title(s.edit.category)
    };
    let mut groups = col()
        .w_full()
        .gap(2.)
        .grow(1.)
        .min_h(0.)
        .mt(10.)
        .pb(12.)
        .key("library-groups")
        .scroll(rune::ScrollSpec::default());
    for i in (0..library::TWITCH).chain([library::ALL]) {
        groups = groups.child(group_line(s, i))
    }
    let nav = col()
        .w(NAV)
        .h_full()
        .px(12.)
        .fill(ui(0.23))
        .child(
            row().h(68.).px(12.).center_y().child(
                text(t!("editor-shelf"))
                    .font(TextStyle::new(17., 600.))
                    .color(ui(0.97)),
            ),
        )
        .child(library::search(s, k))
        .child(groups);
    let head = row()
        .h(68.)
        .w_full()
        .center_y()
        .child(text(title).font(TextStyle::new(20., 600.)).color(ui(0.98)))
        .child(el().grow(1.))
        .child(
            controls::icon_button(t!("common-close"), "close", ui(0.9))
                .size(34., 34.)
                .mr(-10.)
                .key("library-close")
                .on_press(prefs::close),
        );
    let content = row()
        .w_full()
        .grow(1.)
        .min_h(0.)
        .gap(PAD)
        .child(col().w(left).h_full().min_h(0.).child(cards_of(s, left, k)))
        .child(details(s, side, k));
    let main = col().w(w - NAV).h_full().px(PAD).child(head).child(content);
    // A widget on its way from the list to the screen needs to see where it goes.
    let away = s.edit.placing();
    let first = layer.len();
    rune_kit::Dialog::new("library", t!("widgets-in-all"))
        .open(true)
        .width(w)
        .height(h)
        .header(false)
        .layer_margin(24.)
        .on_close(prefs::close)
        .child(
            row()
                .w(w)
                .h(h)
                .radius(18.)
                .clip_rounded(18.)
                .child(nav)
                .child(main)
                .child(
                    el().absolute(0., 0.)
                        .size(w, h)
                        .radius(18.)
                        .border(1., ui(0.38))
                        .inert(),
                ),
        )
        .build(k, layer);
    if away {
        for part in &mut layer[first..] {
            let shown = std::mem::replace(part, el());
            *part = shown.opacity(0.)
        }
    }
}
