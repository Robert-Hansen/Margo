//! A screen with its widgets, large and small.
use super::*;

/// `long` is the long side of the display.
pub fn widget_face(
    s: &Deck,
    item: Widget,
    slot: usize,
    width: f32,
    height: f32,
    long: f32,
    preview: bool,
) -> (El, f32, f32) {
    let u = long / 2560.;
    if let Some(whole) = themes::now().and_then(|_| {
        let mut whole = None;
        let drawn = studio::widget(s, item.look, || {
            let face = themes::face(s, item, width, height, u);
            whole = Some(face.is_some());
            face.unwrap_or_else(el)
        });
        whole.filter(|w| *w).map(|_| drawn)
    }) {
        return (whole, width, height);
    }
    let themed = themes::now().is_some();
    let clock = kinds::is_clock(item.kind);
    let card = match s.options.cards {
        options::FLAT => false,
        options::CARD => true,
        _ => !clock && item.style == 1,
    };
    let inset = width.min(height)
        * if item.kind == kinds::MIXER {
            if themed { 0.05 } else { 0. }
        } else {
            if studio::enabled(s) || themed {
                [0.065, 0.03, 0.09][item.spacing as usize]
            } else {
                [0.045, 0.015, 0.085][item.spacing as usize]
            }
        };
    let (cw, ch) = (width - 2. * inset, height - 2. * inset);
    let style = if item.kind == kinds::MIXER {
        (card && !studio::enabled(s) && !themed) as u8
    } else {
        item.style
    };
    let contents = studio::widget(s, item.look, || match item.kind {
        kinds::THREADS..=kinds::TEMPERATURE | kinds::RESOURCE_TRENDS..=kinds::CUSTOM_CHART
            if charts::panel::enabled(item) =>
        {
            charts::panel::draw(s, item, cw, ch)
        }
        kinds::FOLDER => folder::draw(s, item.id, cw, ch, preview, item.folder_columns()),
        folder::MACRO => folder::macro_tile(s, item.id, cw, ch, preview),
        kinds::SENSOR_LIST.. => extras::draw(s, item, cw, ch, preview),
        kinds::SENSORS..=kinds::MIXER => dashboard::widget(
            s,
            item.kind - kinds::SENSORS,
            cw,
            ch,
            preview,
            style,
            item.mode,
            item.id,
        ),
        _ => tile(
            s,
            slot,
            item.kind,
            (cw / 355.).min(ch / 285.),
            cw,
            ch,
            preview,
            style,
            item.mode,
            item.id,
        ),
    });
    let content = if folder::holds(item.kind) || (item.kind == kinds::MUSIC && item.mode == 0) {
        if themes::boxed() {
            themes::card(width, height, u, contents)
        } else {
            contents
        }
    } else if themed {
        themes::card(width, height, u, contents)
    } else if studio::enabled(s) {
        studio::card(s, width, height, u, contents)
    } else if card && item.kind != kinds::MIXER {
        el().size(width, height)
            .center()
            .radius(width.min(height) * [0.1, 0.04, 0.16][s.options.corners as usize])
            .gradient(
                tint(s).alpha([0.15, 0., 0.32][s.options.tint as usize]),
                ink(0.25),
            )
            .border(u.max(0.6), ink(0.36))
            .child(contents)
    } else {
        contents
    };

    (content, cw, ch)
}

pub fn board(s: &Deck, page: usize, w: f32, h: f32, preview: bool) -> El {
    themes::moving(themes::place(s, preview), || {
        themes::on_screen(s, page, || draw_board(s, page, w, h, preview))
    })
}

