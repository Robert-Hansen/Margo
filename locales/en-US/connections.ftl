### Connections: accounts and services.

connections-open-on-display = Open on display
connections-overlay-off = Your widgets are hidden
connections-overlay-help = Show widgets on the display to connect.
connections-signed-in = Signed in
connections-saved = Saved
connections-not-signed-in = Not signed in
connections-music-help = Music also plays without an account.
connections-not-open = Not open
connections-music-open = Open Music on the display to sign in.
connections-paused = Turned off in Connections
connections-connection = Connection
connections-open = Open Connections
connections-calendar-help = Google: Secret address in iCal format. Outlook: Publish calendar, ICS link.

## The list

connections-help = Set up once. Every widget, button and scene can use them.
connections-add = Add connection
connections-empty = Bring in the things you use
connections-empty-help = See your calls, calendar and lights on your display. Margo only connects to what you add.
connections-use = Use { $name }
connections-change = Change { $name }
connections-not-saved = Could not save your connections
connections-looking = Not found. Margo keeps looking.
connections-stopped = Not found. Margo looks again now and then.
connections-enter-password = Enter password
connections-enter-token = Enter token
connections-change-link = Change link
connections-sign-in = Sign in
connections-overlay-on = Show widgets
connections-overlay-waits = Waits until widgets are shown.

## Adding one

connections-pick = Add a connection
connections-search = Search connections
connections-search-hint = Search by name, or by what it is for, such as lights
connections-added = Added
connections-instead = Instead of { $name }.
connections-nothing = Nothing found for “{ $text }”
connections-nothing-help = Check the spelling, or search for what it does. Margo may not support it yet.
connections-group-calls = Calls and streaming
connections-group-lights = Lights and home
connections-group-work = Work
connections-group-music = Music

## Setting one up

connections-all = All connections
connections-connect-title = Connect { $name }
connections-fill-in = Nothing happens until you fill this in.
connections-kept = Kept in the password store of your system.
connections-saved-help = Leave it empty to keep the one you have.
connections-replaces = You use { $old } now. Margo has one light system at a time, so { $new } takes its place when it is connected.

## Removing one

connections-remove = Remove { $name }
connections-remove-help = Forgets the address, password and sign-in. Widgets that use it stay, but show nothing.
connections-remove-question = Remove { $name }?
connections-remove-uses =
    { $widgets ->
        [0] { $scenes ->
            [one] 1 scene uses it. It stays where it is, and works again when you add it back.
           *[other] { $scenes } scenes use it. They stay where they are, and work again when you add it back.
        }
        [one] { $scenes ->
            [0] 1 widget uses it. It stays where it is, and works again when you add it back.
            [one] 1 widget and 1 scene use it. They stay where they are, and work again when you add it back.
           *[other] 1 widget and { $scenes } scenes use it. They stay where they are, and work again when you add it back.
        }
       *[other] { $scenes ->
            [0] { $widgets } widgets use it. They stay where they are, and work again when you add it back.
            [one] { $widgets } widgets and 1 scene use it. They stay where they are, and work again when you add it back.
           *[other] { $widgets } widgets and { $scenes } scenes use it. They stay where they are, and work again when you add it back.
        }
    }
connections-remove-detail = Margo forgets the address, password and sign-in.
connections-remove-pause = To pause it for a while, turn it off in the list.
connections-keep = Keep it

## Errors

connections-overlay-why = It connects through the display, so your widgets have to be shown there.
connections-save-help = Margo could not write its settings. Check that the disk is not full, then try again.
connections-no-answer = No answer
connections-no-answer-help = Check that it runs, then try again.

## Discord

connections-discord-about = See your call, mute and join channels.
connections-discord-words = voice chat microphone friends calls
connections-discord-step1 = Start Discord on this computer.
connections-discord-step2 = Press Connect here.
connections-discord-step3 = Choose Authorize in the Discord window.
connections-discord-busy = Waiting for you in Discord
connections-discord-closed = Discord is closed
connections-discord-open = Open Discord on this computer, then try again.
connections-discord-stopped = Discord is closed. Open it first.
connections-discord-denied = Discord did not give permission
connections-discord-denied-help = Press Connect again and choose Authorize in the Discord window.

## OBS

connections-obs-about = Record, stream and change scenes.
connections-obs-words = studio recording streaming video capture
connections-obs-step1 = In OBS, open Tools, then WebSocket Server Settings.
connections-obs-step2 = Turn the server on and choose Show Connect Info.
connections-obs-step3 = Copy the password into the field here.
connections-obs-address = Leave it like this when OBS runs on this computer.
connections-obs-password-hint = From OBS
connections-obs-busy = Looking for OBS
connections-obs-closed = OBS is not open
connections-obs-refused = OBS refuses the password.
connections-obs-refused-help = OBS refused this password. Copy it again from Show Connect Info.
connections-obs-lost = OBS does not answer
connections-obs-lost-help = Check that OBS is open and that its WebSocket server is on.

