//! The settings of the music page.
use super::*;

pub fn settings_nav(s: &Deck, w: f32, h: f32, u: f32) -> El {
    use Category::{
        Account, Appearance, Content, Discord, Equalizer, Lyrics, Playback, Sound, Stats,
    };

    let m = &s.ytm;
    let input = touch::field(t!("prefs-search"), &m.settings_query, u, |f| {
        f.on_edit(|s: &mut Deck| &mut s.ytm.settings_query)
    })
    .key("ytm-settings-search");
    let compact = h < 600. * u;
    let header = row().size(w, TOUCH * u).center_y().gap(10. * u).child(
        icon_button("left", t!("music-back"), TOUCH * u, false, |m| {
            m.settings = false;
            m.settings_query = Default::default()
        })
        .key("ytm-close-settings"),
    );
    let mut list = col().size(w, h).gap(10. * u);
    // With the player bar open, the search field takes the title's place so more rows fit.
    list = if compact {
        list.child(header.child(el().w(w - (TOUCH + 10.) * u).child(input)))
    } else {
        list.child(header.child(label(t!("common-settings"), 29. * u, ink(1.))))
            .child(el().w(w).child(input))
    };
    let query = m.settings_query.text.trim().to_lowercase();
    let mut group = "";
    let mut sections = col()
        .gap(4. * u)
        .grow(1.)
        .min_h(0.)
        .scroll(rune::ScrollSpec::default())
        .key("ytm-settings-list");
    for (category, section, glyph, words) in [
        (
            Playback,
            t!("music-group-listening"),
            "triangle",
            t!("music-playback-words"),
        ),
        (
            Sound,
            t!("music-group-listening"),
            "speaker",
            t!("music-sound-words"),
        ),
        (
            Equalizer,
            t!("music-group-listening"),
            "equalizer",
            t!("music-equalizer-words"),
        ),
        (
            Lyrics,
            t!("music-group-listening"),
            "queue",
            t!("music-lyrics-words"),
        ),
        (
            Content,
            t!("music-group-listening"),
            "heart",
            t!("music-content-words"),
        ),
        (
            Stats,
            t!("music-group-listening"),
            "stats",
            t!("music-stats-words"),
        ),
        (
            Appearance,
            t!("music-group-look"),
            "theme",
            t!("music-appearance-words"),
        ),
        (
            Account,
            t!("music-group-accounts"),
            "files",
            t!("music-account-words"),
        ),
        (
            Discord,
            t!("music-group-accounts"),
            "discord",
            t!("music-discord-words"),
        ),
    ] {
        if local_audio() && !matches!(category, Playback | Lyrics) {
            continue;
        }
        if !query.split_whitespace().all(|word| words.contains(word)) {
            continue;
        }
        if group != section {
            group = section;
            if !compact {
                sections = sections.child(label(group, 18. * u, ink(0.7)));
            }
        }
        let active = category == m.category;
        let name = category.title();
        sections = sections.child(
            row()
                .size(w, TOUCH * u)
                .radius(11. * u)
                .center_y()
                .gap(12. * u)
                .fill(if active { ink(0.28) } else { ink(0.135) })
                .hover(ink(0.24))
                .press(ink(0.34))
                .child(el().w(2. * u))
                .child(icons::symbol(glyph, 27. * u, ink(0.9)))
                .child(fitted(
                    name,
                    23. * u,
                    w - 59. * u,
                    ink(if active { 1. } else { 0.86 }),
                ))
                .label(name)
                .role("button")
                .clickable()
                .focusable(true)
                .key(format!("settings-{name}"))
                .on_press(move |s: &mut Deck| {
                    s.ytm.category = category;
                    s.ytm.picker = None;
                    if category == Stats {
                        s.ytm.stats.load()
                    }
                }),
        );
    }
    if group.is_empty() {
        sections = sections
            .child(label(t!("common-no-matches"), 21. * u, ink(0.8)))
            .child(key(t!("common-clear-search"), w, TOUCH * u, false, |m| {
                m.settings_query = Default::default()
            }));
    }
    list = list.child(sections);
    list
}

