//! The box with the lines of the log, the search in them and the one that is selected.
use super::*;
use margo_log::Line;
use rune::{GrowthSpec, TextHighlight};
use rune_kit::{ScrollBar, ScrollBarStyle};

/// The least room for the lines. In a small window the page scrolls instead.
pub const LEAST: f32 = 150.;
/// One line of text with the room around it. Longer ones are measured when they come into view.
const ROW: f32 = 25.;
/// Lines this close to the end count as the end.
const NEAR: f32 = 24.;
/// Further down than any log.
const END: f32 = 1e7;
const SIDE: f32 = 264.;

pub fn lines(s: &Deck, wide: bool, k: &Kit) -> El {
    let open = !s.support.page.lines_folded;
    let all = col()
        .w_full()
        .radius(14.)
        .clip_rounded(14.)
        .fill(ui(0.23))
        .border(1., ui(0.34))
        .key("log-box")
        .child(title(s, open, k));
    if !open {
        // What stands below stays at the lower end of the page.
        return col().w_full().grow(1.).child(all);
    }
    let selected = s.support.selected().filter(|_| wide);
    all.grow(1.).child(
        row()
            .w_full()
            .h(LEAST)
            .grow(1.)
            .child(stage(s, k).grow(1.).min_w(0.).shrink())
            .children(selected.map(|line| side(s, line, k))),
    )
}

/// The name of the box, and the ways to search while there is something to search for.
fn title(s: &Deck, open: bool, k: &Kit) -> El {
    let count = s.support.shown.len().to_string();
    let fold = fold("log-lines-fold", t!("support-lines"), count, open, |page| {
        page.lines_folded = !page.lines_folded
    });
    let bar = row()
        .w_full()
        .min_h(44.)
        .px(16.)
        .py(5.)
        .gap(14.)
        .center_y()
        .flex_wrap()
        .child(fold);
    if open && !s.support.search.text.is_empty() {
        bar.children(searching(s, k))
    } else {
        bar
    }
}

fn searching(s: &Deck, k: &Kit) -> Vec<El> {
    let log = &s.support;
    let names = [t!("support-filter"), t!("support-highlight")];
    let now = Some(usize::from(log.mode == Mode::Highlight));
    let modes = segments(k, "log-mode", &names, now, 190., |s, i| {
        s.support.mode = [Mode::Filter, Mode::Highlight][i]
    });
    let regex = controls::toggle(t!("profiles-regex"), log.regex)
        .on_toggle(|s| {
            s.support.regex = !s.support.regex;
            support::poll(s);
        })
        .build(k)
        .key("log-regex");
    let found = match &log.wrong {
        Some(why) => muted(why)
            .color(notices::Level::Warning.color())
            .key("log-wrong"),
        None => muted(found(s)).key("log-count"),
    };
    let steps = (log.wrong.is_none() && !log.hits.is_empty()).then(|| {
        row().gap(4.).children(
            [
                ("log-before", t!("support-before"), true),
                ("log-after", t!("support-after"), false),
            ]
            .map(|(key, name, back)| {
                let turn = if back { std::f32::consts::PI } else { 0. };
                controls::icon_button(name, "disclosure", ui(0.9))
                    .rotate(turn)
                    .rotate_motion(rune::Anim::INSTANT)
                    .key(key)
                    .on_press(move |s: &mut Deck, tx: &mut Tx| step(s, back, tx))
            }),
        )
    });
    let regex = row()
        .gap(10.)
        .center_y()
        .child(regex)
        .child(body(t!("profiles-regex")));
    let found = found.min_w(0.).wrap();
    let mut all = vec![modes, regex, el().grow(1.), found];
    all.extend(steps);
    all
}

/// How many lines match, or which of them this is.
fn found(s: &Deck) -> String {
    let log = &s.support;
    let count = match log.mode {
        Mode::Filter => log.shown.len(),
        Mode::Highlight => log.hits.len(),
    };
    if count == 0 {
        return t!("common-no-matches").into();
    }
    match (log.mode, log.hit) {
        (Mode::Filter, _) => t!("support-lines-of", count = count, total = log.total),
        (_, Some(i)) => t!("support-match-of", number = i + 1, count = count),
        (_, None) => t!("support-matches", count = count),
    }
}

