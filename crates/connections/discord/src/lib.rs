//! Discord: calls and voice channels.
use margo_connections_base::*;
use rune::Icon;

/// From Simple Icons, see `docs/credits.md`.
static LOGO: Icon = Icon::svg("discord", include_str!("../logo.svg"));

pub struct Discord;

impl Connection for Discord {
    fn service(&self) -> Service {
        Service::Discord
    }

    fn key(&self) -> &'static str {
        "discord"
    }

    fn name(&self) -> &'static str {
        "Discord"
    }

    fn logo(&self) -> Option<(&'static Icon, [u8; 3])> {
        Some((&LOGO, [0x58, 0x65, 0xF2]))
    }

    fn group(&self) -> Group {
        Group::Calls
    }

    fn about(&self) -> &'static str {
        id!("connections-discord-about")
    }

    fn words(&self) -> &'static str {
        id!("connections-discord-words")
    }

    fn steps(&self) -> &'static [&'static str] {
        &[
            id!("connections-discord-step1"),
            id!("connections-discord-step2"),
            id!("connections-discord-step3"),
        ]
    }

    fn busy(&self) -> &'static str {
        id!("connections-discord-busy")
    }

    fn far(&self) -> bool {
        true
    }

    fn look(&self, s: &Deck) -> Look {
        if !s.active {
            return Look::waits();
        }
        match s.links.lock().unwrap().discord {
            "ready" => Look::good(),
            "asking" => Look::calm(t!("calls-authorize")),
            "closed" => Look::calm(t!("connections-discord-closed")),
            "stopped" => Look::bad(t!("connections-discord-stopped"), Fix::Again),
            "connect" => Look::bad(t!("common-not-connected"), Fix::Connect),
            "broken" => Look::bad(t!("calls-part-missing"), Fix::Again),
            _ => Look::calm(t!("common-connecting")),
        }
    }

    fn problem(&self, why: Fault) -> Option<Problem> {
        Some(match why {
            Fault::Closed => Problem::page(
                t!("connections-discord-closed"),
                t!("connections-discord-open"),
            ),
            Fault::Denied => Problem::page(
                t!("connections-discord-denied"),
                t!("connections-discord-denied-help"),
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
