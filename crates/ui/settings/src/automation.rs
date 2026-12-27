//! What happens by itself, as one list of sentences: when this, do that. Some lines change the
//! screen, the sound or the lights, others choose a profile.
use super::*;
use controls::SelectField;
use profiles::{Line, Matches};
use rune::Tx;
use scenes::When;

/// The height of a line, and the room between two.
pub const ROW: f32 = 68.;
const GAP: f32 = 10.;
/// The key of the settings of an event, which are folded away at first.
const DETAILS: &str = "event-details-";

/// Opens the part of the page that hides a setting.
pub fn unfold(s: &mut Deck, above: &str) {
    if above == profiles::OVERVIEW {
        s.profiles.all = true
    }
    if let Some(i) = above.strip_prefix(DETAILS) {
        s.scenes.open = i.parse().ok()
    }
}

/// How high each line is. The open one has its settings below it.
fn heights(s: &Deck, lines: &[Line]) -> Vec<f32> {
    let open = s.scenes.open.map(Line::Event);
    let extra = |line: &Line| {
        if Some(*line) == open {
            s.scenes.height
        } else {
            0.
        }
    };
    lines.iter().map(|line| ROW + extra(line)).collect()
}

/// Where a line lands that is dragged this far.
fn target(from: usize, dy: f32, heights: &[f32]) -> usize {
    let top = |i: usize| heights[..i].iter().map(|h| h + GAP).sum::<f32>();
    let middle = |i: usize| top(i) + heights[i] / 2.;
    let edge = top(from) + dy + if dy > 0. { heights[from] } else { 0. };
    (0..heights.len())
        .filter(|&i| i != from)
        .filter(|&i| {
            if i < from {
                edge > middle(i)
            } else {
                edge >= middle(i)
            }
        })
        .count()
}

pub fn move_line(s: &mut Deck, from: usize, to: usize, tx: &mut Tx, keyboard: bool) {
    let mut book = s.profiles.book.clone();
    let mut lines = book.lines();
    if from == to || from >= lines.len() || to >= lines.len() {
        return;
    }
    let line = lines.remove(from);
    lines.insert(to, line);
    book.arrange(&lines);
    if profiles::commit(s, book) {
        access::audit(s, "move rule", format!("{} to {}", from + 1, to + 1));
        s.status = notices::done(t!("profiles-rule-moved"));
        if keyboard {
            tx.focus(format!("rule-grip-{to}"), true);
            tx.scroll_into_view(format!("rule-grip-{to}"));
            tx.announce(
                t!("profiles-priority", number = to + 1),
                rune::LiveRegion::Polite,
            )
        }
    }
}

fn grip(s: &Deck, at: usize, heights: Vec<f32>) -> El {
    let last = heights.len() - 1;
    el().key(format!("rule-grip-{at}"))
        .size(30., 40.)
        .center()
        .role("button")
        .label(t!("profiles-priority-help", number = at + 1))
        .focusable(true)
        .help(t!("profiles-drag-help"))
        .radius(9.)
        .hover(controls::mark().alpha(0.08))
        .press(controls::mark().alpha(0.16))
        .feedback()
        .on_key(move |s: &mut Deck, ev, tx| {
            let to = match ev.key {
                rune::Key::Up => at.saturating_sub(1),
                rune::Key::Down => (at + 1).min(last),
                _ => return false,
            };
            move_line(s, at, to, tx, true);
            true
        })
        .child(icons::symbol("grip", 16., ui(0.76)))
        .cursor(if s.profiles.drag.is_some() {
            rune::Cursor::Grabbing
        } else {
            rune::Cursor::Grab
        })
        .on_drag(move |s: &mut Deck, d, tx| {
            tx.animated();
            if d.cancelled || d.escaped {
                s.profiles.drag = None;
            } else if matches!(d.phase, rune::Phase::Up) {
                s.profiles.drag = None;
                move_line(s, at, target(at, d.dy, &heights), tx, false)
            } else {
                s.profiles.drag = Some((at, d.dy))
            }
        })
}

