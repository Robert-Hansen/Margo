//! Moving, adding and removing, and taking it back.
use super::*;

pub fn change_face(s: &mut Deck, i: usize, face: u8) {
    let mut r = s.layouts[s.page][i];
    if kinds::is_clock(r.kind) {
        r.style = face
    } else {
        r.face = face
    }
    change_layout(s, i, r)
}

pub fn poll(s: &mut Deck, tx: &mut Tx) -> bool {
    if let Some(v) = &s.edit.landing {
        if v.start.elapsed().as_millis() >= 200 {
            s.edit.landing = None
        } else {
            tx.wake_after(Duration::from_millis(16))
        }
        return true;
    }
    false
}

pub fn undo(s: &mut Deck) {
    let p = s.page;
    if let Some(old) = s.edit.undo.get_mut(&p).and_then(Vec::pop) {
        let now = std::mem::replace(&mut s.layouts[p], old);
        s.edit.redo.entry(p).or_default().push(now);
        select(s, 0);
        save(s)
    }
}

pub fn redo(s: &mut Deck) {
    let p = s.page;
    if let Some(next) = s.edit.redo.get_mut(&p).and_then(Vec::pop) {
        let now = std::mem::replace(&mut s.layouts[p], next);
        s.edit.undo.entry(p).or_default().push(now);
        select(s, 0);
        save(s)
    }
}

/// Take a widget off the open screen.
pub fn remove(s: &mut Deck, i: usize) {
    let mut list = s.layouts[s.page].clone();
    if i < list.len() {
        list = take(&list, i);
        commit(s, list, 0)
    }
}

pub fn commit(s: &mut Deck, mut list: Vec<Widget>, i: usize) {
    settle(&mut list);
    if touch::active(s) {
        return touch::stage(s, list, i);
    }
    for r in &mut list {
        if kinds::is_own(r.kind) && !kinds::is_sensors(r.kind) && r.id == 0 {
            r.id = fresh_id()
        }
    }

    let old = std::mem::replace(&mut s.layouts[s.page], list);
    remember(s, s.page, old);
    select(s, i);
    s.status.clear();
    save(s)
}

pub fn local(s: &Deck, d: &rune::Drag) -> (f32, f32) {
    let [x, y, w, h] = s.edit.bounds;
    let (cols, rows) = grid(s.tall);
    (
        (d.window[0] - x) * cols as f32 / w,
        (d.window[1] - y) * rows as f32 / h,
    )
}

pub fn drag_and_mirror(s: &mut Deck, d: &mut rune::Drag, i: usize, corner: i32, preview: bool) {
    let previous = s.edit.ghost;
    drag(s, d, i, corner);
    // Moves follow the pointer between snaps. Resizes change only at grid boundaries.
    if preview && (previous != s.edit.ghost || (corner == 0 && s.edit.moving.is_some())) {
        publish_preview(s, corner == 0);
    }
}

pub fn publish_preview(s: &Deck, animate: bool) {
    if s.active
        && let Some(output) = &s.output
    {
        let plan = s.edit.live_preview();
        let animate = animate || plan.is_none();
        let (profile, page) = (s.profile, s.page);
        output.update(move |deck, tx| {
            if deck.profile == profile && deck.page == page {
                deck.edit.mirror_preview(plan);
                if animate { tx.animated() } else { tx.instant() }
            }
        });
    }
}

