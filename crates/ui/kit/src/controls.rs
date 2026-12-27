//! Shared controller styling. Builders keep Rune Kit's native keyboard,
//! accessibility and popup behavior available at each call site.
pub use margo_core::controls::*;

use super::*;
use rune_kit::{Button, Combobox, ComboboxOption, ComboboxState, ControlSize, SegmentedControl};

/// Width of the settings beside the display.
pub const SIDE: f32 = 288.;
thread_local! {static NARROW:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}

pub fn narrow() -> bool {
    NARROW.get()
}

/// Draw settings for the column beside the display: a control goes below its name.
pub fn beside<T>(draw: impl FnOnce() -> T) -> T {
    NARROW.set(true);
    let result = draw();
    NARROW.set(false);
    result
}

/// The room for a field that shares its line with a short button.
pub const FIELD: f32 = SIDE - 78.;

/// Text on `mark`.
pub fn on_mark() -> Color {
    if LIGHT.get() { ink(1.) } else { ink(0.2) }
}

pub fn kit(light: bool) -> Kit {
    let mut k = Kit::neutral(!light);
    k.metrics.popover = Some(rune_kit::PopoverMetrics {
        border_width: 0.,
        ..rune_kit::PopoverMetrics::kit(&k)
    });
    k.metrics.dialog = Some(rune_kit::DialogMetrics {
        radius: 18.,
        ..rune_kit::DialogMetrics::kit(&k)
    });
    k.metrics.menu = Some(rune_kit::MenuMetrics {
        standard_inner_border: 0.,
        border_width: 0.,
        ..rune_kit::MenuMetrics::kit(&k)
    });
    k.elevation.floating = k.elevation.md.clone();
    k.motion.overlay = rune::Spring::new(0.20, 0.);
    k.radius.xs = 5.;
    k.radius.sm = 7.;
    k.radius.md = 9.;
    k.radius.lg = 13.;
    k.radius.xl = 18.;
    k.c.bg_contrast = mark();
    k.c.text_contrast = on_mark();
    k.c.bg_accent = mark();
    k.c.knob_on = on_mark();
    k.metrics.button = Some({
        let mut m = rune_kit::ButtonMetrics::kit(&k);
        m.regular.height = 30.;
        m.regular.radius = 9.;
        m.large.height = 38.;
        m.large.padding_x = 18.;
        m.large.radius = 12.;
        m
    });
    k.segments_fit_labels = true;
    k.metrics.segmented = Some(rune_kit::SegmentedMetrics {
        height: 36.,
        radius: 11.,
        inset: 3.,
        padding_x: 8.,
        ..rune_kit::SegmentedMetrics::kit(&k)
    });
    k.metrics.segmented_look = Some(rune_kit::SegmentedLook {
        track_fill: ui(0.235),
        track_border_width: 0.,
        track_border_color: ui(0.235),
        indicator_fill: if light { ink(1.) } else { ui(0.34) },
        indicator_border_width: 0.,
        indicator_border_color: ui(0.34),
        active_ink: ui(0.97),
        inactive_ink: ui(0.76),
        flat: true,
    });
    k.c.border_focus = focus_color(light);
    k.c.bg_button_neutral = ui(0.34);
    if light {
        k.c.layer_04 = oklcha(0.69, 0.015, 280., 1.);
        k.c.knob = ink(1.);
    } else {
        k.c.bg_base = ui(0.235);
        k.c.bg_deep = ui(0.2);
        k.c.layer_01 = ui(0.268);
        k.c.layer_02 = ui(0.3);
        k.c.layer_03 = ui(0.33);
        k.c.layer_04 = ui(0.42);
        k.c.knob = ink(1.);
        k.c.text_base = ui(0.96);
        k.c.text_muted = ui(0.76);
        k.c.text_accent = brand();
        k.c.surface_base = ui(0.235);
        k.c.surface_float = ui(0.29);
        k.c.surface_hover = ui(0.335);
        k.c.border_base = ui(0.355);
        k.c.border_muted = ui(0.30);
    }
    k
}

// Keep dismissal and focus handlers on the original Rune surfaces.
pub fn popup_motion(mut surface: El) -> El {
    let key = surface.key.as_deref().unwrap_or_default().to_owned();
    if let Some(name) = key
        .strip_suffix("-content")
        .or_else(|| key.strip_suffix("-menu"))
    {
        let enter = name.to_owned();
        let exit = enter.clone();
        surface = surface
            .on_mount(move |s: &mut Deck, tx| s.arrows.target(&enter, true, tx))
            .on_unmount(move |s: &mut Deck, tx| s.arrows.target(&exit, false, tx));
    }

    let transition = if key.ends_with("-menu") {
        // Rune Kit sets instant_changes on anchored menus, including their exits.
        surface.flags.set(rune::el::ElFlags::INSTANT_CHANGES, false);
        rune::Transition::scale_anchor(0.96, rune::Vec2::new(0., 0.))
    } else if key.ends_with("-content") {
        // Keep Rune's placement-aware transform when a dropdown flips upwards.
        return reveal(surface);
    } else if key.ends_with("-layer") {
        rune::Transition::scale(0.975)
    } else if key.ends_with("-scrim") {
        rune::Transition::opacity()
    } else {
        return surface;
    };
    reveal(surface.transition(transition))
}

