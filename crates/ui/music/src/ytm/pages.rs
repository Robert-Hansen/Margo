//! What a page looks like: songs in rows, shelves to swipe, results or covers.
use super::*;
use rune::ScrollSpec;

/// Height of a song in a list, and the space below it.
const LINE: f32 = 74.;
const SPACE: f32 = 6.;
/// The part with the cover of an album or playlist.
const FRONT: f32 = 350.;
/// Pages that are taller than this have no use for shelves that move sideways.
const TALL: f32 = 800.;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Form {
    Grid,
    /// The songs of an album or a playlist, with its cover beside them.
    Tracks,
    Lines,
    Shelves,
    /// The same with the artist beside them.
    Artist,
    /// Everything that was found, with the best result first.
    Results,
}

pub fn form(m: &State, h: f32, u: f32) -> Form {
    let songs = m.rows.iter().all(|t| !t.list);
    match m.location.as_ref().map_or("", |p| p.op) {
        "album" | "playlist" if songs => Form::Tracks,
        "search" if !local_audio() => match m.search_kind() {
            "All" => Form::Results,
            "Songs" => Form::Lines,
            _ => Form::Grid,
        },
        "home" | "search" if local_audio() => Form::Lines,
        "home" | "charts" if h <= TALL * u => Form::Shelves,
        "artist" if h <= TALL * u => Form::Artist,
        _ => Form::Grid,
    }
}

pub fn page(s: &Deck, w: f32, h: f32, u: f32, visible: &[usize]) -> El {
    let m = &s.ytm;
    if visible.is_empty() {
        return grid(s, w, h, u, visible);
    }
    match form(m, h, u) {
        Form::Grid => grid(s, w, h, u, visible),
        Form::Lines => lines(s, w, h, u, visible, false),
        Form::Shelves => shelves(s, h, w, u, visible),
        Form::Results => results(s, w, h, u, visible),
        Form::Artist => {
            let side = FRONT * u;
            let gap = 40. * u;
            row()
                .size(w, h)
                .gap(gap)
                .child(artist(s, side, h, u, visible))
                .child(shelves(s, h, w - side - gap, u, visible))
        }
        Form::Tracks => {
            let side = FRONT * u;
            let gap = 40. * u;
            row()
                .size(w, h)
                .gap(gap)
                .child(front(s, side, h, u, visible))
                .child(lines(s, w - side - gap, h, u, visible, true))
        }
    }
}

fn choose(card: El, t: &Item, idx: usize) -> El {
    let card = card
        .label(t.title.clone())
        .key(format!("ytm-card-{idx}"))
        .clickable()
        .on_press(move |s: &mut Deck| {
            if !flair::shut(&format!("ytm-card-{idx}")) {
                s.ytm.choose(idx)
            }
        });
    if t.list {
        card
    } else {
        menu::hold(card, menu::Place::Row(idx))
    }
}

fn dimmed(m: &State, t: &Item, card: El) -> El {
    let disliked = m.ratings.get(t.rating_key()).is_some_and(|r| r.disliked);
    if m.prefs.content.dim && disliked {
        card.opacity(0.58)
    } else {
        card
    }
}

/// A cover with its rating, as far as it is known.
fn rated(s: &Deck, t: &Item, d: f32, u: f32) -> El {
    let picture = cover(s, t, d, false);
    if s.ytm.prefs.content.badges {
        el().size(d, d).child(picture).child(s.ytm.badge(t, u))
    } else {
        picture
    }
}

fn plays(m: &State, t: &Item) -> bool {
    m.now().is_some_and(|n| n.id == t.id)
}

fn name_color(s: &Deck, t: &Item) -> Color {
    if plays(&s.ytm, t) {
        charts::accent(s)
    } else {
        ink(1.)
    }
}

