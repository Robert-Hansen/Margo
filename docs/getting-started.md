# Getting started

## Connect the display

1. Connect the display and choose **Extend** in your system's display settings.
2. For touch, connect its USB cable too.
3. Start Margo. It picks a 2560 × 720 display by itself if there is one.

Another monitor works as well. Choose it in **Preferences › Displays**. Widgets keep their place on the grid and adapt to the shape of the screen.

<img src="pictures/monitors.png" alt="The same screen on a touch display, an ultrawide, a 16:9 and a 4:3 monitor" width="100%">

The display can also stand upright. Turn it in the settings of your system, and Margo stacks the widgets from top to bottom. Each direction keeps its own arrangement, so turning it back brings the old one back.

<img src="pictures/upright.png" alt="Four screens on an upright 2560 × 720 display" width="60%">

## The main window

<img src="pictures/window.png" alt="The main window of Margo" width="100%">

| Where | What |
| --- | --- |
| Left | Your screens. Drag them to change the swipe order |
| Middle | The open screen, as it looks on the display |
| Right | Settings of the selected widget |
| Bottom left | Preferences, with a [search](settings-and-privacy.md#find-a-setting) |

On a small or strongly scaled screen the window gets smaller as a whole, so nothing is cut off.

## Start from a screen that somebody else made

<img src="pictures/screens-from-others.png" alt="Screens from others in Preferences: sim racing, home office, kitchen, quiet PC, render farm and stream night" width="100%">

**Preferences › Screens from others** shows screens that people shared. An empty screen leads there too.

- Under each one is what you have to connect first. The contents in the pictures are made up.
- **Try on the display** shows it on your display at once. Then keep it, or remove it again.
- **Add to my screens** puts it behind your other screens.
- Buttons that press keys or open apps come empty. You set them up yourself.

You need no account to use them. To share one of yours, see [Contributing](../CONTRIBUTING.md#share-a-screen).

## Add and arrange widgets

<img src="pictures/arrange.gif" alt="A widget is dragged to another place" width="100%">

- Under the screen is **Add a widget**. Drag one onto the screen, or press it to put it in the free space.
- Drag a widget to move it. Drop it on another one to swap them.
- Drag a white corner to resize it. The preview shows the smallest and largest size.
- Red means it does not fit there.
- **Undo** and **Redo** go back 40 steps on each screen.

Right-click a widget or a screen for more, such as duplicate, export and remove.

### Widgets that share one place

<img src="pictures/stack.png" alt="Weather, a timer and a calendar share one place. The timer came to the front, and buttons beside it bring back the others" width="100%">

A small display fills up quickly. Several widgets can take turns in one place:

- Select a widget and press **Add a widget to this place** in its settings. Up to six can share.
- Swipe up or down to change between them, or tap the buttons at the side. Where these do not all fit, one button goes to the next.
- The widget that has something to tell comes forward by itself, and goes back afterwards: a timer that rings within a minute, a meeting, somebody at the door, water on the floor, rain, cheap power, a call, or a coding agent that asks. When you choose another one meanwhile, that one stays.
- Turn off **Comes forward by itself** to choose only by hand.
- The widgets behind rest: they draw nothing. A timer behind still rings.

They all have the same size, so the place is no larger than the smallest of them allows.

### Edit on the display itself

Hold a widget with your finger, or choose **Edit screen** in the [quick panel](#the-quick-panel). The screen gets smaller and the buttons stand beside it:

- Drag a widget to move it, or the corners of the selected one to resize it.
- **Replace** puts another widget in its place, and **Remove** takes it away.
- **Share place** adds another widget [to the same place](#widgets-that-share-one-place).
- **Add widget** opens the list of widgets that still fit.
- **Undo** goes one step back. **Cancel** leaves the screen as it was, **Done** keeps the changes.

## Use it with your finger

| Do this | To |
| --- | --- |
| Swipe sideways | Change the screen |
| Swipe up or down on widgets that share a place | Show the next one |
| Pull down from the top edge | Open the quick panel |
| Drag a slider | Change volume or light |
| Tap a speaker or microphone | Mute it |
| Tap the arrows of the mixer | Switch the sound device |

### The quick panel

It lies over any screen and has your screens, the speakers and microphone, the lights, and buttons to edit the screen, dim the display or go back to the desktop. Push it up or tap beside it to close it.

To get the normal desktop back from the main window, turn off the switch at the top, or press `Ctrl + O`.

## Next

- Look at [screens for different uses](use-cases.md).
- Give the screen a [theme](themes.md).
- Let Margo [change screens by itself](automation.md).

## Update Margo

Open **Preferences › Updates** and choose **When I quit** or **Update and restart** when a
version is offered. If the computer shuts down before the update goes in, Margo installs it at
the next start. **Release channel** lets you choose Stable or Nightly. Nightly contains the
latest changes and may break. Margo keeps a settings copy before switching to Nightly.