pub fn drag(s: &mut Deck, d: &mut rune::Drag, i: usize, corner: i32) {
    if d.cancelled || d.escaped {
        s.edit.ghost = None;
        s.edit.moving = None;
        return;
    }
    if matches!(d.phase, rune::Phase::Down) {
        if touch::active(s) {
            s.edit.selected = i;
            s.edit.limit = "";
            return;
        }
        s.panel = s.page + 2;
        select(s, i);
        s.status.clear();
        return;
    }
    let [_, _, w, h] = s.edit.bounds;
    if w <= 0. || h <= 0. {
        return;
    }
    let Some(&original) = s.layouts[s.page].get(i) else {
        return;
    };
    let mut r = original;
    let [min_w, min_h, max_w, max_h] = r.bounds();
    let (cols, rows) = grid(r.tall);
    let dx = (d.dx * cols as f32 / w).round() as i32;
    let dy = (d.dy * rows as f32 / h).round() as i32;
    match corner {
        0 => {
            r.x = (r.x + dx).clamp(0, cols - r.w);
            r.y = (r.y + dy).clamp(0, rows - r.h)
        }
        1 => {
            r.w = (r.w + dx).clamp(min_w, max_w.min(cols - r.x));
            r.h = (r.h + dy).clamp(min_h, max_h.min(rows - r.y))
        }
        _ => {
            let right = r.x + r.w;
            let bottom = r.y + r.h;
            r.x = (r.x + dx).clamp((right - max_w).max(0), right - min_w);
            r.y = (r.y + dy).clamp((bottom - max_h).max(0), bottom - min_h);
            r.w = right - r.x;
            r.h = bottom - r.y
        }
    }
    let max_h = r.max_height();
    if r.h > max_h {
        if corner == 2 {
            r.y += r.h - max_h
        }
        r.h = max_h;
    }
    let max_w = r.max_width();
    if r.w > max_w {
        if corner == 2 {
            r.x += r.w - max_w
        }
        r.w = max_w;
    }
    let max_w = r.max_width();
    let max_h = r.max_height();
    let list = &s.layouts[s.page];
    let (x, y) = local(s, d);
    if corner == 0 {
        if d.dx.hypot(d.dy) < 3. && s.edit.moving.is_none() {
            return;
        }
        let proposed = placement(list, i, r, x, y).filter(|next| agreed(list, next));
        if matches!(d.phase, rune::Phase::Up) {
            s.edit.moving = None;
            s.edit.ghost = None;
            if let Some(next) = proposed
                && next != *list
            {
                commit(s, next, i);
                if s.status.is_empty() {
                    s.status = notices::done(t!("editor-moved"))
                }
            }
        } else {
            let target = proposed.as_ref().map_or(r, |next| next[i]);
            s.edit.ghost = Some((target, proposed.is_some()));
            s.edit.limit = if proposed.is_none() {
                t!("editor-no-drop")
            } else {
                ""
            };
            s.edit.moving = Some(MovePreview {
                index: i,
                source: DragSource::Placed([d.dx, d.dy]),
                proposed,
            });
        }
        return;
    }
    let proposed = resize_plan(list, i, r).filter(|next| agreed(list, next));
    let valid = proposed.is_some();
    if !matches!(d.phase, rune::Phase::Up) {
        let direction = if corner == 1 { 1 } else { -1 };
        let tw = original.w + direction * dx;
        let th = original.h + direction * dy;
        s.edit.limit = if !valid {
            t!("editor-blocked")
        } else if dx != 0 && tw <= min_w {
            t!("editor-min-width")
        } else if dx != 0 && tw >= max_w {
            t!("editor-max-width")
        } else if dy != 0 && th <= min_h {
            t!("editor-min-height")
        } else if dy != 0 && th >= max_h {
            t!("editor-max-height")
        } else if tw != r.w || th != r.h {
            t!("editor-edge")
        } else {
            ""
        };
        s.edit.ghost = Some((r, valid));
        s.edit.moving = Some(MovePreview {
            index: i,
            source: DragSource::Resize,
            proposed,
        });
        return;
    }
    s.edit.ghost = None;
    s.edit.moving = None;
    if let Some(next) = proposed
        && next != *list
    {
        commit(s, next, i)
    }
}

pub fn duplicate(s: &mut Deck, i: usize) {
    let mut list = s.layouts[s.page].clone();
    let original = list[i].inner();
    let [min_w, min_h, _, _] = original.bounds();
    let Some(mut copy) = nearest_space(&list, None, original).or_else(|| {
        nearest_space(
            &list,
            None,
            Widget {
                w: min_w,
                h: min_h,
                ..original
            },
        )
    }) else {
        s.status = notices::check(t!("editor-resize-one"));
        return;
    };
    copy.away = None;
    if kinds::is_counter(copy.kind) {
        copy.id = fresh_id()
    }
    if kinds::has_settings(copy.kind) {
        copy.id = fresh_id();
        s.work.copy(original.id, copy.id)
    }
    if kinds::is_picture(copy.kind) {
        copy.id = fresh_id();
        s.tools.duplicate(original.id, copy.id)
    }
    let n = list.len();
    list.push(copy);
    commit(s, list, n)
}

pub fn add(s: &mut Deck, kind: usize) {
    let list = &s.layouts[s.page];
    if let Some(next) = joined(list, |list| first_space(list, kind, s.tall)) {
        let i = next.len() - 1;
        commit(s, next, i);
    } else {
        s.status = notices::check(t!("editor-resize-one"))
    }
}

pub fn move_to(s: &mut Deck, i: usize, id: usize) {
    if let Some(next) = destination(s, i, id) {
        commit(s, next, i);
        if s.status.is_empty() {
            s.status = notices::done(t!("editor-moved"))
        }
    }
}
