//! The songs that come next, which a finger can move or swipe away.
use super::*;
use margo_ui_kit::ytm::queue::Lifted;
use rune::Phase;
use std::collections::HashMap;

const ROW: f32 = 76.;
const PITCH: f32 = 84.;

/// The current song and those after it, by their place in the queue.
fn shown(m: &State) -> Vec<usize> {
    let rest = (m.index + 1..m.queue.len()).filter(|&i| !m.hidden(&m.queue[i]));
    std::iter::once(m.index).chain(rest).collect()
}

/// How far down the list the lifted song is, and the place it would take.
fn hangs(m: &State, held: Lifted, count: usize, u: f32) -> (f32, usize) {
    let pitch = PITCH * u;
    let last = count.saturating_sub(1).max(1);
    let top = held.pointer - m.queue_at.0[1] - held.grab + m.queue_at.1;
    let top = top.clamp(pitch, last as f32 * pitch);
    (top, ((top / pitch).round() as usize).clamp(1, last))
}

/// Puts the song down where it hangs.
fn drop_song(m: &mut State, u: f32) {
    let Some(held) = m.lifted.take() else { return };
    let songs = shown(m);
    let (_, to) = hangs(m, held, songs.len(), u);
    if let (Some(&from), Some(&to)) = (songs.get(held.from), songs.get(to)) {
        m.move_queued(from, to)
    }
}

fn grip(place: usize, u: f32) -> El {
    el().size(TOUCH * u, ROW * u)
        .center()
        .child(icons::symbol("grip", 32. * u, ink(0.72)))
        .label(t!("music-move-song"))
        .cursor(rune::Cursor::Pointer)
        .on_drag(move |s: &mut Deck, d, tx| {
            let m = &mut s.ytm;
            if d.cancelled || d.escaped {
                m.lifted = None
            } else if d.phase == Phase::Down {
                m.lifted = Some(Lifted {
                    from: place,
                    pointer: d.window[1],
                    grab: d.y,
                })
            } else if let Some(held) = &mut m.lifted {
                held.pointer = d.window[1];
                if d.phase == Phase::Up {
                    drop_song(m, u)
                }
            }
            tx.instant()
        })
        .touch_drags_at_once()
        .key(format!("ytm-grip-{place}"))
}

fn face(s: &Deck, i: usize, w: f32, u: f32) -> El {
    let m = &s.ytm;
    let song = &m.queue[i];
    let name = if i == m.index {
        charts::accent(s)
    } else {
        ink(1.)
    };
    let room = w - 88. * u;
    let text = col()
        .gap(3. * u)
        .child(music::scrolling_label(&song.title, 25. * u, room, name))
        .child(music::scrolling_label(
            &song.artist,
            20. * u,
            room,
            ink(0.8),
        ));
    let face = row()
        .size(w, ROW * u)
        .center_y()
        .gap(18. * u)
        .child(cover(s, song, 66. * u, false))
        .child(text)
        .clickable()
        .label(song.title.clone())
        .on_press(move |s: &mut Deck| {
            if !flair::shut(&format!("ytm-next-{i}")) {
                s.ytm.select_queued(i)
            }
        });
    menu::hold(face, menu::Place::Queue(i))
}

