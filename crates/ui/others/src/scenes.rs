//! Moments of the page for pictures and tests, with the screens of the project.
use super::*;

/// The folder `screens` as it is in this version.
macro_rules! files {
    ($($name:literal),* $(,)?) => {
        [$(($name, include_str!(concat!("../../../../screens/", $name, ".json")))),*]
    };
}

const LIST: &str = include_str!("../../../../screens/list.json");
const FILES: [(&str, &str); 6] = files![
    "sim-racing",
    "home-office",
    "kitchen",
    "quiet-pc",
    "render-farm",
    "stream-night",
];

pub fn all(s: &mut Deck) {
    show(s, list(LIST).unwrap_or_default());
    for offer in &mut s.others.offers {
        let file = FILES.iter().find(|(name, _)| *name == offer.entry.file);
        offer.content = read(file.map(|f| f.1))
    }
    s.others.state.step = Step::Here;
    s.links.lock().unwrap().used = used::Used::first(&[Service::Calendar, Service::Twitch], false);
    s.panel = GALLERY
}

pub fn one(s: &mut Deck) {
    all(s);
    s.active = true;
    s.others.open = Some("stream-night".into())
}

pub fn trying(s: &mut Deck) {
    one(s);
    take(s, "stream-night", true)
}

pub fn offline(s: &mut Deck) {
    s.others.state.step = Step::Failed;
    s.panel = GALLERY
}
