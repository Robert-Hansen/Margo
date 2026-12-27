# Automation

## Scenes

<img src="pictures/automation.png" alt="The list of what Margo does by itself, in the preferences" width="100%">

**Preferences › Automation** is one list of what Margo does by itself: when a call begins, when a game starts, and when an app is open. If several happen at once, the one highest in the list counts. Drag a line to move it, or switch it off for a while.

A call or a game can:

- open a screen
- set the volume
- dim the touch display
- change smart lights

Everything goes back afterwards.

| Event | How Margo notices |
| --- | --- |
| Game starts | A program fills a display and draws at least 20 pictures a second (on macOS filling the display is enough) |
| Call begins | You join a Discord call |

## Macro buttons

A **Macro button** does up to twelve things in order:

- open an app
- press a shortcut
- control music or set the volume
- mute, leave or join in Discord
- control OBS and lights
- wait

## Profiles

<img src="pictures/profiles.gif" alt="The main window changes between three profiles" width="100%">

A profile is a full set of screens. Make one for work and one for games. Add an app to the list in **Preferences › Automation**, and Margo switches when that app is open or comes to the front. Timers ring in every profile.

## Screensavers

The display dims after ten minutes without touch, mouse or keyboard, and wakes at the first touch. In **Preferences › Screensaver** you can change the time, turn it off, or choose what shows meanwhile: darker widgets, only a clock, or a screensaver.

| Screensaver | |
| --- | --- |
| Koi pond | Koi swim over the time at the bottom of a pond |
| Starlings | A flock turns in the evening sky, then gathers and spells the time |
| Lighthouse | The beam lights up the time as it passes |
| Lava lamp | Wax rises through the time, and both change colours where they meet |
| Cat nap | A cat sleeps by the window until a firefly comes by |

**Try on the display** shows the chosen one for half a minute, while your widgets are on the display. A ringing timer and a meeting that starts still come through. With the **Static** setting, a screensaver is a picture that only changes with the time.

## When something needs you

<img src="pictures/needs.png" alt="A card at the right side of the display: a coding agent asks whether it may run a command. The widgets beside it stay in place" width="100%">

A ringing timer, a meeting that starts, somebody at the door, rain, cheap power and a coding agent that asks all share one card at the side of the display. You can still use the widgets beside it. When several wait, the card says how many, and the arrow shows the next one.

What cannot wait comes first: water, the doorbell and timers. Everything else waits until you are done with what is on the card. A touch counts only after the card was there for a moment, so nothing is answered by accident.

**Preferences › Displays** moves the card to the left side, and says whether coding agents may use it.

## Shortcuts

Press `?` in the main window, or open **Preferences › Shortcuts**, to see all shortcuts and change them. The search there finds an action by its name or by its keys, such as `Ctrl D`. If the keys are already in use, Margo says for what. On macOS, use `Cmd` in place of `Ctrl`, and `Option` in place of `Alt`.

| Keys | Action |
| --- | --- |
| `Ctrl + K` | Open a screen, repeat what you used last, or find any action or page |
| `Ctrl + N` | New screen |
| `Ctrl + L` | Add a widget |
| `Ctrl + O` | Show or hide the widgets |
| `Ctrl + Z` | Undo |
| `Ctrl + 1` to `9` | Go to a screen |
| `Ctrl + ←` `→` | Previous or next screen |
| `Ctrl + Shift + T` | Light or dark |
| `Ctrl + ,` | Preferences |
| `Ctrl + F` | Search the preferences, while they are open |

Under **Everywhere** are shortcuts that also work while another app is in front, such as the ones that switch profiles. Linux with Wayland may ask you first.
