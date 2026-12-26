//! YouTube Music: the account for the Music widget.
use margo_connections_base::*;
use rune::Icon;

/// From Simple Icons, see `docs/credits.md`.
static LOGO: Icon = Icon::svg("youtube-music", include_str!("../logo.svg"));

pub struct YouTubeMusic;

impl Connection for YouTubeMusic {
    fn service(&self) -> Service {
        Service::Music
    }

    fn key(&self) -> &'static str {
        "music"
    }

    fn name(&self) -> &'static str {
        "YouTube Music"
    }

    fn logo(&self) -> Option<(&'static Icon, [u8; 3])> {
        Some((&LOGO, [0xFF, 0x00, 0x00]))
    }

    fn group(&self) -> Group {
        Group::Music
    }

    fn about(&self) -> &'static str {
        id!("connections-music-about")
    }

    fn words(&self) -> &'static str {
        id!("connections-music-words")
    }

    fn steps(&self) -> &'static [&'static str] {
        &[
            id!("connections-music-step1"),
            id!("connections-music-step2"),
            id!("connections-music-step3"),
        ]
    }

    fn press(&self) -> &'static str {
        id!("connections-open-on-display")
    }

    fn busy(&self) -> &'static str {
        id!("connections-music-busy")
    }

    fn far(&self) -> bool {
        true
    }

    // The connection is only the account, so a pause would be signing out.
    fn pauses(&self) -> bool {
        false
    }

    fn look(&self, s: &Deck) -> Look {
        if !s.active {
            return Look::waits();
        }
        match s.links.lock().unwrap().music {
            Some(true) => Look::good(),
            Some(false) => Look::bad(t!("connections-music-signed-out"), Fix::SignIn),
            None => Look::calm(t!("connections-music-not-open")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_logo_can_be_drawn() {
        assert_eq!(LOGO.view_box(), Some([0., 0., 24., 24.]));
        assert_eq!(LOGO.body.matches("<path").count(), 1);
    }
}
