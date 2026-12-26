//! The box Timeline: when things happened, in a row for each part of Margo.
use super::*;
use chrono::{DateTime, Local};
use rune::{Anim, Curve, Easing, Phase, Shape, canvas};
use rune_kit::ScrollBar;
use support::timeline::{Lane, Mark};
use support::{Span, Timeline};
use themes::motion;

/// A row, when nobody chose a height, and at most.
const LANE: f32 = 18.;
const TALL: f32 = 44.;
const GRIP: f32 = 14.;
/// Everything on the page except the rows and the lines.
const AROUND: f32 = 214.;
/// Room for the names of the parts.
const NAMES: f32 = 112.;
const PAD: f32 = 16.;
/// This far beside a mark the pointer is still on it.
const TIP: f32 = 8.;
/// Room for one of the times below the rows.
const TIME: f32 = 64.;

/// How high the rows can be together, and how high they are.
struct Height {
    least: f32,
    most: f32,
    now: f32,
}

impl Height {
    fn new(s: &Deck, lanes: usize, h: f32) -> Self {
        let whole = lanes as f32 * LANE;
        let lines = if s.support.page.lines_folded {
            0.
        } else {
            lines::LEAST
        };
        let least = whole.min(3. * LANE);
        // In a small window the page scrolls, so all rows fit at any rate.
        let most = (h - AROUND - lines).clamp(whole, lanes as f32 * TALL);
        let now = s.support.page.tall.unwrap_or(whole).clamp(least, most);
        Self { least, most, now }
    }
}

pub fn timeline(s: &Deck, w: f32, h: f32, k: &Kit) -> Option<El> {
    let timeline = s.support.timeline.as_ref()?;
    let open = !s.support.page.folded;
    let quick = if motion::lively() {
        Anim::from(Curve::tween(0.2, Easing::EASE_OUT))
    } else {
        Anim::INSTANT
    };
    let height = Height::new(s, timeline.lanes.len(), h);
    let mut rows = rows(s, timeline, w - 2. - 2. * PAD - NAMES, height.now, k).child(grip(height));
    if !open {
        rows = rows.inert().a11y_hidden()
    }
    Some(
        col()
            .w_full()
            .radius(14.)
            .clip_rounded(14.)
            .fill(ui(0.2))
            .border(1., ui(0.34))
            .key("log-timeline")
            .child(title(s, timeline, k))
            .child(col().w_full().animated_height_auto(open, quick).child(rows)),
    )
}

/// The lower edge, which can be dragged. A double press gives the rows their own height again.
fn grip(height: Height) -> El {
    let Height { least, most, now } = height;
    let set = move |s: &mut Deck, tall: f32| {
        support::arrange(s, |page| page.tall = Some(tall.clamp(least, most)))
    };
    row()
        .w_full()
        .h(GRIP)
        .center()
        .role("separator")
        .label(t!("support-resize"))
        .help(t!("support-resize-help"))
        .cursor(rune::Cursor::ResizeRow)
        .focusable(true)
        .hover(controls::mark().alpha(0.06))
        .key("log-resize")
        .child(el().size(36., 4.).radius(2.).fill(ui(0.5)))
        .on_key(move |s: &mut Deck, ev, _| {
            let by = match ev.key {
                Key::Up => -LANE,
                Key::Down => LANE,
                _ => return false,
            };
            set(s, now + by);
            true
        })
        .on_drag(move |s: &mut Deck, d, _| {
            // Saved only when it is let go.
            let moved = |s: &Deck| (d.data + d.dy / s.zoom.get()).clamp(least, most);
            match d.phase {
                Phase::Down => d.data = now,
                Phase::Move => s.support.page.tall = Some(moved(s)),
                Phase::Up if d.cancelled => s.support.page.tall = Some(d.data),
                Phase::Up if d.clicks == 2 => support::arrange(s, |page| page.tall = None),
                Phase::Up if d.dy != 0. => set(s, moved(s)),
                Phase::Up => {}
            }
        })
}

