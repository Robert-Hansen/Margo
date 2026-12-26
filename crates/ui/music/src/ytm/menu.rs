//! The menu that opens when a song is held: the queue, radio, ratings, playlists and
//! the pages behind the song.
pub use margo_ui_kit::ytm::menu::*;

use super::*;
use touch::Picker;

/// Opens the menu when the song is held, or clicked with the right mouse button.
pub fn hold(node: El, place: Place) -> El {
    node.on_long_press(move |s: &mut Deck, _, _| s.ytm.hold(place))
        .on_secondary_press(move |s: &mut Deck, _, _| s.ytm.hold(place))
}

/// The button that opens the menu without holding the song.
pub fn dots(place: Place, u: f32) -> El {
    let name = match place {
        Place::Row(i) => format!("ytm-more-{i}"),
        Place::Queue(i) => format!("ytm-more-next-{i}"),
    };
    el().size(68. * u, 68. * u)
        .radius(34. * u)
        .center()
        .hover(ink(0.3))
        .press(ink(0.38))
        .child(icons::symbol("more", 30. * u, ink(0.86)))
        .role("button")
        .label(t!("common-more"))
        .focusable(true)
        .clickable()
        .on_press(move |s: &mut Deck| s.ytm.hold(place))
        .key(name)
}

/// These are large buttons in one row, and the rest are rows below.
fn quick(action: Action) -> bool {
    use Action::{Dislike, Like, PlayNext, Queue, Radio, Remove};
    matches!(action, PlayNext | Queue | Remove | Radio | Like | Dislike)
}

fn tile(action: Action, glyph: &str, name: &str, w: f32, u: f32) -> El {
    let sign = if glyph == "heart-filled" {
        blue()
    } else {
        ink(0.95)
    };
    col()
        .size(w, 118. * u)
        .center()
        .gap(9. * u)
        .radius(16. * u)
        .fill(ink(0.28))
        .hover(ink(0.35))
        .press(ink(0.42))
        .child(icons::symbol(glyph, 32. * u, sign))
        .child(
            label(name, 18. * u, ink(1.))
                .align(rune::Align::Center)
                .max_w(w - 14. * u)
                .wrap(),
        )
        .label(name.to_owned())
        .role("button")
        .focusable(true)
        .clickable()
        .key(format!("ytm-menu-{action:?}"))
        .on_press(move |s: &mut Deck| s.ytm.act(action))
}

fn entry(glyph: &str, name: &str, w: f32, u: f32) -> El {
    row()
        .size(w, 70. * u)
        .center_y()
        .gap(16. * u)
        .radius(15. * u)
        .fill(ink(0.28))
        .hover(ink(0.35))
        .press(ink(0.42))
        .child(el().w(4. * u))
        .child(icons::symbol(glyph, 28. * u, ink(0.95)))
        .child(music::scrolling_label(name, 23. * u, w - 84. * u, ink(1.)))
        .label(name.to_owned())
        .role("button")
        .focusable(true)
        .clickable()
}

