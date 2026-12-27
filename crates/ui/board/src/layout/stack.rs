//! Widgets that share one place: the one in front, the buttons beside it, and their settings.
use super::*;
use pen::Pen;
use rune_kit::Kit;

/// Shortest side of anything tappable, before scaling.
const TOUCH: f32 = 68.;
const GAP: f32 = 8.;

/// The picture on the button of a widget. Those without one get the first letter of their name.
fn glyph(kind: usize) -> &'static str {
    match kind {
        kinds::CLOCK | kinds::CLOCK_FACE | kinds::BINARY_CLOCK | timers::KIND | kinds::FOCUS => {
            "time"
        }
        kinds::CALENDAR | calendar::KIND => "calendar",
        kinds::WEATHER | kinds::AIR => "temp",
        kinds::RAIN => "drop",
        kinds::NOW_PLAYING | kinds::MUSIC => "disc",
        kinds::POWER => "bolt",
        kinds::HOUSE | kinds::UNIFI_HOME => "home",
        kinds::MESSAGES | kinds::TWITCH_CHAT => "chat",
        kinds::AGENTS => "ask",
        kinds::UNIFI_BELL => "bell",
        kinds::UNIFI_CAMERAS => "camera",
        kinds::UNIFI_ROOMS => "door",
        kinds::UNIFI_INTERNET | kinds::LAG => "globe",
        kinds::MIXER => "equalizer",
        voice::KIND => "discord",
        clipboard::KIND => "copy",
        kinds::KEYBOARD => "keyboard",
        _ if kinds::is_picture(kind) => "eye",
        _ if kinds::reads_sensors(kind) => "stats",
        _ => "",
    }
}

fn button(p: &mut Pen, area: [f32; 4], key: String, name: &str, on: bool, inside: El) -> El {
    let fill = if on { blue() } else { ink(0.3) };
    p.area(area[0], area[1], area[2], area[3])
        .center()
        .radius(20. * p.u)
        .fill(fill)
        .key(key)
        .role("button")
        .label(name.to_owned())
        .a11y_selected(on)
        .hover(ink(0.6).alpha(0.14))
        .press(ink(0.6).alpha(0.3))
        .cursor(rune::Cursor::Pointer)
        .child(inside)
}

/// The buttons at the side. Where they do not all fit, one of them goes to the next widget.
fn rail(s: &Deck, page: usize, i: usize, u: f32, w: f32, h: f32) -> El {
    let list = &s.layouts[page];
    let all = layout::members(list, i);
    let mut p = Pen::at(u, w / u, h / u);
    let wide = p.w - 2. * GAP;
    let count = all.len() as f32;
    let high = ((p.h - GAP) / count - GAP).min(96.);
    if high < TOUCH {
        let at = all.iter().position(|&j| j == i).unwrap_or(0) + 1;
        let text = t!("needs-count", at = at, count = all.len());
        let high = (p.h - 2. * GAP).min(120.);
        let area = [0., (p.h - high) / 2., wide, high];
        let words = col()
            .items_center()
            .child(icons::symbol("disclosure", 30. * u, ink(1.)))
            .child(fitted(&text, 22. * u, (wide - 12.) * u, ink(1.)));
        let key = format!("stack-{page}-{i}-next");
        let next = button(&mut p, area, key, t!("common-next"), false, words)
            .on_press(move |s: &mut Deck| stacks::step(s, page, i, 1));
        p.add(next);
        return p.done();
    }
    let whole = count * (high + GAP) - GAP;
    let top = (p.h - whole) / 2.;
    for (n, j) in all.into_iter().enumerate() {
        let on = i == j;
        let name = layout::name(list[j].kind);
        let color = if on { themes::over(blue()) } else { ink(1.) };
        let inside = match glyph(list[j].kind) {
            "" => label(name.chars().take(1).collect::<String>(), 36. * u, color),
            glyph => icons::symbol(glyph, 38. * u, color),
        };
        let area = [0., top + n as f32 * (high + GAP), wide, high];
        let key = format!("stack-{page}-{j}");
        let face = button(&mut p, area, key, name, on, inside)
            .on_press(move |s: &mut Deck| stacks::choose(s, page, j));
        p.add(face)
    }
    p.done()
}