fn title(s: &Deck, timeline: &Timeline, k: &Kit) -> El {
    let log = &s.support;
    let open = !log.page.folded;
    let fold = fold(
        "log-fold",
        t!("support-timeline"),
        between(timeline),
        open,
        |page| page.folded = !page.folded,
    );
    let all = log.part.map(|_| {
        button(k, "log-all-parts", t!("support-all-parts")).on_press(|s: &mut Deck| {
            s.support.part = None;
            support::poll(s);
        })
    });
    let spans = [Span::Hour, Span::Day, Span::All];
    let names = [t!("support-hour"), t!("common-day"), t!("support-all-time")];
    let span = open.then(|| {
        let now = spans.iter().position(|v| *v == log.span);
        segments(k, "log-span", &names, now, 176., |s, i| {
            s.support.span = [Span::Hour, Span::Day, Span::All][i]
        })
    });
    row()
        .w_full()
        .min_h(44.)
        .px(PAD)
        .py(5.)
        .gap(8.)
        .center_y()
        .flex_wrap()
        .child(fold)
        .child(el().grow(1.))
        .children(all)
        .children(span)
}

/// How a time is written, with its day when the first and the last are not of the same.
fn form(timeline: &Timeline) -> &'static str {
    if timeline.from.date_naive() == timeline.to.date_naive() {
        "%H:%M"
    } else {
        "%-d %b %H:%M"
    }
}

/// The first and the last time.
fn between(timeline: &Timeline) -> String {
    let (from, to, form) = (timeline.from, timeline.to, form(timeline));
    t!(
        "support-from-to",
        from = from.written(form),
        to = to.written(form)
    )
}

fn rows(s: &Deck, timeline: &Timeline, w: f32, all: f32, k: &Kit) -> El {
    // Lower than their own height the rows scroll, higher they grow.
    let high = (all / timeline.lanes.len() as f32).max(LANE);
    let problems = support::problems(s);
    let chosen = s.support.selected().and_then(|l| timeline.place(l));
    let lanes = timeline.lanes.iter().map(|lane| {
        let wrong = problems.iter().any(|p| part(*p) == PARTS[lane.part]);
        let here = chosen.filter(|c| c.0 == lane.part).map(|c| c.1);
        row()
            .w_full()
            .h(high)
            .center_y()
            .key(format!("log-row{}", lane.part))
            .child(name(s, lane.part, wrong, high))
            .child(marks(s, lane, here, [w, high], form(timeline)))
    });
    let mut times = el().size(w, LANE).ml(PAD + NAMES).mt(4.).key("log-times");
    for (slot, time) in timeline.ticks() {
        // Beside the last mark there is only the edge of the box.
        let x = Timeline::x(slot, w).min(w - TIME / 2. + PAD) - TIME / 2.;
        times = times.child(
            row()
                .absolute(x, 0.)
                .w(TIME)
                .center()
                .child(muted(written(time))),
        )
    }
    let lanes = col()
        .w_full()
        .h(all)
        .px(PAD)
        .key("log-lanes")
        .scroll(ScrollSpec::default())
        .children(lanes)
        .scroll_bar_styled(lines::bar(k));
    col().w_full().child(lanes).child(times)
}

/// Midnight is written as the day that begins.
fn written(time: DateTime<Local>) -> String {
    let clock = time.written("%H:%M");
    if clock == "00:00" {
        time.written("%-d %b")
    } else {
        clock
    }
}

/// The name of a part. A press shows only its lines, or those of all parts again.
fn name(s: &Deck, part: usize, wrong: bool, high: f32) -> El {
    let on = s.support.part == Some(part);
    let faint = s.support.part.is_some() && !on;
    let ink = ui(if on {
        0.98
    } else if faint {
        0.5
    } else {
        0.82
    });
    let caution = icons::symbol("caution", 13., notices::Level::Warning.color());
    row()
        .size(NAMES - 8., high)
        .mr(8.)
        .gap(6.)
        .center_y()
        .radius(5.)
        .role("button")
        .label(PARTS[part])
        .help(about(part))
        .help_above()
        .checked(on)
        .focusable(true)
        .clickable()
        .hover(controls::mark().alpha(0.07))
        .key(format!("log-part{part}"))
        .on_press(move |s: &mut Deck| {
            s.support.part = (!on).then_some(part);
            support::poll(s);
        })
        .child(muted(PARTS[part]).color(ink))
        .children(wrong.then_some(caution))
}

