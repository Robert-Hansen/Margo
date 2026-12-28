# Guidelines for this project

For people and AI agents who change the code. [Development](docs/development.md) has every build and release detail, [Rust guidelines](docs/rust.md) the rules for code.

Margo shows widgets on a second, often small and touchable, display. It runs all day beside games and work, on Windows, Linux and macOS. It is written in Rust with the [Rune](https://github.com/anomalyco/rune) interface library.

## Commands

| | |
| --- | --- |
| Build both programs | `bash scripts/bundle.sh` |
| Run | `target/Margo-debug/margo` |
| Test everything | `cargo t`, or some: `cargo t lyrics` |
| Lint | `cargo lint` |
| Format | `cargo fmt --all` |
| Everything GitHub checks | `bash scripts/check.sh` |
| Free disk space | `bash scripts/clean.sh` |

On Windows, Bash comes with [Git](https://git-scm.com).

Before you call something done: `bash scripts/check.sh`. Report what failed or was not tried.

## Where things are

A package is called after its folder: `crates/ui/dice` is `margo-ui-dice`.

| Folder | What | Knows about |
| --- | --- | --- |
| `locales/` | Every text that people see, one folder for each language | |
| `crates/language` | Finds these texts, and writes dates and numbers | nothing else |
| `crates/kinds` | The number and name of each widget, and groups of them | nothing else |
| `crates/log` | Records recent events and strips private details | nothing else |
| `crates/version` | Version and repository of the build | nothing else |
| `crates/upgrade` | Settings snapshots and format migrations | nothing else |
| `crates/services/release` | Release checks, downloads and update recovery | upgrade, platform, version |
| `crates/platform` | What differs between systems | kinds, language, log |
| `crates/themes/` | `base` has what themes share, `gallery` lists them, the rest is one crate for each theme | platform |
| `crates/savers` | The screensavers: one file for each, and the digits of their time | themes/base |
| `crates/look` | Motion, icons, messages and limits of values | themes/base |
| `crates/connections/` | One crate for each service that people connect: its name, logo, steps and errors. `base` has what they share | core |
| `crates/sensors/`, `crates/services/` | Reading the computer, and the world: calendar, news, calls, lights | platform |
| `crates/music` | State of the music page | look, services |
| `crates/layout` | Where widgets lie on a screen, how large each may be, and saving it | music, sensors |
| `crates/profiles` | Profiles and their rules, commands, and what happens by itself | look, savers |
| `crates/content` | What widgets hold: pictures, videos, and what they fetch | layout, services |
| `crates/core` | `Deck`, the state of the whole app, and what changes it | all above |
| `crates/ui/kit` | Everything reusable for drawing: controls, gestures, messages | core |
| `crates/ui/` | One crate for each widget and page. `board` draws a screen, `settings` the Preferences, `unpack` brings back what was saved to a file | kit |
| `crates/app` | The program `margo`: windows and start | all above |
| `crates/player/` | The program `margo-player`: plays music, talks to Discord, OBS and lights | language |
| `crates/installer` | The Windows installer | language |
| `screens/` | [Screens from others](CONTRIBUTING.md#share-a-screen), which Margo reads from GitHub. `list.json` names them | |
| `tests/` | Tests that need several crates | the app |
| `scripts/` | [Tools](docs/development.md#scripts) for building, checking and cleaning up | |

## Crates

- **Keep them small.** One topic each, so that a change builds quickly. Split a crate that grows past about 4000 lines, and a file past about 1000.
- **Put code in the lowest crate where it works.** Code that does not need `Deck` stays below `core`.
- **Reusable drawing goes into `ui/kit`.** Prefer it to a widget that borrows from another widget.
- **A module can go on in a higher crate.** `core/src/timers.rs` starts with `pub use margo_services_timers::timers::*;` and adds what needs `Deck`. So `timers::x` works everywhere.
- **Add no dependency for a few lines.** A new one must pass `cargo deny check`.

## Code

- One empty line between functions, methods, tests and types. `cargo t spacing` names the places.
- Short names and plain words. A comment says why, not what.
- Widgets have names, not numbers: `kinds::WEATHER`. So do the choices in `Options`.
- Turn a lint off only in one place, with `#[expect(..., reason = "...")]`.
- Nothing left over: no unused code, no switched-off code, no warnings.
- Code for one system is behind `cfg`, and [Platforms](docs/platforms.md) says what the others get.

## Design

- **Nothing moves at rest.** Motion only answers a touch or a change, and follows the **Static** setting. A screen where nothing changes draws nothing. Except the empty Connections page and the screensavers.
- **Hidden means stopped.** No timers, reading or drawing for widgets that are not on screen.
- **Text is never cut off.** Wrap it, make it smaller or let it scroll.
- **Every text is in `locales/`, never in the code.** Use `t!("id")`, and add the text in English and Danish. Look in `common.ftl` first. Leave other languages to people who speak them: a missing text appears in English. [Languages](docs/languages.md) explains how.
- **Follow the theme.** Take colours from `themes` and `studio`, not fixed ones.
- **Fingers need room.** Anything that can be touched has at least 68 units before scaling.
- **Our own graphics.** Themes may be inspired by games. Never copy their pictures, logos or fonts. Except the logo of a service, only to name its connection.

## Tests

- Tests of one crate live in it. Short ones stand at the end of the file, long ones in `tests.rs` beside the module.
- Tests that need several crates live in `tests/together/`.
- Sample data longer than a few lines goes into a `fixtures/` folder.
- The feature `testing` keeps tests away from the real settings and computer. Only `[dev-dependencies]` turn it on.
- Tests marked `ignored` need real hardware or the network. Say so if you did not run them.

## A new theme

1. Copy a crate in `crates/themes/`, such as `pixel`, and change its `Design`. The trait in `themes/base` explains each part.
2. Add it to `Cargo.toml`, and to the list in `crates/themes/gallery`. The tests then cover it.
3. Add a line for it in `scripts/showcase.py`, and to [Themes](docs/themes.md).

## A new widget

1. Make a crate in `crates/ui/` and add it to `Cargo.toml`.
2. Give it a number and name at the end of the list in `crates/kinds`, sizes and a description in `crates/layout/src/layout.rs`, and a name in `crates/ui/charts/src/layout.rs`.
3. Draw it from `widget_face` in `crates/ui/board/src/layout/draw.rs`.
4. Add it to [Widgets](docs/widgets.md).

## A new connection

1. Copy a crate in `crates/connections/`, such as `obs`, and change its `Connection`. The trait in `connections/base` explains each part.
2. Add it to `Cargo.toml`, to `Service` in `crates/services/links/src/used.rs`, and to the list in `crates/ui/connections`.
3. Add its texts to `locales/`. Give it a page in `docs/connections/`, and a line in [Connections](docs/connections.md). Its widgets and pictures go on that page, not in the README.

The code that talks to the service is in `crates/player/`.

## Settings formats

When a release changes what a settings file means, add a step to `STEPS` and a fixture
of the format before. A new field with a default needs no step. Before a release,
breaking changes are fine.

## Private data

- Settings, logins and history belong to the person who runs Margo. Do not read, print or commit them.
- Pictures for the documents come only from `scripts/showcase.py`, which uses made-up data.
- Do not get around the checks of YouTube or other services.

## For AI agents

- **Clean up old builds.** Every change leaves gigabytes in `target/`. Run `bash scripts/clean.sh` when a task is done, and `--all` when the disk is nearly full.
- Use the one `target/` folder. Do not make others with `CARGO_TARGET_DIR` or `--target-dir`, or remove them afterwards.
- Scripts that stay go into `scripts/`. Write them in Bash, so that they run on every system.
- Remove scripts, logs and pictures you made to try something.
- Stop only programs that you started. The person may be using Margo right now.
- Commit, push and publish only when asked. Titles look like `feat(music): play albums`, because the release notes are made from them.
