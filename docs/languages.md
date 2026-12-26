# Languages

Margo speaks these languages:

<!-- languages -->
| Language | Folder | Translated |
| --- | --- | --- |
| Dansk | `da-DK` | 100 % |
| English | `en-US` | 100 % |
<!-- languages end -->

`bash scripts/languages.sh` counts the texts and writes this table. A text that a language does not have yet appears in English.

Margo starts in English. Choose another language under **Preferences › General › Window › Language**. It changes at once, also for days, numbers and how dates are written.

Yours is missing, or not complete? [Add it](#add-a-language), no code needed.

What stays the same in every language:

- Names of products and themes, and what you wrote yourself.
- The log, and the form for issues on GitHub. They are in English, because the people who fix things read them.
- These documents, which are only in English.

Every text is in the folder `locales`, apart from the code. The files are written in [Fluent](https://projectfluent.org/fluent/guide/), and any text editor opens them.

## Change a text

Each language has a folder with the same files, one for each topic:

| File | Texts |
| --- | --- |
| `common.ftl` | Words and counts that many places share, such as **Cancel** and "5 minutes" |
| `prefs.ftl`, `style.ftl`, `profiles.ftl`, … | One page or part of Preferences |
| `widgets.ftl` | The library: names and descriptions of the widgets |
| `clock.ftl`, `music.ftl`, `weather.ftl`, … | One widget or page |
| `dates.ftl` | Days, months, and how dates are written |
| `language.ftl` | The name of the language and its decimal point |

To find a text, search for it in `locales/en-US`. Its name starts with the name of the file, so `clock-…` is in `clock.ftl`. Change what stands after the `=`, and build Margo again.

```ftl
# $count is the number of days.
dates-days-ago =
    { $count ->
        [one] { $count } day ago
       *[other] { $count } days ago
    }
```

- Words in `{ }` are filled in by Margo. Keep them, but put them where the language wants them.
- `[one]` and `[other]` are the forms for one and for many. [Other languages](https://www.unicode.org/cldr/charts/latest/supplemental/language_plural_rules.html) can have more.
- A line that starts with `#` explains the text below it.

## Add a language

1. Copy `locales/en-US` to a folder with the tag of the language, such as `locales/de-DE`.
2. Write its own name and decimal point in `language.ftl`. The name is what people choose in Preferences.
3. Translate the other files. The names before the `=` stay as they are. Leave out what you are not sure about: a missing text appears in English.
4. In `dates.ftl`, also write the patterns for dates the way the language does.
5. Run `cargo t`, and [look at it](#look-at-it).
6. Run `bash scripts/languages.sh`, so that the table above has your language.

No code needs to change. Only English and Danish must have every text. `COMPLETE` in `crates/language/src/tests.rs` lists them, and another language can join when somebody looks after it.

**Only add texts that somebody who speaks the language has read.** English is better than a wrong translation, also one from an AI. When the meaning of an English text changes, give it a new name. The old translations then no longer appear, instead of saying something that is no longer true.

Letters that the dots of the **Pixel** theme lack appear in a normal font. `glyph` in `crates/themes/pixel/src/lib.rs` is the place to add them.

Some places are narrow. A comment in the file says so, and a shorter word is better there than the exact one.

## Use a text in code

```rust
t!("common-cancel")            // a text
t!("dates-days-ago", count = 3) // a text with a variable
id!("common-cancel")           // the name of a text, for a list in a `const`
id!("common-minutes", 25)      // the same for a count
language::text(id)             // looks up an `id!`
language::named(id)            // looks up an `id!` that can have a count
decimal(3.5, 1)                // a number, with the decimal point of the language
```

- Add the text to English and Danish. Look in `common.ftl` first, as the word may be there.
- Do not put sentences together from pieces. Other languages have another order. Use one text with variables.
- Keep `t!` out of what is saved or compared. Those need a name that is the same in every language.
- Names of products and themes, and what people wrote themselves, are not translated. Where the test takes something like that for a text, write `// Not translated:` and the reason above it.

## What the tests check

| Test | Fails when |
| --- | --- |
| `crates/language/src/tests.rs` | English or Danish misses a text, any language has a mistake or other variables, or code and files do not match |
| `tests/together/literals.rs` | A text stands in the code instead of `locales` |
| `tests/together/words.rs` | A scene shows the name of a text instead of the text |
| `tests/together/finder.rs` | A setting cannot be found in Preferences, in any language |
| `tests/together/sizes.rs` | Something sticks out or covers something else, in any language |

## Look at it

This opens only the window, with made-up data and a folder of its own for the settings:

```sh
MARGO_LANGUAGE=da-DK MARGO_SETTINGS=/tmp/margo MARGO_SAMPLE=1 target/Margo-debug/margo --window-preview --scene startup
```

`crates/app/src/previews.rs` has the names of all scenes. With `--output-preview` instead of `--window-preview` it shows those of the display.