fn chip((glyph, text): (&'static str, String)) -> El {
    row()
        .h(28.)
        .px(11.)
        .gap(7.)
        .center_y()
        .radius(9.)
        .fill(ui(0.34))
        .child(icons::symbol(glyph, 14., ui(0.76)))
        .child(label(text, 12.5, ui(0.95)))
}

/// What one line says and does.
struct Card {
    glyph: &'static str,
    title: String,
    /// Something to know about it, such as that it waits for another one.
    note: Option<&'static str>,
    results: Vec<(&'static str, String)>,
    active: bool,
    on: bool,
}

fn card(s: &Deck, line: Line) -> Card {
    let book = &s.profiles.book;
    match line {
        Line::Event(i) => Card {
            glyph: scenes::glyph(&s.scenes.scenes[i].when),
            title: scenes::sentence(s, &s.scenes.scenes[i]),
            note: scenes::missing(s, &s.scenes.scenes[i]).filter(|_| s.scenes.scenes[i].on),
            results: if s.scenes.scenes[i].on {
                scenes::changes(s, &s.scenes.scenes[i])
            } else {
                Vec::new()
            },
            active: s.scenes.now[i].active,
            on: s.scenes.scenes[i].on,
        },
        Line::Rule(i) => {
            let r = &book.rules[i];
            let apps = &s.profiles.apps;
            let twin = |other: &profiles::Rule| !other.off && other.same_conditions(r);
            let name = &book.profiles[r.target].name;
            Card {
                glyph: "monitor",
                title: profiles::sentence(r),
                note: book.rules[..i]
                    .iter()
                    .any(twin)
                    .then(|| t!("profiles-same-above")),
                results: vec![("menu", t!("profiles-to-profile", name = name))],
                active: book.manual.is_none() && book.winner(apps) == Some(i) && apps.matches(r),
                on: !r.off,
            }
        }
    }
}

fn line(
    s: &Deck,
    k: &Kit,
    w: f32,
    (at, line): (usize, Line),
    heights: &[f32],
    layer: &mut Vec<El>,
) -> El {
    let v = card(s, line);
    let reading = finder::reading();
    let open = matches!(line, Line::Event(i) if s.scenes.open == Some(i));
    let key = match line {
        Line::Event(i) => format!("event-{i}"),
        Line::Rule(i) => format!("rule-{i}"),
    };
    // More than two would leave no room for the words, so they stand below them.
    let wide = w > 640. && v.results.len() < 3;
    let mut title = col()
        .gap(2.)
        .min_w(0.)
        .shrink()
        .child(label(&v.title, 14., ui(if v.on { 0.97 } else { 0.76 })).wrap());
    let results: Vec<_> = v.results.iter().map(|r| r.1.as_str()).collect();
    if let Some(note) = v.note {
        title = title.child(muted(note).wrap())
    } else if !wide && !open && !results.is_empty() {
        title = title.child(muted(results.join("  ·  ")).truncate_fade())
    }
    let mut words = row()
        .grow(1.)
        .min_w(0.)
        .h(ROW - 8.)
        .px(8.)
        .gap(10.)
        .center_y()
        .radius(10.)
        .key(key)
        .role("button")
        .label(v.title.clone())
        .focusable(true)
        .clickable()
        .hover(controls::mark().alpha(0.05))
        .press(controls::mark().alpha(0.1))
        .child(title);
    if matches!(line, Line::Event(_)) {
        words = words.expanded(open)
    }
    if v.active {
        words = words.child(label(t!("profiles-active-now"), 12., brand()))
    }
    words = words.child(el().grow(1.));
    if wide && !open {
        for result in v.results {
            words = words.child(chip(result))
        }
    }
    let arrow = if matches!(line, Line::Event(_)) {
        let turn = if open { std::f32::consts::PI } else { 0. };
        el().size(16., 16.)
            .center()
            .rotate(turn)
            .child(icons::symbol("disclosure", 16., ui(0.76)))
    } else {
        icons::symbol("right", 16., ui(0.76))
    };
    let words = words.child(arrow).on_press(move |s: &mut Deck| match line {
        Line::Event(i) => s.scenes.open = (s.scenes.open != Some(i)).then_some(i),
        Line::Rule(i) => s.profiles.edit_rule(i),
    });
    let switch = controls::toggle(&v.title, v.on)
        .on_toggle(move |s: &mut Deck| match line {
            Line::Event(i) => {
                scenes::change(s, i, |v| v.on = !v.on);
                // Turned on for the first time, it needs to hear what to do.
                if s.scenes.scenes[i].on && scenes::changes(s, &s.scenes.scenes[i]).is_empty() {
                    s.scenes.open = Some(i)
                }
            }
            Line::Rule(i) => {
                let mut book = s.profiles.book.clone();
                book.rules[i].off = !book.rules[i].off;
                profiles::commit(s, book);
            }
        })
        .build(k)
        .key(match line {
            Line::Event(i) => format!("event-on-{i}"),
            Line::Rule(i) => format!("rule-on-{i}"),
        });
    let head = row()
        .w_full()
        .h(ROW)
        .px(14.)
        .gap(10.)
        .center_y()
        .child(grip(s, at, heights.to_vec()))
        .child(
            el().size(38., 38.)
                .center()
                .radius(11.)
                .fill(ui(0.23))
                .child(icons::symbol(v.glyph, 20., ui(0.95))),
        )
        .child(words)
        .child(switch);
    let details = match line {
        Line::Event(i) if open || reading => Some(
            col()
                .w_full()
                .on_layout(|s: &mut Deck, b| s.scenes.height = b[3])
                .child(
                    col()
                        .pl(14.)
                        .pr(14.)
                        .pb(8.)
                        .key(format!("{DETAILS}{i}"))
                        .child(el().w_full().h(1.).fill(ui(0.36)))
                        .child(scenes::settings(s, i, w - 28., k, layer)),
                ),
        ),
        _ => None,
    };
    let title = v.title;
    let card = col()
        .w_full()
        .radius(15.)
        .fill(ui(0.29))
        .border(1., if v.active { brand() } else { ui(0.36) })
        .child(head)
        .children(details);
    findable(card, &title, t!("profiles-rules-words"))
}

/// The lines, and the one under a finger or mouse on its way to another place.
fn list(s: &Deck, k: &Kit, w: f32, layer: &mut Vec<El>) -> El {
    let lines = s.profiles.book.lines();
    let heights = heights(s, &lines);
    let mut all = col().w(w).gap(GAP);
    for (at, l) in lines.iter().copied().enumerate() {
        let mut item = el()
            .w_full()
            .key(format!("priority-{at}"))
            .motion(rune::Spring::new(0.21, 0.));
        let mut offset = 0.;
        if let Some((from, dy)) = s.profiles.drag.filter(|d| d.0 < lines.len()) {
            let to = target(from, dy, &heights);
            let step = heights[from] + GAP;
            if from == at {
                offset = dy;
                item = item.raise().offset_motion(rune::Anim::INSTANT).opacity(0.8)
            } else if from < at && at <= to {
                offset = -step
            } else if from > at && at >= to {
                offset = step
            }
        }
        all = all.child(
            item.offset(0., offset)
                .child(line(s, k, w, (at, l), &heights, layer)),
        )
    }
    all
}

/// What applies while nothing in the list does.
fn otherwise(s: &Deck, k: &Kit, w: f32, layer: &mut Vec<El>) -> El {
    let m = &s.profiles;
    let rest = controls::select(
        "otherwise",
        &m.dest,
        &profiles::options(m),
        |s: &mut Deck| &mut s.profiles.dest,
    )
    .label(t!("profiles-otherwise"))
    .current(Some(&m.book.order.rest.to_string()))
    .width(190.)
    .menu_width(260.)
    .on_choose(|s, id, _| {
        if let Ok(i) = id.parse() {
            let mut book = s.profiles.book.clone();
            book.order.rest = i;
            profiles::commit(s, book);
            s.profiles.last = None
        }
    })
    .build_select(s, k, layer);
    let open = m.all || finder::reading();
    let turn = if open { std::f32::consts::PI } else { 0. };
    let all = controls::button(t!("profiles-show-all"))
        .leading(
            el().size(14., 14.)
                .center()
                .rotate(turn)
                .child(icons::symbol("disclosure", 14., ui(0.95))),
        )
        .on_press(|s: &mut Deck, tx: &mut Tx| {
            s.profiles.all = !s.profiles.all;
            if s.profiles.all {
                tx.scroll_into_view(profiles::OVERVIEW)
            }
        })
        .build(k)
        .clickable()
        .expanded(open)
        .key("show-profiles");
    let text = if w > 640. {
        row().gap(12.).center_y()
    } else {
        col().gap(2.)
    };
    findable(
        row()
            .w(w)
            .min_h(72.)
            .px(4.)
            .gap(10.)
            .center_y()
            .child(
                text.min_w(0.)
                    .shrink()
                    .child(label(t!("profiles-otherwise"), 14., ui(0.97)))
                    .child(muted(t!("profiles-otherwise-help")).wrap()),
            )
            .child(el().grow(1.))
            .child(rest)
            .child(all),
        t!("profiles-otherwise"),
        t!("common-profiles"),
    )
}

pub fn page(s: &Deck, w: f32, k: &Kit, layer: &mut Vec<El>) -> El {
    let page = col()
        .w(w)
        .h_full()
        .min_h(0.)
        .scroll(rune::ScrollSpec::default())
        .gap(10.);
    if s.profiles.building {
        return page.child(profiles::builder(s, k, w, layer));
    }
    let add = controls::button(t!("profiles-new-rule"))
        .leading(icons::symbol("plus", 15., controls::on_mark()))
        .variant(ButtonVariant::Contrast)
        .on_press(|s: &mut Deck, tx: &mut Tx| {
            scenes::add(s);
            if let Some(i) = s.scenes.open {
                tx.scroll_into_view(format!("{DETAILS}{i}"))
            }
        })
        .build(k)
        .clickable()
        .key("new-scene");
    let switch = controls::button(t!("scenes-switch-profile"))
        .on_press(|s: &mut Deck| {
            s.profiles.building = true;
            s.profiles.target = s.profiles.current;
            s.profiles.last = None
        })
        .build(k)
        .clickable()
        .key("new-rule");
    let book = &s.profiles.book;
    let chosen = book.manual.filter(|_| !book.rules.is_empty()).map(|i| {
        let name = book.profiles[i].name.as_str();
        findable(
            row()
                .w(w)
                .px(14.)
                .py(10.)
                .gap(12.)
                .center_y()
                .radius(12.)
                .fill(ui(0.29))
                .child(
                    body(t!("profiles-rules-wait", name = name))
                        .grow(1.)
                        .min_w(0.)
                        .wrap(),
                )
                .child(
                    controls::action(k, t!("profiles-resume"), |s| profiles::shortcut(s, 0))
                        .key("resume"),
                ),
            t!("profiles-resume"),
            "",
        )
    });
    let open = s.profiles.all || finder::reading();
    let all = open.then(|| {
        profiles::overview(s, w - 32., k, layer)
            .px(16.)
            .py(8.)
            .w(w)
            .radius(15.)
            .fill(ui(0.29))
    });
    page.child(findable(
        row()
            .w(w)
            .min_h(40.)
            .mb(4.)
            .gap(14.)
            .center_y()
            .child(muted(t!("profiles-order")).grow(1.).min_w(0.).wrap())
            .child(switch)
            .child(add),
        t!("profiles-add-rule"),
        t!("profiles-rules-words"),
    ))
    .children(chosen)
    .child(list(s, k, w, layer))
    .child(otherwise(s, k, w, layer))
    .children(all)
    .child(el().h(16.))
}

/// Everything the page can show, for pictures.
pub fn scene(s: &mut Deck) {
    profiles::scene(s);
    let all = |level| Some(scenes::Lights::all(level));
    let base = scenes::Scene {
        on: true,
        ..Default::default()
    };
    let lines = [
        scenes::Scene {
            screen: Some(1),
            volume: Some(50),
            lights: all(30),
            ..base.clone()
        },
        scenes::Scene {
            when: When::Call,
            volume: Some(25),
            ..base.clone()
        },
        scenes::Scene {
            when: When::Night,
            home: true,
            lights: all(60),
            theme: Some("night-drive".into()),
            ..base.clone()
        },
        scenes::Scene {
            when: When::Sensor {
                key: "cpu".into(),
                above: true,
                level: 95.,
            },
            tell: true,
            ..base.clone()
        },
        scenes::Scene {
            when: When::Meeting(5),
            screen: Some(0),
            weekdays: true,
            ..base
        },
    ];
    s.scenes = scenes::State::of(lines.into());
    s.profiles.book.fit(5);
    s.scenes.now[0].active = true;
    s.profiles.book.rules[0].off = true;
    s.work.set_calendar("https://example.com/a.ics");
    let mut hub = s.links.lock().unwrap();
    hub.used = used::Used::first(&[used::Service::Unifi], false);
    hub.unifi = unifi::Unifi::sample()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dragged_line_lands_where_it_is_let_go() {
        let even = [ROW; 4];
        let step = ROW + GAP;
        for from in 0..4 {
            for to in 0..4 {
                let dy = (to as f32 - from as f32) * step;
                assert_eq!(target(from, dy, &even), to, "{from} to {to}")
            }
        }
        assert_eq!(target(1, 900., &even), 3);
        assert_eq!(target(1, -900., &even), 0);
        assert_eq!(target(2, 10., &even), 2);
        // An open line is passed later.
        assert_eq!(target(0, step, &[ROW, 400., ROW]), 0);
        assert_eq!(target(0, 260., &[ROW, 400., ROW]), 1);
    }
}
