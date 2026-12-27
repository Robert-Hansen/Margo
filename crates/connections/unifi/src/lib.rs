//! UniFi: the network, cameras and sensors at home.
use margo_connections_base::*;
use rune::Icon;

/// The mark of Ubiquiti, from Simple Icons, see `docs/credits.md`.
static LOGO: Icon = Icon::svg("unifi", include_str!("../logo.svg"));

pub struct Unifi;

impl Connection for Unifi {
    fn service(&self) -> Service {
        Service::Unifi
    }

    fn key(&self) -> &'static str {
        "unifi"
    }

    fn name(&self) -> &'static str {
        "UniFi"
    }

    fn logo(&self) -> Option<(&'static Icon, [u8; 3])> {
        Some((&LOGO, [0x05, 0x59, 0xC9]))
    }

    fn group(&self) -> Group {
        Group::Lights
    }

    fn about(&self) -> &'static str {
        id!("connections-unifi-about")
    }

    fn words(&self) -> &'static str {
        id!("connections-unifi-words")
    }

    fn steps(&self) -> &'static [&'static str] {
        &[
            id!("connections-unifi-step1"),
            id!("connections-unifi-step2"),
            id!("connections-unifi-step3"),
        ]
    }

    fn address(&self) -> Option<Field> {
        Some(Field {
            name: id!("common-address"),
            hint: "192.168.1.1",
            help: id!("connections-unifi-address-help"),
            optional: false,
        })
    }

    fn secret(&self) -> Option<Field> {
        Some(Field {
            name: id!("connections-unifi-key"),
            hint: "",
            help: id!("connections-unifi-key-help"),
            optional: false,
        })
    }

    fn busy(&self) -> &'static str {
        id!("connections-unifi-busy")
    }

    fn look(&self, s: &Deck) -> Look {
        match s.links.lock().unwrap().unifi.state.as_str() {
            "ready" => Look::good(),
            "lost" => Look::calm(t!("connections-looking")),
            "stopped" => Look::bad(t!("connections-stopped"), Fix::Again),
            "refused" => Look::bad(t!("unifi-key-refused"), Fix::Connect),
            "changed" => Look::bad(t!("unifi-changed"), Fix::Connect),
            "old" => Look::bad(t!("unifi-old"), Fix::Again),
            _ => Look::calm(t!("common-connecting")),
        }
    }

    fn problem(&self, why: Fault) -> Option<Problem> {
        Some(match why {
            Fault::Address => Problem::field(Spot::Address, t!("connections-unifi-bad-address")),
            Fault::Token => Problem::field(Spot::Secret, t!("connections-unifi-bad-key")),
            Fault::Old => Problem::page(t!("unifi-old"), t!("unifi-old-help")),
            Fault::Lost => Problem::page(
                t!("connections-no-answer"),
                t!("connections-unifi-no-answer"),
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