## Twitch

connections-twitch-about = See who is live, read chats and run your own stream.
connections-twitch-words = stream chat live raid poll ads clip
connections-twitch-step1 = Press Connect here. A code shows up.
connections-twitch-step2 = Open the page of Twitch and sign in there.
connections-twitch-step3 = Check that the code is the same, then choose Authorize.
connections-twitch-busy = Waiting for you on Twitch
connections-twitch-code = Twitch asks for this code:
connections-twitch-open = Open Twitch
connections-twitch-app = This version cannot sign in to Twitch
connections-twitch-app-help = It was built without the number that Twitch gives to apps. The document about connections says how to get one.
connections-twitch-denied = Twitch did not give permission
connections-twitch-denied-help = Press Connect again and choose Authorize on the page of Twitch.
connections-twitch-late = The code is too old
connections-twitch-late-help = Press Connect again to get a new one.

## UniFi

connections-unifi-about = Your network, WiFi for guests, cameras, doors and rooms.
connections-unifi-words = ubiquiti network internet wifi router switch camera doorbell protect sensor guest
connections-unifi-step1 = Open your UniFi console in the browser.
connections-unifi-step2 = Under Settings, Control Plane, Integrations, make an API key.
connections-unifi-step3 = Copy it into the field here.
connections-unifi-address-help = The address of the console in your own network.
connections-unifi-key = API key
connections-unifi-key-help = Margo keeps it in the password store of your computer and sends it only to this console.
connections-unifi-busy = Looking for your console
connections-unifi-bad-address = Write the address in your own network, such as 192.168.1.1.
connections-unifi-bad-key = UniFi refused this key. Copy all of it, or make a new one.
connections-unifi-no-answer = Check the address, and that this computer is in the same network.

## Philips Hue and Home Assistant

connections-lights-about = Switch and dim your lights.
connections-lights-words = lights lamps bulbs plugs smart home
connections-hue-step1 = Press Find my bridge.
connections-hue-step2 = Press the round button on the bridge.
connections-hue-address = Bridge address
connections-hue-address-hint = Found by itself
connections-hue-address-help = Only needed when Margo cannot find the bridge.
connections-hue-press = Find my bridge
connections-hue-busy = Looking for your bridge
connections-hue-button = Now press the button on the bridge
connections-hue-removed = The bridge does not know Margo anymore.
connections-hue-changed = Another device answers at the address of the bridge.
connections-hue-none = No bridge found
connections-hue-none-help = Check that it has power and is on the same network as this computer. Or enter its address below.
connections-hue-late = The button was not pressed in time
connections-hue-late-help = Press Try again, then the round button on the bridge.
connections-home-step1 = In Home Assistant, open your profile, then Security.
connections-home-step2 = Make a long-lived access token.
connections-home-step3 = Copy it into the field here.
connections-home-address = The address you open in your browser.
connections-home-address-start = Start the address with http:// or https:// and use https:// outside your home.
connections-home-token-hint = From your profile page
connections-home-busy = Looking for Home Assistant
connections-home-refused = The access token was refused.
connections-home-refused-help = Home Assistant refused this token. Make a new one and copy all of it.
connections-home-lost = Home Assistant does not answer
connections-home-lost-help = Check the address, and that Home Assistant is running.

## Calendar

connections-calendar-words = appointments meetings events google outlook ical
connections-calendar-step1 = Google: open the settings of your calendar and copy the Secret address in iCal format.
connections-calendar-step2 = Outlook: open Shared calendars, publish the calendar and copy the ICS link.
connections-calendar-link = Calendar link
connections-calendar-link-help = Anyone with this link can read your calendar.
connections-calendar-busy = Reading your calendar
connections-calendar-broken = This link is not a calendar anymore.
connections-calendar-start = Start the link with https:// or webcal://
connections-calendar-wrong = This link is not a calendar. Google: use the Secret address in iCal format.
connections-calendar-lost = The calendar does not answer. Check the link and your internet connection.

## YouTube Music

connections-music-about = Your own playlists and likes.
connections-music-words = songs account google
connections-music-step1 = Show widgets on the display.
connections-music-step2 = Press Open on display.
connections-music-step3 = Sign in on the display.
connections-music-busy = Waiting for you on the display
connections-music-signed-out = Signed out.
connections-music-not-open = Connects when Music is open.
