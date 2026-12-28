//! Home Assistant: lights and plugs at home.
use margo_connections_base::*;
use rune::Icon;

/// From Simple Icons, see `docs/credits.md`.
static LOGO: Icon = Icon::svg("home-assistant", include_str!("../logo.svg"));

pub struct HomeAssistant;

impl Connection for HomeAssistant {
    fn service(&self) -> Service {
        Service::Home
    }

    fn key(&self) -> &'static str {
        "home"
    }

    fn name(&self) -> &'static str {
        "Home Assistant"
    }

    fn logo(&self) -> Option<(&'static Icon, [u8; 3])> {
        Some((&LOGO, [0x18, 0xBC, 0xF2]))
    }

    fn group(&self) -> Group {
        Group::Lights
    }

    fn about(&self) -> &'static str {
        id!("connections-lights-about")
    }

    fn words(&self) -> &'static str {
        id!("connections-lights-words")
    }

    fn steps(&self) -> &'static [&'static str] {
        &[
            id!("connections-home-step1"),
            id!("connections-home-step2"),
            id!("connections-home-step3"),
        ]
    }

    fn address(&self) -> Option<Field> {
        Some(Field {
            name: id!("common-address"),
            hint: "http://homeassistant.local:8123",
            help: id!("connections-home-address"),
            optional: false,
        })
    }

    fn secret(&self) -> Option<Field> {
        Some(Field {
            name: id!("lights-token"),
            hint: id!("connections-home-token-hint"),
            help: id!("connections-kept"),
            optional: false,
        })
    }

    fn busy(&self) -> &'static str {
        id!("connections-home-busy")
    }

    fn look(&self, s: &Deck) -> Look {
        let hub = s.links.lock().unwrap();
        match hub.lamps.state.as_str() {
            "ready" if hub.lamps.away => Look::calm(t!("connections-looking")),
            "ready" => Look::good(),
            "lost" => Look::calm(t!("connections-looking")),
            "stopped" if hub.lamps.why == id!("player-lights-locked") => {
                Look::bad(t!("player-lights-locked"), Fix::Again)
            }
            "stopped" => Look::bad(t!("connections-stopped"), Fix::Again),
            "setup" => Look::bad(t!("connections-home-refused"), Fix::Token),
            _ => Look::calm(t!("common-connecting")),
        }
    }

    fn problem(&self, why: Fault) -> Option<Problem> {
        Some(match why {
            Fault::Address => Problem::field(Spot::Address, t!("connections-home-address-start")),
            Fault::Token => Problem::field(Spot::Secret, t!("connections-home-refused-help")),
            Fault::Lost => Problem::page(
                t!("connections-home-lost"),
                t!("connections-home-lost-help"),
            ),
            _ => return None,
        })
    }
}
