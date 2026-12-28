//! The list of screens, and one of them with what it needs.
use super::*;

const GAP: f32 = 14.;
/// The least width of a card.
const CARD: f32 = 220.;

fn button(k: &Kit, key: &str, name: &str, variant: ButtonVariant) -> El {
    controls::button(name)
        .variant(variant)
        .on_press(|_: &mut Deck| {})
        .build(k)
        .clickable()
        .key(key.to_owned())
}

fn good() -> rune::Color {
    if LIGHT.get() {
        oklcha(0.5, 0.13, 150., 1.)
    } else {
        oklcha(0.78, 0.13, 150., 1.)
    }
}

pub fn page(s: &Deck, w: f32, k: &Kit) -> El {
    if s.access.viewer {
        // They cannot add one, so nothing is asked.
        return muted(t!("prefs-viewer")).py(40.);
    }
    let inside = match open(s) {
        Some((offer, opened)) => one(s, offer, opened, w, k),
        None => all(s, w, k),
    };
    col()
        .w(w)
        .h_full()
        .min_h(0.)
        .scroll(rune::ScrollSpec::default())
        .child(inside)
        .child(el().h(16.))
}

fn open(s: &Deck) -> Option<(&Offer, &Opened)> {
    let file = s.others.open.as_ref()?;
    let offer = s.others.offers.iter().find(|o| o.entry.file == *file)?;
    match &offer.content {
        Content::Here(opened) => Some((offer, opened)),
        _ => None,
    }
}

fn all(s: &Deck, w: f32, k: &Kit) -> El {
    let groups = [Group::Work, Group::Gaming, Group::Home, Group::Streaming];
    let names = [
        t!("profiles-all"),
        t!("guide-work"),
        t!("guide-gaming"),
        t!("unifi-home"),
        t!("guide-streaming"),
    ];
    let at = s
        .others
        .group
        .and_then(|g| groups.iter().position(|o| *o == g));
    let choice = controls::segments(&names, Some(at.map_or(0, |i| i + 1)))
        .width(Some(520_f32.min(w)))
        .on_pick(move |s: &mut Deck, i: usize, _: &mut Tx| {
            s.others.group = i.checked_sub(1).map(|i| groups[i])
        })
        .build(k)
        .clickable()
        .key("others-group");
    let choice = finder::findable(choice, t!("prefs-others"), "");
    let list = match s.others.state.step {
        Step::Here => cards(s, w, k),
        Step::Failed if !s.others.offers.is_empty() => {
            col().w(w).gap(16.).child(failed(k)).child(cards(s, w, k))
        }
        _ if !s.others.offers.is_empty() => cards(s, w, k),
        Step::Failed => failed(k),
        Step::New | Step::Asking => muted(t!("common-loading")).py(40.),
    };
    col()
        .w(w)
        .gap(16.)
        .child(muted(t!("others-help")).w_full().wrap())
        .child(choice)
        .child(list)
        .child(controls::section(t!("others-share")).mt(8.))
        .child(share(w, k))
}

/// The list came, but not this screen.
fn lost(file: &str, k: &Kit) -> El {
    let key = format!("others-again-{file}");
    let again = button(k, &key, t!("common-try-again"), ButtonVariant::Neutral);
    let again = again.on_press(|s: &mut Deck| s.others.state.again());
    col()
        .w_full()
        .gap(8.)
        .child(muted(t!("others-not-loaded")).w_full().wrap())
        .child(row().child(again))
}

fn failed(k: &Kit) -> El {
    let again = button(
        k,
        "others-again",
        t!("common-try-again"),
        ButtonVariant::Neutral,
    )
    .on_press(|s: &mut Deck| {
        s.others.state.ask();
    });
    col()
        .w_full()
        .py(30.)
        .gap(12.)
        .child(body(t!("others-offline")).w_full().wrap())
        .child(row().child(again))
}

/// Two steps, because nothing is ever sent by itself.
fn share(w: f32, k: &Kit) -> El {
    let save = button(
        k,
        "others-save",
        t!("others-save-screen"),
        ButtonVariant::Neutral,
    )
    .on_press(|s: &mut Deck| {
        s.backup.some = true;
        s.panel = BACKUP
    });
    let mut rows = vec![setting(t!("others-save"), t!("others-save-help"), save)];
    if let Some(project) = margo_version::repository() {
        let form = format!("{project}/issues/new?template=screen.yml");
        let send = button(
            k,
            "others-send",
            t!("others-open-form"),
            ButtonVariant::Neutral,
        )
        .on_press(move |_: &mut Deck| platform::open_link(&form));
        rows.push(setting(t!("others-send"), t!("others-send-help"), send))
    }
    group(w, rows)
}

