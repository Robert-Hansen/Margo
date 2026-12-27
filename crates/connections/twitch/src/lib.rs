//! Twitch: live channels, chats and the person's own stream.
use margo_connections_base::*;
use rune::Icon;

/// From Simple Icons, see `docs/credits.md`.
static LOGO: Icon = Icon::svg("twitch", include_str!("../logo.svg"));

pub struct Twitch;

impl Connection for Twitch {
    fn service(&self) -> Service {
        Service::Twitch
    }

    fn key(&self) -> &'static str {
        "twitch"
    }

    fn name(&self) -> &'static str {
        "Twitch"
    }

    fn logo(&self) -> Option<(&'static Icon, [u8; 3])> {
        Some((&LOGO, [0x91, 0x46, 0xFF]))
    }

    fn group(&self) -> Group {
        Group::Calls
    }

    fn about(&self) -> &'static str {
        id!("connections-twitch-about")
    }

    fn words(&self) -> &'static str {
        id!("connections-twitch-words")
    }

    fn steps(&self) -> &'static [&'static str] {
        &[
            id!("connections-twitch-step1"),
            id!("connections-twitch-step2"),
            id!("connections-twitch-step3"),
        ]
    }

    fn busy(&self) -> &'static str {
        id!("connections-twitch-busy")
    }

    fn look(&self, s: &Deck) -> Look {
        match s.links.lock().unwrap().twitch.state.as_str() {
            "ready" => Look::good(),
            "expired" => Look::bad(t!("twitch-signed-out"), Fix::Connect),
            "stopped" => Look::bad(t!("connections-stopped"), Fix::Again),
            "lost" => Look::calm(t!("common-not-found")),
            _ => Look::calm(t!("common-connecting")),
        }
    }

    fn problem(&self, why: Fault) -> Option<Problem> {
        Some(match why {
            Fault::App => Problem::page(
                t!("connections-twitch-app"),
                t!("connections-twitch-app-help"),
            ),
            Fault::Denied => Problem::page(
                t!("connections-twitch-denied"),
                t!("connections-twitch-denied-help"),
            ),
            Fault::Late => Problem::page(
                t!("connections-twitch-late"),
                t!("connections-twitch-late-help"),
            ),
            _ => return None,
        })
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