pub fn draw_board(s: &Deck, page: usize, w: f32, h: f32, preview: bool) -> El {
    let mut stage = el().key(format!("canvas{page}")).size(w, h);
    let places: Vec<_> = layout::seen(&s.layouts[page])
        .map(|item| item.cells())
        .collect();
    if let Some(back) = themes::backdrop(w, h, &places) {
        stage = stage.child(back)
    }
    if preview {
        // Beside the widgets is the screen itself, with settings of its own.
        stage = stage
            .on_layout(|s: &mut Deck, b| s.edit.bounds = b)
            .on_press(|s: &mut Deck| {
                s.panel = s.page + 2;
                select(s, NONE)
            })
    }
    let editing = !preview && page == s.page && touch::active(s);

    let mirrored = !preview && !editing && page == s.page && s.edit.output_preview.is_some();
    let moving = if mirrored {
        s.edit.output_preview.as_ref()
    } else {
        s.edit.moving.as_ref().filter(|_| preview || editing)
    };
    if preview && s.layouts[page].is_empty() && moving.is_none() && !s.edit.busy() {
        let mut illustration = row().gap(4.);
        for n in 0..3 {
            illustration = illustration.child(
                el().size(if n == 0 { 34. } else { 18. }, 26.)
                    .radius(5.)
                    .border(1., ink(0.7))
                    .fill(ink(1.).alpha(if n == 0 { 0.65 } else { 0.2 })),
            )
        }
        stage = stage.child(
            col()
                .absolute(0., 0.)
                .size(w, h)
                .center()
                .gap(9.)
                .child(illustration)
                .child(label(t!("editor-empty"), 14., ink(0.95)))
                .child(
                    el().h(32.)
                        .px(14.)
                        .center()
                        .radius(10.)
                        .fill(ink(0.3))
                        .hover(ink(0.36))
                        .press(ink(0.42))
                        .clickable()
                        .focusable(true)
                        .child(label(t!("editor-start-with-clock"), 13., ink(1.)))
                        .key("empty-add")
                        .role("button")
                        .label(t!("editor-start-with-clock"))
                        .on_press(|s: &mut Deck| add(s, 12)),
                ),
        );
    }
    let resizing = moving.is_some_and(|m| matches!(m.source, DragSource::Resize));
    for (i, &original) in s.layouts[page].iter().enumerate() {
        if original.stack.behind {
            continue;
        }
        let held = moving.filter(|m| !resizing && m.index == i);
        let item = moving
            .filter(|m| resizing || m.index != i)
            .and_then(|m| m.proposed.as_ref())
            .and_then(|list| list.get(i))
            .copied()
            .unwrap_or(original);
        let [x, y, width, height] = item.pixels(w, h);
        let gap = widget_gap(s, page, w.max(h));
        let (x, y, width, height) = (x + gap, y + gap, width - 2. * gap, height - 2. * gap);
        let (content, cw, ch) = themes::on_widget(item, i, || {
            stack::face(s, page, i, item, [width, height], w.max(h), preview)
        });
        let mut area = el()
            .absolute(x, y)
            .size(width, height)
            .center()
            .key(format!("widget{i}"))
            .child(if preview || editing {
                content.inert()
            } else {
                content
            });
        if !preview && page == s.page {
            area = touch::hold(area, s, i, w, h)
        }
        if preview || editing || mirrored {
            if resizing && moving.is_some_and(|m| m.index == i) {
                area = area.raise().instant_changes().motion(rune::Spring::NONE);
            } else {
                area = area.motion(rune::Spring::new(0.20, 0.));
            }
            if let Some(lift) = held {
                let DragSource::Placed([dx, dy]) = lift.source else {
                    continue;
                };
                let (dx, dy) = if mirrored { (dx * w, dy * h) } else { (dx, dy) };
                area = area
                    .raise()
                    .offset_motion(rune::Anim::INSTANT)
                    .offset(
                        dx.clamp(-x, (w - width - x).max(-x)),
                        dy.clamp(-y, (h - height - y).max(-y)),
                    )
                    .radius(7.)
                    .fill(ink(0.23))
                    .border(1.5, plain(1.).alpha(0.5))
                    .opacity(if lift.proposed.is_none() { 0.45 } else { 0.84 });
            }
            area = flair::lift(area, held.is_some(), unit(w, h));
            if mirrored {
                stage = stage.child(area);
                continue;
            }
            if editing {
                stage = stage
                    .child(area.child(themes::outside(|| touch::cover(s, i, item, width, height))));
                continue;
            }
            let selected = s.edit.selected == i;
            let key = cover_key(s, page, i);
            let mut cover = el()
                .absolute(0., 0.)
                .size(width, height)
                .key(key)
                .focusable(true)
                .role("button")
                .label(name(item.kind))
                .on_key(move |s: &mut Deck, ev, _| {
                    if ev.key == rune::Key::Enter {
                        s.panel = s.page + 2;
                        select(s, i);
                        true
                    } else {
                        false
                    }
                })
                .cursor(if selected && s.edit.ghost.is_some() {
                    rune::Cursor::Grabbing
                } else {
                    rune::Cursor::Grab
                })
                .hover(plain(1.).alpha(0.06))
                .press(plain(1.).alpha(0.1))
                .feedback()
                .radius(8.)
                .fill(plain(0.1).alpha(0.001))
                .border(
                    if selected { 2. } else { 1. },
                    if held.is_some_and(|m| m.proposed.is_none()) {
                        oklcha(0.69, 0.2, 28., 1.)
                    } else if selected {
                        plain(1.)
                    } else {
                        plain(1.).alpha(0.)
                    },
                )
                .on_secondary_press(move |s: &mut Deck, press, tx| {
                    tx.focus("widget-actions-item0", true);
                    s.panel = s.page + 2;
                    select(s, i);
                    s.edit.menu = Some((Target::Placed(i), press));
                })
                .on_drag(move |s: &mut Deck, d, tx| {
                    if s.edit.reposition
                        && selected
                        && item.kind == kinds::IMAGE
                        && item.mode == 1
                        && let Some(v) = s.tools.clip(item.id)
                    {
                        tx.instant();
                        v.pan(d, cw, ch);
                        if let Some(o) = &s.output {
                            o.update(|_, tx| tx.instant());
                        }
                        return;
                    }
                    tx.animated();
                    drag_and_mirror(s, d, i, 0, preview)
                });
            if selected && themes::now().is_some() {
                cover = cover.child(
                    el().absolute(2., 2.)
                        .size((width - 4.).max(0.), (height - 4.).max(0.))
                        .radius(6.)
                        .border(1., plain(0.1).alpha(0.7))
                        .inert(),
                )
            }
            if selected && (moving.is_none() || resizing) {
                for (corner, left, top) in [(1, width - 18., height - 18.), (2, -3., -3.)] {
                    cover = cover.child(
                        el().absolute(left, top)
                            .size(20., 20.)
                            .center()
                            .key(format!("resize{i}-{corner}"))
                            .cursor(rune::Cursor::ResizeNwse)
                            .feedback()
                            .child(
                                el().size(11., 11.)
                                    .radius(2.5)
                                    .fill(plain(1.))
                                    .border(1., plain(0.2)),
                            )
                            .on_drag(move |s: &mut Deck, d, tx| {
                                if matches!(d.phase, rune::Phase::Up) && s.edit.moving.is_none() {
                                    tx.instant()
                                } else {
                                    tx.animated()
                                }
                                drag_and_mirror(s, d, i, corner, preview);
                            }),
                    )
                }
            }
            area = area.child(cover)
        }
        stage = stage.child(area)
    }
    let target = if mirrored {
        moving
            .and_then(|m| m.proposed.as_ref()?.get(m.index).copied())
            .map(|r| (r, true))
    } else if preview || editing {
        s.edit.ghost
    } else {
        None
    };
    if target.is_some() || moving.is_some() {
        // Keep the fade independent of instant geometry updates during resizing.
        let mut grid = el()
            .key("snap-grid")
            .inert()
            .size(w, h)
            .absolute(0., 0.)
            .animated_changes()
            .enter_in_instant()
            .transition(rune::Transition::opacity())
            .transition_motion(
                rune::Curve::tween(0.16, rune::Easing::EASE_OUT),
                rune::Curve::tween(0.18, rune::Easing::EASE_IN),
            );
        let (cols, rows) = layout::grid(s.tall);
        for n in 1..cols {
            grid = grid.child(
                el().absolute(w * n as f32 / cols as f32, 0.)
                    .size(1., h)
                    .fill(ink(1.).alpha(if n % 4 == 0 { 0.32 } else { 0.14 })),
            )
        }
        for n in 1..rows {
            grid = grid.child(
                el().absolute(0., h * n as f32 / rows as f32)
                    .size(w, 1.)
                    .fill(ink(1.).alpha(if n % 4 == 0 { 0.32 } else { 0.14 })),
            )
        }
        stage = stage.child(grid);
    }
    if let Some((r, valid)) = target {
        let [x, y, w, h] = r.pixels(w, h);
        let c = if valid {
            ink(1.)
        } else {
            oklcha(0.69, 0.2, 28., 1.)
        };
        if resizing && valid {
            return stage;
        }
        stage = stage.child(
            el().key("drop-slot")
                .inert()
                .absolute(x, y)
                .size(w, h)
                .radius(7.)
                .border(2., c)
                .fill(c.alpha(0.18)),
        );
    }
    if mirrored && moving.is_some_and(|m| matches!(m.source, DragSource::Library { .. })) {
        return draw_library_lift(s, stage, moving, [0., 0., w, h], true);
    }
    stage
}

