# Rust guidelines

How we keep the code of Margo good. Most of it is checked by tools, so nobody has to remember it.

- [Checks](#checks)
- [How we choose rules](#how-we-choose-rules)
- [Our rules](#our-rules)
- [Rules we left out](#rules-we-left-out)
- [Exceptions](#exceptions)
- [Errors](#errors)
- [Unsafe code](#unsafe-code)
- [Code for one system](#code-for-one-system)
- [The compiler](#the-compiler)
- [After changing a rule](#after-changing-a-rule)

## Checks

```sh
bash scripts/check.sh
```

| Step | Checks |
| --- | --- |
| `format` | The layout of the code. `cargo fmt --all` corrects it |
| `crates` | Names and sizes of crates and files, and that no crate skips the lints |
| `licenses` | That the license of every dependency can go into a release |
| `lint` | The rules in `Cargo.toml` |
| `dependencies` | Known holes and licenses |
| `test` | All tests, and the empty line above each function |

A warning is fine while you work. GitHub accepts none.

## How we choose rules

A rule has to be worth its trouble:

- It prevents a mistake that really happens, or work and memory for nothing.
- A tool finds it, and is rarely wrong.
- We counted what it finds in our code before we turned it on.

Stricter is not better. A rule that is often wrong teaches people to ignore all of them.

## Our rules

They stand once in `Cargo.toml`, under `[workspace.lints]`. Each crate takes them over with `[lints] workspace = true`.

| Rule | Why |
| --- | --- |
| `clippy::pedantic` | Many small mistakes at once. The parts that do not fit us are off |
| `dbg_macro`, `print_stdout`, `todo`, `unimplemented` | Left behind by accident |
| `redundant_clone`, `large_stack_arrays`, `mem_forget` | Margo runs all day, so memory counts |
| `let_underscore_future` | Work that silently never happens |
| `allow_attributes`, `allow_attributes_without_reason` | See [Exceptions](#exceptions) |

`clippy.toml` lets tests panic and print.

## Rules we left out

The number says how often each one spoke up on 24 December 2026, without tests.

| Rule | Found | Why not |
| --- | ---: | --- |
| Broken links in comments (`cargo doc`) | 2 | It takes five minutes, and nobody publishes these pages |
| `missing_docs` | 2715 | For libraries that strangers use. We write a comment when a name does not say enough |
| `indexing_slicing` | 958 | Drawing goes through lists of a known size |
| The `cast_` rules | about 960 | Drawing turns counts into pixels all the time |
| `unwrap_used` | 239 | Nearly all are locks and fixed values. [Errors](#errors) says when it is fine |
| `wildcard_imports` | 265 | A module goes on in a higher crate with `pub use lower::module::*` |
| `too_many_lines`, `too_many_arguments` | 71 | Drawing is long and takes sizes and colours |

## Exceptions

Turn a rule off in one place, not for a crate, and say why:

```rust
#[expect(clippy::print_stdout, reason = "a test shows the times")]
```

Use `expect` and not `allow`. It warns once it is no longer needed.

## Errors

- Margo runs beside a game. A broken file, network or device must never stop it: show a message or go on without.
- `unwrap` is fine for a lock, and for something that the line above makes certain. Anything from outside is handled.
- `expect("...")` says what was believed: `expect("a scene that can be drawn")`.
- Do not throw an error away silently when the person would wonder why nothing happened.

## Unsafe code

Only for talking to the system, and only in a few crates such as `platform` and `sensors`.

- Keep the block small, and put a safe function around it.
- Say above it with `// SAFETY:` why it is allowed: who owns the memory, how large it is, who gives it back. Clippy asks for this.
- An `unsafe fn` has a `# Safety` part that says what the caller must take care of.
- Give back what the system lends: handles, icons, memory.

## Code for one system

Clippy only sees the code of the system it runs on. GitHub therefore lints on Windows, Linux and macOS. From Windows you can check the app for macOS:

```sh
rustup target add aarch64-apple-darwin
cargo clippy --workspace --exclude 'margo-player*' --exclude margo-installer --all-targets --target aarch64-apple-darwin
```

## The compiler

`rust-toolchain.toml` fixes the version, so that everyone gets the same warnings. Rustup installs it by itself. Dependabot offers new versions.

## After changing a rule

Break it once on purpose and run `scripts/check.sh lint`. If that passes, the rule is not on.
