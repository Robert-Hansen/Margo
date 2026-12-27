<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/logo-1024.png">
  <img src="assets/logo-light-1024.png" alt="Margo logo" width="112">
</picture>

# Margo

**Widgets, music and controls for the small touch display on your desk.**

[![CI](../../actions/workflows/ci.yml/badge.svg)](../../actions/workflows/ci.yml)
![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux-333?style=flat-square)
![Built with Rust](https://img.shields.io/badge/built%20with-Rust-f0643c?style=flat-square)
[![License](https://img.shields.io/badge/license-GPL--3.0-333?style=flat-square)](LICENSE)

[Install](#install) · [First steps](#first-steps) · [Documentation](docs/README.md) · [Contribute](CONTRIBUTING.md)

<img src="docs/pictures/tour.gif" alt="A finger swipes through five Margo screens, each with its own theme and widgets" width="100%">

</div>

Margo fills a second screen with things you want to see and touch: system load, an audio mixer, music, timers, smart lights, a Discord call. It is made for wide touch displays of 2560 × 720 and works on any monitor.

It is a native program written in Rust. There is no browser inside the dashboard, and nothing is drawn while nothing changes.

## What it does

| | |
| --- | --- |
| **Widgets** | Over 100 on a free 48 × 12 grid: sensors, charts, clocks, weather, media, tasks and more |
| **Themes** | Twelve animated looks, one for each screen if you like |
| **Music** | YouTube Music in the app, with lyrics, an equalizer and crossfade |
| **Task manager** | Which apps are open, what they use, and a way to close them |
| **Control** | Volume per app, macro buttons, touchpad, OBS, Philips Hue, Home Assistant |
| **Discord** | See who talks in your call. Mute, deafen and leave with a tap |
| **Twitch** | Who is live, chats, and your own stream: polls, ads, clips and raids |
| **UniFi** | Internet speed, devices, WiFi for guests, cameras, who is home, and open doors |
| **Automatic scenes** | Change the screen, volume and lights when a game or a call starts |

## Twitch on your desk

See who is live and read along, or run your own stream without leaving your game.

<img src="docs/pictures/twitch-stream.png" alt="Your stream with viewers and a graph, your chat, a poll, the next ad and the last raid" width="100%">

<div align="center"><b>When you stream.</b> Viewers, chat, polls, ads and raids, each with buttons for a finger.</div>

<br>

<img src="docs/pictures/twitch.png" alt="The channels that are live, the chat of one of them and two streamers" width="100%">

<div align="center"><b>When you watch.</b> Who is live, their chat, and your favourite streamers.</div>

<br>

Eight widgets: **Live on Twitch**, **Twitch chat**, **Twitch streamer**, **My Twitch stream**, **What happened on Twitch**, **Twitch polls**, **Twitch ads** and **Twitch raid**. [What each one does](docs/widgets.md#twitch) · [How to connect](docs/connections.md#twitch)

## Your home network with UniFi

Do you have a UniFi console from Ubiquiti? See how fast your internet is, what is connected and who is at the door, without opening an app.

<img src="docs/pictures/unifi.png" alt="The speed of the internet, the devices in the network, the equipment, a new device, a picture for guests to scan and the ports of a switch" width="100%">

<div align="center"><b>Your network.</b> Speed, devices, equipment and switch ports. Guests scan a picture to join the WiFi.</div>

<br>

<img src="docs/pictures/unifi-home.png" alt="The front door with the last rings, four cameras, who is home, and doors and rooms" width="100%">

<div align="center"><b>Your home.</b> The doorbell, cameras, who is home, open doors and temperatures.</div>

<br>

Touch a device to see its speed, block it for an hour or disconnect it. Touch a port to see what is on it, even the virtual machines inside a server. Margo talks to your console directly, not through your Ubiquiti account.

Ten widgets: **Home internet**, **Network equipment**, **Devices**, **New on your network**, **Guest WiFi**, **Switch ports**, **Doorbell**, **Cameras**, **Who is home** and **Doors and rooms**. [What each one does](docs/widgets.md#unifi) · [How to connect](docs/connections.md#unifi)

## See it move

<img src="docs/pictures/tasks.gif" alt="A finger opens an app in the list of open apps, goes back and sorts the list" width="100%">

<div align="center"><b>Task manager.</b> Every open app with its own icon. Tap one to see more, slow it down or close it.</div>

<br>

<table>
  <tr>
    <td width="50%"><img src="docs/pictures/music-widget.gif" alt="The music widget goes to the next song, the lyrics follow"></td>
    <td width="50%"><img src="docs/pictures/touch.gif" alt="A finger checks a task, rolls a die, counts and turns on a light"></td>
  </tr>
  <tr>
    <td align="center"><b>Music</b> with lyrics that move along</td>
    <td align="center"><b>Touch</b> everything, and it answers</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/pictures/screens.gif" alt="A finger swipes between three screens"></td>
    <td width="50%"><img src="docs/pictures/day.gif" alt="The Horizon theme from morning to night"></td>
  </tr>
  <tr>
    <td align="center"><b>Swipe</b> to the next screen</td>
    <td align="center"><b>Horizon</b> follows the time of day</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/pictures/drinks.gif" alt="A finger adds soda and wine until they answer, then a glass of water"></td>
    <td width="50%"><img src="docs/pictures/game-night.gif" alt="A finger gives a point, flips a coin and rolls two dice"></td>
  </tr>
  <tr>
    <td align="center"><b>Drinks</b>: count water, or soda and wine</td>
    <td align="center"><b>Game night</b> with score, coin and dice</td>
  </tr>
</table>

## A screen for what you do

<table>
  <tr>
    <td width="50%"><img src="docs/pictures/case-gaming.gif" alt="A screen for gaming"></td>
    <td width="50%"><img src="docs/pictures/case-work.gif" alt="A screen for work"></td>
  </tr>
  <tr>
    <td align="center"><b>Gaming</b><br>FPS, Discord call, load, batteries</td>
    <td align="center"><b>Work</b><br>Calendar, tasks, timers, weather</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/pictures/case-streaming.gif" alt="A screen for streaming"></td>
    <td width="50%"><img src="docs/pictures/case-rendering.gif" alt="A screen for rendering"></td>
  </tr>
  <tr>
    <td align="center"><b>Streaming</b><br>OBS, call, macro button, lights</td>
    <td align="center"><b>Rendering</b><br>One app in detail, heat, memory</td>
  </tr>
</table>

[All eight, with the widgets they use](docs/use-cases.md): also music, coding, home and racing.

## Fits your display

Made for 2560 × 720, lying or upright. Turn the display, and the widgets stack from top to bottom.

<img src="docs/pictures/upright.png" alt="Four screens on an upright 2560 × 720 display: sensors, work, gaming and home" width="60%">

Any other monitor works too. The same screen on a touch display, an ultrawide, a 16:9 and a 4:3 monitor:

<img src="docs/pictures/monitors.png" alt="One screen on four displays of different shapes" width="100%">

## Themes

<table>
  <tr>
    <td width="50%"><img src="docs/pictures/night-drive.gif" alt="The Night drive theme"></td>
    <td width="50%"><img src="docs/pictures/aurora.gif" alt="The Aurora theme"></td>
  </tr>
  <tr>
    <td align="center"><b>Night drive</b></td>
    <td align="center"><b>Aurora</b></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/pictures/blocks.gif" alt="The Blocks theme"></td>
    <td width="50%"><img src="docs/pictures/cassette.gif" alt="The Cassette theme"></td>
  </tr>
  <tr>
    <td align="center"><b>Blocks</b></td>
    <td align="center"><b>Cassette</b></td>
  </tr>
</table>

[All twelve themes](docs/themes.md)

<details>
<summary><b>The main window</b></summary>

<table>
  <tr>
    <td width="50%"><img src="docs/pictures/arrange.gif" alt="A widget is dragged to another place"></td>
    <td width="50%"><img src="docs/pictures/light-dark.gif" alt="The window changes between light and dark"></td>
  </tr>
  <tr>
    <td align="center">Drag widgets where you want them</td>
    <td align="center">Light, dark or like your system</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/pictures/theme-change.gif" alt="Another theme is chosen and applied"></td>
    <td width="50%"><img src="docs/pictures/profiles.gif" alt="The window changes between three profiles"></td>
  </tr>
  <tr>
    <td align="center">Choose a theme for each screen</td>
    <td align="center">Profiles for games, work and music</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/pictures/music.gif" alt="A song is chosen and its lyrics open"></td>
    <td width="50%"><img src="docs/pictures/library.png" alt="The widget library"></td>
  </tr>
  <tr>
    <td align="center">The music player</td>
    <td align="center">The widget library</td>
  </tr>
</table>

</details>

## Install

Get the newest version from [Releases](../../releases).

| System | File | How |
| --- | --- | --- |
| **Windows** 10 or 11 | `Margo-Setup.exe` | Run it. No administrator rights needed |
| **Windows** on ARM, such as Snapdragon | `Margo-Setup-aarch64.exe` | The same |
| **macOS** on Apple silicon | `margo-macos-aarch64.dmg` | Open it and drag Margo to Applications |
| **macOS** on Intel | `margo-macos-x86_64.dmg` | The same |
| **Ubuntu**, **Debian** | `margo-linux-x86_64.deb` | `sudo apt install ./margo-linux-x86_64.deb` |
| **Fedora** | `margo-linux-x86_64.rpm` | `sudo dnf install ./margo-linux-x86_64.rpm` |
| **openSUSE** | `margo-linux-x86_64.rpm` | `sudo zypper install --allow-unsigned-rpm ./margo-linux-x86_64.rpm` |
| **Arch** | `margo-linux-x86_64.pkg.tar.zst` | `sudo pacman -U ./margo-linux-x86_64.pkg.tar.zst` |
| Other **Linux** | `margo-linux-x86_64.AppImage` | Make it executable and start it |

<details>
<summary>Without installing</summary>

The `.zip` and `.tar.gz` files are portable: unpack one anywhere, and start `margo`. It keeps its settings in the folder `data` beside it. Delete `portable.txt` to use the settings of your user account instead.

</details>

<details>
<summary>Windows says it does not know the app</summary>

The files are not signed yet. Choose **More info**, then **Run anyway**.

</details>

<details>
<summary>macOS refuses to open it</summary>

Apple does not know the app yet, so macOS stops it the first time:

1. Open Margo, and close the warning.
2. Go to **System Settings › Privacy & Security** and choose **Open Anyway** next to Margo.

</details>

<details>
<summary>What Linux needs</summary>

A graphics card with Vulkan, and for some features a few small programs. [Platforms](docs/platforms.md#linux) has the list.

</details>

## First steps

1. Connect the display and use it as an extended desktop.
2. Start Margo. It asks for the display and a first screen.
3. Drag what you like from **Add a widget**, under the screen, onto the screen.
4. Turn on **Show widgets on the display**.

Swipe sideways on the display to change screens. [Getting started](docs/getting-started.md) shows the rest.

## Documentation

| Read this | For |
| --- | --- |
| [Getting started](docs/getting-started.md) | Displays, screens, widgets and touch |
| [Widgets](docs/widgets.md) | Everything in the library |
| [Use cases](docs/use-cases.md) | Screens for gaming, work, streaming and more |
| [Themes and looks](docs/themes.md) | Themes, motion, colours and the logo |
| [Music](docs/music.md) | YouTube Music, lyrics, sound |
| [Connections](docs/connections.md) | Discord, Twitch, UniFi, OBS, lights, calendar |
| [Automation](docs/automation.md) | Scenes, macros, profiles, shortcuts |
| [Platforms](docs/platforms.md) | What works on which system and hardware |
| [Settings and privacy](docs/settings-and-privacy.md) | Files, backups and what goes online |
| [Languages](docs/languages.md) | What is translated, and how to add yours |
| [Troubleshooting](docs/troubleshooting.md) | When something does not work |
| [Development](docs/development.md) | Build, test and release |

## Build it yourself

You need [Git](https://git-scm.com) and [Rust](https://rustup.rs) on every system, and one thing more:

| System | Also needed |
| --- | --- |
| **Windows** | [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with **Desktop development with C++**. Run the commands in **Git Bash**, which comes with Git |
| **macOS** | Apple's command line tools: `xcode-select --install` |
| **Linux** | [A few packages](docs/development.md#linux-packages) |

```sh
git clone https://github.com/Robert-Hansen/Margo.git
cd Margo
cargo install --locked --features cli cargo-about
bash scripts/bundle.sh --release
```

`cargo-about` is needed once. It collects the licenses of the projects inside Margo.

The app is then in `target/Margo-release`.

## Good to know

- YouTube Music has no official way for apps like this. A change on YouTube's side can stop playback until Margo is updated.
- Margo is not connected to Google, Discord, Twitch, Ubiquiti, Philips, OBS or any other company named here.

## License

Margo is free software under the [GNU General Public License v3.0](LICENSE). It is built with [Rune](https://github.com/anomalyco/rune) (MIT). [Credits](docs/credits.md) lists the services and projects it relies on.
