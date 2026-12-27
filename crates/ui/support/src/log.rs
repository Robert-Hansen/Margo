//! The page Log: what happened and when, and what is wrong now.
mod chart;
mod lines;

use super::*;
use margo_log::{Level, PARTS};
use report::{button, press};
use rune::{Color, Key, ScrollSpec};
use rune_kit::ButtonVariant;
use support::{Mode, Problem, Show, What};

/// Narrower than this, the parts of the page stand below each other.
const WIDE: f32 = 760.;
/// Letters that are copied, so that they fit in an issue on GitHub.
const SHARED: usize = 60_000;

pub fn log_page(s: &Deck, w: f32, h: f32, k: &Kit) -> El {
    let wide = w >= WIDE;
    col()
        .w(w)
        .h_full()
        .min_h(0.)
        .gap(12.)
        .pb(16.)
        .scroll(ScrollSpec::default())
        .children((!wide).then(|| {
            col()
                .w_full()
                .gap(12.)
                .child(levels(s, k))
                .child(search(s, k).w_full())
        }))
        .children(chart::timeline(s, w, h, k))
        .child(lines::lines(s, wide, k))
        .child(foot(s, wide, k))
}

/// What stands beside the name of the page. In a narrow window it is on the page.
pub fn log_tools(s: &Deck, w: f32, k: &Kit) -> Option<El> {
    (w >= WIDE).then(|| {
        row()
            .center_y()
            .gap(12.)
            .child(levels(s, k))
            .child(search(s, k).w(230.))
    })
}

fn levels(s: &Deck, k: &Kit) -> El {
    let names = [
        t!("support-problem-lines"),
        t!("support-info"),
        t!("support-debug"),
    ];
    let count = |(name, count): (&str, usize)| format!("{name} {count}");
    let all: Vec<_> = names.into_iter().zip(s.support.counts).map(count).collect();
    let now = Show::ALL.iter().position(|v| *v == s.support.show);
    segments(k, "log-show", &all, now, 320., |s, i| {
        s.support.show = Show::ALL[i]
    })
}

/// The title of a box, which folds it and opens it again.
fn fold(
    key: &'static str,
    name: &str,
    more: String,
    open: bool,
    flip: fn(&mut support::Page),
) -> El {
    let turn = if open { std::f32::consts::PI } else { 0. };
    row()
        .gap(8.)
        .h(32.)
        .px(8.)
        .ml(-8.)
        .radius(8.)
        .center_y()
        .role("button")
        .label(name.to_owned())
        .expanded(open)
        .focusable(true)
        .clickable()
        .hover(controls::mark().alpha(0.06))
        .key(key)
        .on_press(move |s: &mut Deck, tx: &mut Tx| {
            tx.animated();
            support::arrange(s, flip)
        })
        .child(
            el().size(16., 16.)
                .center()
                .child(icons::symbol("disclosure", 16., ui(0.82)))
                .rotate(turn)
                .rotate_motion(rune::Anim::INSTANT),
        )
        .child(body(name))
        .child(muted(more))
}

/// A choice on this page, which decides what is shown.
fn segments<T: AsRef<str>>(
    k: &Kit,
    key: &'static str,
    names: &[T],
    now: Option<usize>,
    width: f32,
    pick: fn(&mut Deck, usize),
) -> El {
    controls::segments(names, now)
        .width(Some(width))
        .on_pick(move |s: &mut Deck, i: usize, _: &mut Tx| {
            pick(s, i);
            support::poll(s);
        })
        .build(k)
        .clickable()
        .key(key)
}

fn search(s: &Deck, k: &Kit) -> El {
    let log = &s.support;
    let mut input = controls::field(t!("support-search"), &log.search)
        .placeholder(t!("common-search"))
        .on_edit(|s: &mut Deck| &mut s.support.search)
        .on_change(|s: &mut Deck, _| {
            s.support.page.lines_folded = false;
            support::poll(s);
        })
        .on_key_preview(|s: &mut Deck, ev, tx| {
            let go = ev.key == Key::Enter && s.support.mode == Mode::Highlight;
            if go {
                step(s, ev.mods.shift, tx)
            }
            go
        });
    if !log.search.text.is_empty() {
        input = controls::clearable(input, t!("common-clear-search"), "log-search", |s| {
            s.support.search = Default::default();
            s.support.page.lines_folded = false;
            support::poll(s);
        });
    }
    input.build(k).key("log-search")
}

