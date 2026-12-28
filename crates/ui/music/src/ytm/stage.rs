//! Now Playing over the whole page: the cover, the lyrics and what comes next.
use super::*;
use std::time::Duration;

/// From this width the lyrics and the queue stand side by side.
const WIDE: f32 = 1800.;
/// How long the next song takes to come in.
const COMES: Duration = Duration::from_millis(600);
/// The old cover stays this long while the next one is fetched.
const PATIENCE: Duration = Duration::from_secs(4);
/// Room for the visualizer below everything.
const BARS: f32 = 44.;

pub fn wide(w: f32, u: f32) -> bool {
    w >= WIDE * u
}

fn lately(at: Option<Instant>, time: Duration) -> bool {
    at.is_some_and(|t| t.elapsed() < time)
}

/// Whether the song has just changed.
pub fn fresh(m: &State) -> bool {
    lately(m.began, COMES)
}

/// Whether something of the song still comes in.
pub fn arriving(m: &State) -> bool {
    let time = COMES + Duration::from_millis(60);
    themes::motion::lively()
        && [m.began, m.dressed, m.lit]
            .iter()
            .any(|at| lately(*at, time))
}

/// The cover of the current song. The next one comes in over the last one, from the side where
/// it is in the queue.
pub fn sleeve(s: &Deck, d: f32, round: f32) -> El {
    let m = &s.ytm;
    let Some(t) = m.now() else { return el() };
    let here = m.cover.is_some() || m.thumbs.contains_key(&t.art);
    let waits = !here && lately(m.began, PATIENCE);
    let comes = here && lately(m.dressed, COMES);
    let mut all = el().size(d, d);
    if themes::motion::lively()
        && (waits || comes)
        && let Some((old, _)) = &m.past
    {
        let old = el()
            .absolute(0., 0.)
            .size(d, d)
            .clip_rounded(d * round)
            .pixels_fit(old, rune::SurfaceFit::Fill);
        all = all.child(old.key("cover-past"));
        if waits {
            return all;
        }
    }
    let new = art(s, t, d, round)
        .absolute(0., 0.)
        .key(format!("cover-{}", m.g));
    all.child(if comes {
        flair::come(new, [m.turn * d * 0.3, 0.], 0.)
    } else {
        new
    })
}

/// The width of the queue beside the lyrics.
pub fn side(w: f32, u: f32) -> f32 {
    (w * 0.31).max(700. * u).min(w)
}

/// Where the large cover is on Now Playing: x, y and size.
fn frame(m: &State, w: f32, h: f32, u: f32) -> [f32; 3] {
    let h = h - if m.prefs.appearance.bars {
        BARS * u
    } else {
        0.
    };
    if wide(w, u) {
        let d = (h - 8. * u).min(w * 0.24);
        return [0., (h - d) / 2., d];
    }
    let side = w * SIDE;
    let d = (h - 115. * u).min(side - 54. * u);
    [(side - d) / 2., ((h - d - NAMES * u) / 2.).max(0.), d]
}

/// The part of a narrow page that the cover has, and the room for the names below it.
const SIDE: f32 = 0.405;
const NAMES: f32 = 105.;

/// The cover on its way between the bar and Now Playing. `place` is where the page begins.
pub fn flight(s: &Deck, [w, body]: [f32; 2], place: [f32; 2], u: f32) -> El {
    let m = &s.ytm;
    let f = m.progress();
    let [x, y, d] = frame(m, w, body, u);
    let mix = |a: f32, b: f32| a + (b - a) * f;
    let size = mix(SMALL * u, d);
    let small = [20. * u, body + (16. + 23.) * u];
    let [x, y] = [mix(small[0], x), mix(small[1], y)];
    el().absolute(place[0] + x, place[1] + y)
        .size(size, size)
        .child(sleeve(s, size, mix(0.078, 0.036)))
        .inert()
        .key("ytm-flight")
}

fn bars(s: &Deck, w: f32, u: f32) -> El {
    let height = BARS * u;
    let mut bars = row().size(w, height).center();
    for &value in &s.ytm.bands {
        let size = (3. + 37. * value) * u;
        bars = bars.child(
            el().size(w / 24., height).child(
                el().absolute(3. * u, height - size)
                    .size(w / 24. - 6. * u, size)
                    .radius(5. * u)
                    .fill(charts::accent(s)),
            ),
        );
    }
    bars.inert()
}

pub fn stage(s: &Deck, w: f32, h: f32, u: f32) -> El {
    if !s.ytm.prefs.appearance.bars {
        return expanded(s, w, h, u);
    }
    let inner = expanded(s, w, h - BARS * u, u);
    col().size(w, h).child(inner).child(bars(s, w, u))
}

