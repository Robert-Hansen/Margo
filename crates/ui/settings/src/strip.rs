//! Comfort on the touch display: dimming while nobody is around, and the dots that show
//! which screen is open.
pub use margo_ui_profiles::strip::*;

use super::*;

use controls::choice_action;
use std::time::Instant;

/// Minutes without any input before the display dims. Zero never dims.
const MINUTES: [u16; 5] = [0, 5, 10, 20, 60];
const NAMES: [&str; 5] = [
    id!("prefs-dim-never"),
    id!("common-minutes-short", 5),
    id!("common-minutes-short", 10),
    id!("common-minutes-short", 20),
    id!("common-hours", 1),
];

fn change(s: &mut Deck, edit: impl Fn(&mut Strip)) {
    edit(&mut s.strip);
    if profiles::stored()
        && profiles::write(0, FILE, &serde_json::to_vec(&s.strip).unwrap()).is_err()
    {
        s.status = t!("prefs-display-not-saved").into()
    }
}

fn settings(s: &Deck, w: f32, k: &Kit) -> El {
    let picked = MINUTES.iter().position(|m| *m == s.strip.minutes);
    let names = NAMES.map(language::named);
    let dim = setting(
        t!("prefs-dim"),
        t!("prefs-dim-help"),
        choice_action(
            k,
            "strip-dim",
            &names.each_ref().map(String::as_str),
            picked.unwrap_or(0),
            |s, i| change(s, |v| v.minutes = MINUTES[i]),
        ),
    );
    let mut rows = vec![also(dim, t!("prefs-dim-words"))];
    if s.strip.minutes > 0 {
        rows.push(setting(
            t!("prefs-while-dimmed"),
            "",
            choice_action(
                k,
                "strip-clock",
                &[
                    t!("prefs-dim-darker"),
                    t!("prefs-dim-clock"),
                    t!("savers-screensaver"),
                ],
                if s.strip.saver.is_some() {
                    2
                } else {
                    s.strip.clock as usize
                },
                |s, i| {
                    change(s, |v| {
                        v.saver = (i == 2).then(|| v.saver.unwrap_or(Saver::Koi));
                        if i < 2 {
                            v.clock = i == 1
                        }
                    })
                },
            ),
        ))
    }
    group(w, rows)
}

/// What happens while nobody is there, for the page Displays.
pub fn away(s: &Deck, k: &Kit) -> El {
    let v = &s.strip;
    let time = if v.minutes == 60 {
        t!("common-hours", count = 1)
    } else {
        t!("common-minutes", count = v.minutes)
    };
    let text = match v.saver {
        _ if v.minutes == 0 => t!("prefs-away-never").into(),
        Some(saver) => t!("prefs-away-saver", name = saver.name(), time = time),
        None if v.clock => t!("prefs-away-clock", time = time),
        None => t!("prefs-away-dims", time = time),
    };
    let button = controls::action(k, t!("common-change"), |s| prefs::go(s, SAVERS));
    let line = setting(t!("prefs-away"), &text, button.key("open-savers"));
    also(line, t!("prefs-away-words"))
}

/// Where the card for what needs somebody comes up, and who may use it.
pub fn needs(s: &Deck, k: &Kit) -> [El; 2] {
    let v = s.strip;
    let side = choice_action(
        k,
        "needs-side",
        &[t!("needs-left"), t!("needs-right")],
        usize::from(!v.left),
        |s, i| change(s, |v| v.left = i == 0),
    );
    let agents = controls::toggle(t!("needs-agents"), v.agents)
        .on_toggle(|s: &mut Deck| change(s, |v| v.agents = !v.agents))
        .build(k)
        .key("needs-agents");
    [
        setting(t!("needs-side"), t!("needs-side-help"), side),
        setting(t!("needs-agents"), t!("needs-agents-help"), agents),
    ]
}

/// A screensaver with the time now. It moves in the place `moves`, or shows one picture.
pub fn picture(s: &Deck, saver: Saver, moves: Option<themes::motion::Place>, w: f32, h: f32) -> El {
    let form = if s.options.twelve { "%-I:%M" } else { "%H:%M" };
    let now = themes::clock().format(form).to_string();
    themes::motion::moving(moves, || saver.draw(&now, w, h))
}

