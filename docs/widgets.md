# Widgets

Search under **Add a widget**, below the screen, or pick a group. **All widgets** opens the whole library. The tags on top, such as **UniFi** or **Smart home**, narrow it: choose several to see only what has all of them. A widget that you choose shows its own tags, and pressing one shows everything like it. Every widget has a few sizes, and most have settings on the right side of the main window.

<img src="pictures/library.png" alt="The widget library" width="100%">

- [System and sensors](#system-and-sensors)
- [Task manager](#task-manager)
- [Charts](#charts)
- [Audio and media](#audio-and-media)
- [Twitch](#twitch)
- [UniFi](#unifi)
- [Controls](#controls)
- [Time and productivity](#time-and-productivity)
- [Weather and air](#weather-and-air)
- [Online data](#online-data)
- [Games and fitness](#games-and-fitness)

## System and sensors

| Widget | Shows |
| --- | --- |
| Processor, Memory, Resources, Activity | Load now and over the last minute |
| Sensors, Sensor list | One to four values you choose, as gauges or numbers |
| CPU threads, Top threads | Load of each thread |
| Drive space, Drive comparison | Free and used space |
| Network speed, Network traffic | Download and upload |
| Battery, Device batteries | This computer, and Bluetooth devices or controllers |
| Uptime, System | How long the computer has been on |

You can give every sensor a name of your own, for example "Graphics card" in place of "Temperature".

Which sensors exist depends on your hardware. [Platforms](platforms.md#sensors) explains it.

## Task manager

<img src="pictures/tasks.gif" alt="A finger opens an app in the list of open apps, goes back and sorts the list" width="100%">

| Widget | Use it to |
| --- | --- |
| Open apps | See every open app. Touch a column to sort, an app for more |
| App details | Follow one app, bring it to the front, slow it down or close it |
| Who uses what | See how apps share the processor, graphics card, memory and disk |
| Memory blocks | Compare apps by size. Warmer means more processor |
| Busiest app | See what is using the most right now |
| One app | Keep an eye on a single app |
| Not responding | Hear about an app that hangs, then wait or close it |
| App icons | Bring an app to the front |

**Good to know**

- Apps show their own icon, the same one as in your taskbar.
- Hold the button to close an app. Margo asks the app to close first. It only ends apps that do not respond or have no window.
- Margo looks every two seconds, and only while one of these widgets is on the open screen.
- Network use is for the whole computer, not for each app.
- The ready-made **Task manager** screen has five of these widgets on it.

## Charts

<img src="pictures/charts.gif" alt="Load as bars, memory as blocks for each app, the busiest threads and download speed" width="100%">

Resource trends, Load timeline, Load range, Load histogram, Load correlation, Thread spread, Memory split, Traffic split, Speed peaks, Thermal ranking, GPU heat and Mixer levels.

**Custom chart** takes the sensors you choose and shows them as lines, bars, a heatmap and more.

## Audio and media

| Widget | Use it to |
| --- | --- |
| Audio mixer | Set the volume of speakers, microphone and every app |
| Volume, Mute, Switch audio | Do one of these with a tap |
| YouTube Music | Browse and play, see [Music](music.md) |
| Lyrics | Read the line that is sung now |
| Now Playing, Media keys | Control any player on the computer |
| Image / Video, Slideshow | Show your own files |
| Discord call | See and control a call, see [Connections](connections.md#discord) |

### Video

- **Fit** shows the whole picture, **Fill** fills the frame. Use **Reposition** to choose the part you see.
- Pause and drag the timeline, then choose **Set start** and **Set end** to play only a part.
- **Recent** opens files you used before. Clearing it leaves the files on your disk.

## Twitch

<img src="pictures/twitch-stream.png" alt="Your stream with viewers and a graph, your chat, a poll, the next ad and the last raid" width="100%">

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

[Connect Twitch](connections.md#twitch) once for all of them.

**Good to know**

- Choose the channel of a chat or streamer on the right side of the main window. A chat without one is your own.
- Tap the picture or name on top of a chat to change to somebody else who is live.
- Scroll a chat with a finger to read older messages. A button takes you back to the newest.
- Tap a message to see what else its writer said, answer it or open their page on Twitch. In your own chat you can also delete it or give the writer a break of ten minutes. The chat waits meanwhile.
- A chat says so when you are in a timeout there, or banned from it.
- The button in the corner of a chat opens your messages. Add your own in the main window. Each chat keeps up to 30.
- Write your own questions for polls in the main window. Each widget keeps up to eight.
- Running ads, ending a poll and saying who was right take two taps. A raid takes a long press, and Twitch then counts down before your viewers leave.
- Small sizes show the most important part, such as the newest message.

## UniFi

<img src="pictures/unifi.png" alt="The speed of the internet, the devices in the network, the equipment, a new device, a picture for guests to scan and the ports of a switch" width="100%">

| Widget | Use it to |
| --- | --- |
| Home internet | See how fast it is now and over the last hour. Touch the graph for a moment, or **connected** for everything in your network |
| Network equipment | See what is offline. Open a device to see its load and restart it |
| Devices | See everything in your network, the fastest first: which WiFi or cable, for how long, and its last hour. Block a device or disconnect it |
| New on your network | Hear about devices that you do not know yet |
| Guest WiFi | Let guests scan a picture to join, and give them a code |
| Switch ports | See what is connected and how fast. Turn the power of a port off and on |
| Doorbell | See who is at the door, and who rang before |
| Cameras | See up to four cameras. Touch one to see it large |
| Who is home | See who is there, by their phones |
| Doors and rooms | See open doors, temperatures and water |

<img src="pictures/unifi-home.png" alt="The front door with the last rings, four cameras, who is home, and doors and rooms" width="100%">

[Connect UniFi](connections.md#unifi) once for all of them. The first six read UniFi Network, and so does **Who is home**. The doorbell, cameras, doors and rooms read UniFi Protect.

**Good to know**

- Restarting a device and turning off the power of a port take a long press, because others lose their connection for a moment.
- Margo can tell you when a device is back, when somebody comes home or leaves, when a door stays open for ten minutes, or when a room gets too cold. Open it and touch the button at the bottom. A card then shows on any screen.
- When somebody rings, or a sensor finds water, a card shows on your other screens as well. This needs the widget on one of them.
- UniFi does not tell who lives with you. Choose their phones on the right side of the main window, and give them a name. A phone counts as away two to three minutes after it left the WiFi.
- A port shows the name of what UniFi finds on it. A computer with virtual machines, such as Proxmox, lists all of them, with itself on top. A name that you write in the main window comes first.
- **Devices** blocks something for an hour, until six the next morning, or always. Margo allows it again when the time is over, or at its next start. The computer with Margo cannot be blocked there.
- UniFi counts traffic about every 20 seconds, so speeds are the average of that time. The speed of a device includes traffic inside your home, such as from a server to your computer. **Home internet** only counts what goes in and out.
- A device that you disconnect may come back by itself. Only blocking keeps it out.
- Speeds, blocking and the names on ports use a part of UniFi that is not published. An update of UniFi may change it. **Devices** then lists everything without them, and a phone counts as away after five minutes.
- Everybody who sees the display can join the WiFi that **Guest WiFi** shows. Codes need a guest WiFi with a hotspot page that asks for them.
- The pictures of cameras change every three seconds. There is no sound.
- **Doorbell** lists who rang since Margo started. UniFi does not tell about earlier rings.

## Controls

<img src="pictures/controls.gif" alt="A keyboard, a touchpad, a folder with shortcuts and media controls" width="100%">

| Widget | Use it to |
| --- | --- |
| Macro button | Do up to twelve things with one tap, see [Automation](automation.md#macro-buttons) |
| Folder | Group up to 24 apps, shortcuts and actions |
| Launch, Screen jump | Open an app or another screen |
| Touchpad, Keyboard | Move the pointer and type with the display |
| Notifications | Open the notifications of your system |
| OBS control, Smart lights | See [Connections](connections.md) |

## Time and productivity

<img src="pictures/time.gif" alt="A focus timer, the time until midnight, a binary clock, progress of the day, a deadline and a calendar" width="100%">

- **Clocks:** Clock, Clock face, World clock, Binary clock, Daylight
- **Dates:** Calendar, Calendar events, Week strip, Countdown, Deadline, Progress
- **Timers:** Focus timer, Timers & alarms, Chronograph
- **Notes:** Checklist, Quick note, Clipboard history

**Timers & alarms** holds up to eight. One that rings covers the open screen until you tap **Stop**, or for two minutes. Margo has to be running. It cannot wake a sleeping computer, but tells you afterwards what you missed.

**Clipboard history** is off until you turn it on. It keeps the last 20 texts in memory only and skips what password managers mark as private.

## Weather and air

Weather, Temperature, Wind, Air quality and Daylight. Set your place in the settings of any of them.

## Online data

<img src="pictures/online.gif" alt="A stock, a cryptocurrency, an exchange rate, news, a repository and downloads on a departure board" width="100%">

| Widget | Source |
| --- | --- |
| Stock | Yahoo Finance, may be delayed |
| Crypto | Coinbase |
| Exchange rate | Frankfurter, once a day |
| RSS reader | Any RSS or Atom feed |
| Repository, CI status, Releases, Pull requests | Public projects on GitHub |
| npm downloads | npm |

## Games and fitness

<img src="pictures/game-night.gif" alt="A finger gives a point, flips a coin and rolls two dice" width="100%">

Game stats, Rest timer, Water tracker, Tap tempo, Counter, Scoreboard, Dice and Decision coin.

Dice, the coin and the water tracker have four styles each, in the menu of the widget:

| Widget | Styles |
| --- | --- |
| Dice | Engraved numbers, pips, glass, or a pair with its total. All but pips roll from D4 to D20 |
| Decision coin | Sun and moon, two metals, the last ten flips, or the whole tile turns over |
| Water tracker | A glass for each, a drop, the whole tile fills up, or one large glass |

<img src="pictures/drinks.gif" alt="A finger adds soda and wine until they answer with Burp and Cheers, then a glass of water" width="100%">

The water tracker can count soda or wine instead. Soda fizzes, and wine comes in its own glass. Reach the goal, or go past it, and see what they say. **Color** in its menu gives any drink another colour.

They move as in real life: dice bounce and lose their spin, a coin rattles until it lies flat, and drinks splash and swing. **Static** turns this off.

**Game stats** shows frames per second and the slowest one percent of the game in front.

- It uses reports from Windows, or from the X server on Linux. Nothing is added to the game. macOS has no such reports, so it shows load and heat only.
- On Windows, games that use only Vulkan, OpenGL or DirectX 9 may show no value.
- On Windows your account needs administrator rights or the group **Performance Log Users**.
- After a full-screen game you can look back at the last 40 sessions.
