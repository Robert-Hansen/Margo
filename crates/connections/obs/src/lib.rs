//! OBS Studio: recording and streaming.
use margo_connections_base::*;
use rune::Icon;

/// From Simple Icons, see `docs/credits.md`.
static LOGO: Icon = Icon::svg("obs", include_str!("../logo.svg"));

pub struct Obs;

impl Connection for Obs {
    fn service(&self) -> Service {
        Service::Obs
    }

    fn key(&self) -> &'static str {
        "obs"
    }

    fn name(&self) -> &'static str {
        "OBS"
    }

    fn logo(&self) -> Option<(&'static Icon, [u8; 3])> {
        Some((&LOGO, [0x30, 0x2E, 0x31]))
    }

    fn group(&self) -> Group {
        Group::Calls
    }

    fn about(&self) -> &'static str {
        id!("connections-obs-about")
    }

    fn words(&self) -> &'static str {
        id!("connections-obs-words")
    }

    fn steps(&self) -> &'static [&'static str] {
        &[
            id!("connections-obs-step1"),
            id!("connections-obs-step2"),
            id!("connections-obs-step3"),
        ]
    }

    fn address(&self) -> Option<Field> {
        Some(Field {
            name: id!("common-address"),
            hint: links::HERE,
            help: id!("connections-obs-address"),
            optional: false,
        })
    }

    // A server without a password needs none here.
    fn secret(&self) -> Option<Field> {
        Some(Field {
            name: id!("common-password"),
            hint: id!("connections-obs-password-hint"),
            help: id!("connections-kept"),
            optional: true,
        })
    }

    fn busy(&self) -> &'static str {
        id!("connections-obs-busy")
    }

    fn look(&self, s: &Deck) -> Look {
        match s.links.lock().unwrap().studio.state.as_str() {
            "ready" => Look::good(),
            "closed" => Look::calm(t!("connections-obs-closed")),
            "password" => Look::bad(t!("connections-obs-refused"), Fix::Password),
            "stopped" => Look::bad(t!("connections-stopped"), Fix::Again),
            "setup" => Look::bad(t!("common-not-set-up"), Fix::Connect),
            _ => Look::calm(t!("common-connecting")),
        }
    }

    fn problem(&self, why: Fault) -> Option<Problem> {
        Some(match why {
            Fault::Password => Problem::field(Spot::Secret, t!("connections-obs-refused-help")),
            Fault::Lost => {
                Problem::page(t!("connections-obs-lost"), t!("connections-obs-lost-help"))
            }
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
