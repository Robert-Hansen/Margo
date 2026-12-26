//! Made up songs for films. No sound is played and nothing is asked from the web.
use super::*;

pub const SONGS: [(&str, &str, u64); 6] = [
    ("Night Train", "The Quiet Hours", 220),
    ("Harbour Lights", "Mara Lind", 198),
    ("Paper Boats", "Northern Rooms", 241),
    ("Glass Houses", "The Quiet Hours", 205),
    ("First Snow", "Mara Lind", 187),
    ("Late Checkout", "Velvet Avenue", 232),
];
pub const LINES: [[&str; 6]; 2] = [
    [
        "Rain on the window",
        "the whole town is asleep",
        "I turn the music up",
        "every light is ours tonight",
        "and the road goes on",
        "night train, take me home",
    ],
    [
        "Down by the water",
        "the boats are coming in",
        "I count the harbour lights",
        "one for every year",
        "and you are still here",
        "still here with me",
    ],
];
/// Where a song is when a film begins, and how long each line lasts.
pub const BEGIN: u64 = 45_000;
pub const LINE: u64 = 2600;

pub fn picture(i: usize) -> Option<rune::Pixels> {
    let data = std::fs::read(format!("covers/{i}.png")).ok()?;
    let cache = rune::ImageCache::new(std::sync::Arc::new(|| {}));
    Some(cache.load(&*data.leak()).pixels().clone())
}

impl State {
    pub fn song(&mut self) {
        let i = self.now().and_then(|t| t.id.parse().ok()).unwrap_or(0);
        self.cover = picture(i);
        self.hue = None;
        self.lyrics = Some(String::new());
        self.timed = LINES[i % 2]
            .iter()
            .enumerate()
            .map(|(n, l)| (BEGIN - 1500 + n as u64 * LINE, l.to_string()))
            .collect()
    }

    /// Answers like the player.
    pub fn pretend(&mut self, v: &Value) {
        if v["op"] == "play" {
            self.playback = Playback::Playing;
            self.song()
        }
        self.asking = false
    }
}
