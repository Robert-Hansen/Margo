### What happens by itself, and when.

scenes-not-saved = Could not save automatic scenes
scenes-switch-profile = Switch profile for an app

## What a line waits for, as the start of a sentence

scenes-when-game = When a game starts
scenes-when-call = When a Discord call begins
# Times such as 08:00 and 16:00
scenes-when-time = From { $from } to { $to }
scenes-when-night = At sunset
scenes-when-day = At sunrise
scenes-when-home = When someone comes home
scenes-when-away = When everyone has left
scenes-when-app = When an app is open
# $name is a sensor, $level such as 85 °C
scenes-when-above = When { $name } is over { $level }
scenes-when-below = When { $name } is under { $level }
scenes-a-sensor = a sensor
scenes-when-meeting =
    { $count ->
        [0] When a meeting starts
        [one] { $count } minute before a meeting
       *[other] { $count } minutes before a meeting
    }
# $when is such as: At sunset. $what is such as: someone is home
scenes-if = { $when }, if { $what }
scenes-if-home = someone is home
scenes-if-weekday = it is a weekday
scenes-if-calm = no game runs

## What to wait for, in the settings

scenes-when-words = automatic rule trigger condition
scenes-kind-time = A time
scenes-kind-sun = Sunset or sunrise
scenes-kind-people = Someone comes or goes
scenes-kind-game = A game
scenes-kind-app = An app
scenes-kind-call = A call
scenes-kind-sensor = A sensor
scenes-kind-meeting = A meeting
scenes-game-help = Notices games that fill a display.
scenes-call-help = Notices calls in Discord. Connect it on the Discord widget first.
scenes-from = From
scenes-until = Until
scenes-sun-help = Lasts until the sun rises or sets again, at the place of your weather.
scenes-comes = Comes home
scenes-goes = Everyone left
scenes-people-help = The people from the widget “Who is home”.
scenes-app-help = Lasts while the app is open. Open it now to find it in the list.
scenes-side = Starts when it is
scenes-side-help = It ends a little later, so that it does not go back and forth.
scenes-above = Over
scenes-below = Under
scenes-level = This value
scenes-early = How long before
scenes-early-help = Lasts until the meeting ends.
scenes-less = Less
scenes-more = More

## What is missing before a line can work

scenes-needs-sun = The weather service does not answer, so Margo does not know yet when the sun rises and sets.
scenes-needs-place = Choose your place in the weather widget first.
scenes-needs-people = Choose who lives here in the widget “Who is home” first. It needs a UniFi console.
scenes-needs-calendar = Connect your calendar under Connections first.

## Only if

scenes-only = Only if
scenes-only-home = Someone is home
scenes-only-weekdays = It is a weekday
scenes-only-calm = No game runs

## What happens then

scenes-then = Then
scenes-keep = Keep
scenes-open-screen = Open a screen
scenes-lights-help = Set them up under Connections first.
scenes-which-light = Which light
scenes-all-lights = All lights
scenes-tell = Tell me
scenes-tell-help = A card at the side of the display.
scenes-theme-help = On every screen, until it is over.
# A button
scenes-dim = Dim
scenes-dim-display = Dim the display
scenes-touch-display-help = A touch wakes it.
scenes-button-help = Does what this button does, once.
scenes-house = Scene at home
scenes-house-help = Starts it once in Home Assistant.
scenes-back = Put everything back afterwards
scenes-back-help = The screen, the volume and the lights.

## The same, short

scenes-to-screen = Screen { $name }
scenes-to-volume = Volume { $level }%
scenes-to-dim = Dark display
scenes-to-lights = Lights { $level }%
