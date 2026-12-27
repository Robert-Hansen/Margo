//! The cards of widgets that are dragged onto the screen, and those under it.
use super::*;

pub fn library_plan(
    list: &[Widget],
    kind: usize,
    x: f32,
    y: f32,
    grab: [f32; 2],
    tall: bool,
) -> Option<Vec<Widget>> {
    let mut options: Vec<_> = candidates(kind, x, y, grab, tall).collect();
    options.dedup();
    // Prefer a free slot at the pointer to moving a neighbor unnecessarily.
    if let Some(&r) = options.iter().find(|r| r.fits(list, None)) {
        let mut next = list.to_vec();
        next.push(r);
        return Some(next);
    }
    let used: i32 = list.iter().map(|r| r.w * r.h).sum();
    for r in options {
        if used + r.w * r.h > COLS * ROWS {
            continue;
        }
        let mut next = list.to_vec();
        next.push(r);
        if let Some(plan) = reflow(list, list.len(), r, next) {
            return Some(plan);
        }
    }
    None
}

// Draw at window level to escape the library's scroll clip.
pub fn library_lift(s: &Deck, frame: El) -> El {
    if let Some(v) = &s.edit.landing {
        let fade = (1. - v.start.elapsed().as_secs_f32() / 0.2).max(0.);
        let [x, y, w, h] = std::array::from_fn(|i| v.to[i] + (v.from[i] - v.to[i]) * fade.powi(3));
        let mut ghost = el()
            .absolute(x, y)
            .size(w, h)
            .center()
            .radius(9.)
            .border(2., ink(1.))
            .fill(ink(0.20))
            .opacity(fade * 0.75)
            .inert();
        if v.valid {
            ghost = ghost.child(label("✓", 22., ink(1.)))
        } else {
            ghost = ghost.child(miniature(s, v.kind, w, h))
        }
        return frame.child(ghost);
    }
    draw_library_lift(s, frame, s.edit.moving.as_ref(), s.edit.bounds, false)
}

pub fn draw_library_lift(
    s: &Deck,
    frame: El,
    moving: Option<&MovePreview>,
    bounds: [f32; 4],
    mirrored: bool,
) -> El {
    let Some(MovePreview {
        source:
            DragSource::Library {
                kind,
                pointer,
                grab,
                size,
            },
        proposed,
        ..
    }) = moving
    else {
        return frame;
    };
    let [left, top, w, h] = bounds;
    let [px, py] = if mirrored {
        [pointer[0] * w, pointer[1] * h]
    } else {
        *pointer
    };
    let inside = (left..left + w).contains(&px) && (top..top + h).contains(&py);
    let target = proposed.as_ref().and_then(|v| v.last());
    let (width, height, contents) = if let Some(&item) = target {
        let [_, _, width, height] = item.pixels(w, h);
        let gap = widget_gap(s, s.page, w.max(h));
        let (width, height) = (width - 2. * gap, height - 2. * gap);
        (
            width,
            height,
            themes::on_screen(s, s.page, || {
                themes::on_widget(item, s.layouts[s.page].len(), || {
                    widget_face(s, item, 100 + *kind, width, height, w.max(h), true).0
                })
            }),
        )
    } else {
        (size[0], size[1], miniature(s, *kind, size[0], size[1]))
    };
    let edge = if inside && target.is_none() {
        oklcha(0.7, 0.20, 28., 1.)
    } else {
        ink(1.)
    };
    let (x, y) = (px - grab[0] * width, py - grab[1] * height);
    let (x, y) = if mirrored {
        (
            x.clamp(0., (w - width).max(0.)),
            y.clamp(0., (h - height).max(0.)),
        )
    } else {
        (x, y)
    };
    let held = el()
        .inert()
        .key("library-lift")
        .absolute(0., 0.)
        .offset(x, y)
        .offset_motion(rune::Anim::INSTANT)
        .raise()
        .size(width, height)
        .radius(9.)
        .fill(ink(0.225))
        .border(2., edge)
        .opacity(if inside && target.is_none() {
            0.42
        } else {
            0.84
        })
        .cursor(rune::Cursor::Grabbing)
        .center()
        .child(contents);
    frame.child(flair::lift(held, true, unit(w, h)))
}

pub fn cover_key(s: &Deck, page: usize, i: usize) -> String {
    let kind = s.layouts[page][i].kind;
    if s.layouts[page][..i].iter().any(|other| other.kind == kind) {
        return format!("widget-{page}-{i}");
    }
    if kind >= kinds::SENSORS {
        format!("region{}", kind - kinds::SENSORS)
    } else {
        format!("pick{}", page * 4 + i)
    }
}

