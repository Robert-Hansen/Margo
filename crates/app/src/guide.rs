//! The first start: choose a display, then a ready-made screen. Those are also offered on every
//! empty screen.
pub use margo_ui_settings::guide::*;

use super::*;

/// Whether this is the first start, before anything was saved.
pub fn begin(s: &mut Deck) {
    if profiles::stored()
        && !voice::preview()
        && !s.access.viewer
        && !profiles::file(0, "layout.bin").exists()
    {
        s.guide = Some(Step::Display)
    }
}

/// Whether the chosen display is another than the main one. There Margo would cover the desktop
/// all of a sudden, and at every start. Whoever wants that turns it on in the Preferences.
fn aside(s: &Deck) -> bool {
    s.displays.get(s.selected).is_some_and(|d| !d.primary)
}

pub fn finish(s: &mut Deck) {
    s.guide = None;
    s.panel = 2 + s.page;
    s.access.tips |= 1;
    let _ = profiles::write(0, "tips.bin", &[s.access.tips]);
    save(s);
    if !s.active && aside(s) {
        s.setup.pending_output = None;
        start(s)
    }
}

pub fn card(
    key: String,
    on: bool,
    w: f32,
    h: f32,
    inside: El,
    f: impl Fn(&mut Deck) + 'static,
) -> El {
    el().key(key)
        .size(w, h)
        .radius(12.)
        .fill(ui(0.275))
        .border(
            if on { 2.5 } else { 1. },
            if on { controls::mark() } else { ui(0.36) },
        )
        .role("button")
        .focusable(true)
        .cursor(rune::Cursor::Pointer)
        .hover(controls::mark().alpha(0.05))
        .press(controls::mark().alpha(0.1))
        .feedback()
        .child(inside.absolute(0., 0.))
        .on_press(move |s: &mut Deck| f(s))
}

/// One of the screens with made up contents, in its own theme.
fn picture(s: &Deck, ready: &Ready, w: f32) -> El {
    let h = w * 0.28125;
    let version = (s.last, s.options, [w.to_bits(), h.to_bits()]);
    rune::memo(format!("ready-{}", ready.name), version, || {
        themes::trying(ready.theme(), || {
            themes::on_screen(s, 0, || layout::arranged(s, widgets(ready.plan), w, h))
        })
        .inert()
        .a11y_hidden()
    })
}

/// The screen that was chosen here.
fn chosen(s: &Deck) -> Option<&'static Ready> {
    let name = s.sidebar.titles.first()?;
    READY.iter().find(|r| language::text(r.name) == name)
}

/// Take widgets, name and theme from the first screen.
fn clear(s: &mut Deck) {
    s.page = 0;
    s.layouts[0].clear();
    s.looks.remove(&s.names[0]);
    if let Some(t) = s.sidebar.titles.first_mut() {
        t.clear()
    }
}

fn choose(s: &mut Deck, i: usize) {
    clear(s);
    fill(s, i)
}

/// Begin with nothing on the first screen.
fn empty(s: &mut Deck) {
    clear(s);
    layout::select(s, layout::NONE);
    finish(s)
}

pub fn text(title: &str, detail: String, w: f32) -> El {
    col()
        .gap(4.)
        .child(label(title, 16., ui(0.98)).max_w(w).truncate_fade())
        .child(muted(detail).max_w(w).truncate_fade())
}

