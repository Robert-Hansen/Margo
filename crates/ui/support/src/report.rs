use super::*;
use rune::ScrollSpec;
use rune_kit::ButtonVariant;
use support::What;

pub fn show(s: &mut Deck) {
    s.support.report = true;
}

pub fn report_dialog(s: &Deck, k: &Kit, w: f32, h: f32, layer: &mut Vec<El>) {
    if !s.support.report {
        return;
    }
    let close = |s: &mut Deck| s.support.report = false;
    let read = move |s: &mut Deck| {
        close(s);
        s.finder.clear();
        s.panel = LOG;
        support::poll(s);
    };
    let copied = s
        .support
        .copied
        .map(|told| t!("support-report-copied", count = told.rows));
    let copy = copied.as_deref().unwrap_or(t!("support-copy"));
    let sign_in = step(
        t!("support-report-sign-in-step"),
        t!("support-report-sign-in-help"),
    )
    .child(
        actions()
            .child(link_button(
                k,
                "report-join",
                t!("support-report-join"),
                "https://github.com/signup".into(),
            ))
            .child(link_button(
                k,
                "report-sign-in",
                t!("support-report-sign-in"),
                "https://github.com/login".into(),
            )),
    );
    let keys = if cfg!(target_os = "macos") {
        "Cmd + V"
    } else {
        "Ctrl + V"
    };
    let help = t!("support-report-open-help", keys = keys);
    let mut finish = step(t!("support-report-open-step"), &help);
    finish = finish.child(match s.release.repository {
        Some(address) => actions().child(
            press(
                k,
                "report-open",
                t!("support-report-open"),
                ButtonVariant::Contrast,
            )
            .on_press(move |s: &mut Deck| {
                let facts = support::facts(s).text();
                let errors = support::errors(&s.support.lines());
                let link = support::link(address, &facts, &errors, support::LINK_LIMIT);
                platform::open_link(&link)
            }),
        ),
        None => muted(t!("support-report-no-project")).w_full().wrap(),
    });
    let wide = w * s.zoom.get() >= 900.;
    let close_button = || button(k, "report-close", t!("common-close")).on_press(close);
    let steps = col()
        .min_w(0.)
        .grow(1.)
        .px(32.)
        .pt(28.)
        .pb(28.)
        .gap(18.)
        .child(
            text(t!("support-report"))
                .mb(-11.)
                .font(TextStyle::new(23., 650.))
                .color(ui(0.98))
                .w_full()
                .wrap(),
        )
        .child(
            text(t!("support-report-public"))
                .font(TextStyle::new(14., 450.))
                .color(ui(0.75))
                .w_full()
                .wrap(),
        )
        .child(numbered("1", sign_in))
        .child(numbered(
            "2",
            step(
                t!("support-report-copy-step"),
                t!("support-report-copy-help"),
            )
            .child(
                actions()
                    .child(button(k, "report-copy", copy).on_press(copy_report))
                    .child(button(k, "report-read", t!("support-report-read")).on_press(read)),
            ),
        ))
        .child(numbered("3", finish))
        .children(wide.then(|| actions().child(close_button())));
    let form = form();
    let content = if wide {
        row().w_full().child(steps).child(form.w(340.))
    } else {
        col().w_full().child(steps).child(form.w_full())
    };
    let scroll = col()
        .w_full()
        .min_h(0.)
        .max_h(if wide { h - 62. } else { h - 126. })
        .key("report-scroll")
        .scroll(ScrollSpec::default())
        .child(content);
    let panel = col()
        .w_full()
        .radius(18.)
        .clip_rounded(18.)
        .border(1., ui(0.42))
        .child(scroll)
        .children((!wide).then(|| {
            row()
                .w_full()
                .px(24.)
                .py(12.)
                .fill(ui(0.26))
                .child(close_button())
        }));
    controls::dialog("report", t!("support-report"), (w - 48.).min(900.))
        .header(false)
        .body_padded(false)
        .on_close(close)
        .child(panel)
        .build(k, layer);
}

