# Platforms

Margo runs on Windows, Linux and macOS. It was made on Windows. Nearly everything works on all three, and [what is missing](#what-is-missing-and-why) has a reason.

- [What works where](#what-works-where)
- [What is missing, and why](#what-is-missing-and-why)
- [Sensors](#sensors)
- [Linux](#linux)
- [macOS](#macos)
- [Screens](#screens)

## How well it is tested

| System | State |
| --- | --- |
| Windows 11 | Used every day, all tests run |
| Linux | All tests run on Ubuntu. Windows, shortcuts, hanging apps, less power and the restart were also tried there on a virtual desktop. Not tried: real games, and AMD, Intel or NVIDIA cards |
| macOS | It compiles. It has not been tried on a Mac yet, so ✅ means built, not proven |

Reports from Linux and macOS are very welcome.

## What works where

✅ works · ➖ partly · ❌ not possible or not built

| Feature | Windows | Linux | macOS |
| --- | :---: | :---: | :---: |
| Screens, themes, touch | ✅ | ✅ | ✅ |
| YouTube Music, lyrics | ✅ | ✅ | ✅ |
| Control other players | ✅ | ✅ `playerctl` | ➖ Spotify and Music |
| Main volume | ✅ | ✅ `pactl` | ✅ |
| Volume per app | ✅ | ✅ `pactl` | ❌ |
| Switch sound device | ✅ | ✅ `pactl` | ✅ |
| Touchpad, keyboard, shortcuts | ✅ | ✅ `xdotool` or `ydotool` | ➖ needs permission |
| Messages of other programs | ✅ | ❌ | ❌ |
| Your day: time of each program | ✅ | ➖ X11 windows | ✅ |
| Clipboard history | ✅ | ✅ `xclip`, `xsel` or `wl-clipboard` | ✅ |
| Dim when idle, screensavers | ✅ | ✅ GNOME, KDE or `xprintidle` | ✅ |
| Shortcuts that work everywhere | ✅ | ✅ Wayland may ask first | ✅ |
| Keep the pointer off the display | ✅ | ➖ X11 only | ✅ |
| Scene when a game starts | ✅ | ➖ games that use X11 | ✅ |
| Frames per second | ✅ | ➖ games that use X11 | ❌ |
| Is it me or them? | ✅ | ✅ `ping` and `ip` | ✅ |
| Restart after a crash | ✅ | ✅ | ✅ |

### Task manager

| Feature | Windows | Linux | macOS |
| --- | :---: | :---: | :---: |
| Processor, memory, disk per app | ✅ | ✅ | ✅ |
| Graphics card per app | ✅ | ✅ AMD, Intel, NVIDIA | ➖ Apple silicon |
| Bring to the front | ✅ | ➖ X11 windows | ✅ |
| Close an app | ✅ | ✅ | ✅ |
| Give less power | ✅ | ➖ apps started from the menu, with systemd | ✅ |
| Tell when an app hangs | ✅ | ➖ X11 windows | ❌ |

"X11" includes programs that run through XWayland on a Wayland desktop, which nearly all games do.

## What is missing, and why

| Missing | Reason |
| --- | --- |
| Frames per second on macOS | macOS does not tell how often other programs draw |
| Volume per app on macOS | macOS has no such setting. All sound would have to pass through Margo |
| Messages on macOS | macOS lets no program read the notifications of others |
| Messages on Linux | Not built yet. A program could listen to them on D-Bus, but nobody has tried it with Margo |
| Your day on pure Wayland | Wayland does not tell which window is in front. Without any X server the widget says so. With XWayland it counts only the programs that use it |
| Hanging apps on macOS | macOS keeps this to itself |
| Pure Wayland windows on Linux | Wayland hides windows and the pointer from other programs on purpose |

## Sensors

### Graphics cards

| Maker | Windows | Linux |
| --- | --- | --- |
| NVIDIA | Everything, through its own tool. Without it, what Windows knows | Everything, through `nvidia-smi` |
| AMD | Load, memory, temperature and more, as far as the driver tells | Load, memory, temperature, power, fan |
| Intel | Load and memory, temperature on some cards | Load is an estimate from how long the card sleeps |

With more than one card, a card of its own comes before the one built into the processor.

### Processor temperature

| System | Source |
| --- | --- |
| Windows | [Libre Hardware Monitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor) with **Options › Remote Web Server › Run** turned on |
| Linux | The system itself, on AMD and Intel |
| macOS | The system itself, where it tells |

## Linux

Margo needs a graphics card with Vulkan. These programs add features. Margo works without them.

| Program | For |
| --- | --- |
| `curl` | Weather, news, stocks, calendars and updates. The packages bring it along |
| `pactl` (`pulseaudio-utils`) | Volume and devices, also with PipeWire |
| `ping` and `ip` (`iputils-ping`, `iproute2`) | Is it me or them? |
| `playerctl` | Other music players |
| `xdotool` | Touchpad, typing and shortcuts on X11 |
| `ydotool` | The same on Wayland |
| `xclip`, `xsel` or `wl-clipboard` | Clipboard history |

On Ubuntu or Debian:

```sh
sudo apt install curl pulseaudio-utils playerctl xdotool xclip libwebkit2gtk-4.1-0 mesa-vulkan-drivers
```

A changed app logo shows in the taskbar after a restart.

## macOS

Drag Margo from the `.dmg` to **Applications** before you start it. Otherwise it cannot update itself.

Touchpad, typing and shortcuts need a permission: **System Settings › Privacy & Security › Accessibility**.

## Screens

Automatic tests draw the main window, the preferences and every ready-made screen for these sizes:

- 1280 × 720 to 3840 × 2160, with scaling from 100 % to 300 %
- 2560 × 720 and 1920 × 480 touch displays, the first also upright
- 4:3, 16:9, ultrawide and portrait

They check that nothing sticks out or covers something else. When there is little room, the main window gets smaller as a whole.

## Updates

Windows installations made with Margo Setup use the installer. Portable Windows builds
and the released `.tar.gz` for Linux and macOS replace the programs in their folder. That folder
must be writable to update from within Margo. On macOS it is inside `Margo.app`. Finder still
shows the version from the `.dmg` after that, and **About** the real one.

The `.deb`, `.rpm`, Arch package and AppImage do not update themselves. Margo says when there
is a new version and links to it. Install that one over the old one.