/// What can be done with the held song, or the playlists it can go to. It stands at the right
/// side of the page, so that the player below stays in use.
pub fn aside(s: &Deck, w: f32, h: f32, u: f32) -> Option<El> {
    let m = &s.ytm;
    let lists = m.picker == Some(Picker::AddTo);
    let held = m
        .held
        .as_ref()
        .filter(|_| lists || m.picker == Some(Picker::Song))?;
    let wide = (888. * u).min(w);
    let inner = wide - 48. * u;
    let gap = 10. * u;
    let t = &held.item;
    let room = inner - (64. + 2. * 16. + TOUCH) * u - if lists { 78. * u } else { 0. };
    let (title, below) = if lists {
        (t!("music-add-to-playlist"), t.title.as_str())
    } else {
        (t.title.as_str(), t.artist.as_str())
    };
    let mut head = row().size(inner, 68. * u).center_y().gap(16. * u);
    if lists {
        head = head.child(
            icon_button("left", t!("common-back"), TOUCH * u, false, |m| {
                m.picker = Some(Picker::Song)
            })
            .key("ytm-menu-back"),
        )
    }
    head = head
        .child(cover(s, t, 64. * u, false))
        .child(
            col()
                .w(room)
                .gap(3. * u)
                .child(music::scrolling_label(title, 26. * u, room, ink(1.)))
                .child(music::scrolling_label(below, 20. * u, room, ink(0.78))),
        )
        .child(
            icon_button("close", t!("common-close"), TOUCH * u, false, |m| {
                m.picker = None
            })
            .hover(ink(0.33))
            .press(ink(0.42))
            .key(if lists {
                "ytm-picker-cancel"
            } else {
                "ytm-menu-cancel"
            }),
        );
    let half = (inner - gap) / 2.;
    let mut entries: Vec<El> = Vec::new();
    let mut body = col()
        .w(inner)
        .grow(1.)
        .min_h(0.)
        .gap(gap)
        .scroll(rune::ScrollSpec::default())
        .key(if lists { "ytm-lists" } else { "ytm-actions" });
    if lists {
        for (i, list) in playlists(m).enumerate() {
            let row = entry("library", &list.title, half, u).key(format!("ytm-pick-{i}"));
            entries.push(row.on_press(move |s: &mut Deck| {
                s.ytm.picker = None;
                s.ytm.add_to_playlist(i)
            }))
        }
    } else {
        let (large, rest): (Vec<_>, Vec<_>) = m.actions(held).into_iter().partition(|a| quick(a.0));
        let count = large.len().max(1) as f32;
        let size = (inner - gap * (count - 1.)) / count;
        let mut tiles = row().gap(gap);
        for (action, glyph, name) in large {
            tiles = tiles.child(tile(action, glyph, name, size, u))
        }
        body = body.child(tiles);
        for (action, glyph, name) in rest {
            let row = entry(glyph, name, half, u).key(format!("ytm-menu-{action:?}"));
            entries.push(row.on_press(move |s: &mut Deck| s.ytm.act(action)))
        }
    }
    let mut entries = entries.into_iter();
    while let Some(left) = entries.next() {
        body = body.child(row().gap(gap).child(left).children(entries.next()))
    }
    let panel = col()
        .absolute(w - wide, 0.)
        .size(wide, h)
        .px(24. * u)
        .py(18. * u)
        .gap(16. * u)
        .radius(24. * u)
        .fill(ink(0.2))
        .border(1., ink(0.34))
        .child(head)
        .child(body)
        .on_press(|_: &mut Deck| {})
        .on_escape(|s: &mut Deck, _| s.ytm.picker = None)
        .key("ytm-menu");
    let veil = el()
        .absolute(0., 0.)
        .size(w, h)
        .fill(Color::BLACK.alpha(0.42))
        .on_press(|s: &mut Deck| s.ytm.picker = None)
        .key("ytm-menu-veil");
    Some(
        el().absolute(0., 0.)
            .size(w, h)
            .child(flair::arrive(veil))
            .child(flair::come(panel, [150. * u, 0.], 0.)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(m: &State) -> String {
        m.queue.iter().map(|t| t.id.as_str()).collect()
    }

    fn song(id: &str) -> Item {
        Item {
            id: id.into(),
            title: id.into(),
            ..Default::default()
        }
    }

    fn held(m: &mut State, id: &str) {
        m.rows = vec![song(id)];
        m.heading = "Songs".into();
        m.hold(Place::Row(0));
    }

    #[test]
    fn queue_changes_keep_the_current_song_and_survive_shuffle() {
        let mut s = init();
        scene(&mut s);
        let m = &mut s.ytm;
        m.index = 2;
        held(m, "a");
        m.act(Action::PlayNext);
        held(m, "b");
        m.act(Action::Queue);
        assert_eq!((ids(m).as_str(), m.index), ("012a345b", 2));
        m.toggle_shuffle();
        assert_eq!(m.now().unwrap().id, "2");
        m.toggle_shuffle();
        assert_eq!((ids(m).as_str(), m.index), ("012a345b", 2));
        m.show_queue();
        m.hold(Place::Row(0));
        m.act(Action::Remove);
        assert_eq!((ids(m).as_str(), m.index), ("12a345b", 1));
        assert_eq!(m.rows.len(), 7);
        // Moves inside the queue instead of appearing twice.
        m.hold(Place::Queue(6));
        m.act(Action::PlayNext);
        assert_eq!((ids(m).as_str(), m.index), ("12ba345", 1));
        // The current song cannot be removed.
        m.hold(Place::Queue(1));
        let offered = m.actions(m.held.as_ref().unwrap());
        assert!(!offered.iter().any(|a| a.0 == Action::Remove));
        m.act(Action::Remove);
        assert_eq!(ids(m), "12ba345");
    }

    #[test]
    fn radio_continues_the_current_song() {
        let mut s = init();
        scene(&mut s);
        let m = &mut s.ytm;
        let g = m.g;
        m.hold(Place::Queue(0));
        m.act(Action::Radio);
        let token = m.serial;
        let rows = json!([song("0"), song("x"), song("y")]);
        m.receive(json!({"radio":true,"token":token - 1,"rows":rows}));
        assert_eq!(ids(m), "012345");
        m.receive(json!({"radio":true,"token":token,"rows":rows}));
        assert_eq!((ids(m).as_str(), m.g), ("0xy", g));
        m.hold(Place::Queue(1));
        m.act(Action::Radio);
        m.receive(json!({"radio":true,"token":m.serial,"rows":[]}));
        assert_eq!(ids(m), "0xy");
        m.hold(Place::Queue(1));
        m.act(Action::Radio);
        m.receive(json!({"radio":true,"token":m.serial,"rows":rows}));
        assert_eq!((ids(m).as_str(), m.g), ("x0y", g + 1));
    }

    #[test]
    fn a_song_opens_on_the_website() {
        assert_eq!(
            page("a-B_9").unwrap(),
            "https://music.youtube.com/watch?v=a-B_9"
        );
        assert!(page("").is_none() && page("a&list=b").is_none());
        let mut s = init();
        menu_scene(&mut s);
        let held = s.ytm.held.as_ref().unwrap();
        let names: Vec<_> = s.ytm.actions(held).iter().map(|a| a.2).collect();
        assert!(names.contains(&"Open in YouTube Music"));
    }

    #[test]
    fn the_first_queued_song_plays() {
        let mut s = init();
        held(&mut s.ytm, "a");
        s.ytm.act(Action::Queue);
        assert!(ids(&s.ytm) == "a" && s.ytm.playback == Playback::Loading);
    }

    #[test]
    fn holding_opens_the_menu_without_playing() {
        let mut s = init();
        menu_scene(&mut s);
        s.ytm.picker = None;
        s.ytm.held = None;
        let g = s.ytm.g;
        let mut rt =
            rune::Runtime::new(s, ytm::tests::draw, (2560., 720.), rune::Env::new(true, 1.));
        rt.frame(0.);
        let (x, y) = rt.find("ytm-card-1").unwrap();
        rt.pointer_down(x, y);
        for _ in 0..50 {
            rt.frame(0.016);
        }
        assert_eq!(rt.state.ytm.picker, Some(Picker::Song));
        rt.pointer_up(x, y);
        rt.frame(0.016);
        // Letting go neither plays the song nor closes the menu.
        assert_eq!(rt.state.ytm.picker, Some(Picker::Song));
        assert_eq!(rt.state.ytm.g, g);
        testing::tap(&mut rt, "ytm-menu-Like");
        assert!(rt.state.ytm.ratings["1"].pending);
        assert_eq!(rt.state.ytm.picker, None);
        // A short tap still plays.
        testing::tap(&mut rt, "ytm-card-1");
        assert!(rt.state.ytm.g == g + 1 && rt.state.ytm.picker.is_none());
    }

    #[test]
    fn playlists_and_pages() {
        let mut s = init();
        menu_scene(&mut s);
        let mut rt =
            rune::Runtime::new(s, ytm::tests::draw, (2560., 720.), rune::Env::new(true, 1.));
        rt.frame(0.);
        testing::tap(&mut rt, "ytm-menu-Playlist");
        assert_eq!(rt.state.ytm.picker, Some(Picker::AddTo));
        testing::tap(&mut rt, "ytm-pick-0");
        assert!(rt.state.ytm.picker.is_none() && rt.state.ytm.held.is_none());
        rt.state.ytm.receive(json!({"added":true}));
        assert_eq!(rt.state.ytm.rating_note.unwrap().1, "Added to playlist");
        let m = &mut rt.state.ytm;
        m.hold(Place::Row(2));
        m.receive(json!({"g":m.g,"metadata":{"id":"2"}}));
        assert!(m.held.as_ref().unwrap().item.artist_id.is_some());
        m.act(Action::Artist);
        assert!(m.busy && m.location.as_ref().unwrap().op == "artist");
    }
}
