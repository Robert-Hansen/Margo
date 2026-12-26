//! The song that plays: its widget and the bar below the page.
use super::*;

/// The cover in the bar.
pub const SMALL: f32 = 86.;

pub fn player_tile(s: &Deck, w: f32, h: f32, t: &Item, scale: f32) -> El {
    let m = &s.ytm;
    let wide = w >= 1.8 * h && (w >= 438. * scale || h < 200. * scale);
    let u = if wide {
        (w / 490.).min(h / 188.)
    } else {
        (w / 335.).min(h / 232.)
    };
    let pad = 16. * u;
    let d = if wide {
        (h - 2. * pad).min(w * 0.285)
    } else {
        (h * 0.42).min(w * 0.32)
    };
    let available = w - 2. * pad;
    let content = if wide { available - d - pad } else { available };
    // The editor and the output use the same physical touch budget, even during live resize.
    let controls_u = (content / 350.).min(u);
    let extra = controls_u * 56. >= 44. * scale;
    let split = wide && content >= 646. * u;
    let button_w = if split { 374. * u } else { content };
    let headline_w = if split {
        content - button_w - pad
    } else {
        content
    };
    let text_room = if wide {
        headline_w
    } else {
        headline_w - d - pad
    };
    let show_heart =
        m.account && controls_u * 62. >= 44. * scale && text_room - 70. * controls_u >= 113. * u;
    let heart_w = if show_heart { 70. * controls_u } else { 0. };
    let text_w = text_room - heart_w;
    let details = col()
        .w(text_w)
        .gap(5. * u)
        .child(music::scrolling_label(&t.title, 25. * u, text_w, ink(1.)))
        .child(music::scrolling_label(
            match m.playback {
                Playback::Loading => t!("music-loading-audio"),
                Playback::Failed if !m.playback_error.is_empty() => &m.playback_error,
                Playback::Failed => t!("music-retry"),
                _ if m.ratings.get(t.rating_key()).is_some_and(|r| r.failed) => {
                    t!("music-rating-failed")
                }
                _ => &t.artist,
            },
            20. * u,
            text_w,
            ink(0.78),
        ));
    let header_h = if wide { 62. * u } else { d.max(62. * u) };
    let mut header = row()
        .size(headline_w - heart_w, header_h)
        .center_y()
        .gap(pad);
    if !wide {
        header = header.child(if m.prefs.content.badges {
            el().size(d, d)
                .child(cover(s, t, d, false))
                .child(m.badge(t, u))
        } else {
            cover(s, t, d, false)
        })
    }
    let open = gesture(header.child(details).label(t!("music-open")), u, |s| {
        s.ytm.launch()
    })
    .key("ytm-open");
    let mut headline = row().size(headline_w, header_h).center_y().child(open);
    if show_heart {
        headline = headline.child(el().size(heart_w, header_h).center().child(heart_control(
            s,
            t,
            controls_u,
            "ytm-tile-heart",
        )))
    }
    let playing = m.playback == Playback::Playing;
    let button_u = if extra { controls_u } else { u };
    let gap = if extra {
        ((button_w - 298. * button_u) / 4.).min(38. * button_u)
    } else {
        24. * u
    };
    let mut buttons = row().size(button_w, 62. * u).center().gap(gap);
    if extra {
        buttons = buttons.child(shuffle_control(s, button_u).key("ytm-tile-shuffle"))
    }
    buttons = buttons
        .child(
            icon_button(
                "back",
                t!("music-previous-song"),
                56. * button_u,
                false,
                State::previous,
            )
            .key("ytm-tile-prev"),
        )
        .child(
            icon_button(
                if playing { "pause" } else { "triangle" },
                if playing {
                    t!("common-pause")
                } else {
                    t!("common-play")
                },
                62. * button_u,
                true,
                State::toggle,
            )
            .key("ytm-tile-play"),
        )
        .child(
            icon_button(
                "next",
                t!("music-next-song"),
                56. * button_u,
                false,
                State::next_song,
            )
            .key("ytm-tile-next"),
        );
    if extra {
        buttons = buttons.child(repeat_control(s, button_u).key("ytm-tile-repeat"))
    }
    let progress = el()
        .size(content, 5. * u)
        .clip_rounded(2.5 * u)
        .fill(ink(0.38))
        .child(
            el().size(content * m.fraction(), 5. * u)
                .fill(charts::accent(s)),
        );
    let main = if split {
        let elapsed = clock(m.position);
        let duration = if t.len > 0 {
            clock(t.len)
        } else {
            "—".into()
        };
        col()
            .w(content)
            .gap(15. * u)
            .child(row().center_y().gap(pad).child(headline).child(buttons))
            .child(progress)
            .child(
                row()
                    .w(content)
                    .child(label(elapsed, 18. * u, ink(0.78)))
                    .child(el().grow(1.))
                    .child(label(duration, 18. * u, ink(0.78))),
            )
    } else {
        col()
            .w(content)
            .gap(12. * u)
            .child(headline)
            .child(progress)
            .child(buttons)
    };
    let mut tile = row().size(w, h).center().gap(pad);
    if wide {
        tile = tile.child(gesture(
            cover(s, t, d, false).label(t!("music-open")),
            u,
            |s| s.ytm.launch(),
        ))
    }
    tile.child(main)
}

