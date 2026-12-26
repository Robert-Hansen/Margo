# Connections

**Preferences › Connections** holds everything that needs an address, a password or a sign-in. Set it up once and every widget, macro button and scene can use it.

Passwords and tokens are kept in the password store of your system, not in a file.

1. Choose **Add connection** and pick a service, or search for what it does, such as `lights`.
2. Follow the steps and choose **Connect**. When it fails, Margo says what to change.

| In the list | |
| --- | --- |
| Switch | Pauses a connection. Margo keeps the password and does not contact the service. A calendar widget with a link of its own goes on |
| **Change** | Another address, password or sign-in |
| **Change › Remove** | Forgets everything about it. Widgets stay where they are |

Margo only contacts what you added and what a widget, button or scene uses. When something is not found, Margo tries again five times in about four minutes and then stops. Tap **Try again** on the widget or in **Connections** when it is back.

You can use Philips Hue or Home Assistant, not both at once. Discord connects through the display, so your widgets have to be shown there.

## Discord

1. Start Discord on the same computer.
2. Add **Discord** in **Connections** and choose **Connect**.
3. Choose **Authorize** in Discord.

| In a call | Outside a call |
| --- | --- |
| See who is there and who talks | Join a favourite voice channel with one tap |
| Mute, deafen and leave | Tap the top line to browse servers and add favourites |
| Tap a person to change their volume for you | |

Two extras are in the widget's settings: lower the music while someone talks, and show message pop-ups. Pop-ups need one more permission in Discord.

> Discord only allows this for people its app owner has invited, until Discord has approved the app.

## Twitch

1. Add **Twitch** in **Connections** and choose **Connect**. A code shows up.
2. Choose **Open Twitch** and sign in on the page of Twitch. Margo never sees your password.
3. Check that the code is the same, then choose **Authorize**.

One sign-in is enough for all eight [Twitch widgets](widgets.md#twitch). Margo asks for what they do: your chat, clips, markers, polls, predictions, ads, raids, and who follows or subscribes. Polls, predictions and ads need a channel that is an affiliate or partner.

**Remove** signs Margo out at Twitch as well.

> Twitch shows the name **Margo App** when you sign in. If you publish a changed Margo of your own, register an app at [dev.twitch.tv](https://dev.twitch.tv/console/apps) with the client type **Public** and put its **Client ID** into `APP` in `crates/services/twitch/src/lib.rs`. It is not a secret.

## OBS

1. In OBS 28 or later open **Tools › WebSocket Server Settings**.
2. Turn the server on and choose **Show Connect Info**.
3. Copy the password to Margo and choose **Connect**.

**OBS control** records, streams, changes scenes and mutes the microphone.

## Lights

**Philips Hue:** choose **Connect**, then press the round button on the bridge.

**Home Assistant:** enter its address and a long-lived access token from your profile page there.

Tap a light to switch it. Drag to dim it.

## YouTube Music

Sign in with Google to see your own playlists and likes. Music plays without it too.

## Calendar

**Calendar events** reads any iCal link.

| Calendar | Where to find the link |
| --- | --- |
| Google | **Settings › your calendar › Secret address in iCal format** |
| Outlook | **Settings › Shared calendars › Publish a calendar › ICS** |

Anyone with this link can read your calendar. Margo leaves it out when you export a screen.