/// What a part of Margo does, in the order of `PARTS`.
fn about(part: usize) -> &'static str {
    let all: [_; PARTS.len()] = [
        t!("support-part-app"),
        t!("support-part-displays"),
        t!("support-part-music"),
        t!("support-part-media"),
        t!("support-part-sensors"),
        t!("support-part-weather"),
        t!("support-part-connections"),
        t!("support-part-updates"),
        t!("support-part-guard"),
    ];
    all[part]
}

/// Says what a mark is while the pointer rests on it, or beside it as far as the next one.
fn tips(lane: &Lane, [w, high]: [f32; 2], form: &str) -> Vec<El> {
    let x = |mark: &Mark| Timeline::x(mark.slot as f32, w);
    let all = &lane.marks;
    let tip = |(i, mark): (usize, &Mark)| {
        let here = x(mark);
        let before = i.checked_sub(1).map_or(0., |i| x(&all[i]).midpoint(here));
        let after = all.get(i + 1).map_or(w, |next| x(next).midpoint(here));
        let (left, right) = (before.max(here - TIP), after.min(here + TIP));
        let (time, level) = (mark.time.written(form), level(mark.level));
        el().absolute(left, 0.)
            .size(right - left, high)
            .key(format!("log-mark{}", mark.number))
            .help(format!("{time} {level}: {}", mark.text))
            .help_above()
    };
    all.iter().enumerate().map(tip).collect()
}

/// The marks of a part. The lines can be reached with the keyboard, so these need not.
fn marks(s: &Deck, lane: &Lane, chosen: Option<usize>, [w, high]: [f32; 2], form: &str) -> El {
    let faint = s.support.part.is_some_and(|p| p != lane.part);
    let middle = high / 2.;
    // Taller marks in taller rows, but no wider: they would cover each other.
    let grow = (high / LANE).min(2.);
    let mut shape = Shape::new().rounded_rect([0., middle - 0.5, w, 1.], 0., ui(0.3));
    // Problems last, so that nothing lies over them.
    let mut order: Vec<&Mark> = lane.marks.iter().collect();
    order.sort_by_key(|m| (Some(m.slot) == chosen, m.found, 4 - m.level as u8));
    for mark in order {
        let ([mw, mh], c) = match mark.level {
            Level::Error => ([8., 14.], color(Level::Error)),
            Level::Warning => ([7., 12.], color(Level::Warning)),
            Level::Info => ([4., 8.], ui(0.62)),
            Level::Debug => ([4., 6.], ui(0.48)),
        };
        let mh = mh * grow;
        let x = Timeline::x(mark.slot as f32, w);
        let around = |shape: Shape, more: f32, c: Color| {
            let (w, h) = (mw + 2. * more, (mh + 2. * more).min(high));
            let radius = (w / 2.).min(2. + more);
            shape.rounded_rect([x - w / 2., middle - h / 2., w, h], radius, c)
        };
        if Some(mark.slot) == chosen {
            shape = around(shape, 3.5, controls::mark());
            shape = around(shape, 1.5, ui(0.2))
        }
        let clear = match (mark.found, faint) {
            (false, _) => 0.22,
            (true, true) => 0.45,
            (true, false) => 1.,
        };
        shape = around(shape, 0., c.alpha(clear))
    }
    let part = lane.part;
    el().size(w, high)
        .a11y_hidden()
        .cursor(rune::Cursor::Pointer)
        .key(format!("log-lane{part}"))
        .child(canvas(shape).absolute(0., 0.).size(w, high))
        .children(tips(lane, [w, high], form))
        .on_drag(move |s: &mut Deck, d, tx| {
            let log = &mut s.support;
            let Some(number) = log
                .timeline
                .as_ref()
                .and_then(|t| t.nearest(part, d.x / d.w))
            else {
                return;
            };
            let same = log.chosen == Some(number);
            match d.phase {
                // Another press on the selected mark lets go of it, until the next press.
                Phase::Down if same => {
                    d.data = 1.;
                    log.deselect()
                }
                Phase::Down | Phase::Move if !same && d.data == 0. => go(s, part, number, tx),
                _ => {}
            }
        })
}

/// To the line of a mark.
fn go(s: &mut Deck, part: usize, number: u64, tx: &mut Tx) {
    let log = &mut s.support;
    if log.part.is_some_and(|p| p != part) {
        log.part = None;
    }
    log.go(number);
    support::poll(s);
    show(number, tx)
}