/// Follow the log again, from its end.
fn newest(s: &mut Deck, tx: &mut Tx) {
    s.support.follow = true;
    s.support.gone = false;
    tx.scroll_to_y("log-lines", END)
}

pub fn bar(k: &Kit) -> ScrollBarStyle {
    ScrollBarStyle::from_kit(k)
        .inside()
        .always_visible()
        .track_inset(9.)
        .width(6.)
        .thumb(ui(0.53))
        .thumb_hover(ui(0.68))
}

/// The lines, and the way back to the newest.
fn stage(s: &Deck, k: &Kit) -> El {
    let log = &s.support;
    let shown = log.shown.len();
    let list = if shown == 0 {
        col().child(
            muted(t!("support-no-lines"))
                .px(14.)
                .py(14.)
                .key("log-empty"),
        )
    } else {
        col()
            .key("log-rows")
            .w_full()
            .growth(GrowthSpec::default())
            .virtual_rows(
                shown,
                ROW,
                |s: &Deck, i| key(s.support.shown[i].number).into(),
                |s: &Deck, i| line(s, &s.support.shown[i]),
            )
    };
    let area = col()
        .key("log-lines")
        .role("log")
        .label(t!("prefs-log"))
        .w_full()
        .h_full()
        .min_h(0.)
        .py(8.)
        .focusable(true)
        .on_key(|s: &mut Deck, ev, tx| {
            let by = match ev.key {
                Key::Up => -1,
                Key::Down => 1,
                Key::Escape if s.support.selected().is_some() => {
                    s.support.deselect();
                    return true;
                }
                _ => return false,
            };
            if let Some(number) = s.support.along(by) {
                show(number, tx)
            }
            true
        })
        .scroll(ScrollSpec {
            stick_bottom: log.follow,
        })
        .on_scroll_tail_gap_if(NEAR, |s: &mut Deck, far| {
            let log = &mut s.support;
            // Going to a line near the end is no wish to follow.
            let follow = !far && (log.follow || !log.gone);
            let changed = (log.away, log.follow) != (far, follow);
            (log.away, log.follow) = (far, follow);
            changed
        })
        .child(list)
        .scroll_bar_styled(bar(k));
    let mut stage = el().h_full().fill(ui(0.2)).child(area);
    if log.away && shown > 0 {
        let button = press(
            k,
            "log-newest",
            t!("support-newest"),
            ButtonVariant::Contrast,
        )
        .on_press(newest);
        stage = stage.child(
            col()
                .absolute(0., 0.)
                .w_full()
                .h_full()
                .px(16.)
                .py(16.)
                .child(el().grow(1.))
                .child(row().w_full().child(el().grow(1.)).child(button)),
        )
    }
    stage
}

fn words(t: impl Into<String>, c: Color) -> El {
    text(t.into())
        .font(TextStyle::new(12.5, 400.).mono())
        .color(c)
}

/// The level as a sign that also differs in its shape.
fn sign(of: Level, size: f32) -> El {
    let c = color(of);
    let dot = |d: f32| el().size(d, d).radius(d / 2.);
    let sign = match of {
        Level::Error => dot(size).fill(c).center().child(
            col()
                .gap(size * 0.1)
                .child(
                    el().size(size * 0.14, size * 0.34)
                        .fill(controls::on_mark()),
                )
                .child(
                    el().size(size * 0.14, size * 0.14)
                        .fill(controls::on_mark()),
                ),
        ),
        Level::Warning => icons::symbol("caution", size, c),
        Level::Info => dot(size * 0.5).fill(c),
        Level::Debug => dot(size * 0.5).border(1.5, c),
    };
    el().size(size, size)
        .center()
        .role("img")
        .label(level(of))
        .child(sign)
}

