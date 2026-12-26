//! The texts that people see, in the language they chose. They are in the folder `locales`,
//! with one folder for each language and one file for each topic.
//!
//! `t!("clock-seconds")` is a text, and `t!("folder-steps", count = 3)` fills in its variables.
pub mod dates;
mod source;

use fluent_bundle::{FluentArgs, FluentResource, FluentValue, concurrent::FluentBundle};
use std::{borrow::Cow, collections::HashMap, sync::OnceLock};

pub use source::source;

include!(concat!(env!("OUT_DIR"), "/locales.rs"));

/// The language Margo starts with. It also has every text that another one misses.
pub const DEFAULT: &str = "en-US";
/// Tells the player which language the app has.
pub const VARIABLE: &str = "MARGO_LANGUAGE";

/// A text by its name in `locales`, with a value for each of its variables.
#[macro_export]
macro_rules! t {
    ($id:literal) => {
        $crate::text($id)
    };
    ($id:literal, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::filled($id, [$((stringify!($name), $crate::Value::from(&$value))),+])
    };
}

/// The name of a text, for lists that stand in the code before a language is chosen. `named`
/// looks it up later. `id!("common-minutes", 5)` is one that needs a count.
#[macro_export]
macro_rules! id {
    ($id:literal) => {
        $id
    };
    ($id:literal, $count:literal) => {
        concat!($id, " ", $count)
    };
}

/// What a variable of a text can be. A count chooses between one and many.
pub struct Value<'a>(FluentValue<'a>);

macro_rules! counts {
    ($($kind:ty)+) => {$(
        impl From<&$kind> for Value<'_> {
            fn from(count: &$kind) -> Self {
                Self(FluentValue::from(*count))
            }
        }
    )+};
}
counts!(u8 u16 u32 u64 usize i32 i64);

macro_rules! words {
    ($($kind:ty)+) => {$(
        impl<'a> From<&'a $kind> for Value<'a> {
            fn from(text: &'a $kind) -> Self {
                Self(FluentValue::String(Cow::Borrowed(text)))
            }
        }
    )+};
}
words!(str &str String &String Cow<'_, str>);

struct Texts {
    bundle: FluentBundle<FluentResource>,
    /// The names of all texts, in the order of the files.
    ids: Vec<String>,
    /// Those without variables, ready to show.
    plain: HashMap<String, String>,
}

fn read(tag: &str, files: &[(&str, &str)]) -> Texts {
    let mut bundle = FluentBundle::new_concurrent(vec![tag.parse().unwrap_or_default()]);
    // The marks around variables are for languages from right to left.
    bundle.set_use_isolating(false);
    let (mut all, mut plain) = (Vec::new(), HashMap::new());
    for (_, file) in files {
        // What cannot be read is left out, and English fills in. A test names the place.
        let file = FluentResource::try_new((*file).into()).unwrap_or_else(|(rest, _)| rest);
        let ids: Vec<String> = file.entries().filter_map(name).collect();
        let _ = bundle.add_resource(file);
        for id in ids {
            all.push(id.clone());
            let mut errors = Vec::new();
            if let Some(pattern) = bundle.get_message(&id).and_then(|m| m.value()) {
                let text = bundle.format_pattern(pattern, None, &mut errors);
                if errors.is_empty() {
                    let text = text.into_owned();
                    plain.insert(id, text);
                }
            }
        }
    }
    Texts {
        bundle,
        ids: all,
        plain,
    }
}

fn name(entry: &fluent_syntax::ast::Entry<&str>) -> Option<String> {
    match entry {
        fluent_syntax::ast::Entry::Message(message) => Some(message.id.name.into()),
        _ => None,
    }
}

fn texts(language: usize) -> &'static Texts {
    static ALL: [OnceLock<Texts>; LOCALES.len()] = [const { OnceLock::new() }; LOCALES.len()];
    ALL[language].get_or_init(|| read(LOCALES[language].0, LOCALES[language].1))
}

fn position(tag: &str) -> Option<usize> {
    LOCALES.iter().position(|(known, _)| *known == tag)
}

/// First the chosen language, then English.
fn choices() -> impl Iterator<Item = &'static Texts> {
    let (chosen, english) = (chosen::get(), position(DEFAULT));
    let second = english.filter(|english| *english != chosen);
    [Some(chosen), second].into_iter().flatten().map(texts)
}