fn cards(s: &Deck, w: f32, k: &Kit) -> El {
    let count = (((w + GAP) / (CARD + GAP)) as usize).clamp(1, 3);
    let wide = ((w - GAP * (count - 1) as f32) / count as f32).floor();
    let shown = |o: &&Offer| s.others.group.is_none_or(|g| g == o.entry.group);
    let list: Vec<_> = s
        .others
        .offers
        .iter()
        .filter(shown)
        .map(|offer| card(s, offer, wide, k))
        .collect();
    if list.is_empty() {
        return muted(t!("others-none")).py(40.);
    }
    row().w_full().flex_wrap().gap(GAP).children(list)
}

/// How high a picture of a screen is.
fn high(w: f32) -> f32 {
    let (long, high) = layout::shape(false);
    (w * high / long).round()
}

/// A screen with made-up contents, because nothing is connected to it yet.
fn drawn(deck: &Deck, w: f32, h: f32, key: String) -> El {
    let narrow = if deck.tall {
        let (short, long) = layout::shape(true);
        (h * short / long).round()
    } else {
        w
    };
    let version = (LIGHT.get(), [w.to_bits(), h.to_bits()]);
    rune::memo(key, version, || {
        let list = layout::seen(&deck.layouts[0]).copied().collect();
        let draw = || themes::on_screen(deck, 0, || layout::arranged(deck, list, narrow, h));
        el().size(w, h)
            .center()
            .child(themes::at_rest(draw))
            .inert()
            .a11y_hidden()
    })
}

fn card(s: &Deck, offer: &Offer, w: f32, k: &Kit) -> El {
    let (wide, file) = (w - 20., offer.entry.file.clone());
    let place = el()
        .size(wide, high(wide))
        .clip_rounded(8.)
        .center()
        .fill(ui(0.24));
    let (picture, line) = match &offer.content {
        Content::Here(opened) => {
            let deck = &opened.decks[0];
            let key = format!("others-{file}");
            let picture = drawn(deck, wide, high(wide), key);
            (place.child(picture), ready(&needed(s, deck)))
        }
        Content::Waiting if s.others.state.busy() => (place, muted(t!("common-loading"))),
        Content::Waiting => (place, lost(&file, k)),
        Content::Missing => (place, muted(t!("others-missing")).w_full().wrap()),
    };
    let title = name(&offer.entry);
    let face = col()
        .w(w)
        .px(10.)
        .py(10.)
        .gap(7.)
        .fill(ui(0.32))
        .border(1., ui(0.38))
        .child(picture)
        .child(
            body(title)
                .font(rune::TextStyle::new(14., 600.))
                .w_full()
                .wrap(),
        )
        .child(line);
    if !matches!(offer.content, Content::Here(_)) {
        return face.radius(10.);
    }
    let key = format!("others-open-{file}");
    let about = offer.entry.about.read(language::current());
    let face = controls::navigation(face, false)
        .role("button")
        .label(title.to_owned())
        .key(key)
        .on_press(move |s: &mut Deck, tx: &mut Tx| {
            s.others.open = Some(file.clone());
            tx.scroll_into_view("others-back")
        });
    finder::findable(face, title, about)
}

/// One line about what is missing, or that nothing is.
fn ready(needed: &[Needed]) -> El {
    let missing: Vec<_> = needed
        .iter()
        .filter(|n| !n.ready)
        .map(|n| connections::of(n.service).name())
        .collect();
    let (symbol, color, words) = if missing.is_empty() {
        ("check", good(), t!("others-ready").to_owned())
    } else {
        let names = missing.join(", ");
        ("link", ui(0.8), t!("others-connect-first", names = names))
    };
    row()
        .w_full()
        .gap(7.)
        .child(icons::symbol(symbol, 14., color).mt(1.))
        .child(muted(words).color(color).min_w(0.).shrink().wrap())
}