/// Draws a widget, and what belongs to the stack it is in front of.
pub(super) fn face(
    s: &Deck,
    page: usize,
    i: usize,
    item: Widget,
    [width, height]: [f32; 2],
    long: f32,
    preview: bool,
) -> (El, f32, f32) {
    let slot = page * 4 + i;
    if !item.stacked() {
        return widget_face(s, item, slot, width, height, long, preview);
    }
    let side = width * layout::RAIL as f32 / item.w as f32;
    let (inner, u) = (item.inner(), long / 2560.);
    let (front, cw, ch) = widget_face(s, inner, slot, width - side, height, long, preview);
    let front = el()
        .size(width - side, height)
        .center()
        .key(format!("front-{i}"))
        .child(front);
    let front = flair::arrive(front);
    let buttons = themes::outside(|| rail(s, page, i, u, side, height));
    let whole = el()
        .size(width, height)
        .child(front)
        .child(buttons.absolute(width - side + GAP * u / 2., 0.));
    (whole, cw, ch)
}

/// A finger that goes up or down changes the widget, and one that goes sideways the screen.
/// A list below the finger scrolls instead.
pub(super) fn swipe(area: El, i: usize, u: f32) -> El {
    area.on_drag(move |s: &mut Deck, d, tx| {
        let up = matches!(d.phase, rune::Phase::Up) && !d.cancelled && !d.escaped;
        let far = d.dy.abs() > 60. * u && d.dy.abs() > d.dx.abs();
        if up && far && d.data_xy[0] != 1. {
            stacks::step(s, s.page, i, if d.dy < 0. { 1 } else { -1 });
            tx.animated();
            return;
        }
        page_drag(s, d, tx, u, &|_| {})
    })
    .claims_drag_axis(false)
}

/// The screen with a new widget of this kind at the place of another one, in front of it.
pub fn share(s: &Deck, i: usize, kind: usize) -> Option<(Vec<Widget>, usize)> {
    let mut new = blank(kind, 0, 0, s.tall);
    new.mode = u8::from(kinds::is_sensors(kind));
    layout::put(&s.layouts[s.page], i, new)
}

/// What shares the place of a widget, at the end of its settings.
pub fn stack_settings(s: &Deck, i: usize, k: &Kit) -> El {
    let page = s.page;
    let list = &s.layouts[page];
    let Some(item) = list.get(i).copied() else {
        return el();
    };
    let mut all = col().w_full().mt(18.).gap(8.).key("stack-settings");
    all = all
        .child(body(t!("stacks-title")))
        .child(muted(t!("stacks-help")).w_full().wrap());
    let members = layout::members(list, i);
    let room = members.len() < layout::MOST;
    if item.stacked() {
        for j in members {
            let name = layout::name(list[j].kind);
            let on = !list[j].stack.behind;
            all = all.child(
                controls::navigation(row().w_full().h(38.).px(12.).center_y(), on)
                    .key(format!("stack-row-{j}"))
                    .role("button")
                    .label(name)
                    .a11y_selected(on)
                    .child(body(name).shrink().min_w(0.).truncate_fade())
                    .on_press(move |s: &mut Deck| {
                        stacks::choose(s, page, j);
                        select(s, j)
                    }),
            )
        }
        let alone = !item.stack.by_hand;
        let toggle = controls::toggle(t!("stacks-alone"), alone)
            .on_toggle(move |s: &mut Deck| {
                let all = layout::members(&s.layouts[page], i);
                for j in all {
                    s.layouts[page][j].stack.by_hand = alone
                }
                save(s)
            })
            .build(k)
            .key("stack-alone");
        all = all.child(controls::setting(
            t!("stacks-alone"),
            t!("stacks-alone-help"),
            toggle,
        ))
    }
    if room {
        let add = move |s: &mut Deck| prefs::beside(s, i);
        all = all.child(row().child(controls::action(k, t!("stacks-add"), add).key("stack-add")))
    }
    all
}