/// A cover with its names below, `d` wide and 72 taller.
pub fn card(s: &Deck, idx: usize, d: f32, u: f32) -> El {
    let t = &s.ytm.rows[idx];
    let name = name_color(s, t);
    let card = col()
        .size(d, d + 72. * u)
        .gap(6. * u)
        .child(rated(s, t, d, u))
        .child(music::scrolling_label(&t.title, 22. * u, d, name))
        .child(music::scrolling_label(&t.artist, 19. * u, d, ink(0.76)));
    dimmed(&s.ytm, t, choose(card, t, idx))
}

/// A song in one row. `number` is its place on an album or in a playlist.
fn line(s: &Deck, idx: usize, number: Option<usize>, w: f32, u: f32) -> El {
    let m = &s.ytm;
    let t = &m.rows[idx];
    let active = plays(m, t);
    // Every song of an album has the cover that stands beside them.
    let plain = number.is_some() && m.location.as_ref().is_some_and(|p| p.op == "album");
    let mut room = w - (14. + 8. + 68. + if plain { 0. } else { 72. }) * u;
    let mut face = row()
        .size(w, LINE * u)
        .center_y()
        .gap(14. * u)
        .radius(13. * u)
        .fill(if active { ink(0.24) } else { ink(1.).alpha(0.) })
        .hover(ink(0.24))
        .press(ink(0.3));
    if let Some(n) = number {
        room -= 58. * u;
        let sign = if active {
            icons::symbol("speaker", 26. * u, charts::accent(s))
        } else {
            label(n.to_string(), 21. * u, ink(0.7))
        };
        face = face.child(el().size(44. * u, LINE * u).center().child(sign))
    } else {
        face = face.child(el().w(0.))
    }
    let time = (t.len > 0 && !t.list).then(|| clock(t.len));
    if time.is_some() {
        room -= 78. * u
    }
    let picture = (!plain).then(|| rated(s, t, 58. * u, 0.58 * u));
    face = face.children(picture).child(
        col()
            .w(room)
            .gap(2. * u)
            .child(music::scrolling_label(
                &t.title,
                23. * u,
                room,
                name_color(s, t),
            ))
            .child(music::scrolling_label(&t.artist, 19. * u, room, ink(0.76))),
    );
    if let Some(time) = time {
        face = face.child(row().size(64. * u, LINE * u).center().child(label(
            time,
            19. * u,
            ink(0.76),
        )))
    }
    let end = if t.list {
        el().size(68. * u, LINE * u)
            .center()
            .child(icons::symbol("right", 28. * u, ink(0.6)))
    } else {
        menu::dots(menu::Place::Row(idx), u)
    };
    dimmed(m, t, choose(face.child(end), t, idx))
}

/// Songs in rows, in as many columns as there is room for.
fn lines(s: &Deck, w: f32, h: f32, u: f32, visible: &[usize], numbered: bool) -> El {
    let m = &s.ytm;
    let count = (w / (600. * u)).floor().clamp(1., 4.) as usize;
    let gap = 28. * u;
    let width = (w - 20. * u - gap * (count - 1) as f32) / count as f32;
    let tall = visible.len().div_ceil(count);
    // An album is read down one column and then the next. A list that grows, or has the best
    // first, is read across.
    let down = numbered && !m.liked_view;
    let mut columns = row().gap(gap);
    for c in 0..count {
        let mut column = col().w(width).gap(SPACE * u);
        for r in 0..tall {
            let n = if down { c * tall + r } else { r * count + c };
            if let Some(&idx) = visible.get(n) {
                column = column.child(line(s, idx, numbered.then_some(n + 1), width, u))
            }
        }
        columns = columns.child(column)
    }
    let mut list = col()
        .size(w, h)
        .gap(16. * u)
        .scroll(ScrollSpec::default())
        .key("ytm-lines")
        .child(columns);
    if let Some(more) = load_more(m, u) {
        list = list.child(more)
    }
    list
}

pub fn load_more(m: &State, u: f32) -> Option<El> {
    (m.liked_view && m.more.is_some()).then(|| {
        if m.appending {
            return flair::bone(248. * u, TOUCH * u, 0.);
        }
        key(
            t!("music-load-more"),
            248. * u,
            TOUCH * u,
            false,
            State::more_likes,
        )
    })
}

