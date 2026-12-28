# Contributing

Thank you for helping. Bug reports, ideas, themes and code are all welcome.

## Before you start

- For a small fix, open a pull request.
- For something bigger, open an issue first, so nobody works for nothing.
- Be kind. The [code of conduct](CODE_OF_CONDUCT.md) applies everywhere in this project.

## Set up

[Development](docs/development.md) explains how to build and test. The [guidelines](AGENTS.md) say where things go, and how to add a theme or a widget.

## Share a screen

People see your screen in Margo under **Preferences › Screens from others**. You need no code for it:

1. Save it with **Preferences › Backup › Only some screens**. Choose one screen.
2. Open the file in an editor. The names of your profile, your screen and your buttons are in it. Change what you do not want to share.
3. Attach the file to [this form](https://github.com/Robert-Hansen/Margo/issues/new?template=screen.yml).

Whoever adds it puts the file into `screens/`, and a line into `screens/list.json` with a name and a description in English, and in other languages they speak. `cargo t others` says what is wrong with a file. Look at the file and at the screen first: no names of people, no advertising.

Margo reads that folder from GitHub, so a new screen is there without an update.

## What matters here

| | |
| --- | --- |
| **Light** | Margo runs all day. It draws nothing while nothing changes |
| **Smooth** | Values glide to their new place. They do not jump |
| **Readable** | Text is never cut off, on any screen size |
| **Its own look** | Draw your own graphics. Do not copy them from games or other apps |
| **Everywhere** | If something works on one system only, say so in [Platforms](docs/platforms.md) |

## Send a pull request

1. Make a branch from `develop`, and send the pull request there.
2. Run the checks from [Development](docs/development.md#checks).
3. Give it a title like `feat(music): play albums`. The [release notes](docs/development.md#release-notes) are made from it, and GitHub checks it.
4. Fill in the template, with a picture if something looks different.

Your contribution is licensed under the [GPL-3.0](LICENSE), like the rest.