pub fn dock(s: &Deck, w: f32, u: f32) -> El {
    let m = &s.ytm;
    let t = m.now().unwrap();
    let h = 132. * u;
    // Wide displays have room for a longer timeline, which makes seeking precise.
    let center = 524. * u + ((w - 1432. * u) * 0.4).max(0.);
    let side = (w - center) / 2.;
    let rating = m.ratings.get(t.rating_key());
    let down = m.account && m.prefs.content.dislike;
    let heart = if down {
        130. * u
    } else if m.account {
        68. * u
    } else {
        0.
    };
    let title = side - heart - 144. * u;
    let subtitle = if m.source.is_empty() {
        t.artist.clone()
    } else {
        format!("{}  ·  {}", t.artist, ytm::heading(&m.source))
    };
    let track = row()
        .size(side - heart, h)
        .center_y()
        .gap(18. * u)
        .child(el().w(2. * u))
        .child(
            // It leaves for Now Playing, and is back once the large one is there.
            sleeve(s, SMALL * u, 0.078).opacity(if m.progress() <= 0. {
                1.
            } else {
                ((m.progress() - 0.7) / 0.3).clamp(0., 1.)
            }),
        )
        .child({
            let names = col()
                .gap(6. * u)
                .child(music::scrolling_label(&t.title, 25. * u, title, ink(1.)))
                .child(music::scrolling_label(
                    match m.playback {
                        Playback::Loading => t!("music-loading-audio"),
                        Playback::Failed if !m.playback_error.is_empty() => &m.playback_error,
                        Playback::Failed => t!("music-failed"),
                        _ if rating.is_some_and(|r| r.failed) => t!("music-rating-failed"),
                        _ => m
                            .rating_note
                            .filter(|(at, _)| at.elapsed().as_secs_f32() < 3.)
                            .map_or(&subtitle, |(_, note)| note),
                    },
                    21. * u,
                    title,
                    ink(0.78),
                ))
                .key(format!("ytm-song-{}", m.g));
            if stage::fresh(m) {
                flair::come(names, [m.turn * 40. * u, 0.], 0.)
            } else {
                names
            }
        })
        .clickable()
        .label(t!("music-toggle-playing"))
        .key("ytm-expand")
        .on_press(|s: &mut Deck| s.ytm.expand());
    let track = menu::hold(track, menu::Place::Queue(m.index));
    let playing = m.playback == Playback::Playing;
    let pos = m.seeking.map_or(m.position, |f| (f * t.len as f32) as u64);
    let middle = col()
        .size(center, h)
        .center()
        .child(
            // Lifted a little so the play button keeps clear of the bar's edge.
            row()
                .mt(-12. * u)
                .center_y()
                .gap(12. * u)
                .child(label(clock(pos), 19. * u, ink(0.8)))
                .child(slider(s, center - 174. * u, u, true))
                .child(label(
                    if t.len == 0 {
                        "—".to_string()
                    } else {
                        clock(t.len)
                    },
                    19. * u,
                    ink(0.8),
                )),
        )
        .child(
            row()
                .center_y()
                .gap(26. * u)
                .child(shuffle_control(s, u).key("ytm-shuffle"))
                .child(icon_button(
                    "back",
                    t!("music-previous-song"),
                    66. * u,
                    false,
                    |m| m.previous(),
                ))
                .child(
                    round_button(
                        flair::turn(icons::symbol(
                            if playing { "pause" } else { "play" },
                            68. * 0.52 * u,
                            ink(0.13),
                        ))
                        .key(if playing { "pause" } else { "play" }),
                        if playing {
                            t!("common-pause")
                        } else {
                            t!("common-play")
                        },
                        68. * u,
                        true,
                        State::toggle,
                    )
                    .key("ytm-play"),
                )
                .child(icon_button(
                    "next",
                    t!("music-next-song"),
                    66. * u,
                    false,
                    |m| m.next_song(),
                ))
                .child(repeat_control(s, u).key("ytm-repeat")),
        );
    let level = m.level();
    let spare = (side - 442. * u).max(0.);
    let volume = 176. * u + spare * 0.4;
    // Small windows keep the sleep timer in the settings only.
    let sleep = if spare * 0.6 >= 88. * u { 88. * u } else { 0. };
    let more = if spare * 0.6 - sleep >= 80. * u {
        80. * u
    } else {
        0.
    };
    let right = row()
        .size(side, h)
        .center_y()
        .gap(12. * u)
        .child(
            el().w(spare * 0.6 - sleep - more)
                .h(h)
                .clickable()
                .label(t!("music-toggle-player"))
                .on_press(|s: &mut Deck| s.ytm.expand()),
        )
        .children((more > 0.).then(|| menu::dots(menu::Place::Queue(m.index), u)))
        .children((sleep > 0.).then(|| sound::sleep_button(s, u)))
        .child(
            icon_button(
                if level > 0. { "speaker" } else { "silent" },
                t!("music-mute"),
                TOUCH * u,
                false,
                |m| {
                    m.set_level(if m.level() == 0. {
                        m.volume.unwrap_or(0.55)
                    } else {
                        0.
                    })
                },
            )
            .key("ytm-mute"),
        )
        .child(slider(s, volume, u, false).key("ytm-volume"))
        .child(
            el().w(66. * u)
                .child(label(format!("{:.0}%", 100. * level), 21. * u, ink(0.84))),
        )
        .child(
            el().size(64. * u, 88. * u)
                .center()
                .child(label(if m.expanded { "⌄" } else { "⌃" }, 38. * u, ink(1.)))
                .clickable()
                .label(t!("music-toggle-expanded"))
                .on_press(|s: &mut Deck| s.ytm.expand()),
        );
    row()
        .size(w, h)
        .center_y()
        .fill(ink(0.17))
        .border(1., ink(0.32))
        .radius(20. * u)
        .child(track)
        .child(if m.account {
            let mut actions =
                row()
                    .size(heart, h)
                    .center()
                    .child(heart_control(s, t, u, "ytm-heart"));
            if down {
                let active = rating.is_some_and(|r| r.disliked);
                let b = mode_icon(
                    s,
                    "dislike",
                    if active {
                        t!("music-remove-dislike-long")
                    } else {
                        t!("music-dislike-song")
                    },
                    active,
                    u,
                    |m| m.rate(true, true),
                )
                .key("ytm-dislike");
                actions = actions.child(if rating.is_some_and(|r| r.pending) {
                    b.inert().opacity(0.5)
                } else {
                    b
                })
            }
            actions
        } else {
            el().size(0., 0.)
        })
        .child(middle)
        .child(right)
}

