# Home Assistant

[All connections](../connections.md)

**Smart lights** shows your lights. Tap a light to switch it. Drag to dim it.

<img src="../pictures/case-home.gif" alt="A screen for home with lights, weather, air quality, daylight, a world clock and the calendar" width="100%">

**Whole home** shows the rest: heating, locks, blinds, garage doors, plugs, fans, vacuums, sensors and scenes.

<img src="../pictures/house.png" alt="Tiles for heating, a front door, blinds, lamps and sensors, with rooms above and scenes at the right" width="100%">

- Tap a light or a switch to change it. Heating, blinds and vacuums open a page with more buttons.
- Unlocking a door or opening a garage takes a second tap, so that nobody does it by accident. Locking takes one.
- Choose a room above the tiles, and in the settings of the widget which kinds of things it shows.
- Something that is wrong stands out: an open lock or garage, water, smoke.

## Connect

1. Make a long-lived access token on your profile page in Home Assistant.
2. Add **Home Assistant** in **Connections**. Enter its address and the token.
3. Choose **Connect**.

Rooms need the token of an administrator. Without one, everything stands in one list.

## Good to know

- Locks that need a code can be seen but not opened. The widget cannot ask for the code.
- Whoever can touch the display can unlock your doors. Leave out **Locks** and **Blinds and garage doors** in the settings of the widget if others use it.
- It shows up to 120 things and 24 scenes. The rest of your home is read only while the widget is in view.

You can use Philips Hue or Home Assistant, not both at once. See [Philips Hue](hue.md).