pub fn view(s: &Deck, step: Step, k: &Kit, w: f32, h: f32) -> El {
    let room = (w - 80.).min(if step == Step::Widgets { 1120. } else { 860. });
    let (n, title, detail) = match step {
        Step::Display => (1, t!("guide-welcome"), t!("guide-welcome-help")),
        Step::Widgets => (2, t!("guide-screen"), t!("guide-screen-help")),
    };
    let mut page = col()
        .w(room)
        .gap(18.)
        .child(muted(t!("guide-step", n = n)))
        .child(label(title, 27., ui(0.98)))
        .child(muted(detail).max_w(room).wrap().mt(-8.));
    match step {
        Step::Display => {
            let mut list = col().gap(10.);
            for (i, d) in s.displays.iter().take(6).enumerate() {
                let name = s
                    .display_titles
                    .get(i)
                    .cloned()
                    .unwrap_or_else(|| t!("window-display-number", number = i + 1));
                let main = if d.primary {
                    t!("guide-main-display")
                } else {
                    ""
                };
                let inside = row()
                    .size(room, 64.)
                    .px(18.)
                    .gap(16.)
                    .center_y()
                    .child(icons::symbol("monitor", 26., ui(0.92)))
                    .child(text(
                        &name,
                        format!("{} × {}{main}", d.size.0, d.size.1),
                        room - 90.,
                    ));
                list = list.child(card(
                    format!("guide-display-{i}"),
                    i == s.selected,
                    room,
                    64.,
                    inside,
                    move |s| {
                        s.selected = i;
                        s.setup.pending_output = None;
                        layout::follow(s)
                    },
                ))
            }
            if s.displays.is_empty() {
                list = list.child(body(t!("guide-no-display")))
            }
            page = page.child(list).child(
                row().child(
                    controls::button(t!("prefs-display-numbers"))
                        .on_press(identify::show)
                        .build(k)
                        .clickable(),
                ),
            )
        }
        Step::Widgets => {
            // As large as fits, so that all four are in view.
            let wide = ((room - 24.) / 2.).min(((h - 500.) / 2.).max(80.) / 0.28125 + 24.);
            let inner = wide - 24.;
            let high = inner * 0.28125 + 84.;
            let now = chosen(s).map(|r| r.name);
            let mut list = col().gap(18.);
            for line in [0, 2] {
                let mut r = row().gap(24.);
                for (i, ready) in READY.iter().enumerate().skip(line).take(2) {
                    let (name, detail) = (language::text(ready.name), language::text(ready.help));
                    let inside = col()
                        .size(wide, high)
                        .px(12.)
                        .py(12.)
                        .gap(12.)
                        .child(
                            el().size(inner, inner * 0.28125)
                                .clip_rounded(10.)
                                .child(picture(s, ready, inner)),
                        )
                        .child(
                            col()
                                .px(4.)
                                .gap(3.)
                                .child(label(name, 16., ui(0.98)))
                                .child(fitted(detail, 13., inner - 8., ui(0.76))),
                        );
                    let on = now == Some(ready.name);
                    r = r.child(
                        card(
                            format!("guide-layout-{i}"),
                            on,
                            wide,
                            high,
                            inside,
                            move |s| choose(s, i),
                        )
                        .label(name),
                    )
                }
                list = list.child(r)
            }
            page = page.child(list)
        }
    }
    let next = |name: String| {
        controls::button(name)
            .variant(ButtonVariant::Contrast)
            .on_press(move |s: &mut Deck| match step {
                Step::Display => {
                    s.guide = Some(Step::Widgets);
                    if chosen(s).is_none() {
                        choose(s, 0)
                    }
                }
                Step::Widgets => finish(s),
            })
            .build(k)
            .key("guide-next")
            .cursor(rune::Cursor::Pointer)
    };
    let buttons = row().w(room).gap(10.).center_y();
    let buttons = match step {
        Step::Display => buttons
            .child(controls::action(k, t!("guide-skip"), finish).key("guide-skip"))
            .child(el().grow(1.))
            .child(next(t!("common-next").into())),
        Step::Widgets => buttons
            .child(controls::action(k, t!("guide-empty"), empty).key("guide-empty"))
            .child(el().grow(1.))
            .child(controls::action(k, t!("common-back"), |s| {
                s.guide = Some(Step::Display)
            }))
            .child(next(match chosen(s) {
                Some(r) => t!("guide-start", name = language::text(r.name)),
                None => t!("common-start").into(),
            })),
    };
    col()
        .size(w, h)
        .fill(ui(0.225))
        .child(
            row()
                .w(w)
                .h(56.)
                .px(14.)
                .window_drag()
                .center_y()
                .gap(10.)
                .child(logo::mark())
                .child(el().grow(1.))
                .child(chrome()),
        )
        .child(
            col()
                .w(w)
                .grow(1.)
                .min_h(0.)
                .center()
                .child(page.child(buttons.mt(6.))),
        )
}

pub fn scene(s: &mut Deck, step: Step) {
    refresh(s, rune::displays());
    s.guide = Some(step);
    if step == Step::Widgets {
        fill(s, 0)
    }
}

pub fn ready_scene(s: &mut Deck, i: usize) {
    links::scene(s);
    voice::call_scene(s);
    s.page = 0;
    fill(s, i)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walks_through_the_first_start() {
        let mut s = init();
        assert_eq!(READY.iter().filter_map(Ready::theme).count(), 4);
        s.guide = Some(Step::Display);
        s.displays = vec![rune::Display {
            id: None,
            name: Some("EDGE".into()),
            position: (0, 0),
            size: (2560, 720),
            primary: false,
            scale: 1.,
        }];
        let mut rt = rune::Runtime::new(s, crate::view, (1200., 900.), rune::Env::new(true, 1.));
        rt.frame(0.);
        let tap = testing::tap;
        tap(&mut rt, "guide-display-0");
        tap(&mut rt, "guide-next");
        assert_eq!(rt.state.sidebar.titles[0], "Gaming");
        tap(&mut rt, "guide-layout-1");
        tap(&mut rt, "guide-layout-3");
        assert_eq!(rt.state.sidebar.titles[0], "Streaming");
        assert_eq!(rt.state.layouts[0].len(), READY[3].plan.len());
        assert_eq!(themes::of(&rt.state, 0), READY[3].theme());
        tap(&mut rt, "guide-next");
        assert!(rt.state.guide.is_none() && rt.state.panel == 2);
    }

    #[test]
    fn the_only_display_is_not_covered() {
        let mut s = init();
        s.displays.clear();
        assert!(!aside(&s));
        for (n, primary) in [true, false].into_iter().enumerate() {
            s.displays.push(rune::Display {
                id: None,
                name: None,
                position: (0, 0),
                size: (1920, 1080),
                primary,
                scale: 1.,
            });
            s.selected = n;
            assert_eq!(aside(&s), !primary);
        }
    }

    #[test]
    fn can_begin_with_nothing() {
        let mut s = init();
        s.guide = Some(Step::Widgets);
        let mut rt = rune::Runtime::new(s, crate::view, (1200., 900.), rune::Env::new(true, 1.));
        rt.frame(0.);
        testing::tap(&mut rt, "guide-layout-0");
        testing::tap(&mut rt, "guide-empty");
        assert!(rt.state.guide.is_none() && rt.state.layouts[0].is_empty());
        assert_eq!(themes::of(&rt.state, 0), None);
    }

    #[test]
    fn an_empty_screen_offers_layouts() {
        let mut s = init();
        s.layouts[0].clear();
        s.panel = 2;
        let mut rt = rune::Runtime::new(s, crate::view, (1200., 900.), rune::Env::new(true, 1.));
        rt.frame(0.);
        testing::tap(&mut rt, "layout-2");
        assert_eq!(rt.state.layouts[0].len(), READY[2].plan.len());
        rt.frame(0.1);
        assert!(rt.find("layout-2").is_none());
    }
}
