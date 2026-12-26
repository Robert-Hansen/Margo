//! Made up songs for films. No sound is played and nothing is asked from the web.
pub use margo_ui_settings::ytm::film::*;

use super::*;

pub fn songs(s: &mut Deck) {
    let open = s.ytm.open;
    scene(s);
    let m = &mut s.ytm;
    m.open = open;
    m.account = true;
    m.volume = Some(0.55);
    m.query = rune::TextEdit::new("Evening");
    for (i, (t, (title, artist, len))) in m.rows.iter_mut().zip(SONGS).enumerate() {
        t.title = title.into();
        t.artist = artist.into();
        t.main_artist = artist.into();
        t.len = len;
        t.art = format!("cover-{i}");
        if let Some(p) = picture(i) {
            m.thumbs.insert(t.art.clone(), p);
        }
    }
    m.queue = m.rows.clone();
    m.index = 0;
    m.playback = Playback::Playing;
    m.song();
    m.ms = BEGIN;
    m.position = BEGIN / 1000
}

/// Lets the song go on. Whether it moved.
pub fn play_on(s: &mut Deck, gone: Duration) -> bool {
    let m = &mut s.ytm;
    if m.playback != Playback::Playing {
        return false;
    }
    // A new song starts where its made up words are.
    m.ms = m.ms.max(BEGIN) + gone.as_millis() as u64;
    m.position = m.ms / 1000;
    m.anchor = Some(Instant::now());
    true
}