/// The cover, the name and the buttons of an album or a playlist.
fn front(s: &Deck, w: f32, h: f32, u: f32, visible: &[usize]) -> El {
    let m = &s.ytm;
    let d = front_cover(w, h, u);
    let first = &m.rows[visible[0]];
    let empty = Front::default();
    let front = m.front.as_ref().unwrap_or(&empty);
    let picture = if let Some(p) = &front.cover {
        el().size(d, d)
            .clip_rounded(d * 0.05)
            .pixels_fit(p, rune::SurfaceFit::Fill)
    } else if m.liked_view {
        el().size(d, d)
            .radius(d * 0.05)
            .gradient(tint(s), tint(s).alpha(0.55))
            .center()
            .child(icons::symbol("heart-filled", d * 0.42, Color::WHITE))
    } else {
        cover(s, first, d, false)
    };
    let title = if front.title.is_empty() {
        ytm::heading(&m.heading)
    } else {
        &front.title
    };
    let album = m.location.as_ref().is_some_and(|p| p.op == "album");
    let by = if front.by.is_empty() && album {
        &first.artist
    } else {
        &front.by
    };
    let seconds: u64 = visible.iter().map(|&i| m.rows[i].len).sum();
    let mut facts = vec![t!("music-song-count", count = visible.len())];
    if !front.year.is_empty() {
        facts.insert(0, front.year.clone())
    }
    if seconds > 0 {
        facts.push(stats::duration(seconds * 1000))
    }
    let half = (w - 10. * u) / 2.;
    col()
        .size(w, h)
        .gap(8. * u)
        .child(picture)
        .child(music::scrolling_label(title, 30. * u, w, ink(1.)))
        .children((!by.is_empty()).then(|| music::scrolling_label(by, 21. * u, w, ink(0.82))))
        .child(music::scrolling_label(
            &facts.join("  ·  "),
            19. * u,
            w,
            ink(0.72),
        ))
        .child(
            row()
                .gap(10. * u)
                .child(
                    key(t!("common-play"), half, TOUCH * u, true, |m| {
                        m.play_page(false)
                    })
                    .key("ytm-page-play"),
                )
                .child(
                    key(t!("music-mix"), half, TOUCH * u, false, |m| {
                        m.play_page(true)
                    })
                    .key("ytm-page-mix"),
                ),
        )
}

/// The picture, the name and the buttons of an artist.
fn artist(s: &Deck, w: f32, h: f32, u: f32, visible: &[usize]) -> El {
    let m = &s.ytm;
    let d = artist_picture(w, h, u);
    let front = m.front.as_ref();
    let picture = el().size(d, d).clip_rounded(d / 2.);
    let picture = if let Some(p) = front.and_then(|f| f.cover.as_ref()) {
        flair::arrive(picture.pixels_fit(p, rune::SurfaceFit::Fill).key("artist"))
    } else {
        picture
            .gradient(ink(0.32), ink(0.21))
            .center()
            .child(icons::symbol("mic", d * 0.3, ink(0.65)))
    };
    let title = front.map(|f| f.title.as_str()).filter(|t| !t.is_empty());
    let half = (w - 10. * u) / 2.;
    let mut buttons = row().h(TOUCH * u).gap(10. * u);
    if let Some(&first) = visible.iter().find(|&&i| !m.rows[i].list) {
        buttons = buttons.child(
            key(t!("music-mix"), half, TOUCH * u, true, |m| {
                m.play_page(true)
            })
            .key("ytm-page-mix"),
        );
        if !local_audio() {
            buttons = buttons.child(
                key(t!("music-radio"), half, TOUCH * u, false, move |m| {
                    if let Some(song) = m.rows.get(first).cloned() {
                        m.ask_radio(song)
                    }
                })
                .key("ytm-page-radio"),
            )
        }
    }
    col()
        .size(w, h)
        .gap(8. * u)
        .child(picture)
        .child(music::scrolling_label(
            title.unwrap_or(&m.heading),
            32. * u,
            w,
            ink(1.),
        ))
        .child(label(t!("music-artist"), 20. * u, ink(0.76)))
        .child(el().h(2. * u))
        .child(buttons)
}