pub fn list(s: &Deck, w: f32, h: f32, u: f32) -> El {
    let m = &s.ytm;
    let songs = shown(m);
    let pitch = PITCH * u;
    let line = w - 20. * u;
    let held = m
        .lifted
        .filter(|l| (1..songs.len()).contains(&l.from))
        .map(|l| (l.from, hangs(m, l, songs.len(), u)));
    let mut all = el().size(line, songs.len() as f32 * pitch);
    let mut known = HashMap::new();
    for (place, &i) in songs.iter().enumerate() {
        let song = &m.queue[i];
        let times = known.entry(&song.id).or_insert(0);
        *times += 1;
        let up = held.is_some_and(|(from, _)| from == place);
        let y = match held {
            Some((_, (top, _))) if up => top,
            Some((from, (_, to))) => {
                let without = place - usize::from(place > from);
                (without + usize::from(without >= to)) as f32 * pitch
            }
            None => place as f32 * pitch,
        };
        // A long queue is only drawn around what can be seen.
        let seen = m.queue_at.1 - h..m.queue_at.1 + 2. * h;
        if !up && !seen.contains(&y) {
            continue;
        }
        let first = place == 0;
        let room = line - (2. * TOUCH + 14.) * u;
        let song_face = face(s, i, room, u);
        let mut parts = row().size(line, ROW * u).center_y().gap(7. * u);
        parts = parts.child(if first {
            song_face.key(format!("ytm-next-{i}"))
        } else {
            let size = [room, ROW * u];
            song_row(i, song, song_face, size, u, flair::Fold::Up, 0.)
        });
        parts = parts.child(menu::dots(menu::Place::Queue(i), u));
        if !first {
            parts = parts.child(grip(place, u))
        }
        let parts = if up {
            flair::lift(parts.radius(14. * u).fill(ink(0.25)), true, u)
        } else {
            flair::lift(parts.radius(14. * u), false, u)
        };
        let key = format!("queue-{}-{times}", song.id);
        let to = [0., y, line, ROW * u];
        let body = el().absolute(0., y).size(line, ROW * u).child(parts);
        let body = if up {
            glide::carry(body, &key, to).raise()
        } else {
            glide::place(body, &key, to, None)
        };
        all = all.child(body.key(key))
    }
    let edges = rune::DragAutoScroll::new(70. * u, 700. * u).on_pointer_drag(true);
    col()
        .size(w, h)
        .scroll(rune::ScrollSpec::default())
        .scroll_drag_auto_scroll(edges)
        .on_layout(|s: &mut Deck, at| s.ytm.queue_at.0 = at)
        .on_scroll_offset_state(|s: &mut Deck, at, tx| {
            if s.ytm.queue_at.1 != at.offset[1] {
                s.ytm.queue_at.1 = at.offset[1];
                s.ytm.touched()
            }
            tx.instant()
        })
        .key("ytm-up-next")
        .child(all)
}

/// The height of the offer to bring songs back.
const UNDO: f32 = 78.;

/// What the list above it leaves free.
pub fn undo_room(m: &State, u: f32) -> f32 {
    if m.removed.is_some() {
        (UNDO + 10.) * u
    } else {
        0.
    }
}

/// Offers to bring back what was just taken out of the queue.
pub fn undo(m: &State, w: f32, h: f32, u: f32) -> Option<El> {
    let removed = m.removed.as_ref()?;
    let text = match removed.songs.as_slice() {
        [(_, song)] => t!("music-removed", name = song.title.as_str()),
        songs => t!("music-removed-count", count = songs.len()),
    };
    let wide = stage::side(w, u);
    let name = t!("common-undo");
    let button = fit(name, u).max(120. * u);
    let room = wide - button - 44. * u;
    let bar = row()
        .absolute(w - wide, h - UNDO * u)
        .size(wide, UNDO * u)
        .center_y()
        .gap(12. * u)
        .radius(18. * u)
        .fill(ink(0.97))
        .on_press(|_: &mut Deck| {})
        .child(el().w(12. * u))
        .child(
            el().w(room)
                .child(music::scrolling_label(&text, 23. * u, room, ink(0.15))),
        )
        .child(
            el().size(button, TOUCH * u)
                .center()
                .radius(14. * u)
                .fill(ink(0.17))
                .hover(ink(0.25))
                .press(ink(0.33))
                .child(label(name, 23. * u, ink(1.)))
                .role("button")
                .label(name.to_owned())
                .focusable(true)
                .clickable()
                .on_press(|s: &mut Deck| s.ytm.undo_removed())
                .key("ytm-undo"),
        )
        .key("ytm-undo-bar");
    Some(flair::come(bar, [0., 50. * u], 0.))
}

/// How many songs follow and for how long, and the button that takes them away.
pub fn ahead(m: &State, u: f32) -> El {
    let (count, seconds) = m.ahead();
    let line = row().h(TOUCH * u).center_y().gap(16. * u);
    if count == 0 {
        return line;
    }
    let facts = format!(
        "{}  ·  {}",
        t!("music-song-count", count = count),
        stats::duration(seconds * 1000)
    );
    let name = t!("common-hold-to-clear");
    let clear = key(name, fit(name, u), TOUCH * u, false, |_| {});
    line.child(label(facts, 20. * u, ink(0.76)))
        .child(flair::hold(clear, "ytm-queue-clear", 20. * u, |s| {
            s.ytm.clear_queue()
        }))
}
