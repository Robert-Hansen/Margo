//! Which text of `locales` a shown one was made from. The log uses it to tell in English what
//! was shown, without what filled the text in, which may be the name of a file or a song.
use super::{DEFAULT, Texts, choices, position, texts};
use fluent_syntax::{
    ast::{Expression, InlineExpression, Pattern, PatternElement, VariantKey},
    unicode::unescape_unicode_to_string,
};

/// A text of fewer fixed letters fits too much to tell anything.
const LETTERS: usize = 4;

/// The English text that `shown` was made from, with `<name>` for each variable. None if it
/// cannot be told, so that nothing of `shown` goes on.
pub fn source(shown: &str) -> Option<String> {
    let chosen: Vec<_> = choices().collect();
    find(&chosen, texts(position(DEFAULT)?), shown)
}

/// `choices` are the languages that `shown` may be from, the chosen one first.
pub(crate) fn find(choices: &[&Texts], english: &Texts, shown: &str) -> Option<String> {
    let first = |id: &str| choices.iter().find(|texts| texts.bundle.has_message(id));
    let plain = english
        .ids
        .iter()
        .find(|id| first(id).is_some_and(|t| t.plain.get(*id).is_some_and(|p| p == shown)));
    if let Some(id) = plain {
        return english.plain.get(id).cloned();
    }
    let (id, found) = english
        .ids
        .iter()
        .filter(|id| !english.plain.contains_key(*id))
        .flat_map(|id| {
            let forms = first(id).and_then(|texts| forms_of(texts, id));
            forms.into_iter().flatten().map(move |form| (id, form))
        })
        .filter(|(_, form)| form.fits(shown))
        .max_by_key(|(_, form)| (form.letters(), form.length()))
        .filter(|(_, form)| form.letters() >= LETTERS)?;
    let forms = forms_of(english, id)?;
    // The same count as in the language that was shown, where English has it.
    let form = (forms.iter().find(|form| form.keys == found.keys))
        .or_else(|| forms.iter().find(|form| form.usual))?;
    Some(form.fixed.join("<name>"))
}

/// One way a text can come out: a text with counts has several.
#[derive(Clone)]
struct Form {
    /// The variants that were chosen, such as `one`.
    keys: Vec<String>,
    /// Whether all of them are those for any other value.
    usual: bool,
    /// The words around the variables: one more than there are variables.
    fixed: Vec<String>,
}

impl Form {
    fn write(&mut self, text: &str) {
        if let Some(last) = self.fixed.last_mut() {
            last.push_str(text)
        }
    }

    /// Whether the fixed words stand in `shown` in order, and at both of its ends.
    fn fits(&self, shown: &str) -> bool {
        let [first, middle @ .., last] = self.fixed.as_slice() else {
            return self.fixed.first().is_some_and(|all| all == shown);
        };
        let inner = shown.strip_prefix(first.as_str());
        let Some(mut rest) = inner.and_then(|rest| rest.strip_suffix(last.as_str())) else {
            return false;
        };
        middle
            .iter()
            .all(|words| match rest.split_once(words.as_str()) {
                Some((_, after)) => {
                    rest = after;
                    true
                }
                None => false,
            })
    }

    fn length(&self) -> usize {
        self.fixed.iter().map(String::len).sum()
    }

    fn letters(&self) -> usize {
        let letters = self.fixed.iter().flat_map(|words| words.chars());
        letters.filter(|c| c.is_alphabetic()).count()
    }
}

fn forms_of(texts: &Texts, id: &str) -> Option<Vec<Form>> {
    let empty = Form {
        keys: Vec::new(),
        usual: true,
        fixed: vec![String::new()],
    };
    forms(vec![empty], texts.bundle.get_message(id)?.value()?)
}

/// What can come of `before` followed by this pattern. None for what Margo does not use, such
/// as a text inside a text.
fn forms(mut before: Vec<Form>, pattern: &Pattern<&str>) -> Option<Vec<Form>> {
    for part in &pattern.elements {
        match part {
            PatternElement::TextElement { value } => {
                before.iter_mut().for_each(|form| form.write(value))
            }
            PatternElement::Placeable { expression } => before = filled(before, expression)?,
        }
    }
    Some(before)
}

fn filled(mut before: Vec<Form>, expression: &Expression<&str>) -> Option<Vec<Form>> {
    let inline = match expression {
        Expression::Inline(inline) => inline,
        Expression::Select { variants, .. } => {
            let mut after = Vec::new();
            for variant in variants {
                let (VariantKey::Identifier { name: key }
                | VariantKey::NumberLiteral { value: key }) = variant.key;
                let mut chosen = before.clone();
                for form in &mut chosen {
                    form.keys.push(key.into());
                    form.usual &= variant.default;
                }
                after.extend(forms(chosen, &variant.value)?);
            }
            return Some(after);
        }
    };
    match inline {
        InlineExpression::VariableReference { .. } | InlineExpression::FunctionReference { .. } => {
            before
                .iter_mut()
                .for_each(|form| form.fixed.push(String::new()))
        }
        InlineExpression::StringLiteral { value } => {
            let value = unescape_unicode_to_string(value);
            before.iter_mut().for_each(|form| form.write(&value))
        }
        InlineExpression::NumberLiteral { value } => {
            before.iter_mut().for_each(|form| form.write(value))
        }
        InlineExpression::Placeable { expression } => return filled(before, expression),
        InlineExpression::MessageReference { .. } | InlineExpression::TermReference { .. } => {
            return None;
        }
    }
    Some(before)
}