/// `h` is what the visualizer leaves.
fn expanded(s: &Deck, w: f32, h: f32, u: f32) -> El {
    let m = &s.ytm;
    let Some(t) = m.now() else { return el() };
    let full = h + if m.prefs.appearance.bars {
        BARS * u
    } else {
        0.
    };
    let [x, y, d] = frame(m, w, full, u);
    let mut page = el().size(w, h);
    // Until then the cover flies.
    if m.progress() >= 1. {
        page = page.child(el().absolute(x, y).size(d, d).child(sleeve(s, d, 0.036)))
    }
    if wide(w, u) {
        let gap = 48. * u;
        let side = side(w, u);
        let taken = (TOUCH + 12.) * u + upcoming::undo_room(m, u);
        let left = d + gap;
        let middle = w - left - gap - side;
        let head = row()
            .size(side - 20. * u, TOUCH * u)
            .center_y()
            .child(label(t!("music-up-next"), 27. * u, ink(1.)))
            .child(el().grow(1.))
            .child(upcoming::ahead(m, u));
        let next = col()
            .absolute(w - side, 0.)
            .size(side, h)
            .gap(12. * u)
            .child(head)
            .child(upcoming::list(s, side, h - taken, u));
        return page
            .child(
                el().absolute(left, 0.)
                    .size(middle, h)
                    .child(lyric_view(s, middle, h, u)),
            )
            .child(next);
    }
    let side = w * SIDE;
    let width = w - side - 42. * u;
    let room = side - 42. * u;
    let names = col()
        .size(side, NAMES * u)
        .center()
        .gap(10. * u)
        .child(music::scrolling_label(&t.title, 32. * u, room, ink(1.)))
        .child(music::scrolling_label(&t.artist, 23. * u, room, ink(0.82)));
    let mut switch = row()
        .size(width, TOUCH * u)
        .center_y()
        .gap(14. * u)
        .child(key(
            t!("widgets-lyrics"),
            150. * u,
            TOUCH * u,
            !m.up_next,
            |m| {
                m.up_next = false;
                if m.lyrics.as_deref() == Some("") && m.timed.is_empty() {
                    m.lyrics = None
                }
                m.ask_lyrics()
            },
        ))
        .child(key(
            t!("music-up-next"),
            160. * u,
            TOUCH * u,
            m.up_next,
            |m| {
                m.up_next = true;
                m.queue_art(true)
            },
        ));
    let below = h - 84. * u;
    let pane = if m.up_next {
        switch = switch
            .child(el().grow(1.))
            .child(upcoming::ahead(m, u).mr(20. * u));
        upcoming::list(s, width, below - upcoming::undo_room(m, u), u)
    } else {
        lyric_view(s, width, below, u)
    };
    let pane = el()
        .size(width, below)
        .child(pane)
        .key(format!("ytm-side-{}", m.up_next));
    page.child(names.absolute(0., y + d)).child(
        col()
            .absolute(w - width, 0.)
            .size(width, h)
            .gap(22. * u)
            .child(switch)
            .child(flair::arrive(pane)),
    )
}

pub fn phase_at(lines: &[(u64, String)], ms: u64) -> (usize, f32) {
    let n = lines.partition_point(|(start, _)| *start <= ms);
    if n == 0 {
        return (0, 0.);
    }
    let i = n - 1;
    let span = lines
        .get(i + 1)
        .map_or(390, |l| l.0.saturating_sub(lines[i].0).clamp(1, 390));
    (n, eased((ms - lines[i].0) as f32 / span as f32))
}

pub fn lyric_view(s: &Deck, w: f32, h: f32, u: f32) -> El {
    let m = &s.ytm;
    let mut pane = el()
        .size(w, h)
        .clip_rounded(0.)
        .key(format!("lyrics-{}", m.g));
    if m.lyrics.is_none() && !m.asking && m.now().is_some_and(|t| m.unsung.about(&t.id)) {
        let text = label(t!("lyrics-not-loaded"), 34. * u, ink(0.9)).w(w - 36. * u);
        return pane.child(text);
    }
    if m.lyrics.is_none() {
        let mut waiting = col().gap(40. * u);
        for (i, f) in [0.66, 0.9, 0.57, 0.76].into_iter().enumerate() {
            waiting = waiting.child(flair::bone(w * f, 38. * u, i as f32 * 0.6))
        }
        return pane.child(waiting);
    }
    if m.no_lyrics() {
        return pane.child(alike::list(s, w, h, u));
    }
    if m.timed.is_empty() {
        let mut plain = col()
            .size(w, h)
            .gap(24. * u)
            .scroll(rune::ScrollSpec::default());
        let lines = m.lyrics.iter().flat_map(|text| text.lines());
        for line in lines.filter(|s| !s.trim().is_empty()) {
            plain = plain.child(label(line, 34. * u, ink(0.9)).w(w - 36. * u))
        }
        return pane.child(plain);
    }
    let ms = m.time_ms().saturating_add_signed(m.prefs.offset as i64);
    let (n, f) = phase_at(&m.timed, ms);
    let current = n.saturating_sub(1);
    let pitch = 106. * u;
    let offset = if current == 0 { 0. } else { 1. - f };
    for i in current.saturating_sub(2)..(current + 6).min(m.timed.len()) {
        let (at, line) = &m.timed[i];
        let dy = i as f32 - current as f32 + offset;
        let y = h * 0.30 + dy * pitch;
        if y < -pitch || y > h {
            continue;
        }
        let weight = if n == 0 {
            0.
        } else if i == current {
            f
        } else if i + 1 == current {
            1. - f
        } else {
            0.
        };
        let font = (34. + 9. * weight) * u;
        let measure = rune_text::measure(line, &[], studio::font(font, 600.), None).0;
        let size = font.min(font * (w - 22. * u) / measure.max(1.));
        let at = *at;
        pane = pane.child(
            el().absolute(0., y)
                .size(w, pitch)
                .center_y()
                .clickable()
                .label(t!("lyrics-seek"))
                .on_press(move |s: &mut Deck| s.ytm.seek(at))
                .child(label(line, size, ink(0.68 + 0.32 * weight))),
        )
    }
    pane
}
