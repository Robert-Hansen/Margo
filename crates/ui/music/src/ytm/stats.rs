//! What was played, for how long and how often. Everything stays in a file on this
//! computer.
pub use margo_ui_kit::ytm::stats::*;

use super::touch::TOUCH;
use super::*;
use chrono::Local;

const RANGES: [(Range, &str); 4] = [
    (Range::Today, id!("dates-today")),
    (Range::Week, id!("dates-days", 7)),
    (Range::Month, id!("dates-days", 30)),
    (Range::All, id!("music-all-time")),
];

pub fn duration(ms: u64) -> String {
    match ms / 60_000 {
        0 => t!("common-seconds-short", count = ms / 1000),
        n if n < 60 => t!("common-minutes-short", count = n),
        n => t!("common-hours-minutes", hours = n / 60, minutes = n % 60),
    }
}

pub fn panel(s: &Deck, page: El, w: f32, u: f32) -> El {
    let m = &s.ytm;
    let sum = m.stats.summary(Local::now().date_naive());
    let mut ranges = row().center_y().gap(8. * u);
    for (range, name) in RANGES {
        ranges = ranges.child(
            key(
                &language::named(name),
                128. * u,
                TOUCH * u,
                m.stats.range == range,
                move |m| m.stats.range = range,
            )
            .key(format!("ytm-stats-{name}")),
        )
    }
    let w = w - 20. * u;
    let page = page.child(
        row()
            .size(w, TOUCH * u)
            .center_y()
            .child(ranges)
            .child(el().grow(1.))
            .child(
                key(t!("music-erase"), 128. * u, TOUCH * u, false, |m| {
                    m.picker = Some(Picker::EraseStats)
                })
                .key("ytm-stats-erase"),
            ),
    );
    if sum.songs.is_empty() {
        return page.child(el().h(20. * u)).child(label(
            t!("music-stats-empty"),
            24. * u,
            ink(0.85),
        ));
    }
    let third = (w - 24. * u) / 3.;
    let tile = |value: String, name: &str| {
        col()
            .size(third, 104. * u)
            .radius(16. * u)
            .fill(ink(0.19))
            .center()
            .gap(2. * u)
            .child(label(value, 34. * u, ink(1.)))
            .child(label(name, 19. * u, ink(0.76)))
    };
    let tiles = row()
        .gap(12. * u)
        .child(tile(duration(sum.total.ms), t!("music-listened")))
        .child(tile(sum.total.plays.to_string(), t!("music-songs-played")))
        .child(tile(sum.artists.len().to_string(), t!("music-artists")));
    let wide = w > 1000. * u;
    let half = if wide { (w - 24. * u) / 2. } else { w };
    let line = |i: usize, art: Option<El>, name: &str, sub: &str, heard: Heard, top: u64| {
        let room = half - 300. * u - if art.is_some() { 74. * u } else { 0. };
        let mut text =
            col()
                .gap(3. * u)
                .child(music::scrolling_label(name, 23. * u, room, ink(1.)));
        if !sub.is_empty() {
            text = text.child(music::scrolling_label(sub, 18. * u, room, ink(0.76)))
        }
        el().size(half, 72. * u)
            .radius(13. * u)
            .clip_rounded(13. * u)
            .fill(ink(0.17))
            .child(
                // How it compares with the first one.
                el().absolute(0., 0.)
                    .size(half * heard.ms as f32 / top.max(1) as f32, 72. * u)
                    .fill(charts::accent(s).alpha(0.16)),
            )
            .child(
                row()
                    .absolute(0., 0.)
                    .size(half, 72. * u)
                    .center_y()
                    .gap(14. * u)
                    .child(el().size(54. * u, 72. * u).center().child(label(
                        (i + 1).to_string(),
                        22. * u,
                        ink(0.76),
                    )))
                    .child(art.unwrap_or_else(|| el().size(0., 0.)))
                    .child(text)
                    .child(el().grow(1.))
                    .child(
                        col()
                            .gap(3. * u)
                            .child(label(duration(heard.ms), 21. * u, ink(0.95)))
                            .child(label(
                                t!("music-plays", count = heard.plays),
                                18. * u,
                                ink(0.76),
                            )),
                    )
                    .child(el().w(14. * u)),
            )
    };
    const SHOWN: usize = 10;
    let mut songs =
        col()
            .w(half)
            .gap(6. * u)
            .child(label(t!("music-top-songs"), 25. * u, ink(0.95)));
    for (i, (song, heard)) in sum.songs.iter().take(SHOWN).enumerate() {
        let art = cover(
            s,
            &Item {
                art: song.art.clone(),
                ..Default::default()
            },
            58. * u,
            false,
        );
        songs = songs.child(line(
            i,
            Some(art),
            &song.title,
            &song.artist,
            *heard,
            sum.songs[0].1.ms,
        ))
    }
    let mut artists =
        col()
            .w(half)
            .gap(6. * u)
            .child(label(t!("music-top-artists"), 25. * u, ink(0.95)));
    for (i, (name, heard)) in sum.artists.iter().take(SHOWN).enumerate() {
        artists = artists.child(line(i, None, name, "", *heard, sum.artists[0].1.ms))
    }
    let lists = if wide { row() } else { col() };
    page.child(tiles)
        .child(lists.gap(24. * u).child(songs).child(artists))
        .child(label(t!("music-stats-private"), 19. * u, ink(0.76)))
        .child(el().h(16. * u))
}

/// Something to show in the preview pictures.
pub fn sample(m: &mut State) {
    let today = Local::now().date_naive();
    let songs = m.queue.clone();
    m.stats.book = Some(Book::default());
    for (n, song) in songs.iter().enumerate() {
        let mut song = song.clone();
        if n % 2 == 1 {
            song.artist = "Evening trio".into()
        }
        for i in 0..(400 - n as u64 * 55) {
            m.stats.heard(n as u64 + 1, i * 1500, &song, today);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn day(n: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, n).unwrap()
    }

    fn song(id: &str, artist: &str, len: u64) -> Item {
        Item {
            id: id.into(),
            title: id.to_uppercase(),
            artist: artist.into(),
            len,
            ..Default::default()
        }
    }

    /// Plays `seconds` of a song and returns how often it counted as a play.
    fn listen(s: &mut Stats, g: u64, song: &Item, seconds: u64, on: NaiveDate) -> usize {
        (0..=seconds * 10)
            .filter(|n| s.heard(g, n * 100, song, on))
            .count()
    }

    #[test]
    fn ranges_and_file() {
        let mut s = Stats::default();
        let a = song("a", "One", 200);
        for (g, on) in [(1, day(1)), (2, day(16)), (3, day(22))] {
            listen(&mut s, g, &a, 40, on);
        }
        let plays = |s: &mut Stats, range| {
            s.range = range;
            s.summary(day(22)).total.plays
        };
        let all = [Range::Today, Range::Week, Range::Month, Range::All];
        assert_eq!(all.map(|r| plays(&mut s, r)), [1, 2, 3, 3]);
        let text = serde_json::to_string(s.book()).unwrap();
        s.book = Some(serde_json::from_str(&text).unwrap());
        assert_eq!(plays(&mut s, Range::All), 3);
        s.erase();
        assert_eq!(plays(&mut s, Range::All), 0);
    }

    #[test]
    fn readable_times() {
        assert_eq!(duration(42_000), "42 s");
        assert_eq!(duration(59 * 60_000), "59 min");
        assert_eq!(duration(125 * 60_000), "2 h 5 min");
    }
}