fn one(s: &Deck, offer: &Offer, opened: &Opened, w: f32, k: &Kit) -> El {
    let deck = &opened.decks[0];
    let back = button(
        k,
        "others-back",
        t!("themes-all-screens"),
        ButtonVariant::Neutral,
    )
    .on_press(|s: &mut Deck| {
        s.others.open = None;
        s.others.taken = None;
        s.others.failed = false
    });
    let picture = drawn(
        deck,
        w,
        high(w),
        format!("others-large-{}", offer.entry.file),
    );
    let title = text(name(&offer.entry).to_owned())
        .font(rune::TextStyle::new(20., 600.))
        .color(ui(0.98));
    let about = offer.entry.about.read(language::current());
    let words = col()
        .min_w(0.)
        .grow(1.)
        .shrink()
        .gap(6.)
        .child(title.w_full().wrap())
        .child(body(about).w_full().wrap());
    let mut page = col()
        .w(w)
        .gap(14.)
        .child(row().w_full().child(back))
        .child(el().size(w, high(w)).clip_rounded(12.).child(picture))
        .child(
            row()
                .w_full()
                .flex_wrap()
                .center_y()
                .gap(20.)
                .child(words)
                .child(actions(s, offer, k)),
        );
    if s.others.failed {
        page = page.child(hint(
            notices::Level::Error,
            t!("others-not-added").to_owned(),
        ))
    }
    let [_, buttons, _] = opened.lost.get(&(0, 0)).copied().unwrap_or_default();
    if buttons > 0 {
        let words = t!("others-buttons", count = buttons);
        page = page.child(hint(notices::Level::Info, words))
    }
    let needed = needed(s, deck);
    if !needed.is_empty() {
        let rows = needed.into_iter().map(|n| service(n, k)).collect();
        page = page
            .child(controls::section(t!("others-needs")))
            .child(group(w, rows))
    }
    page.child(controls::section(t!("common-widgets")))
        .child(widgets(deck))
}

fn hint(level: notices::Level, words: String) -> El {
    row()
        .w_full()
        .px(12.)
        .py(10.)
        .gap(10.)
        .radius(10.)
        .fill(ui(0.33))
        .child(level.icon())
        .child(body(words).min_w(0.).grow(1.).shrink().wrap())
}

/// The names of the widgets, each with how many there are.
fn widgets(deck: &Deck) -> El {
    let mut all: Vec<(&str, usize)> = Vec::new();
    for r in &deck.layouts[0] {
        let name = layout::name(r.kind);
        match all.iter_mut().find(|(n, _)| *n == name) {
            Some((_, count)) => *count += 1,
            None => all.push((name, 1)),
        }
    }
    let one = |(name, count): (&str, usize)| {
        row()
            .px(10.)
            .py(5.)
            .gap(6.)
            .radius(8.)
            .fill(ui(0.33))
            .child(muted(name))
            .children((count > 1).then(|| muted(format!("× {count}"))))
    };
    row()
        .w_full()
        .flex_wrap()
        .gap(8.)
        .children(all.into_iter().map(one))
}

fn service(n: Needed, k: &Kit) -> El {
    let connection = connections::of(n.service);
    let end = if n.ready {
        row()
            .center_y()
            .gap(7.)
            .child(icons::symbol("check", 15., good()))
            .child(muted(t!("common-ready")).color(good()))
    } else {
        button(
            k,
            &format!("others-connect-{}", connection.key()),
            t!("common-connect"),
            ButtonVariant::Neutral,
        )
        .on_press(move |s: &mut Deck| {
            s.panel = CONNECTIONS;
            connections::set_up(s, n.service)
        })
    };
    row()
        .w_full()
        .min_h(56.)
        .py(8.)
        .gap(14.)
        .center_y()
        .child(margo_connections_base::tile(connection, 34.))
        .child(body(connection.name()).min_w(0.).grow(1.).shrink().wrap())
        .child(end)
}

/// Try it, keep it or give it back.
fn actions(s: &Deck, offer: &Offer, k: &Kit) -> El {
    let line = row().flex_wrap().center_y().gap(10.);
    let file = offer.entry.file.clone();
    let taken = s.others.taken.as_ref().filter(|t| t.file == file);
    if let Some(taken) = taken {
        // Once something else changed, it is removed like any other screen.
        let back = unpack::can_undo(s).then(|| {
            button(
                k,
                "others-give-back",
                t!("common-remove"),
                ButtonVariant::Neutral,
            )
            .on_press(give_back)
        });
        let state = if taken.trying {
            t!("others-trying")
        } else {
            t!("others-kept")
        };
        let keep = taken.trying.then(|| {
            button(k, "others-keep", t!("others-keep"), ButtonVariant::Contrast).on_press(
                |s: &mut Deck| {
                    if let Some(taken) = &mut s.others.taken {
                        taken.trying = false
                    }
                },
            )
        });
        return line
            .child(muted(state).color(good()))
            .children(back)
            .children(keep);
    }
    let try_it = s.active.then(|| {
        let file = file.clone();
        button(k, "others-try", t!("savers-try"), ButtonVariant::Neutral)
            .on_press(move |s: &mut Deck| take(s, &file, true))
    });
    let add = button(k, "others-add", t!("others-add"), ButtonVariant::Contrast)
        .on_press(move |s: &mut Deck| take(s, &file, false));
    line.children(try_it).child(add)
}