/// Whether the player or the lyrics look different by now, without any news.
pub fn moves(m: &mut State) -> bool {
    let playing = m.playback == Playback::Playing;
    if m.open {
        return playing || frame_delay(m) < 100;
    }
    let line = (m.verse && playing).then(|| m.line());
    std::mem::replace(&mut m.sung, line) != line
}

pub fn frame_delay(m: &State) -> u8 {
    if !m.open {
        let verse = m.verse && m.playback == Playback::Playing;
        return if m.playback == Playback::Loading || m.dozing() || m.ending() || verse {
            100
        } else {
            0
        };
    }
    if m.transition
        .is_some_and(|(t, _)| t.elapsed().as_secs_f32() < m.duration() + 0.04)
        || m.sidebar_motion
            .is_some_and(|(t, _)| t.elapsed().as_secs_f32() < m.duration() + 0.04)
        || m.spectrum_on
        || stage::arriving(m)
        || m.turning_calm()
        || (m.expanded
            && m.prefs.appearance.drift
            && !m.prefs.appearance.flat
            && m.playback == Playback::Playing)
        || m.sings() && !m.calm.on && m.playback == Playback::Playing
    {
        return 16;
    }
    if m.appending || m.busy || m.asking || m.fetching || m.playback == Playback::Loading {
        return 32;
    }
    100
}
