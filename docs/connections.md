# Connections

**Preferences › Connections** holds everything that needs an address, a password or a sign-in. Set it up once and every widget, macro button and scene can use it.

| Connection | What it gives you |
| --- | --- |
| [Discord](connections/discord.md) | See who talks in your call, mute, deafen and leave |
| [Twitch](connections/twitch.md) | Who is live, chats and your own stream, in eight widgets |
| [UniFi](connections/unifi.md) | Your network, cameras and who is home, in ten widgets |
| [OBS](connections/obs.md) | Record, stream, change scenes and mute the microphone |
| [Philips Hue](connections/hue.md) | Switch and dim your lights |
| [Home Assistant](connections/home-assistant.md) | The same for lights in Home Assistant, and your whole home: heating, locks, blinds and scenes |
| [YouTube Music](connections/youtube-music.md) | Your own playlists and likes |
| [Calendar](connections/calendar.md) | Your events from Google, Outlook or any iCal link |

## Add one

Passwords and tokens are kept in the password store of your system, not in a file.

1. Choose **Add connection** and pick a service, or search for what it does, such as `lights`.
2. Follow the steps and choose **Connect**. When it fails, Margo says what to change.

| In the list | |
| --- | --- |
| Switch | Pauses a connection. Margo keeps the password and does not contact the service. A calendar widget with a link of its own goes on |
| **Change** | Another address, password or sign-in |
| **Change › Remove** | Forgets everything about it. Widgets stay where they are |

Margo only contacts what you added and what a widget, button or scene uses. When something is not found, Margo tries again five times in about four minutes, and then every five minutes while a widget needs it. Tap **Try again** on the widget or in **Connections** to look at once. A password or key that was refused is not tried again until you enter another one.

You can use Philips Hue or Home Assistant, not both at once.