fn copy_report(s: &mut Deck, tx: &mut Tx) {
    let text = support::paste(&support::facts(s), &s.support.lines());
    copy::take(s, tx, What::Log, text)
}

fn actions() -> El {
    row().w_full().flex_wrap().gap(8.).center_y().pt(6.)
}

fn numbered(n: &str, step: El) -> El {
    row()
        .w_full()
        .gap(12.)
        .child(
            el().size(27., 27.)
                .radius(14.)
                .fill(ui(0.35))
                .center()
                .child(body(n)),
        )
        .child(step.grow(1.).min_w(0.))
}

fn step(title: &str, help: &str) -> El {
    col()
        .gap(4.)
        .child(
            text(title)
                .font(TextStyle::new(16., 650.))
                .color(ui(0.96))
                .w_full()
                .wrap(),
        )
        .child(
            text(help)
                .font(TextStyle::new(14., 450.))
                .color(ui(0.75))
                .w_full()
                .wrap(),
        )
}

fn form() -> El {
    let mut preview = col()
        .gap(16.)
        .px(26.)
        .py(30.)
        .fill(ui(0.23))
        .child(body(t!("support-report-form")).w_full().wrap());
    for (name, hint, height, lines) in [
        (
            t!("support-report-title"),
            t!("support-report-write"),
            24.,
            0,
        ),
        (
            t!("support-report-what"),
            t!("support-report-write"),
            44.,
            0,
        ),
        (t!("support-report-how"), t!("support-report-write"), 44., 0),
        (
            t!("support-report-computer"),
            t!("support-report-filled"),
            65.,
            5,
        ),
        (
            t!("support-report-errors"),
            t!("support-report-filled"),
            34.,
            2,
        ),
        (t!("support-report-log"), t!("support-report-paste"), 34., 2),
    ] {
        let write = hint == t!("support-report-write");
        let paste = hint == t!("support-report-paste");
        let (badge, tint) = if write {
            (brand(), ink(0.17))
        } else if paste {
            (controls::mark(), controls::on_mark())
        } else {
            (ui(0.38), ui(0.95))
        };
        preview = preview.child(
            col()
                .w_full()
                .gap(3.)
                .child(
                    row()
                        .w_full()
                        .flex_wrap()
                        .gap(6.)
                        .child(
                            text(name)
                                .font(TextStyle::new(13., 600.))
                                .color(ui(0.95))
                                .min_w(0.)
                                .grow(1.)
                                .wrap(),
                        )
                        .child(
                            el().px(6.).py(2.).radius(12.).fill(badge).child(
                                text(hint)
                                    .font(TextStyle::new(12., 500.))
                                    .min_w(0.)
                                    .wrap()
                                    .color(tint),
                            ),
                        ),
                )
                .child(preview_field(height, write, lines)),
        );
    }
    preview
}

fn preview_field(height: f32, write: bool, lines: usize) -> El {
    col()
        .w_full()
        .h(height)
        .radius(4.)
        .border(1., if write { brand() } else { ui(0.43) })
        .px(9.)
        .gap(6.)
        .justify_center()
        .children(
            [193., 145., 222., 163., 123.]
                .into_iter()
                .take(lines)
                .map(|w| el().w(w).max_w_full().h(4.).radius(2.).fill(ui(0.53))),
        )
}

pub(super) fn button(k: &Kit, key: &str, name: &str) -> El {
    press(k, key, name, ButtonVariant::Neutral)
}

pub(super) fn press(k: &Kit, key: &str, name: &str, variant: ButtonVariant) -> El {
    controls::button(name)
        .variant(variant)
        .build(k)
        .clickable()
        .key(key.to_owned())
}

pub(super) fn link_button(k: &Kit, key: &str, label: &str, url: String) -> El {
    button(k, key, label).on_press(move |_: &mut Deck| platform::open_link(&url))
}