fn artist_picture(w: f32, h: f32, u: f32) -> f32 {
    (h - 186. * u).clamp(110. * u, w)
}

fn front_cover(w: f32, h: f32, u: f32) -> f32 {
    (h - 214. * u).clamp(110. * u, w)
}

/// The sections of a page side by side. Songs are rows and everything else covers.
fn shelves(s: &Deck, h: f32, w: f32, u: f32, visible: &[usize]) -> El {
    let m = &s.ytm;
    let room = h - 48. * u;
    let gap = 16. * u;
    let mut all = row().gap(46. * u);
    let same = |a: &usize, b: &usize| m.rows[*a].section == m.rows[*b].section;
    for (i, group) in visible.chunk_by(same).enumerate() {
        let songs = group.iter().all(|&i| !m.rows[i].list);
        let mut shelf = row().gap(gap);
        let (deep, wide) = if songs {
            let deep = (room + SPACE * u) / ((LINE + SPACE) * u);
            (deep.floor().max(1.), 440. * u)
        } else {
            let deep = ((room + gap) / (272. * u)).floor().max(1.);
            let d = (room + gap) / deep - gap - 72. * u;
            (deep, d.min(250. * u))
        };
        for part in group.chunks(deep as usize) {
            let mut column = col().gap(if songs { SPACE * u } else { gap });
            for &idx in part {
                column = column.child(if songs {
                    line(s, idx, None, wide, u)
                } else {
                    card(s, idx, wide, u)
                })
            }
            shelf = shelf.child(column)
        }
        let count = group.len().div_ceil(deep as usize) as f32;
        let across = count * (wide + gap) - gap;
        let section = &m.rows[group[0]].section;
        let title = if section.is_empty() {
            ytm::heading(&m.heading)
        } else {
            section
        };
        let shelf = col()
            .size(across, h)
            .gap(10. * u)
            .child(row().h(38. * u).center_y().child(music::scrolling_label(
                title,
                28. * u,
                across,
                ink(1.),
            )))
            .child(shelf)
            .key(format!("ytm-shelf-{i}"));
        // Those further away are not on the screen yet.
        all = all.child(if i < 6 {
            flair::come(shelf, [54. * u, 0.], i as f32 * 0.06)
        } else {
            shelf
        })
    }
    strip(all, w, h, u).key("ytm-shelves")
}

/// Something wider than its place, which is swiped sideways.
pub fn strip(inside: El, w: f32, h: f32, u: f32) -> El {
    row()
        .size(w, h)
        .scroll_x()
        .scroll_x_wheel(true)
        .scroll_mouse_drag(true)
        .scroll_edge_fade(34. * u)
        .child(inside)
}

fn results(s: &Deck, w: f32, h: f32, u: f32, visible: &[usize]) -> El {
    let m = &s.ytm;
    let idx = visible[0];
    let t = &m.rows[idx];
    let wide = best_width(w, u);
    let tall = h.min(470. * u);
    let inner = wide - 40. * u;
    let d = (tall - 196. * u).clamp(96. * u, inner);
    let mut buttons = row().gap(8. * u).child(
        key(
            if t.list {
                t!("common-open")
            } else {
                t!("common-play")
            },
            inner - if t.list { 0. } else { 76. * u },
            TOUCH * u,
            true,
            move |m| m.choose(idx),
        )
        .key("ytm-best"),
    );
    if !t.list {
        buttons = buttons.child(menu::dots(menu::Place::Row(idx), u))
    }
    let best = col()
        .size(wide, tall)
        .px(20. * u)
        .py(18. * u)
        .gap(8. * u)
        .radius(22. * u)
        .fill(ink(0.2))
        .hover(ink(0.24))
        .child(rated(s, t, d, u))
        .child(music::scrolling_label(
            &t.title,
            28. * u,
            inner,
            name_color(s, t),
        ))
        .child(music::scrolling_label(&t.artist, 20. * u, inner, ink(0.78)))
        .child(el().grow(1.))
        .child(buttons);
    let gap = 26. * u;
    let mut page = row()
        .size(w, h)
        .gap(gap)
        .child(dimmed(m, t, choose(best, t, idx)));
    if visible.len() > 1 {
        page = page.child(lines(s, w - wide - gap, h, u, &visible[1..], false))
    }
    page
}

