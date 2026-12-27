# Twitch

[All connections](../connections.md)

See who is live and read along, or run your own stream without leaving your game.

<img src="../pictures/twitch-stream.png" alt="Your stream with viewers and a graph, your chat, a poll, the next ad and the last raid" width="100%">

<div align="center"><b>When you stream.</b> Viewers, chat, polls, ads and raids, each with buttons for a finger.</div>

<br>

<img src="../pictures/twitch.png" alt="The channels that are live, the chat of one of them and two streamers" width="100%">

<div align="center"><b>When you watch.</b> Who is live, their chat, and your favourite streamers.</div>

## Connect

1. Add **Twitch** in **Connections** and choose **Connect**. A code shows up.
2. Choose **Open Twitch** and sign in on the page of Twitch. Margo never sees your password.
3. Check that the code is the same, then choose **Authorize**.

One sign-in is enough for all eight [Twitch widgets](#widgets). Margo asks for what they do: your chat, clips, markers, polls, predictions, ads, raids, and who follows or subscribes. Polls, predictions and ads need a channel that is an affiliate or partner.

**Remove** signs Margo out at Twitch as well.

> Twitch shows the name **Margo App** when you sign in. If you publish a changed Margo of your own, register an app at [dev.twitch.tv](https://dev.twitch.tv/console/apps) with the client type **Public** and put its **Client ID** into `APP` in `crates/services/twitch/src/lib.rs`. It is not a secret.

## Widgets

| Widget | Use it to |
| --- | --- |
| Live on Twitch | See who of those you follow is live. Swipe up for more, and tap one to open the stream |
| Twitch chat | Read a chat. Send one of your own messages with a tap, or write on the display |
| Twitch streamer | Keep an eye on one channel: live or not, and when the next stream is |
| My Twitch stream | See your viewers over the last hour. Make a clip or a marker |
| What happened on Twitch | See new followers, subscribers, bits and raids |
| Twitch polls | Ask your chat with a poll or a prediction |
| Twitch ads | See when the next ad comes. Move it by five minutes or run it now |
| Twitch raid | Send your viewers to somebody else |

## Good to know

- Choose the channel of a chat or streamer on the right side of the main window. A chat without one is your own.
- Tap the picture or name on top of a chat to change to somebody else who is live.
- Scroll a chat with a finger to read older messages. A button takes you back to the newest.
- Tap a message to see what else its writer said, answer it or open their page on Twitch. In your own chat you can also delete it or give the writer a break of ten minutes. The chat waits meanwhile.
- A chat pauses after 5 minutes out of view, and goes on when you come back. What was written meanwhile is missing. Your own chat keeps going. Choose what each chat does in the main window, under **Out of view**.
- A chat says so when you are in a timeout there, or banned from it.
- The button in the corner of a chat opens your messages. Add your own in the main window. Each chat keeps up to 30.
- Write your own questions for polls in the main window. Each widget keeps up to eight.
- Running ads, ending a poll and saying who was right take two taps. A raid takes a long press, and Twitch then counts down before your viewers leave.
- Small sizes show the most important part, such as the newest message.
