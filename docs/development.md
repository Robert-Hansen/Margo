# Development

- [Build](#build)
- [Linux packages](#linux-packages)
- [Checks](#checks)
- [Scripts](#scripts)
- [Where things are](#where-things-are)
- [Disk space](#disk-space)
- [Pictures](#pictures)
- [Licenses](#licenses)
- [Branches](#branches)
- [Release](#release)

## Build

You need [Git](https://git-scm.com) and [Rust](https://rustup.rs) on every system, and one thing more:

| System | Also needed |
| --- | --- |
| **Windows** | [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with **Desktop development with C++**. Run the commands in **Git Bash**, which comes with Git |
| **macOS** | Apple's command line tools: `xcode-select --install` |
| **Linux** | [A few packages](#linux-packages) |

Rustup installs the right version of Rust by itself.

```sh
bash scripts/bundle.sh
```

This builds the app and its music player into `target/Margo-debug`. The two programs belong in one folder.

| Option | Result |
| --- | --- |
| `--release` | A fast build in `target/Margo-release`. It needs [cargo-about](#licenses) |
| `--setup` | Also the Windows installer |

Margo runs once for each settings folder, so a build shows the window of a Margo that is already open. To run one beside your own, give it other settings:

```sh
MARGO_SETTINGS=target/settings target/Margo-debug/margo
```

## Linux packages

```sh
sudo apt install libasound2-dev libdbus-1-dev libgtk-3-dev libwebkit2gtk-4.1-dev \
  libwayland-dev libxkbcommon-dev mesa-vulkan-drivers
```

## Checks

```sh
bash scripts/check.sh
```

This runs everything that GitHub checks. [Rust guidelines](rust.md) explain the rules. One by one:

| Check | Command |
| --- | --- |
| Format | `cargo fmt --all` |
| Lint | `cargo lint` |
| Tests | `cargo t` |
| Speed | `cargo test --workspace --test together speed -- --include-ignored --test-threads=1 --nocapture` |
| Licenses | `bash scripts/notices.sh --check`, with [cargo-about](#licenses) |
| Dependencies | `cargo deny check`, from [cargo-deny](https://embarkstudios.github.io/cargo-deny/) |

GitHub runs these for pull requests, lint and tests on Windows, Linux and macOS. It keeps the dependencies it has built on `develop` and `master` for the next time. Releases are always built from the start.

**CodeQL.** GitHub also looks for security problems with `.github/workflows/codeql.yml`. `.github/codeql/config.yml` leaves the tests out. For this to count, turn the default setup of CodeQL off once in the settings of the repository, under **Advanced Security**.

**Empty lines.** Rust's formatter has no rule for the space between functions. `tests/together/spacing.rs` names the places where one is missing.

**Screen sizes.** `tests/together/sizes.rs` draws the app on screens from 720p to 4K with every usual scaling. It fails when something sticks out or covers something else.

**Languages.** `tests/together/words.rs` draws every scene in every language. [Languages](languages.md#what-the-tests-check) lists the other tests for texts.

**Speed.** `tests/together/speed.rs` fails when a screen at rest still draws, or when a theme or screensaver needs too long for one picture.

Other tests marked `ignored` use your own hardware or the network. Run them by name.

## Scripts

They are in `scripts/` and run in Bash on every system. Each one explains itself in its first lines.

| Script | Does |
| --- | --- |
| `bundle.sh` | Builds the app, and the Windows installer |
| `dmg.sh` | Puts a release build into `Margo.app` and a `.dmg`. Only on macOS |
| `linux.sh` | Puts a release build into a `.deb`, `.rpm`, Arch package and AppImage, and tries them with Docker. Only on Linux |
| `check.sh` | Runs what GitHub checks |
| `clean.sh` | Frees the space of old builds |
| `crates.sh` | Lists our crates by size, and checks their names and lints |
| `notices.sh` | Writes the licenses of all dependencies into `THIRD_PARTY_NOTICES.txt`, for releases |
| `rebuild.sh` | Times how long a small change takes to build |
| `load.sh` | Shows how much processor and memory a running Margo needs |
| `local-music.sh` | Starts Margo with a folder of your own music |
| `languages.sh` | Counts what is translated, for [Languages](languages.md) |
| `title.sh` | Checks the title of a pull request |
| `notes.sh` | Writes the [release notes](#release-notes) |
| `again.sh` | Starts a check again when GitHub had no free machine for it. GitHub runs it |
| `nightly.sh` | Tags the nightly build. GitHub runs it |
| `showcase.py` | Makes the [pictures](#pictures). It is in Python because it edits images |

## Where things are

The code is split into small crates, so that a change builds quickly. The [guidelines](../AGENTS.md#where-things-are) have the map, and the rules for what goes where.

## Disk space

Every change leaves old builds in `target/`, which grows by gigabytes.

| Command | Removes |
| --- | --- |
| `bash scripts/clean.sh` | Old builds of Margo. The next build is still quick |
| `bash scripts/clean.sh --all` | Also the dependencies. The next build takes minutes |

The finished programs in `target/` stay.

## Pictures

After a change to how Margo looks, make every picture in the documents again with one command:

```sh
py -3 scripts/showcase.py all
```

It builds Margo, takes about a quarter of an hour, and ends with a list of pictures that are missing or not used. You need `ffmpeg`, and `pip install pillow`.

| Command | Makes |
| --- | --- |
| `showcase.py film neptune case-work` | Only these GIFs |
| `showcase.py live tasks music` | Only these films with a finger. They need Windows, and a window shows up for a few seconds |
| `showcase.py still` | The pictures of the main window |
| `showcase.py sizes` | The pictures of displays with other shapes |
| `showcase.py sheet` | All screens on one sheet, to look at before filming |
| `showcase.py list` | The names |

- The screens are short lines at the top of `scripts/showcase.py`, the touches are in `scripts/showcase_live.py`.
- `crates/app/src/shows.rs` fills them with made-up apps, songs and people. Your own settings, apps and clipboard are never in a picture. Only the icons of the example apps come from your computer.
- Release builds do not contain any of this.

## Licenses

Every download and the installer contain `LICENSE` and `THIRD_PARTY_NOTICES.txt`. The second is also inside the program, for **Preferences › About › Open source licenses**. `scripts/bundle.sh --release` writes it with [cargo-about](https://github.com/EmbarkStudios/cargo-about), which you install once:

```bash
cargo install --locked --features cli cargo-about
```

Two files name licenses. `deny.toml` says what a dependency may have, and `about.toml` which texts go into the notices and which one is taken when there is a choice. A new license goes into both. When a package names no authors, `check.sh` says so. Add its copyright line to `about.hbs`.

## Branches

| Branch | For |
| --- | --- |
| `develop` | The daily work. Pull requests go here, and nightly builds come from here |
| `master` | What is released. It changes only through a pull request from `develop` |

Merge `develop` into `master` with **Create a merge commit**. Squashing makes the two drift apart, and the release notes lose the separate changes.

## Release

1. On `develop`, change `version` in `Cargo.toml` and run `cargo check`, so that `Cargo.lock` follows. Merge it into `master`.
2. Tag `master` with the same number and push it: `git tag -a v0.2.0 -m v0.2.0 origin/master`, then `git push origin v0.2.0`. Without `-m`, GitHub shows the title of the last commit beside the tag.
3. GitHub builds for all systems and makes a **draft** release. Keep the `.zip` and `.tar.gz` files: Margo updates itself with them.
4. Try the files, then publish the draft.

### Release notes

The notes come from the titles of the commits, and `scripts/notes.sh` puts them in groups:

| Title starts with | In the notes |
| --- | --- |
| `feat` | New |
| `fix` | Fixed |
| `perf` | Faster |
| `build`, `ci` | Packages |
| `docs`, `refactor`, `test`, `style`, `chore`, `revert` | Left out, nobody notices them in the app |
| Anything else | Other |

Labels come from the files that a pull request changes. `.github/labeler.yml` has the rules.

GitHub checks the title of each pull request with `scripts/title.sh`. For this to count, set two things once in the settings of the repository:

1. Under **General**, allow **squash merging**, with the title of the pull request as the message. Use it for pull requests into `develop`.
2. Under **Rules**, require the check **Title for the release notes** on `master`.

A wrong title that slipped through can be corrected in the draft of the release.

**Nightly.** Every night with new commits becomes a pre-release, such as `v0.2.0-nightly.202612240223`. The newest seven stay.

## Log and releases

Use `margo_log` to log a change or an error by part. Write English and omit names, paths,
links, account details and private values.

`MARGO_RELEASE` holds the release tag at build time. The updater recognizes the asset
names in `.github/workflows/release.yml` and `SHA256SUMS.txt`. Keep these names stable for
installed versions. The settings folder's `update/` directory holds a pending download
and replacement order. It also holds the previous programs until an update passes its trial.
