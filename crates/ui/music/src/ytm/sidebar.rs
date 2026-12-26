//! The places on the left.
use super::*;

pub fn sidebar(s: &Deck, w: f32, h: f32, u: f32) -> El {
    let m = &s.ytm;
    let reveal = ((w / u - 66.) / 222.).clamp(0., 1.);
    let open = 288. * u / w;
    let entry = |w: f32,
                 size: f32,
                 glyph: &'static str,
                 name: &'static str,
                 active: bool,
                 action: fn(&mut State)| {
        let fg = if active { ink(0.16) } else { ink(0.87) };
        let mut b = row()
            .size(w, TOUCH * u)
            .gap(size * 0.6 * u)
            .center_y()
            .radius(10. * u)
            .fill(if active { ink(0.96) } else { ink(0.135) })
            .hover(if active { ink(0.9) } else { ink(0.25) })
            .press(ink(0.44))
            .child(el().w(3. * u))
            .child(icons::symbol(glyph, 28. * u, fg))
            .label(name)
            .clickable()
            .focusable(true)
            .on_press(move |s: &mut Deck| action(&mut s.ytm));
        if reveal > 0. {
            // As wide as it gets, so that the text keeps its size while the sidebar opens.
            let room = w * open - (40. + 1.2 * size) * u;
            b = b
                .clip_rounded(10. * u)
                .child(fitted(name, size * u, room, fg).opacity(reveal))
        }
        b
    };
    let item = |glyph, name, active, action| entry(w, 22., glyph, name, active, action);
    let title = el().size(w, TOUCH * u * reveal).clip_rounded(0.).child(
        row()
            .size(288. * u, TOUCH * u)
            .center_y()
            .gap(10. * u)
            .opacity(reveal)
            .child(disc(0.4 * u))
            .child(label(
                if local_audio() {
                    t!("sensors-local")
                } else {
                    t!("guide-music")
                },
                31. * u,
                ink(1.),
            )),
    );
    let mut lists = col()
        .w(w)
        .grow(1.)
        .min_h(0.)
        .gap(4. * u)
        .scroll(rune::ScrollSpec::default())
        .key("ytm-nav")
        .child(item(
            "home",
            t!("music-home"),
            m.heading == "Home" && !m.searching(),
            |m| m.show_home(""),
        ));
    if !local_audio() {
        lists = lists
            .child(
                item(
                    "search",
                    t!("music-search-page"),
                    m.searching(),
                    State::open_search,
                )
                .key("ytm-find"),
            )
            .child(item(
                "compass",
                t!("music-explore"),
                m.heading == "Charts",
                |m| m.browse("charts", "", "Charts"),
            ))
            .child(item(
                "library",
                t!("music-library"),
                m.in_library(),
                State::library,
            ));
    }
    let settings = item("setup", t!("common-settings"), false, |m| {
        m.settings = true;
        m.keys = false
    })
    .key("ytm-settings");
    let back = item("left", t!("common-widgets"), false, State::dismiss).key("ytm-back");
    let nav = col()
        .size(w, h)
        .gap(4. * u)
        .child(back)
        .children((reveal > 0.).then_some(title));
    let finish = |lists: El| {
        nav.child(lists)
            .child(el().size(w, 1.).fill(ink(0.30)))
            .child(settings)
    };
    let queue = item(
        "queue",
        t!("music-queue"),
        m.heading == "Queue",
        State::show_queue,
    );
    if local_audio() {
        return finish(lists.child(queue));
    }
    if m.account {
        lists = lists.child(
            item(
                "heart-filled",
                t!("music-liked-music"),
                m.liked_view,
                State::open_likes,
            )
            .key("ytm-liked"),
        )
    }
    // The signs alone fit without scrolling. Now Playing has the queue as well.
    if reveal > 0. {
        lists = lists.child(queue)
    }
    if reveal > 0. && m.account {
        lists = lists.child(
            row()
                .size(w, TOUCH * u * reveal)
                .clip_rounded(0.)
                .opacity(reveal)
                .center_y()
                .child(el().w(3. * u))
                .child(label(t!("music-playlists-title"), 17. * u, ink(0.7)))
                .child(el().grow(1.))
                .child(icon_button(
                    "replay",
                    t!("music-refresh-playlists"),
                    TOUCH * u,
                    false,
                    State::refresh_library,
                )),
        );
    }
    if !m.account {
        lists = lists.child(item(
            "files",
            if m.login {
                t!("music-signing-in")
            } else {
                t!("common-sign-in")
            },
            false,
            State::sign_in,
        ))
    } else if reveal == 0. {
        return finish(lists);
    } else if m.fetching {
        lists = lists
            .child(flair::bone(w, TOUCH * u, 0.))
            .child(flair::bone(w, TOUCH * u, 0.55))
    } else {
        for t in m.saved.iter().filter(|t| t.id != "LM") {
            let id = t.id.clone();
            let name = t.title.clone();
            let mut card = row()
                .size(w, 66. * u)
                .center_y()
                .gap(10. * u)
                .radius(9. * u)
                .hover(ink(0.24))
                .child(el().w(1. * u))
                .child(cover(s, t, 54. * u, false));
            if w > 90. * u {
                card = card.clip_rounded(8. * u).child(
                    col()
                        .opacity(reveal)
                        .gap(1. * u)
                        .child(music::scrolling_label(
                            &t.title,
                            20. * u,
                            w - 88. * u,
                            ink(1.),
                        ))
                        .child(music::scrolling_label(
                            &t.artist,
                            17. * u,
                            w - 88. * u,
                            ink(0.72),
                        )),
                )
            }
            lists = lists.child(
                card.clickable()
                    .label(t.title.clone())
                    .on_press(move |s: &mut Deck| s.ytm.browse("playlist", &id, &name)),
            )
        }
    }
    finish(lists)
}

pub fn music_switch(title: &str, on: bool, width: f32, u: f32, change: fn(&mut State)) -> El {
    let track = el()
        .size(76. * u, 42. * u)
        .radius(21. * u)
        .fill(if on { blue() } else { ink(0.38) })
        .child(
            el().absolute(if on { 39. * u } else { 5. * u }, 5. * u)
                .size(32. * u, 32. * u)
                .radius(16. * u)
                .fill(ink(1.)),
        );
    row()
        .size(width, 76. * u)
        .center_y()
        .radius(15. * u)
        .fill(ink(0.19))
        .hover(ink(0.25))
        .press(ink(0.31))
        .child(el().w(20. * u))
        .child(label(title, 24. * u, ink(0.95)))
        .child(el().grow(1.))
        .child(track)
        .child(el().w(20. * u))
        .label(format!(
            "{title}, {}",
            if on {
                t!("common-on")
            } else {
                t!("common-off")
            }
        ))
        .role("button")
        .focusable(true)
        .clickable()
        .on_press(move |s: &mut Deck| {
            change(&mut s.ytm);
            s.ytm.save()
        })
}