fn best_width(w: f32, u: f32) -> f32 {
    (w * 0.32).clamp(330. * u, 440. * u)
}

/// The shapes of what is still loading.
pub fn bones(m: &State, w: f32, h: f32, u: f32) -> El {
    let form = form(m, h, u);
    let mut body = row()
        .size(w, h)
        .gap(40. * u)
        .clip_rounded(0.)
        .label(t!("music-loading"));
    let mut left = w;
    match form {
        Form::Grid => return skeleton(w, h, u),
        Form::Shelves => {
            return body.child(shelf_bones(w, h, u));
        }
        Form::Artist => {
            let side = FRONT * u;
            let d = artist_picture(side, h, u);
            let face = col()
                .w(side)
                .gap(14. * u)
                .child(flair::bone(d, d, 0.))
                .child(flair::bone(side * 0.7, 30. * u, 0.2));
            return body.child(face).child(shelf_bones(w - side, h, u));
        }
        Form::Tracks => {
            let side = FRONT * u;
            let d = front_cover(side, h, u);
            left -= side + 40. * u;
            body = body.child(
                col()
                    .w(side)
                    .gap(14. * u)
                    .child(flair::bone(d, d, 0.))
                    .child(flair::bone(side * 0.8, 30. * u, 0.2))
                    .child(flair::bone(side * 0.5, 20. * u, 0.3)),
            )
        }
        Form::Results => {
            let side = best_width(w, u);
            left -= side + 40. * u;
            body = body.child(flair::bone(side, h.min(470. * u), 0.))
        }
        Form::Lines => {}
    }
    let mut rows = col().gap(16. * u);
    for i in 0..(h / (80. * u)).floor().min(9.) as usize {
        rows = rows.child(flair::bone(left, 64. * u, 0.4 + i as f32 * 0.25))
    }
    body.child(rows)
}

fn shelf_bones(w: f32, h: f32, u: f32) -> El {
    let d = (h - 120. * u).min(250. * u);
    let mut line = row().gap(16. * u);
    for i in 0..(w / (d + 16. * u)).ceil() as usize {
        line = line.child(tile_bone(d, i, u))
    }
    col()
        .gap(12. * u)
        .child(flair::bone(207. * u, 36. * u, 0.))
        .child(line)
}

fn tile_bone(d: f32, i: usize, u: f32) -> El {
    let p = i as f32 * 0.44;
    col()
        .gap(9. * u)
        .child(flair::bone(d, d, p))
        .child(flair::bone(d * 0.84, 20. * u, p + 0.16))
        .child(flair::bone(d * 0.56, 16. * u, p + 0.26))
}

fn skeleton(w: f32, h: f32, u: f32) -> El {
    let count = (w / (230. * u)).floor().clamp(2., 10.) as usize;
    let gap = 22. * u;
    let d = ((w - 20. * u + gap) / count as f32 - gap).min(h - 132. * u);
    let mut tiles = row().gap(gap);
    for i in 0..count {
        tiles = tiles.child(tile_bone(d, i, u))
    }
    col()
        .size(w, h)
        .gap(16. * u)
        .clip_rounded(0.)
        .label(t!("music-loading"))
        .child(flair::bone(207. * u, 36. * u, 0.))
        .child(tiles)
}

#[cfg(test)]
mod tests;
