# Settings and privacy

## Where settings live

| System | Folder |
| --- | --- |
| Windows | `%APPDATA%\Margo` |
| macOS | `~/Library/Application Support/Margo` |
| Linux | `~/.config/margo` |

**Preferences** has a button that opens it. A portable copy, with `portable.txt` beside it, uses the folder `data` there. Set the environment variable `MARGO_SETTINGS` to use another folder.

Margo was called Edge Deck before. If you used it then, your settings stay in the `Edge Deck` folder.

## Language

**Preferences › General › Window › Language** has English and Danish. The choice is kept in `language.txt`. Names you gave to screens, profiles and widgets stay as they are. The installer uses the same language when it finds this file, and English otherwise.

## Find a setting

Type in **Search settings** at the top left of **Preferences**, or press `Ctrl + F` there. Part of a name is enough, and so is a related word: `autostart` finds **Start at sign-in**. Each result says which page it is on. Choose one to open that page with the setting marked.

`↑` and `↓` select a result, `Enter` opens it and `Esc` ends the search. Widgets have a search of their own on the **Widgets** page.

## Backup

**Preferences › Backup** saves one file with either of these:

- **Everything**: all profiles with their screens and rules, settings, shortcuts and the places of your media files.
- **Only some screens**: the ones you choose, from any profile. This file is safe to share: your own pictures, videos, notes, lists, timers and links are left out.

**Choose file** shows what is inside a file before anything changes. You then add its profiles, add some of its screens to the profile in use, or replace everything. Adding can be undone until you change something or leave the page. Replacing restarts Margo, hides the widgets, and first makes an automatic copy to go back to. Files from older versions of Margo open as well.

Keep a backup of everything to yourself. It contains file paths, notes, and private links of calendars and feeds. It does not contain passwords, sign-ins, your media files, or what counters and scoreboards show. Buttons that open apps, press shortcuts or join channels have to be set up again.

## Share a screen

Right-click a screen and choose **Export screen**, or choose several under **Preferences › Backup › Only some screens**. File paths, history, calendar links and shortcuts are left out. The names of your profile, your screen and your buttons are in the file.

[Screens from others](getting-started.md#start-from-a-screen-that-somebody-else-made) are such files. Margo throws away what does not belong in one, such as addresses, before it shows a screen.

## What goes online

Margo has no account, no tracking and no server of its own. It talks only to what you use:

| Feature | Talks to |
| --- | --- |
| Weather, air, place search | Open-Meteo |
| Rain ahead | Open-Meteo, and MET Norway in the Nordics |
| Power price | One of Energinet, Hva koster strømmen, Elpriset just nu, Octopus Energy and Energy-Charts, depending on the country. Open-Meteo for the time zone of your place, and Frankfurter where the currency is not the euro. No price service once you type your own prices |
| Is it me or them? | Your router, your provider, and Cloudflare at 1.1.1.1 or the server you typed. They get a `ping` every two seconds, only while the widget is in view |
| YouTube Music | YouTube, Google sign-in |
| Lyrics | LRCLIB, YouTube Music |
| Stock, Crypto, Exchange rate | Yahoo Finance, Coinbase, Frankfurter |
| Developer widgets | GitHub, npm |
| RSS, Calendar events | The links you enter |
| Your own widget | The address you enter, only while the widget is in view |
| Hue, Home Assistant, OBS | Devices in your network, once you added them. Hue asks Philips once where the bridge is |
| Discord | The Discord app on your computer, and Discord for pictures, once you added it |
| Twitch | Twitch, once you added it |
| UniFi | The console in your network, once you added it. When nothing comes in from the internet, Margo checks whether `www.ui.com` can be reached |
| Screens from others | GitHub, when you open that page |
| Updates, once a day | GitHub. Turn it off in **Preferences › Updates** |

## What stays on your computer

- Songs you played, in `music-stats.json`. If you are signed in, plays are also added to your YouTube history. You can turn that off under **Account**.
- Game sessions, in `game-history.json`.
- The services you added under **Connections**, with their addresses, in `links.json`. Passwords and tokens are in the password store of your system. **Remove** erases both.
- For the UniFi widgets, in the same file: the addresses of devices you know, the names you gave to people and ports, who is home and since when, which devices are blocked for a while, and what Margo should tell you.
- What coding agents do and ask. It stays in memory and is never kept or sent anywhere. They reach Margo through the file `.margo/agents.sock` in your home folder, which other people on this computer cannot open.
- Messages of other programs, once you turned that widget on. Margo reads them from the notifications of Windows, only while the widget is in view. They stay in memory, are never written to a file or the log, and are never sent anywhere. Margo forgets them when you turn the widget off or remove it, and when it closes. Pictures of the editor show made-up ones.
- How long each program was in front and when, once you turned on the widget **Your day**, in `day.json`: its name and the times, and never titles of windows, addresses or names of files. Margo erases days that are older than you chose, 7 days at first, also while the widget is off. **Erase all times** in its settings erases every day at once. The times are never in the log, a backup, an exported screen or the automatic copies, and are never sent anywhere. Pictures of the editor show made-up ones.
- What you chose for the power price, and the reminders you set there, in `power.json`.
- The server you typed for “Is it me or them?”, in `lag.json`. What was measured stays in memory.
- What you made with “Your own widget”, with its address, beside your screens. Its keys are in the password store of your system. What came back stays in memory.
- What you chose for races, in `race.json`. The race itself stays in memory. While the racing widget is in view, Margo listens to one port. Only programs on this computer can reach it, unless you say that the game runs on something else.
- Your Google sign-in, in `music-login` and the password store of your system. **Sign out** erases it.

Never share `music-login`.

## Log and copies

**Preferences › Log** shows recent events and errors, and when they happened. The two log files together use at most
2 MB. Margo removes private details such as names, paths, links and accounts. **Report a problem**
opens a GitHub form after you press its button. Review the copied text and the form before you
submit the issue yourself.

Before an update, and before you replace everything, Margo copies settings into
`backups/`. It keeps the newest two of these copies and a copy from before switching to Nightly.
**Preferences › Backup › Automatic copies** restores them.
They hold neither your Google sign-in nor the history of music, games and programs, nor the log.
