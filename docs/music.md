# Music

<img src="pictures/music.gif" alt="A song is chosen and its lyrics open" width="100%">

## YouTube Music

Add the **YouTube Music** widget. Choose **Player** in its settings to have cover and buttons on the screen itself.

You can search and play as a guest. **Sign in** adds your playlists, Liked Music and ratings.

| Do this | To |
| --- | --- |
| Tap the song in the bottom bar | Switch between browsing and Now Playing |
| Swipe the bar up or down | The same |
| Tap **⋯**, or hold or right-click a song | Queue it, start a radio, rate it, add it to a playlist |
| Pull **=** beside a song that comes next | Move it in the queue |
| Swipe a song that comes next to the left | Take it out of the queue. **Undo** brings it back within eight seconds |
| Swipe the shelves and moods sideways | See more of them |
| Tap **Previous** | Start the song again, or go to the one before within three seconds |
| Tap the moon | Set a sleep timer, or see when the music stops |
| Tap the heart | Like the song in your account |
| **Widgets** | Go back to your screen while the music plays |

### Search

Results come while you type. **All** shows the best result large, and the other buttons show one kind only. A song from the results plays with similar songs after it.

The page of an artist has **Shuffle** and **Radio** beside the top songs and albums.

### Now Playing

- A song without lyrics shows similar songs instead. Tap **+** to queue one, or the song to play it.
- After a minute without a touch, cover, title, lyrics and clock become large and the buttons go away. The first touch brings them back and does nothing else. You can turn this off under **Settings › Appearance**.

### Wide screens

On a low and wide screen, such as 2560 × 720, the keyboard stands beside the results, with suggested words right above the keys. **123** has numbers and signs. Now Playing shows cover, lyrics and queue at once. The places on the left are signs only. The first button above the page shows their names.

### Shuffle, repeat and radio

- **Shuffle** mixes the queue and keeps the current song. Turn it off to get the old order back.
- **Repeat** goes through off, queue and one song.
- When the queue ends, similar songs follow. You can turn that off under **Playback**.

### Sound

**Settings › Sound** has crossfade, a 10-band equalizer, volume levelling and a switch that skips silence.

<img src="pictures/equalizer.png" alt="The equalizer" width="100%">

### If songs do not play

YouTube sometimes asks to confirm that you are not a bot. The usual cause is a VPN. Exclude `margo.exe` in its split tunneling and restart Margo.

> YouTube has no official way for apps like this one, and playing outside YouTube's own apps may go against its terms. Age-restricted songs and the higher bitrate of Premium are not supported.

## Lyrics

<img src="pictures/music-widget.gif" alt="The music and lyrics widgets while the next song starts" width="100%">

The **Lyrics** widget shows the current line in large letters, with the lines around it. Lines come from [LRCLIB](https://lrclib.net) or from YouTube Music.

## Your own files

Margo can also play a folder of music. On Windows, macOS or Linux, start it like this:

```sh
margo --music-folder "D:\Music"
```

- It reads WAV, FLAC, MP3, OGG and M4A in that folder, without subfolders.
- Name files `Artist - Title.flac`.
- Put `Artist - Title.lrc` beside a song for lyrics.

A normal start goes back to YouTube Music.

## Other players

**Now Playing** and **Media keys** control whatever plays on the computer, such as Spotify or a browser. Linux needs `playerctl` for this.

The [music player notes](../crates/player/README.md) explain how it works inside.
