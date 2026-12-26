# Music player

`margo-player` is the program that plays music for Margo. It has no window and runs only while it is needed. As a program of its own it cannot slow down or stop the widgets. It also keeps the connections to Discord, OBS and lights, for the same reason.

| Folder | What |
| --- | --- |
| `program` | The start, and playing a folder of your own files |
| `engine` | Sound: loudness, equalizer, fades and the spectrum |
| `transport` | Loading a song of YouTube Music while it plays |
| `youtube` | Songs, search, lyrics and sign-in of YouTube Music |
| `discord` | What Discord shows about the music, and its calls |
| `links` | OBS and lights |

`bash scripts/bundle.sh` in the main folder builds it together with the app. The two programs belong in one folder.

## YouTube Music

How a song plays:

1. `youtube/src/api.rs` asks YouTube for the song as one of the profiles in `PROFILES`. These return complete, plain AAC files. The first covers nearly everything and the second covers songs made for kids. The account session is never sent with this request.
2. `transport` downloads the file in 512 KB ranges into memory, retries dropped connections from the missing byte, and names the reason if YouTube refuses. It reads the file's own index, so a song of any length starts or seeks at the part it needs. Up to 48 MB is loaded ahead, and what was heard is forgotten once a long mix needs the room. YouTube stops direct files after 1 MiB for some guest sessions. The engine checks for that first and then plays the segmented (HLS) version from the same reply.
3. Symphonia decodes it through rodio. `engine/src/shape.rs` applies volume levelling, the 10-band equalizer (`engine/src/equalizer.rs`) and fades, leaves out silence and feeds the spectrum. The app names the next song shortly before the end (`prepare`). It is loaded early, so it follows without a gap or blends in when crossfade is on.

When YouTube asks to confirm that nobody is a bot, the engine stops and says so. The usual cause is a VPN, whose addresses many people share. Exclude `margo.exe` in the VPN's split tunneling, which covers the engine too, and restart Margo.

The profile definitions follow the client table in [yt-dlp](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/youtube/_base.py), which is public domain. YouTube changes these without notice. If every song starts failing, compare that table first. The service is unofficial and playing music outside YouTube's own apps may go against its terms.

`youtube/src/shelves.rs` reads every page type. `youtube/src/resume.rs` keeps the queue in `deck-online-session.json`, tied to one account and channel. Lyrics come from LRCLIB when sync is on and from YouTube Music otherwise. Sign-in opens a window with a new browser profile in `music-login`, and the session is kept in the system credential store. Google replaces parts of a login within the hour. When a reply says `logged_in: 0`, a hidden window visits YouTube Music with that profile, Google's own pages renew the login, and the request is repeated. Signing out erases the profile. It holds a Google login, so never share or commit `music-login`. The MIT licensed [ytmusic-api crate](https://docs.rs/ytmusic-api/0.2.1/) signs account requests and handles ratings. After 30 seconds, or half of a short song, the app sends `history` and the play is added to the account's YouTube history, unless that is turned off under Account.

Discord status (`discord/src/status.rs`) goes through Discord's local connection and shows under the application registered as `APP_ID` in `crates/services/player/src/ytm/discord.rs`. Its name and icon are managed at discord.com/developers/applications.

`margo-player --discord <application id>` serves the Discord call widget as a separate process (`discord/src/call.rs`). It uses Discord's local connection after the user approves it in Discord, reports the call, the people in it and who is talking, and changes mute, deafen and the voice channel. The approval is kept in the system credential store under `Margo - Discord` and needs no client secret, but the application must be marked as a public client. Discord allows this only for the application's owner and its invited testers unless Discord approves the application.

Not supported: age-restricted songs and the higher bitrate of YouTube Music Premium. Both need the signed-in web player.

To test the app and the player together over the network, set `MARGO_PLAYER` to the built program and run `cargo t player_live -- --ignored`.

## Try it locally

Quit the running Margo instance from the tray. From the project root run this with your music folder.

```sh
bash scripts/local-music.sh "D:/Music"
```

Open the existing music widget. The sidebar says Local. The folder is scanned at the top level and Home refreshes it. Use filenames such as `Artist - Title.flac` and an optional matching `Artist - Title.lrc` for timestamped lyrics. The catalog recognizes WAV, FLAC, MP3, OGG and M4A extensions. Actual playback depends on the codec. The first device test covers PCM WAV.

Or start `margo --music-folder <directory>` yourself. A normal launch returns to YouTube Music. Local mode uses `deck-audio-session.json` and `deck-audio-preferences.json` in the working directory. They keep their first names, so that nobody loses settings. These contain local paths and listening history. Keep them out of source control. The rest of the app still uses your usual Margo configuration.

## Architecture and tests

The app owns queue order, shuffle, repeat and rendering. The worker accepts one JSON message per line on stdin and returns JSON events on stdout. Search responses carry the request ID. Playback events carry the play generation and lyrics also carry the request token. The catalog maps issued IDs to files. The player decodes a stream and reports its playback position. No Google account, Discord presence, network provider or browser is involved in local mode.

`cargo test -p margo-player` checks the messages without a network. With `-- --include-ignored` it also plays silence on the default output.