fn reveal(surface: El) -> El {
    surface
        .animated_changes()
        .enter_in_instant()
        .transition_motion(
            rune::Curve::tween(0.24, rune::Easing::EASE_OUT),
            rune::Curve::tween(0.18, rune::Easing::EASE_IN),
        )
}

pub fn search_panel(panel: El) -> El {
    reveal(
        panel.transition(rune::Transition::opacity().combined(rune::Transition::offset(0., -4.))),
    )
}

pub fn field(name: impl Into<String>, edit: &rune::TextEdit) -> rune_kit::TextInput {
    rune_kit::TextInput::new(edit).label(name).width(None)
}

/// Puts a small x into a field that has text. The kit only draws it, so what it does is said
/// here: `empty` takes the text away, and the field called `key` keeps the keyboard.
pub fn clearable(
    field: rune_kit::TextInput,
    name: &str,
    key: impl Into<String>,
    empty: impl Fn(&mut Deck) + 'static,
) -> rune_kit::TextInput {
    let key = key.into();
    field
        .clear_button()
        .clear_button_label(name)
        .on_action(move |s: &mut Deck, tx| {
            empty(s);
            tx.focus(key.clone(), false)
        })
}

pub fn button(name: impl Into<String>) -> Button {
    Button::new(name).control_size(ControlSize::Regular)
}

/// The ground of a message with buttons, which stand out from it in both colors of the window.
pub fn card(el: El) -> El {
    el.fill(ui(if LIGHT.get() { 0.25 } else { 0.3 }))
        .border(1., ui(0.34))
}

pub fn toggle(name: &str, on: bool) -> flair::Toggle {
    flair::Toggle::new(name, on)
}

fn disclosure(s: &Deck, key: &str, open: bool) -> El {
    let v = s
        .arrows
        .turns
        .get(key)
        .map_or(if open { 1. } else { 0. }, |t| t.position);
    let angle = v * v * (3. - 2. * v) * std::f32::consts::PI;
    el().key("chevron")
        .size(16., 16.)
        .center()
        .a11y_hidden()
        .child(icons::symbol("disclosure", 16., ui(0.82)))
        .rotate(angle)
        .rotate_motion(rune::Anim::INSTANT)
}

pub trait SelectField {
    fn build_select(self, s: &Deck, k: &Kit, layer: &mut Vec<El>) -> El;
}

impl SelectField for Combobox<Deck> {
    fn build_select(self, s: &Deck, k: &Kit, layer: &mut Vec<El>) -> El {
        fn turn(node: &mut El, s: &Deck, key: &str, open: bool) {
            if node.key.as_deref() == Some("chevron") {
                *node = disclosure(s, key, open)
            } else {
                for child in &mut node.children {
                    turn(child, s, key, open)
                }
            }
        }

        let before = layer.len();
        let mut field = self.build(k, layer);
        if let Some(key) = field
            .key
            .as_deref()
            .and_then(|id| id.strip_suffix("-trigger"))
            .map(str::to_owned)
        {
            turn(&mut field, s, &key, layer.len() > before);
        }
        field
    }
}

pub fn menu(
    s: &Deck,
    k: &Kit,
    key: &'static str,
    label: &str,
    caption: Option<&str>,
    open: bool,
    show: fn(&mut Deck),
) -> rune_kit::Menu {
    let trigger = format!("{key}-button");
    let mut button = button(caption.unwrap_or("•••"));
    if caption.is_some() {
        button = button.trailing(disclosure(s, key, open));
    }
    rune_kit::Menu::new(key)
        .label(label)
        .trigger(
            button
                .on_press(move |s: &mut Deck, tx: &mut Tx| {
                    show(s);
                    tx.focus(format!("{key}-item0"), true);
                })
                .build(k)
                .clickable()
                .key(trigger.clone()),
        )
        .focus_return(trigger)
        .open(open)
}