/// To the next match.
fn step(s: &mut Deck, back: bool, tx: &mut Tx) {
    if let Some(number) = s.support.step(back) {
        show(number, tx)
    }
}

fn show(number: u64, tx: &mut Tx) {
    tx.scroll_center_unless_visible_in("log-lines", key(number))
}

fn key(number: u64) -> String {
    format!("log-line{number}")
}

fn color(level: Level) -> Color {
    match level {
        Level::Error => notices::Level::Error.color(),
        Level::Warning => notices::Level::Warning.color(),
        Level::Info => notices::Level::Info.color(),
        Level::Debug => ui(0.68),
    }
}

fn level(level: Level) -> &'static str {
    match level {
        Level::Error => t!("support-error"),
        Level::Warning => t!("support-warning"),
        Level::Info => t!("support-info"),
        Level::Debug => t!("support-debug"),
    }
}

/// The part of Margo that a problem is about, as in the log.
fn part(problem: Problem) -> &'static str {
    match problem {
        Problem::Music => "music",
        Problem::Sound => "sensors",
        Problem::Crash => "guard",
    }
}

fn foot(s: &Deck, wide: bool, k: &Kit) -> El {
    let problems = support::problems(s).into_iter().map(|p| wrong(s, k, p));
    let problems = col().gap(8.).children(problems);
    let actions = row()
        .gap(8.)
        .center_y()
        .flex_wrap()
        .child(
            button(k, "log-folder", t!("support-folder"))
                .on_press(|s: &mut Deck| startup::show_folder(s, support::FOLDER)),
        )
        .child(copy::button(
            s,
            k,
            "log-copy",
            t!("support-copy"),
            What::Log,
            share,
        ))
        .child(
            press(
                k,
                "log-report",
                t!("support-report"),
                ButtonVariant::Contrast,
            )
            .on_press(report::show),
        );
    if wide {
        row()
            .w_full()
            .gap(16.)
            .center_y()
            .child(problems.grow(1.).min_w(0.).shrink())
            .child(actions)
    } else {
        col()
            .w_full()
            .gap(12.)
            .child(problems.w_full())
            .child(actions.w_full())
    }
}

/// Something that does not work now, and where to read about it.
fn wrong(s: &Deck, k: &Kit, problem: Problem) -> El {
    let (what, why, place) = match problem {
        Problem::Music => (t!("support-music"), t!("support-music-why"), "music"),
        Problem::Sound => (
            t!("support-sound"),
            s.data.audio_error.unwrap_or_default(),
            "sensors",
        ),
        Problem::Crash => (
            t!("support-crash"),
            t!("support-crash-why"),
            "after-a-crash",
        ),
    };
    let help = s.release.repository.map(|address| {
        button(k, "log-help", t!("support-what-to-do")).on_press(move |_: &mut Deck| {
            platform::open_link(&format!(
                "{address}/blob/HEAD/docs/troubleshooting.md#{place}"
            ))
        })
    });
    let sign = icons::symbol("caution", 18., notices::Level::Warning.color());
    row()
        .w_full()
        .gap(10.)
        .center_y()
        .key(format!("log-problem-{place}"))
        .child(sign)
        .child(
            col()
                .min_w(0.)
                .shrink()
                .child(body(what).w_full().wrap())
                .child(muted(why).w_full().wrap()),
        )
        .children(help)
}

/// Copies all lines, not only those that are shown.
fn share(s: &mut Deck, tx: &mut Tx) {
    let text = margo_log::share(&s.support.lines(), SHARED);
    copy::take(s, tx, What::Log, text)
}
