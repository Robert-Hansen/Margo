//! Philips Hue: lights at home.
use margo_connections_base::*;
use rune::Icon;

/// From Simple Icons, see `docs/credits.md`.
static LOGO: Icon = Icon::svg("hue", include_str!("../logo.svg"));

pub struct Hue;

impl Connection for Hue {
    fn service(&self) -> Service {
        Service::Hue
    }

    fn key(&self) -> &'static str {
        "hue"
    }

    fn name(&self) -> &'static str {
        "Philips Hue"
    }

    fn logo(&self) -> Option<(&'static Icon, [u8; 3])> {
        Some((&LOGO, [0x00, 0x65, 0xD3]))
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
        &[id!("connections-hue-step1"), id!("connections-hue-step2")]
    }

    fn address(&self) -> Option<Field> {
        Some(Field {
            name: id!("connections-hue-address"),
            hint: id!("connections-hue-address-hint"),
            help: id!("connections-hue-address-help"),
            optional: true,
        })
    }

    fn press(&self) -> &'static str {
        id!("connections-hue-press")
    }

    fn busy(&self) -> &'static str {
        id!("connections-hue-busy")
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
            "setup" if hub.lamps.why == id!("player-lights-changed") => {
                Look::bad(t!("connections-hue-changed"), Fix::Connect)
            }
            "setup" => Look::bad(t!("connections-hue-removed"), Fix::Connect),
            _ => Look::calm(t!("common-connecting")),
        }
    }

    fn problem(&self, why: Fault) -> Option<Problem> {
        Some(match why {
            Fault::NoBridge | Fault::Lost => {
                Problem::page(t!("connections-hue-none"), t!("connections-hue-none-help"))
            }
            Fault::Late => {
                Problem::page(t!("connections-hue-late"), t!("connections-hue-late-help"))
            }
            Fault::Address => Problem::field(Spot::Address, t!("player-lights-address")),
            _ => return None,
        })
    }
}