pub fn select(
    key: impl Into<String>,
    state: &ComboboxState,
    options: &[ComboboxOption],
    access: impl Fn(&mut Deck) -> &mut ComboboxState + 'static,
) -> Combobox<Deck> {
    let key = key.into();
    let preferred: f32 = match key.as_str() {
        "widget-font" | "sensor-a" | "sensor-b" | "sensor-c" | "sensor-d" => 280.,
        "profiles" => 240.,
        "rule-profile" => 180.,
        "rule-source" => 202.,
        _ => 192.,
    };
    // Leave room for the search field, panel padding and viewport margin.
    // If even three rows won't fit, let Rune flip the menu above the trigger.
    let mut height = preferred;
    if state.is_open()
        && let Some((_, window)) = rune::memo::window_size()
        && let Some([_, top, _, h]) = rune::memo::window_layout(&format!("{key}-trigger"))
    {
        let below = window - top - h - 68.;
        if below >= 84. {
            height = height.min(below.floor())
        }
    }
    Combobox::new(key, state, options, access)
        .placement(rune_kit::Placement::BottomStart)
        .max_height(height)
        .animate_filtering(true)
        .empty_message(t!("common-no-matches"))
        .search_placeholder(t!("common-search"))
}

pub fn segments<T: AsRef<str>>(items: &[T], selected: Option<usize>) -> SegmentedControl {
    SegmentedControl::new(items, selected)
}

pub fn icon_button(name: &str, symbol: &str, c: Color) -> El {
    el().size(32., 28.)
        .center()
        .radius(7.)
        .role("button")
        .label(name.to_owned())
        .help(name.to_owned())
        .focusable(true)
        .clickable()
        .hover(mark().alpha(0.09))
        .press(mark().alpha(0.18))
        .child(icons::symbol(symbol, 17., c))
}

pub fn interactive(el: El, disabled: bool) -> El {
    el.disabled(disabled).feedback().cursor(if disabled {
        rune::Cursor::NotAllowed
    } else {
        rune::Cursor::Pointer
    })
}

pub fn navigation(el: El, selected: bool) -> El {
    let base = el
        .radius(10.)
        .cursor(rune::Cursor::Pointer)
        .focusable(true)
        .feedback();
    let base = base.hover(mark().alpha(0.05)).press(mark().alpha(0.11));
    if selected { base.fill(ui(0.34)) } else { base }
}

pub fn section(title: &str) -> El {
    let line = text(title.to_owned())
        .font(TextStyle::new(15., 560.))
        .color(ui(0.94))
        .mt(4.);
    finder::heading(line, title)
}

pub fn body(t: impl Into<String>) -> El {
    text(t.into())
        .font(TextStyle::new(13.5, 500.))
        .color(ui(0.95))
}

pub fn muted(t: impl Into<String>) -> El {
    text(t.into())
        .font(TextStyle::new(12.5, 450.))
        .color(ui(0.74))
}

pub fn group(w: f32, rows: Vec<El>) -> El {
    grouped_rows(w, rows, false)
}

pub fn selectable_group(w: f32, rows: Vec<El>) -> El {
    grouped_rows(w, rows, true).clip_rounded(12.)
}

fn grouped_rows(w: f32, rows: Vec<El>, full_width: bool) -> El {
    let mut list = col().w(w);
    for (i, r) in rows.into_iter().enumerate() {
        if i > 0 {
            list = list.child(
                el().h(1.)
                    .w(w - if full_width { 24. } else { 0. })
                    .ml(if full_width { 12. } else { 0. })
                    .fill(ui(0.34)),
            )
        }
        list = list.child(if full_width { r.px(12.) } else { r })
    }
    list
}

/// A line with a name and its control. The search of Preferences finds it by itself.
pub fn setting(name: &str, desc: &str, action: El) -> El {
    let line = if narrow() {
        stacked(name, desc, action)
    } else {
        level(name, desc, action)
    };
    finder::line(line, name)
}

/// One line of a list, with a small button to take it out.
pub fn entry(title: &str, about: &str, key: String, remove: impl Fn(&mut Deck) + 'static) -> El {
    let mut text = col().min_w(0.).shrink().child(body(title).wrap());
    if !about.is_empty() {
        text = text.child(muted(about).wrap())
    }
    let button = icon_button(t!("common-remove"), "close", ui(0.74));
    row()
        .w_full()
        .min_h(36.)
        .pl(12.)
        .pr(4.)
        .py(4.)
        .gap(8.)
        .center_y()
        .justify_between()
        .child(text)
        .child(button.on_press(remove).key(key))
}

/// The lines below each other.
pub fn entries(lines: Vec<El>) -> El {
    let list = col().w_full().py(4.).radius(10.).fill(ui(0.34));
    col().w_full().py(8.).child(list.children(lines))
}

