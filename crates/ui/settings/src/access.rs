pub use margo_ui_profiles::access::*;

use super::*;

fn toggle(s: &mut Deck) {
    if s.access.viewer || s.access.user.is_empty() {
        return;
    }
    let owner = (!s.access.locked).then_some(&s.access.user);
    if profiles::write(0, POLICY, &serde_json::to_vec(&owner).unwrap()).is_err() {
        s.status = t!("prefs-permissions-not-saved").into();
        return;
    }
    s.access.locked = !s.access.locked;
    audit(s, "restrict editing", s.access.locked);
    s.status = notices::done(t!("prefs-permissions-saved"));
}

pub fn settings(s: &Deck, w: f32, k: &Kit) -> El {
    let control = controls::toggle(t!("prefs-only-i-edit"), s.access.locked)
        .on_toggle(toggle)
        .build(k);
    let control = if s.access.user.is_empty() {
        el().child(control.inert()).help(t!("prefs-no-account"))
    } else {
        control.clickable()
    };
    group(
        w,
        vec![
            also(
                setting(
                    t!("prefs-only-i-edit"),
                    t!("prefs-only-i-edit-help"),
                    control,
                ),
                t!("prefs-only-i-edit-words"),
            ),
            also(
                setting(
                    t!("prefs-activity-log"),
                    t!("prefs-activity-log-help"),
                    muted(&s.access.user),
                ),
                "history",
            ),
        ],
    )
}

pub fn view(s: &Deck, w: f32, h: f32) -> El {
    let width = w - 56.;
    let mut list = col()
        .gap(6.)
        .min_h(0.)
        .grow(1.)
        .scroll(rune::ScrollSpec::default());
    for i in 0..s.layouts.len() {
        list = list.child(
            controls::navigation(
                row()
                    .w_full()
                    .h(42.)
                    .center_y()
                    .child(body(display_name(s, i)).ml(14.)),
                i == s.page,
            )
            .on_press(move |s: &mut Deck| select_page(s, i)),
        );
    }
    let ph = (width * 0.28125).min(h * 0.54);

    col()
        .w_full()
        .h_full()
        .fill(ui(0.15))
        .center()
        .gap(14.)
        .child(
            row()
                .w(width)
                .h(54.)
                .center_y()
                .window_drag()
                .child(body("Margo"))
                .child(el().grow(1.))
                .child(muted(t!("prefs-viewer")))
                .child(el().w(14.))
                .child(chrome()),
        )
        .child(themes::at_rest(|| layout::board(s, s.page, ph / 0.28125, ph, false)).inert())
        .child(list.w(width))
}

pub fn tip(s: &Deck, k: &Kit, bit: u8) -> El {
    let mut r = row().w_full().center_y().gap(10.).h(38.);
    if s.access.tips & bit != 0 {
        return el();
    }
    let msg = if bit == 2 {
        t!("prefs-viewer-help")
    } else if s.active {
        t!("prefs-hint-live")
    } else {
        t!("prefs-hint-choose")
    };
    r = r
        .child(label("i", 17., brand()))
        .child(body(msg))
        .child(el().grow(1.));
    if bit == 1 {
        r = r.child(
            controls::button(t!("prefs-edit-screen"))
                .on_press(|s: &mut Deck| s.panel = s.page + 2)
                .build(k)
                .clickable(),
        )
    }
    r.child(
        controls::button(t!("prefs-dismiss"))
            .on_press(move |s: &mut Deck| {
                s.access.tips |= bit;
                if profiles::write(0, "tips.bin", &[s.access.tips]).is_err() {
                    s.status = t!("prefs-hint-not-saved").into()
                }
            })
            .build(k)
            .clickable(),
    )
}
