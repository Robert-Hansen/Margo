//! What all connections share. Each service has a crate of its own beside this one, with its
//! logo, its steps and fields, and the words for its state and its errors.
pub use margo_ui_kit::*;

pub use attempt::Fault;
pub use used::Service;

use rune::{Color, El, Icon, el, icon};

/// Where a service stands in the list to add from.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Group {
    Calls,
    Lights,
    Work,
    Music,
}

impl Group {
    pub const ALL: [Self; 4] = [Self::Calls, Self::Lights, Self::Work, Self::Music];

    pub fn name(self) -> &'static str {
        match self {
            Self::Calls => id!("connections-group-calls"),
            Self::Lights => id!("connections-group-lights"),
            Self::Work => id!("connections-group-work"),
            Self::Music => id!("connections-group-music"),
        }
    }
}

/// One field of the page that sets a service up. The texts are names in `locales/`.
#[derive(Clone, Copy)]
pub struct Field {
    pub name: &'static str,
    /// An example, or the name of a text.
    pub hint: &'static str,
    pub help: &'static str,
    /// Whether it may stay empty.
    pub optional: bool,
}

/// What helps when a service in the list does not work.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fix {
    Again,
    /// Its page opens, to connect once more.
    Connect,
    Password,
    Token,
    Link,
    SignIn,
    Overlay,
}

impl Fix {
    pub fn name(self) -> &'static str {
        match self {
            Self::Again => t!("common-try-again"),
            Self::Connect => t!("common-connect"),
            Self::Password => t!("connections-enter-password"),
            Self::Token => t!("connections-enter-token"),
            Self::Link => t!("connections-change-link"),
            Self::SignIn => t!("connections-sign-in"),
            Self::Overlay => t!("connections-overlay-on"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tone {
    Good,
    /// Nothing to do but wait.
    Calm,
    Bad,
}

/// How a service does, for its line in the list.
#[derive(Clone, PartialEq, Debug)]
pub struct Look {
    pub tone: Tone,
    pub text: &'static str,
    pub fix: Option<Fix>,
}

impl Look {
    pub fn good() -> Self {
        Self {
            tone: Tone::Good,
            text: t!("common-connected"),
            fix: None,
        }
    }

    pub fn calm(text: &'static str) -> Self {
        Self {
            tone: Tone::Calm,
            text,
            fix: None,
        }
    }

    pub fn bad(text: &'static str, fix: Fix) -> Self {
        Self {
            tone: Tone::Bad,
            text,
            fix: Some(fix),
        }
    }

    /// Discord and Music are connected by the overlay.
    pub fn waits() -> Self {
        Self {
            fix: Some(Fix::Overlay),
            ..Self::calm(t!("connections-overlay-waits"))
        }
    }
}

/// Which part of its page an error belongs to.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Spot {
    Page,
    Address,
    Secret,
}

/// Why setting a service up did not work, in words.
#[derive(Clone, PartialEq, Debug)]
pub struct Problem {
    pub spot: Spot,
    /// Empty beside a field.
    pub title: &'static str,
    pub text: &'static str,
}

impl Problem {
    pub fn page(title: &'static str, text: &'static str) -> Self {
        Self {
            spot: Spot::Page,
            title,
            text,
        }
    }

    pub fn field(spot: Spot, text: &'static str) -> Self {
        Self {
            spot,
            title: "",
            text,
        }
    }
}

/// Everything about one service that people see. Texts are names in `locales/`, so that the
/// search also finds the English ones.
pub trait Connection: Sync {
    fn service(&self) -> Service;

    /// Its name in keys of the interface.
    fn key(&self) -> &'static str;

    fn name(&self) -> &'static str;

    /// Its logo and the colour of its brand.
    fn logo(&self) -> Option<(&'static Icon, [u8; 3])> {
        None
    }

    fn group(&self) -> Group;

    /// What it is good for, in one sentence.
    fn about(&self) -> &'static str;

    /// More words that people may search for.
    fn words(&self) -> &'static str;

    fn steps(&self) -> &'static [&'static str];

    fn address(&self) -> Option<Field> {
        None
    }

    fn secret(&self) -> Option<Field> {
        None
    }

    /// The name of the button that connects.
    fn press(&self) -> &'static str {
        id!("common-connect")
    }

    /// What it waits for while it connects.
    fn busy(&self) -> &'static str;

    /// Only the overlay talks to it.
    fn far(&self) -> bool {
        false
    }

    /// Whether it can be paused.
    fn pauses(&self) -> bool {
        true
    }

    fn look(&self, s: &Deck) -> Look;

    /// Words for the errors that only this service has.
    fn problem(&self, _: Fault) -> Option<Problem> {
        None
    }
}

/// The words for an error, those of the service first.
pub fn problem(of: &dyn Connection, why: Fault) -> Problem {
    of.problem(why).unwrap_or_else(|| match why {
        Fault::Overlay => {
            Problem::page(t!("connections-overlay-off"), t!("connections-overlay-why"))
        }
        Fault::Save => Problem::page(t!("common-save-failed"), t!("connections-save-help")),
        Fault::Part => Problem::page(t!("calls-not-available"), t!("calls-part-missing")),
        _ => Problem::page(
            t!("connections-no-answer"),
            t!("connections-no-answer-help"),
        ),
    })
}

/// The logo on the colour of its brand. Our own services have an icon instead.
pub fn tile(of: &dyn Connection, size: f32) -> El {
    let (fill, face) = match of.logo() {
        Some((logo, [r, g, b])) => {
            let white = Color::srgb_u8(255, 255, 255);
            (
                Color::srgb_u8(r, g, b),
                icon(logo, size * 0.55).color(white),
            )
        }
        None => (ui(0.4), icons::symbol(of.key(), size * 0.55, ui(0.98))),
    };
    el().size(size, size)
        .center()
        .radius(size * 0.27)
        .fill(fill)
        .border(1., Color::srgb_u8(255, 255, 255).alpha(0.14))
        .child(face)
        .a11y_hidden()
}