pub fn miniature(s: &Deck, kind: usize, w: f32, height: f32) -> El {
    let contents = studio::scoped(s, || {
        if kind == kinds::CUSTOM_CHART {
            charts::panel::draw(
                s,
                rect(kinds::CUSTOM_CHART, 0, 0, 12, 6),
                w - 8.,
                height - 4.,
            )
        } else if kind >= kinds::SENSOR_LIST {
            extras::draw(s, rect(kind, 0, 0, 0, 0), w - 8., height - 4., true)
        } else if kind >= kinds::SENSORS {
            dashboard::widget(
                s,
                kind - kinds::SENSORS,
                w - 12.,
                height - 4.,
                true,
                0,
                u8::from(kinds::is_sensors(kind)),
                0,
            )
        } else {
            tile(
                s,
                100 + kind,
                kind,
                ((height - 4.) / 270.).min((w - 10.) / 350.),
                w - 8.,
                height - 4.,
                true,
                0,
                0,
                0,
            )
        }
    });
    if studio::enabled(s) {
        studio::card(s, w, height, w / 400., contents)
    } else {
        contents
    }
}

/// A picture of widgets has no parts of its own that can be found or tapped.
pub fn nameless(mut part: El) -> El {
    std::mem::swap(&mut part.key, &mut el().key);
    let inside = std::mem::take(&mut part.children);
    part.children = inside.into_iter().map(nameless).collect();
    part
}