/// Small, normal and large, inside the limits of the widget.
pub fn sizes(kind: usize, tall: bool) -> [Widget; 3] {
    let [min_w, min_h, max_w, max_h] = limits(kind, tall);
    let shape = |w: i32, h: i32| {
        let mut r = blank(kind, w.clamp(min_w, max_w), h.clamp(min_h, max_h), tall);
        if kinds::is_sensors(kind) {
            r.mode = 1;
            r.w = r.h;
        }
        if kind == kinds::MIXER && r.h < 9 {
            r.mode = 1
        }
        r.constrain();
        r
    };
    let normal = shape(16, 6);
    let large = shape(26, 12);
    [
        shape(min_w, min_h),
        normal,
        if large.w * large.h > normal.w * normal.h {
            large
        } else {
            normal
        },
    ]
}

/// The display, with the room a widget takes on it. A tall one is narrower than `w`.
pub fn footprint(r: Widget, w: f32, fill: Color, back: Color, round: f32) -> El {
    let (w, h) = if r.tall {
        (w * 0.6 * 0.28125, w * 0.6)
    } else {
        (w, w * 0.28125)
    };
    let (cols, rows) = grid(r.tall);
    let (a, b) = (w / cols as f32, h / rows as f32);
    el().size(w, h)
        .radius(round)
        .clip_rounded(round)
        .fill(back)
        .child(
            el().absolute(0., 0.)
                .size(r.w as f32 * a, r.h as f32 * b)
                .radius(round)
                .fill(fill),
        )
}

/// What a card is called. Those of the window and those under the screen are there together.
pub fn card_key(s: &Deck, kind: usize) -> String {
    if s.panel == WIDGETS {
        format!("type{kind}")
    } else {
        format!("shelf{kind}")
    }
}

/// A small picture of a widget. It changes as seldom as the pictures of the screens.
pub fn face(s: &Deck, kind: usize, w: f32, h: f32) -> El {
    let version = (
        turn(running(), kind),
        s.options,
        (s.theme, s.custom.rgb, s.widget_font.clone()),
        LIGHT.get(),
        [w.to_bits(), h.to_bits()],
    );
    rune::memo(format!("face-{kind}-{w}"), version, || {
        nameless(themes::at_rest(|| miniature(s, kind, w, h)))
            .inert()
            .a11y_hidden()
    })
}

/// A card of the window, or of the shelf under the screen.
pub fn library_card(s: &Deck, kind: usize, w: f32, shelf: bool) -> El {
    let h = (w * 0.545).round();
    let picked = !shelf && s.edit.choice.kind == kind;
    let key = if shelf {
        format!("shelf{kind}")
    } else {
        format!("type{kind}")
    };
    let picture = el()
        .size(w, h)
        .radius(11.)
        .fill(ink(0.1))
        .child(
            el().size(w, h)
                .center()
                .clip_rounded(11.)
                .child(face(s, kind, w, h)),
        )
        .child(
            el().absolute(0., 0.)
                .size(w, h)
                .radius(11.)
                .border(
                    if picked { 2. } else { 1. },
                    if picked {
                        controls::mark()
                    } else {
                        ink(1.).alpha(0.1)
                    },
                )
                .fill(ink(0.1).alpha(0.001))
                .key(key)
                .role("button")
                .label(name(kind))
                .focusable(true)
                .on_key(move |s: &mut Deck, ev, _| {
                    if ev.key != rune::Key::Enter {
                        return false;
                    }
                    if !shelf && s.edit.choice.kind == kind {
                        place_choice(s)
                    } else {
                        press(s, kind)
                    }
                    true
                })
                .cursor(rune::Cursor::Grab)
                .hover(ink(1.).alpha(0.06))
                .press(ink(1.).alpha(0.12))
                .feedback()
                .on_secondary_press(move |s: &mut Deck, press, tx| {
                    tx.focus("widget-actions-item0", true);
                    s.edit.choice.kind = kind;
                    s.edit.menu = Some((Target::Library(kind), press));
                })
                .on_drag(move |s: &mut Deck, d, tx| {
                    tx.animated();
                    let was_inside = s.edit.ghost.is_some();
                    insert(s, d, kind);
                    if was_inside || s.edit.ghost.is_some() {
                        publish_preview(s, true);
                    }
                }),
        );
    col()
        .w(w)
        .gap(7.)
        .child(picture)
        .child(fitted(name(kind), 13., w, ui(0.94)).help_when_truncated(name(kind)))
}

/// A card was pressed. In the window that chooses it. Under the screen it goes into the free
/// space, and without any the window shows where else there is room.
pub fn press(s: &mut Deck, kind: usize) {
    if s.panel == WIDGETS {
        s.edit.choice.kind = kind
    } else if joined(&s.layouts[s.page], |list| first_space(list, kind, s.tall)).is_some() {
        add(s, kind)
    } else {
        prefs::library(s);
        s.edit.choice.kind = kind
    }
}

