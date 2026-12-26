use super::*;

pub fn chrome() -> El {
    let mut bar = row().center_y().gap(2.);
    for (i, (name, glyph)) in [
        (t!("window-minimize"), "minimize"),
        (t!("window-maximize"), "maximize"),
        (t!("common-close"), "close"),
    ]
    .into_iter()
    .enumerate()
    {
        bar = bar.child(
            el().size(36., 32.)
                .radius(6.)
                .role("button")
                .label(name)
                .center()
                .focusable(true)
                .cursor(rune::Cursor::Pointer)
                .hover(if i == 2 {
                    oklcha(0.57, 0.21, 26., 1.)
                } else {
                    ui(0.34)
                })
                .press(ui(0.45))
                .feedback()
                .child(icons::symbol(glyph, 16., ui(0.9)))
                .on_press(move |s: &mut Deck, tx: &mut Tx| {
                    let hide = match i {
                        0 => s.setup.startup.hide_on_minimize(),
                        2 => s.setup.startup.hide_on_close(),
                        _ => false,
                    };
                    if i != 1 {
                        s.setup.startup.window.flush();
                    }
                    if hide && let Some(app) = &s.identify.app {
                        app.hide();
                        return;
                    }
                    match i {
                        0 => tx.minimize(),
                        1 => tx.toggle_maximized(),
                        _ => tx.close_window(),
                    }
                }),
        )
    }
    bar
}

pub fn create_screen(s: &mut Deck, tx: &mut Tx) {
    add_screen(s);
    tx.scroll_into_view(screens::row_key(s, s.page));
}
