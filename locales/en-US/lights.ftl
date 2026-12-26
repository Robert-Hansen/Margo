### Smart lights.

## State of the connection

lights-count =
    { $count ->
        [one] { $count } light, room or plug
       *[other] { $count } lights, rooms and plugs
    }
lights-press-button = Press the button
lights-not-connected = Your lights are not connected

## On the widget

lights-title = Lights
lights-none = No lights found
lights-connect-help = Connect Philips Hue or Home Assistant.
lights-all-off = All off
lights-none-on = All off
lights-lit = { $lit } on
lights-all-on = All on

## Connecting

lights-token = Access token