/// Cards in as many columns as fit. It scrolls.
pub fn grid_of(s: &Deck, list: &[usize], w: f32, shelf: bool) -> El {
    const GAP: f32 = 15.;
    let n = (((w + GAP) / 170.) as usize).max(2);
    let wide = (w - GAP * (n - 1) as f32) / n as f32;
    let mut grid = controls::search_panel(
        col()
            .w(w)
            .grow(1.)
            .min_h(0.)
            .gap(18.)
            .scroll(rune::ScrollSpec::default()),
    );
    for part in list.chunks(n) {
        let mut line = row().gap(GAP);
        for &kind in part {
            line = line.child(library_card(s, kind, wide, shelf))
        }
        grid = grid.child(line)
    }
    grid.child(el().h(12.))
}

/// One of a few choices beside each other.
pub fn chip(name: &str, on: bool) -> El {
    let (fill, words) = if on {
        (controls::mark(), controls::on_mark())
    } else {
        (ui(0.34), ui(0.95))
    };
    el().h(32.)
        .px(11.)
        .center()
        .radius(16.)
        .fill(fill)
        .hover(controls::mark().alpha(if on { 0.9 } else { 0.14 }))
        .press(controls::mark().alpha(if on { 0.8 } else { 0.22 }))
        .clickable()
        .focusable(true)
        .role("radio")
        .label(name.to_owned())
        .a11y_selected(on)
        .child(label(name, 12.5, words))
}

/// The widgets under the open screen, ready to be dragged onto it.
pub fn shelf(s: &Deck, w: f32, k: &Kit) -> El {
    let searching = library::searching(s) && s.panel != WIDGETS;
    let head = row()
        .w_full()
        .h(62.)
        .center_y()
        .gap(12.)
        .child(
            text(t!("editor-shelf"))
                .font(TextStyle::new(16., 600.))
                .color(ui(0.97)),
        )
        .child(el().grow(1.));
    // The window has the same field, and it is the one in use.
    let head = if s.panel == WIDGETS {
        head
    } else {
        head.child(el().w(230.).child(library::search(s, k)))
    };
    // A full screen offers what people use most. The window then shows where it can go.
    let fits = Room::of(&s.layouts[s.page], s.tall).takes_any(s.tall);
    let shown = |i| {
        if i == library::FITS && !fits {
            library::OFTEN
        } else {
            i
        }
    };
    let open = shown(s.edit.shelf);
    let mut groups = row().w_full().flex_wrap().gap(6.);
    for i in library::shelf(s) {
        let on = i == s.edit.shelf && !searching;
        groups = groups.child(
            chip(library::title(shown(i)), on)
                .key(format!("shelf-group-{i}"))
                .on_press(move |s: &mut Deck| {
                    s.edit.shelf = i;
                    s.search = rune::TextEdit::new("")
                }),
        )
    }
    groups = groups.child(
        chip(t!("widgets-in-all"), false)
            .role("button")
            .key("library")
            .help(commands::tip(s, 4))
            .on_press(|s: &mut Deck| {
                commands::clicked(s, 4);
                prefs::library(s);
                s.edit.category = library::ALL
            }),
    );
    let list = if searching {
        library::results(s, open)
    } else {
        library::group(s, open)
    };
    let cards = if list.is_empty() {
        let text = muted(t!("widgets-no-match"));
        col().w(w).grow(1.).child(text.w_full().wrap())
    } else {
        grid_of(s, &list, w, true).key(format!("shelf-{open}-{}", s.search.text))
    };
    let busy = s.edit.moving.is_some() || s.edit.ghost.is_some() || s.edit.reposition;
    let foot = if busy {
        hint(s)
    } else if fits {
        muted(t!("editor-shelf-help"))
    } else {
        muted(t!("editor-shelf-full"))
    };
    let offer = s.layouts[s.page]
        .is_empty()
        .then(|| guide::offer(k).w_full().flex_wrap().mb(14.));
    col()
        .w(w)
        .grow(1.)
        .min_h(0.)
        .child(head)
        .children(offer)
        .child(groups)
        .child(cards.mt(18.))
        .child(row().w_full().min_h(44.).center_y().child(foot.wrap()))
}

/// Shows where a widget would go that is pressed under the screen.
pub fn free_space(s: &Deck, w: f32, h: f32) -> Option<El> {
    if s.edit.shelf != library::FITS || s.edit.busy() || s.layouts[s.page].is_empty() {
        return None;
    }
    let room = Room::of(&s.layouts[s.page], s.tall);
    if !room.takes_any(s.tall) {
        return None;
    }
    let [x, y, a, b] = room.largest()?;
    let (cols, rows) = grid(s.tall);
    let (cw, ch) = (w / cols as f32, h / rows as f32);
    let (wide, high) = (a as f32 * cw - 8., b as f32 * ch - 8.);
    let words = label(t!("editor-free-space"), 12.5, brand())
        .px(10.)
        .py(4.)
        .radius(8.)
        .fill(ink(0.));
    Some(
        el().absolute(x as f32 * cw + 4., y as f32 * ch + 4.)
            .size(wide, high)
            .center()
            .radius(10.)
            .border(1.5, brand())
            .inert()
            .key("free-space")
            .children((wide > 96. && high > 30.).then_some(words)),
    )
}