pub fn settings(s: &Deck, w: f32, h: f32, u: f32) -> El {
    let m = &s.ytm;
    let width = w.min(1190. * u);
    let line = |name: &str, control: El| {
        row()
            .size(width, 76. * u)
            .center_y()
            .radius(15. * u)
            .fill(ink(0.19))
            .child(el().w(20. * u))
            .child(label(name, 24. * u, ink(0.94)))
            .child(el().grow(1.))
            .child(control)
            .child(el().w(20. * u))
    };
    let mut levels = row().gap(8. * u);
    for (i, n) in [
        t!("common-off"),
        t!("music-quiet"),
        t!("common-normal"),
        t!("music-loud"),
    ]
    .into_iter()
    .enumerate()
    {
        levels = levels.child(key(
            n,
            120. * u,
            TOUCH * u,
            m.prefs.normalize == i as u8,
            move |m| {
                m.prefs.normalize = i as u8;
                m.save()
            },
        ))
    }
    let mut p = col()
        .size(w, h)
        .gap(8. * u)
        .scroll(rune::ScrollSpec::default());
    p = p
        .key(format!("music-settings-{}", m.category.title()))
        .child(label(m.category.title(), 30. * u, ink(1.)))
        .child(el().h(4. * u));
    if matches!(m.category, Category::Appearance | Category::Content) {
        return appearance::panel(m, p, w, u);
    }
    if m.category == Category::Discord {
        let available = w - width - 48. * u;
        if available >= 490. * u {
            let controls = discord::panel(s, p.w(width + 16. * u), width, u, true);
            return row()
                .size(w, h)
                .gap(32. * u)
                .child(controls)
                .child(discord::preview(s, available.min(780. * u), u, true));
        }
        return discord::panel(s, p, width, u, false);
    }
    if m.category == Category::Stats {
        return stats::panel(s, p, w, u);
    }
    if m.category == Category::Equalizer {
        let current = m
            .preset()
            .map_or(t!("common-custom"), |i| language::text(sound::PRESETS[i].0));
        let current = label(current, 22. * u, ink(1.));
        let preset = touch::trigger(
            t!("music-equalizer-preset"),
            current,
            300. * u,
            u,
            Picker::Preset,
        )
        .key("ytm-eq-preset");
        return p
            .child(line(t!("music-preset"), preset))
            .child(sound::bands(s, width, (h - 146. * u).max(300. * u), u));
    }
    if m.category == Category::Sound {
        let mut fades = row().gap(8. * u);
        for n in sound::FADES {
            let name = if n == 0 {
                t!("common-off").into()
            } else {
                t!("common-seconds-short", count = n)
            };
            fades = fades.child(
                key(&name, 94. * u, TOUCH * u, m.prefs.fade == n, move |m| {
                    m.prefs.fade = n;
                    m.save()
                })
                .key(format!("ytm-fade-{n}")),
            )
        }
        return p
            .child(line(t!("common-volume"), slider(s, width * 0.56, u, false)))
            .child(line(t!("music-normalization"), levels))
            .child(label(t!("music-normalization-help"), 19. * u, ink(0.78)))
            .child(line(t!("music-crossfade"), fades))
            .child(label(t!("music-crossfade-help"), 19. * u, ink(0.78)));
    }
    if m.category == Category::Account {
        if !m.account {
            p = p.child(label(t!("music-sign-in-help"), 20. * u, ink(0.8)));
            if !m.notice.is_empty() {
                p = p.child(music::scrolling_label(&m.notice, 21. * u, width, ink(0.9)))
            }
        }
        if !m.account {
            return p.child(line(
                "YouTube Music",
                key(
                    if m.login {
                        t!("music-signing-in")
                    } else {
                        t!("common-sign-in")
                    },
                    180. * u,
                    TOUCH * u,
                    true,
                    State::sign_in,
                ),
            ));
        }
        if m.account {
            let active = m.channels.iter().find(|c| c.active);
            let inner = width - 48. * u;
            let mut account = col()
                .w(width)
                .radius(16. * u)
                .fill(ink(0.19))
                .center()
                .child(
                    row()
                        .size(inner, 112. * u)
                        .center_y()
                        .child(
                            col()
                                .gap(7. * u)
                                .child(music::scrolling_label(
                                    active.map_or("YouTube Music", |c| &c.name),
                                    26. * u,
                                    inner - 210. * u,
                                    ink(1.),
                                ))
                                .child(label(t!("music-signed-in"), 20. * u, ink(0.78))),
                        )
                        .child(el().grow(1.))
                        .child(
                            key(t!("music-sign-out"), 176. * u, TOUCH * u, false, |m| {
                                m.confirm = true
                            })
                            .radius(TOUCH / 2. * u)
                            .hover(ink(0.33))
                            .press(ink(0.42))
                            .key("ytm-logout"),
                        ),
                );
            if m.channels.len() > 1 {
                let display = active.map_or(t!("music-choose-channel"), |c| {
                    c.handle.as_deref().unwrap_or(&c.name)
                });
                let field = 360. * u;
                let current = music::scrolling_label(
                    if m.switching {
                        t!("music-switching-channel")
                    } else {
                        display
                    },
                    22. * u,
                    field - 82. * u,
                    ink(1.),
                );
                let picker = touch::trigger(
                    t!("music-youtube-channel"),
                    current,
                    field,
                    u,
                    Picker::Channel,
                )
                .key("ytm-channel-trigger");
                let picker = if m.switching {
                    picker.inert().opacity(0.5)
                } else {
                    picker
                };
                account = account.child(el().size(inner, 1.).fill(ink(0.31))).child(
                    row()
                        .size(inner, 124. * u)
                        .center_y()
                        .child(
                            col()
                                .gap(5. * u)
                                .child(label(t!("music-channel"), 24. * u, ink(1.)))
                                .child(label(t!("music-channel-help"), 18. * u, ink(0.78)))
                                .child(label(t!("music-channel-stops"), 18. * u, ink(0.78))),
                        )
                        .child(el().grow(1.))
                        .child(picker),
                );
            }
            p = p
                .child(account)
                .child(
                    music_switch(t!("music-save-history"), m.prefs.history, width, u, |m| {
                        m.prefs.history = !m.prefs.history
                    })
                    .key("ytm-history"),
                )
                .child(label(t!("music-save-history-help"), 19. * u, ink(0.78)));
            if !m.notice.is_empty() {
                p = p.child(label(&m.notice, 20. * u, ink(0.85)));
            }
            p = p.child(el().h(14. * u));
        }
        return p;
    }
    if m.category == Category::Playback {
        if !local_audio() {
            p = p.child(
                music_switch(t!("music-skip-silence"), m.prefs.skip, width, u, |m| {
                    m.prefs.skip = !m.prefs.skip
                })
                .key("ytm-skip"),
            );
        }
        p = p
            .child(
                music_switch(t!("music-autoplay"), m.prefs.advance, width, u, |m| {
                    m.prefs.advance = !m.prefs.advance
                })
                .key("ytm-advance"),
            )
            .child(
                music_switch(
                    t!("music-autoplay-similar"),
                    m.prefs.endless,
                    width,
                    u,
                    |m| m.prefs.endless = !m.prefs.endless,
                )
                .key("ytm-endless"),
            )
            .child(line(t!("music-sleep-timer"), {
                let current = match m.sleep {
                    None => t!("common-off").into(),
                    Some(sound::Sleep::AfterSong) => t!("music-sleep-song").into(),
                    Some(_) => t!("common-left", time = m.sleep_label().unwrap_or_default()),
                };
                let current = label(current, 22. * u, ink(1.));
                touch::trigger(t!("music-sleep-timer"), current, 320. * u, u, Picker::Sleep)
                    .key("ytm-sleep-setting")
            }))
            .child(el().h(12. * u));
        return p.child(line(
            t!("music-quit-help"),
            key(t!("music-quit"), 180. * u, TOUCH * u, false, |m| {
                *m = State::default()
            }),
        ));
    }
    p = p
        .child(
            music_switch(t!("lyrics-follow"), m.prefs.synced, width, u, |m| {
                m.prefs.synced = !m.prefs.synced;
                m.lyrics = None;
                m.timed.clear();
                m.asking = false;
            })
            .key("ytm-sync"),
        )
        .child(label(
            if local_audio() {
                t!("lyrics-files")
            } else {
                t!("lyrics-source")
            },
            19. * u,
            ink(0.74),
        ));
    if m.prefs.synced {
        p = p.child(line(
            t!("lyrics-timing"),
            row()
                .center_y()
                .gap(14. * u)
                .child(key(t!("lyrics-later"), 112. * u, TOUCH * u, false, |m| {
                    m.prefs.offset = (m.prefs.offset - 100).max(-5000);
                    m.save()
                }))
                .child(label(
                    t!(
                        "lyrics-milliseconds",
                        offset = format!("{:+}", m.prefs.offset)
                    ),
                    21. * u,
                    ink(0.92),
                ))
                .child(key(t!("lyrics-earlier"), 112. * u, TOUCH * u, false, |m| {
                    m.prefs.offset = (m.prefs.offset + 100).min(5000);
                    m.save()
                }))
                .child(key(t!("common-reset"), 112. * u, TOUCH * u, false, |m| {
                    m.prefs.offset = 0;
                    m.save()
                })),
        ))
    }

    p
}