fn level(name: &str, desc: &str, action: El) -> El {
    let mut title = col().gap(2.).min_w(0.).shrink().child(body(name).wrap());
    if !desc.is_empty() {
        title = title.child(muted(desc).wrap())
    }
    row()
        .w_full()
        .gap(10.)
        .min_h(if desc.is_empty() { 50. } else { 62. })
        .py(9.)
        .center_y()
        .justify_between()
        .child(title)
        .child(action)
}

/// A setting in the column beside the display. A switch or a short text stays on the line
/// of the name, everything else gets a line of its own.
fn stacked(name: &str, desc: &str, action: El) -> El {
    let short = action.role == el().role("switch").role || action.text.is_some();
    let title = body(name).min_w(0.).shrink().wrap();
    let note = |list: El| {
        if desc.is_empty() {
            list
        } else {
            list.child(muted(desc).w_full().wrap())
        }
    };
    let list = col().w_full().py(12.).gap(8.);
    if short {
        let line = row().w_full().center_y().justify_between().gap(10.);
        note(list.child(line.child(title).child(action)))
    } else {
        note(list.child(title)).child(action.flex_wrap())
    }
}

pub fn choice(
    k: &Kit,
    key: &str,
    items: &[&str],
    index: usize,
    f: impl Fn(&mut Deck, usize) + Clone + 'static,
) -> El {
    choice_action(k, key, items, index, move |s, i| {
        f(s, i);
        save(s)
    })
}

pub fn choice_action(
    k: &Kit,
    key: &str,
    items: &[&str],
    index: usize,
    f: impl Fn(&mut Deck, usize) + Clone + 'static,
) -> El {
    let width = if narrow() {
        SIDE
    } else if items.len() >= 5 {
        460.
    } else if items.len() == 3 && items.iter().any(|label| label.chars().count() >= 9) {
        354.
    } else if items[0] == t!("sensors-gauge") {
        182.
    } else {
        276.
    };
    let all = segments(items, Some(index)).width(Some(width));
    if all.labels_fit(k) || items.len() < 3 {
        return all
            .on_pick(move |s: &mut Deck, i: usize, _: &mut Tx| f(s, i))
            .build(k)
            .clickable()
            .key(key.to_string());
    }
    // Words that do not fit on one line get a second one, so none is cut short.
    let half = items.len().div_ceil(2);
    let mut lines = col().gap(6.);
    for (n, part) in items.chunks(half).enumerate() {
        let (f, from) = (f.clone(), n * half);
        let chosen = index.checked_sub(from).filter(|i| *i < part.len());
        lines = lines.child(
            segments(part, chosen)
                .width(Some(width))
                .on_pick(move |s: &mut Deck, i: usize, _: &mut Tx| f(s, from + i))
                .build(k)
                .clickable()
                .key(format!("{key}-{n}")),
        )
    }
    lines.key(key.to_string())
}

pub trait Feedback {
    fn clickable(self) -> Self;
    fn feedback(self) -> Self;
}

impl Feedback for El {
    fn clickable(self) -> Self {
        self.cursor(rune::Cursor::Pointer).feedback()
    }

    fn feedback(self) -> Self {
        let ease = |seconds| rune::Curve::tween(seconds, rune::Easing::EASE_OUT);
        self.hover_motion(ease(0.10), ease(0.16))
            .press_motion(ease(0.055), ease(0.14))
    }
}

pub fn constrained(button: Button, k: &Kit, disabled: bool, reason: &str) -> El {
    let el = interactive(button.disabled(disabled).build(k), disabled);
    if disabled {
        el.help(reason.to_owned())
    } else {
        el
    }
}

pub fn action(k: &Kit, name: &str, f: impl Fn(&mut Deck) + 'static) -> El {
    button(name).on_press(f).build(k).clickable()
}

/// A button for what cannot be undone. It has to be held.
pub fn hold(k: &Kit, name: &str, key: &str, f: impl Fn(&mut Deck) + 'static) -> El {
    let face = button(name).on_press(|_: &mut Deck| {}).build(k);
    flair::hold(face.clickable(), key, 8., f)
}

pub fn dialog(key: &str, title: impl Into<String>, width: f32) -> rune_kit::Dialog {
    rune_kit::Dialog::new(key, title)
        .open(true)
        .fit()
        .width(width)
        .close_button(false)
        .body_padded(true)
}

pub fn alert(key: &str, title: impl Into<String>, width: f32) -> rune_kit::Dialog {
    rune_kit::Dialog::alert(key, title)
        .open(true)
        .fit()
        .width(width)
        .close_button(false)
        .body_padded(true)
}

pub fn footer() -> El {
    row()
        .w_full()
        .mt(18.)
        .center_y()
        .gap(8.)
        .child(el().grow(1.))
}

pub fn focus_color(light: bool) -> Color {
    if light {
        ink(0.24)
    } else {
        oklcha(0.8, 0.1, 40., 1.)
    }
}