/// Counts up when the small picture of `page` is due. They take turns, so that a single second
/// never has to draw all of them.
pub fn turn(seconds: u64, page: usize) -> u64 {
    (seconds + page as u64 * 3) / THUMB
}

/// Seconds since the first small picture.
pub fn running() -> u64 {
    static START: std::sync::LazyLock<Instant> = std::sync::LazyLock::new(Instant::now);
    START.elapsed().as_secs()
}

/// A whole screen, drawn small. Drawing one costs as much as drawing the display, so only the
/// one on the desk follows each second.
pub fn thumbnail(s: &Deck, page: usize, w: f32, h: f32, place: &str) -> El {
    if s.tall && w > h {
        // The place is made for a wide one.
        let (short, long) = shape(true);
        return el()
            .size(w, h)
            .center()
            .child(thumbnail(s, page, h * short / long, h, place));
    }
    let desk = matches!(place, "desk" | "style").then_some(s.last);
    let version = (
        (desk, turn(running(), page)),
        format!("{:?}", s.layouts[page]),
        s.options,
        (s.theme, themes::of(s, page), s.custom.rgb),
        (s.profile, s.widget_font.clone()),
        LIGHT.get(),
        [w.to_bits(), h.to_bits()],
    );
    rune::memo(
        format!("thumb-{place}-{}-{w}", s.names[page]),
        version,
        || {
            dashboard::backdrop(s, w, h)
                .child(nameless(themes::at_rest(|| board(s, page, w, h, false))))
                .inert()
                .a11y_hidden()
        },
    )
}

/// A screen next to the one on show. A finger may pull it in at any moment, so it is there, but
/// once a second is often enough to draw it while it is out of sight.
pub fn beside(s: &Deck, page: usize, w: f32, h: f32) -> El {
    let version = (
        format!("{:?}", s.layouts[page]),
        s.options,
        (s.theme, themes::of(s, page), s.custom.rgb),
        s.last,
        s.profile,
        [w.to_bits(), h.to_bits()],
    );
    rune::memo(format!("beside-{}", s.names[page]), version, || {
        el().size(w, h).child(board(s, page, w, h, false))
    })
}

/// What happens while a widget is moved or resized.
pub fn hint(s: &Deck) -> El {
    if s.edit.reposition {
        return muted(t!("editor-hint-video"));
    }
    if let Some(m) = &s.edit.moving
        && !matches!(m.source, DragSource::Resize)
    {
        return match &m.proposed {
            None if matches!(m.source,DragSource::Library{pointer:[x,y],..} if {let [l,t,w,h]=s.edit.bounds; !(l..l+w).contains(&x)||!(t..t+h).contains(&y)}) => {
                muted(t!("editor-hint-preview"))
            }
            None => label(t!("editor-no-drop"), 12.5, oklcha(0.78, 0.16, 28., 1.)),
            Some(list) => {
                let r = list[m.index];
                muted(t!(
                    "editor-hint-place",
                    column = r.x + 1,
                    row = r.y + 1,
                    w = r.w,
                    h = r.h
                ))
            }
        };
    }
    let Some((r, _)) = s.edit.ghost else {
        return el();
    };
    let [a, b, _, _] = r.bounds();
    let d = r.max_height();
    let c = r.max_width();
    let msg = s.edit.limit;
    let value = if r.kind == kinds::FOLDER {
        let cols = r.folder_columns();
        t!(
            "editor-hint-slots",
            w = r.w,
            h = r.h,
            a = a,
            c = c,
            b = b,
            d = d,
            cols = cols,
            slots = cols * 3
        )
    } else {
        t!(
            "editor-hint-limit",
            msg = msg,
            w = r.w,
            h = r.h,
            a = a,
            c = c,
            b = b,
            d = d
        )
    };
    if msg.is_empty() {
        muted(value)
    } else {
        label(value, 12.5, oklcha(0.84, 0.14, 75., 1.))
    }
}
