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
| Touchpad, keyboard, shortcuts | ✅ | ✅ `xdotool`, or `ydotool` 1.0 on Wayland | ➖ needs permission |
| Messages of other programs | ✅ | ❌ | ❌ |
| Your day: time of each program | ✅ | ➖ X11 windows | ✅ |
| Clipboard history | ✅ | ✅ `xclip`, or `wl-clipboard` | ✅ |
| Dim when idle, screensavers | ✅ | ➖ GNOME, others on X11 with `xprintidle` | ✅ |
| Shortcuts that work everywhere | ✅ | ✅ Wayland may ask first | ✅ |
| Keep the pointer off the display | ✅ | ➖ X11 only | ✅ |
| Rule when a game starts | ✅ | ➖ games that use X11 | ✅ |
| Rule for a program | ✅ | ✅ also inside Wine and Proton. In front: X11 windows | ✅ |
| Rule for the title of a window | ✅ | ➖ X11 windows | ➖ needs permission |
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
| Dimming on KDE and others with Wayland | They tell only through a protocol that Margo does not speak yet. There it never dims by itself |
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
| `ydotool` 1.0 or newer, with its service `ydotoold` | The same on Wayland |
| `xclip` or `wl-clipboard` | Clipboard history |
| `gdbus` (`libglib2.0-bin`) | Dim when idle on GNOME, which brings it along |
| `xprintidle` | Dim when idle on other desktops with X11 |

On Ubuntu or Debian:

```sh
sudo apt install curl iproute2 iputils-ping pulseaudio-utils playerctl xdotool xclip xprintidle libwebkit2gtk-4.1-0 mesa-vulkan-drivers
```

- **`ydotool`:** Ubuntu up to 25.10 and Debian 12 bring version 0.1.8, which has other commands. Margo then uses `xdotool`, which reaches only programs that use X11. `ydotool` presses keys by their place on a keyboard from the USA, so a shortcut can hit another letter on other keyboards.
- **Clipboard history on GNOME with Wayland:** install `xclip`. With only `wl-clipboard`, the program in front may lose the focus for a moment each time Margo looks.
- **Copies that nobody can check:** a text is only remembered when the system tells what kind it is. This keeps passwords out.
- **NVIDIA cards with X11:** the driver may not tell the X server when a game draws. Then there are no frames per second, and Margo may not notice the game. Nobody has tried it yet.

A changed app logo shows in the taskbar after a restart.

## macOS

Drag Margo from the `.dmg` to **Applications** before you start it. Otherwise it cannot update itself.

Some features need a permission under **System Settings › Privacy & Security**:

| Permission | For |
| --- | --- |
| **Accessibility** | Touchpad, typing and shortcuts. macOS asks at the first touch |
| **Automation** | Spotify and Music, and shortcuts through System Events. macOS asks at the first use |
| **Screen Recording** | Rules for the title of a window. Margo does not ask for it: add it there yourself, or such a rule never fits |

After an update, macOS takes Margo for another program, as it is not signed with a certificate from Apple. The touchpad and shortcuts then stop, although the switch is still on. Remove Margo from the list and add it again. macOS may also ask again for saved logins.

Nobody has tried yet how Margo behaves in the Dock. The program that macOS starts only watches over the one with the windows, so the icon may keep jumping, and opening Margo again may not bring back a hidden window.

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
