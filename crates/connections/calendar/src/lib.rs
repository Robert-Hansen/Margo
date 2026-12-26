//! Appointments from any calendar with a link.
use margo_connections_base::*;
pub struct Calendar;

impl Connection for Calendar {
    fn service(&self) -> Service {
        Service::Calendar
    }

    fn key(&self) -> &'static str {
        "calendar"
    }

    fn name(&self) -> &'static str {
        t!("widgets-calendar")
    }

    fn group(&self) -> Group {
        Group::Work
    }

    fn about(&self) -> &'static str {
        id!("calendar-connect-help")
    }

    fn words(&self) -> &'static str {
        id!("connections-calendar-words")
    }

    fn steps(&self) -> &'static [&'static str] {
        &[
            id!("connections-calendar-step1"),
            id!("connections-calendar-step2"),
        ]
    }

    fn address(&self) -> Option<Field> {
        Some(Field {
            name: id!("connections-calendar-link"),
            hint: "https://",
            help: id!("connections-calendar-link-help"),
            optional: false,
        })
    }

    fn busy(&self) -> &'static str {
        id!("connections-calendar-busy")
    }

    fn look(&self, s: &Deck) -> Look {
        match s.work.calendar_fault(&s.layouts) {
            None => Look::good(),
            Some(text) if text == t!("feeds-no-calendar") => {
                Look::bad(t!("connections-calendar-broken"), Fix::Link)
            }
            Some(text) => Look::calm(text),
        }
    }

    fn problem(&self, why: Fault) -> Option<Problem> {
        let text = match why {
            Fault::Address | Fault::Link => t!("connections-calendar-start"),
            Fault::NotCalendar => t!("connections-calendar-wrong"),
            Fault::Lost => t!("connections-calendar-lost"),
            _ => return None,
        };
        Some(Problem::field(Spot::Address, text))
    }
}