/// A picture with the form of the display, as large as it fits.
fn small(s: &Deck, w: f32) -> [f32; 2] {
    let (dw, dh) = s.displays.get(s.selected).map_or((2560, 720), |d| d.size);
    let form = dw.max(1) as f32 / dh.max(1) as f32;
    let high = (w / form).min(w * 0.62);
    [high * form, high]
}

fn pick(s: &mut Deck, saver: Saver) {
    change(s, |v| {
        v.saver = Some(saver);
        // Without this nobody would ever see it.
        if v.minutes == 0 {
            v.minutes = Strip::default().minutes
        }
    })
}

/// Shows it on the display for a while, or ends that.
fn attempt(s: &mut Deck) {
    s.strip.trying = (!s.strip.tried()).then(Instant::now);
    s.strip.dim = s.strip.tried();
    sync(s)
}

pub fn page(s: &Deck, w: f32, k: &Kit) -> El {
    let side = 300f32.min(w * 0.4);
    let left = w - side - 32.;
    let cell = (left - 8. - 18.) / 2.;
    // The last choice is remembered while the display never dims.
    let used = s.strip.minutes > 0;
    let mut gallery = row().w(left).flex_wrap().gap(18.).pl(4.).pt(4.);
    for saver in Saver::ALL {
        let on = used && s.strip.saver == Some(saver);
        let [pw, ph] = small(s, cell);
        let version = (themes::clock().timestamp() / 60, s.options, pw.to_bits());
        let still = rune::memo(format!("saver-{saver:?}"), version, || {
            picture(s, saver, None, pw, ph).inert().a11y_hidden()
        });
        let ring = controls::mark().alpha(if on { 1. } else { 0. });
        let card = col()
            .w(cell)
            .gap(8.)
            .radius(12.)
            .child(
                el().size(pw, ph)
                    .child(el().size(pw, ph).clip_rounded(10.).child(still))
                    .child(
                        el().absolute(-3., -3.)
                            .size(pw + 6., ph + 6.)
                            .radius(13.)
                            .border(2., ring)
                            .inert(),
                    ),
            )
            .child(body(saver.name()))
            .role("radio")
            .label(saver.name())
            .a11y_selected(on)
            .focusable(true)
            .cursor(rune::Cursor::Pointer)
            .key(format!("saver-{saver:?}").to_lowercase())
            .on_press(move |s: &mut Deck| pick(s, saver));
        gallery = gallery.child(findable(card, saver.name(), saver.about()))
    }
    let shown = s.strip.saver.unwrap_or(Saver::Koi);
    let [pw, ph] = small(s, side);
    let moves = (!s.chart_settings.still).then_some(themes::motion::Place::Window);
    let chosen = used && s.strip.saver.is_some();
    let ready = chosen && s.active && s.output.is_some();
    let help = if ready {
        t!("savers-wake")
    } else if chosen {
        t!("savers-try-hidden")
    } else {
        t!("savers-try-choose")
    };
    let name = if s.strip.tried() {
        t!("common-stop")
    } else {
        t!("savers-try")
    };
    let attempt = controls::button(name)
        .control_size(rune_kit::ControlSize::Large)
        .disabled(!ready)
        .on_press(attempt)
        .build(k)
        .key("saver-try");
    let detail = col()
        .w(side)
        .gap(12.)
        .child(
            text(shown.name())
                .font(TextStyle::new(18., 600.))
                .color(ui(0.98)),
        )
        .child(
            el().size(pw, ph)
                .clip_rounded(10.)
                .child(picture(s, shown, moves, pw, ph).inert().a11y_hidden()),
        )
        .child(body(shown.about()).w_full().wrap())
        .child(findable(row().child(attempt), t!("savers-try"), ""))
        .child(muted(help).w_full().wrap());
    col()
        .w(w)
        .gap(22.)
        .child(settings(s, w, k))
        .child(row().w(w).gap(32.).child(gallery).child(detail))
        .child(el().h(16.))
}

pub fn page_scene(s: &mut Deck) {
    s.strip.saver = Some(Saver::Starlings);
    s.panel = SAVERS
}