/// A text without variables. `t!` is shorter where the name is known.
pub fn text(id: &str) -> &str {
    plain(choices(), id)
}

/// A text without variables as English has it, whatever the chosen language is.
pub fn english(id: &str) -> &str {
    plain(position(DEFAULT).map(texts).into_iter(), id)
}

/// The first language that has the text counts. Without any, the name has to do.
fn plain<'a, 'b: 'a>(mut choices: impl Iterator<Item = &'b Texts>, id: &'a str) -> &'a str {
    let found = choices.find_map(|texts| texts.plain.get(id));
    found.map_or(id, |text| text)
}

/// The text for an entry of a list, which `id!` made.
pub fn named(entry: &str) -> String {
    match entry.rsplit_once(' ').map(|(id, n)| (id, n.parse::<u32>())) {
        Some((id, Ok(count))) => filled(id, [("count", Value::from(&count))]),
        _ => text(entry).into(),
    }
}

/// A text with variables, for `t!`.
pub fn filled<const N: usize>(id: &str, values: [(&'static str, Value); N]) -> String {
    fill(choices(), id, values)
}

fn fill<'a, const N: usize>(
    choices: impl Iterator<Item = &'a Texts>,
    id: &str,
    values: [(&'static str, Value); N],
) -> String {
    let mut args = FluentArgs::with_capacity(N);
    for (name, value) in values {
        args.set(name, value.0)
    }
    for texts in choices {
        let mut errors = Vec::new();
        if let Some(pattern) = texts.bundle.get_message(id).and_then(|m| m.value()) {
            let text = texts
                .bundle
                .format_pattern(pattern, Some(&args), &mut errors);
            if errors.is_empty() {
                return text.into_owned();
            }
        }
    }
    id.into()
}

#[cfg(not(feature = "testing"))]
mod chosen {
    use std::sync::{
        LazyLock,
        atomic::{AtomicUsize, Ordering::Relaxed},
    };

    /// One for the whole program, as the windows and what they read run side by side.
    static CHOSEN: LazyLock<AtomicUsize> = LazyLock::new(|| {
        let told = std::env::var(super::VARIABLE).unwrap_or_default();
        let place = super::position(&told).or_else(|| super::position(super::DEFAULT));
        AtomicUsize::new(place.unwrap_or(0))
    });

    pub fn get() -> usize {
        CHOSEN.load(Relaxed)
    }

    pub fn set(language: usize) {
        CHOSEN.store(language, Relaxed)
    }
}

#[cfg(feature = "testing")]
mod chosen {
    use std::cell::Cell;

    thread_local! {static CHOSEN: Cell<Option<usize>> = const { Cell::new(None) };}

    pub fn get() -> usize {
        let english = || super::position(super::DEFAULT);
        CHOSEN.get().or_else(english).unwrap_or(0)
    }

    pub fn set(language: usize) {
        CHOSEN.set(Some(language))
    }
}

/// Every language, by its tag and by its own name. English comes first.
pub fn all() -> Vec<(&'static str, &'static str)> {
    let name = |i: usize| {
        let name = texts(i).plain.get("language-name");
        (LOCALES[i].0, name.map_or(LOCALES[i].0, |name| name))
    };
    let mut all: Vec<_> = (0..LOCALES.len()).map(name).collect();
    all.sort_by_key(|(tag, name)| (*tag != DEFAULT, *name));
    all
}

/// The tag of the chosen language, such as `da-DK`.
pub fn current() -> &'static str {
    LOCALES[chosen::get()].0
}

/// Changes the language. A tag that is not there means English.
pub fn choose(tag: &str) {
    if let Some(language) = position(tag).or_else(|| position(DEFAULT)) {
        chosen::set(language)
    }
}

/// A number with a fixed count of decimals, written like the language does.
pub fn decimal(number: impl Into<f64>, decimals: usize) -> String {
    point(format!("{:.decimals$}", number.into()))
}

/// Gives a number that is already written the decimal point of the language.
pub fn point(number: String) -> String {
    let point = t!("language-decimal-point");
    if point == "." {
        number
    } else {
        number.replace('.', point)
    }
}

#[cfg(test)]
mod tests;