fn line(s: &Deck, line: &Line) -> El {
    let log = &s.support;
    let number = line.number;
    let ink = ui(if line.level == Level::Debug {
        0.74
    } else {
        0.92
    });
    let mut part = words(&*line.part, ui(0.74)).w(86.);
    let mut said = words(&*line.text, ink).w_full().wrap_anywhere();
    if let Some(pattern) = log.marked() {
        let here = log.current() == Some(number);
        let c = notices::Level::Warning.color();
        let mark = |text: &str| {
            let ranges = support::marks(pattern, text).into_iter();
            ranges
                .map(|r| {
                    if here {
                        TextHighlight::new(r, c).color(ui(0.13))
                    } else {
                        TextHighlight::new(r, c.alpha(0.32))
                    }
                })
                .collect::<Vec<_>>()
        };
        part = part.highlight_texts(mark);
        said = said.highlight_texts(mark)
    }
    let mut said = col().grow(1.).min_w(0.).shrink().child(said);
    if line.times > 1 {
        said = said.child(words(format!("× {}", line.times), ui(0.74)))
    }
    let row = row()
        .w_full()
        .px(14.)
        .py(3.)
        .gap(10.)
        .hover(controls::mark().alpha(0.05))
        .cursor(rune::Cursor::Pointer)
        .on_press(move |s: &mut Deck, tx: &mut Tx| {
            if s.support.chosen == Some(number) {
                return s.support.deselect();
            }
            s.support.select(number);
            // Longer lines wrap again beside what opens, which moves this one.
            show(number, tx)
        })
        // The list has the keyboard, or Tab would stop at every line.
        .focusable(false)
        .child(words(line.time.format("%H:%M:%S").to_string(), ui(0.68)).w(62.))
        .child(sign(line.level, 14.).mt(2.))
        .child(part)
        .child(said);
    if log.selected().is_some_and(|l| l.number == number) {
        row.fill(ui(0.34))
    } else if line.level == Level::Error {
        row.fill(color(Level::Error).alpha(0.1))
    } else {
        row
    }
}

/// The selected line with all that is known about it.
fn side(s: &Deck, line: &Line, k: &Kit) -> El {
    let (first, more) = line.text.split_once('\n').unwrap_or((&line.text, ""));
    let more = (!more.is_empty()).then(|| {
        el().w_full()
            .px(12.)
            .py(8.)
            .radius(10.)
            .fill(ui(0.18))
            .child(words(more, ui(0.9)).w_full().wrap_anywhere())
    });
    let times = (line.times > 1).then(|| muted(format!("× {}", line.times)));
    let number = line.number;
    let button = copy::button(
        s,
        k,
        "log-copy-line",
        t!("support-copy-line"),
        What::Line(number),
        move |s: &mut Deck, tx: &mut Tx| {
            let line = s.support.shown.iter().find(|l| l.number == number);
            let text = line.map(|l| margo_log::share(std::slice::from_ref(l), SHARED));
            if let Some(text) = text {
                copy::take(s, tx, What::Line(number), text)
            }
        },
    );
    let name = t!(
        "support-level-in",
        level = level(line.level),
        part = &*line.part
    );
    let top = row()
        .w_full()
        .gap(8.)
        .center_y()
        .child(sign(line.level, 18.))
        .child(body(name).grow(1.).min_w(0.).shrink().wrap())
        .child(
            controls::icon_button(t!("common-close"), "close", ui(0.9))
                .mr(-8.)
                .key("log-deselect")
                .on_press(|s: &mut Deck| s.support.deselect()),
        );
    col()
        .w(SIDE)
        .h_full()
        .min_h(0.)
        .px(18.)
        .py(14.)
        .gap(12.)
        .label(t!("support-selected"))
        .key("log-selected")
        .scroll(ScrollSpec::default())
        .child(
            col()
                .w_full()
                .gap(3.)
                .child(top)
                .child(muted(line.time.written("%-d %b, %H:%M:%S"))),
        )
        .child(
            text(first)
                .font(TextStyle::new(14.5, 500.))
                .color(ui(0.97))
                .w_full()
                .wrap_anywhere(),
        )
        .children(more)
        .children(times)
        .child(row().child(button))
}
