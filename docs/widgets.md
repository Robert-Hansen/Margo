# Widgets

Search under **Add a widget**, below the screen, or pick a group. **All widgets** opens the whole library. The tags on top, such as **UniFi** or **Smart home**, narrow it: choose several to see only what has all of them. A widget that you choose shows its own tags, and pressing one shows everything like it. Every widget has a few sizes, and most have settings on the right side of the main window.

<img src="pictures/library.png" alt="The widget library" width="100%">

- [System and sensors](#system-and-sensors)
- [Task manager](#task-manager)
- [Is it me or them?](#is-it-me-or-them)
- [Charts](#charts)
- [Audio and media](#audio-and-media)
- [Twitch](#twitch)
- [UniFi](#unifi)
- [Controls](#controls)
- [Time and productivity](#time-and-productivity)
- [Your day](#your-day)
- [Weather and air](#weather-and-air)
- [Power price](#power-price)
- [Online data](#online-data)
- [Messages](#messages)
- [Coding agents](#coding-agents)
- [Racing](#racing)
- [Your own widget](#your-own-widget)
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

## Is it me or them?

<img src="pictures/lag.png" alt="It is them: the way from the computer over the router and the provider to a game server, which is red and takes 150 milliseconds" width="100%">

A game lags or a call stutters. This says where: at home, at your provider or VPN, or at the other end. It says since when, and **Last hour** shows each minute. Smaller sizes leave out the way and only say it.

- It measures the way to the internet as a whole. Type the address of a game server or a website in its settings to measure that one.
- Choose there from how many milliseconds on it is slow. Fast games feel it from about 60, calls from about 150.
- With a VPN it shows the VPN in the place of the provider, because the VPN hides the provider.
- Some servers never answer a `ping`, though they work. The widget says so and does not blame them.
- It measures only while you can see it, so the last hour has gaps where you could not. The first answer takes about ten seconds.
- It cannot find the server of a game by itself. Many games show the address, or their website lists it.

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
| Discord call | See and control a call, see [Discord](connections/discord.md) |

### Video

- **Fit** shows the whole picture, **Fill** fills the frame. Use **Reposition** to choose the part you see.
- Pause and drag the timeline, then choose **Set start** and **Set end** to play only a part.
- **Recent** opens files you used before. Clearing it leaves the files on your disk.

## Twitch

<img src="pictures/twitch-stream.png" alt="Your stream with viewers and a graph, your chat, a poll, the next ad and the last raid" width="100%">

**Live on Twitch**, **Twitch chat**, **Twitch streamer**, **My Twitch stream**, **What happened on Twitch**, **Twitch polls**, **Twitch ads** and **Twitch raid**.

[What each one does, and how to connect](connections/twitch.md)

## UniFi

<img src="pictures/unifi.png" alt="The speed of the internet, the devices in the network, the equipment, a new device, a picture for guests to scan and the ports of a switch" width="100%">

**Home internet**, **Network equipment**, **Devices**, **New on your network**, **Guest WiFi**, **Switch ports**, **Doorbell**, **Cameras**, **Who is home** and **Doors and rooms**.

[What each one does, and how to connect](connections/unifi.md)

## Controls

<img src="pictures/controls.gif" alt="A keyboard, a touchpad, a folder with shortcuts and media controls" width="100%">

| Widget | Use it to |
| --- | --- |
| Macro button | Do up to twelve things with one tap, see [Automation](automation.md#macro-buttons) |
| Folder | Group up to 24 apps, shortcuts and actions |
| Launch, Screen jump | Open an app or another screen |
| Touchpad, Keyboard | Move the pointer and type with the display |
| Notifications | Open the notifications of your system. [Messages](#messages) shows them on the display |
| OBS control | Record, stream and change scenes, see [OBS](connections/obs.md) |
| Smart lights | Switch and dim, see [Philips Hue](connections/hue.md) or [Home Assistant](connections/home-assistant.md) |
| Whole home | Heating, locks, blinds, switches, sensors and scenes, see [Home Assistant](connections/home-assistant.md) |

## Time and productivity

<img src="pictures/time.gif" alt="A focus timer, the time until midnight, a binary clock, progress of the day, a deadline and a calendar" width="100%">

- **Clocks:** Clock, Clock face, World clock, Binary clock, Daylight
- **Dates:** Calendar, Calendar events, Week strip, Countdown, Deadline, Progress
- **Timers:** Focus timer, Timers & alarms, Chronograph
- **Notes:** Checklist, Quick note, Clipboard history
- **Programs:** [Your day](#your-day)

**Timers & alarms** holds up to eight. One that rings covers the open screen until you tap **Stop**, or for two minutes. So do the focus and rest timers. Margo has to be running. It cannot wake a sleeping computer, but tells you afterwards what you missed.

**Clipboard history** is off until you turn it on. It keeps the last 20 texts in memory only and skips what password managers mark as private.

**Calendar events** opens an appointment when you touch it, with **Join** if it has a link to a meeting. If the calendar does not answer, the last appointments stay and the widget says how old they are. Touch that line to ask again.

## Your day

<img src="pictures/your-day.png" alt="Four programs with their time today, and the day by hour as blocks in the colours of the programs" width="100%">

How long each program was in front today, and when. Touch a program to light up only its blocks, and to see how long it was in front the day before. Touch it again to see all of them. The arrows lead to earlier days. After two minutes the widget shows the whole of today again. Smaller sizes show the list first and open a program in its place.

It is off until you turn it on. Margo then keeps the name of the program in front and when that was, never the title of its window, an address or the name of a file. [What stays on your computer](settings-and-privacy.md#what-stays-on-your-computer) says more.

| Setting | What it does | At first |
| --- | --- | --- |
| Away after | So long without a key or touch, nobody is there. The time since the last key then does not count | 5 minutes |
| Keep times for | Older days are erased, also while the widget is turned off | 7 days |
| Leave out programs | They are not counted, and the time they have is erased | None |
| Erase all times | Erases every day | |

**Good to know**

- It counts while the widget is on any screen of the profile in use, also when another screen is shown or another widget stands in front of it in the same place. Otherwise the day would have holes. Margo looks at the front window once a second, together with the clock, and writes to the disk every five minutes at most. When no widget is turned on, it does not look at all.
- A locked or sleeping computer does not count, and neither does the empty desktop.
- Controllers do not count as keys or touch. Choose a longer time under **Away after** if you play with one or watch films. With **Never**, only locking and sleep stop it.
- While you only read or watch, the last minutes appear once you touch something again.
- Each minute on the right belongs to the program that had most of it. The times on the left are exact. Programs with less than a minute are not in the list.
- A break is at least as long as **Away after**, or five minutes with **Never**.
- The eight programs with the most time have a colour of their own, the others are grey.
- A program appears under **Leave out programs** once it was counted.
- Screens and profiles that come from a file always have it turned off, also those from your own backup.
- The load of the graphics card and pictures a second are not shown. Reading them all day would keep the computer busy for this widget alone. [Game stats](#games-and-fitness) shows them for the game in front.

## Weather and air

Weather, Temperature, Wind, Air quality and Daylight. Set your place in the settings of any of them.

<img src="pictures/rain.png" alt="Dry for 25 minutes, a graph of the rain in the next two hours, and the hours after" width="100%">

**Rain ahead** says for how long it stays dry, or how long the rain lasts, with a graph of the next two hours and the hours after. Smaller sizes leave out the hours first, then the graph. **Tell me before it rains** shows a card ten minutes before, or five if the rain is closer than that. Touch it again to take it back. Margo has to be running, but the reminder is still there after a restart. The forecast comes from MET Norway in the Nordics and from Open-Meteo everywhere else.

## Power price

<img src="pictures/power.png" alt="The price of power now, bars for the hours until midnight tomorrow, and the best time to start the dishwasher" width="100%">

What power costs now, what comes next, and when to start the dishwasher, the washing machine or the car so that it costs least. **Remind me** shows a card at that time. Touch it again to take it back. Margo has to be running, but the reminder is still there after a restart. Smaller sizes leave out the hours first, then what to start.

Your place decides the prices, the currency and the clock. Prices come by themselves in 30 countries:

| Country | Prices from |
| --- | --- |
| Denmark | Energinet |
| Norway, Sweden | Hva koster strømmen, Elpriset just nu |
| Great Britain | Octopus Agile, with tax and transport. If you have another tariff, type your own prices |
| Austria, Belgium, Bulgaria, Croatia, Czechia, Estonia, Finland, France, Germany, Greece, Hungary, Ireland, Italy, Latvia, Lithuania, Luxembourg, Montenegro, the Netherlands, Northern Ireland, Poland, Portugal, Romania, Serbia, Slovakia, Slovenia, Spain, Switzerland | Energy-Charts |

**It does not work by itself anywhere else**, as Margo knows no free source of what homes pay there. The widget says so. Choose **My own prices** in its settings, and type your price and when it is cheaper, such as at night.

Except in Great Britain these are market prices, so tax and transport are missing. Type both in the settings and the widget adds them. It always says what is in the price. Tomorrow is usually known from the early afternoon.

You can also change how long each of the three runs and how much it uses, and choose an area by hand.

If the prices do not come, the widget says so and tries again by itself. Touch it to try at once.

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

Touch a widget for the next headline or value. The arrow in the corner opens the page of a headline, a release or a pull request in your browser. If a source does not answer, the last value stays with its time, and a touch asks again.

Margo only asks for what is in view, and asks less often while a source does not answer. Widgets with the same source share one answer.

## Messages

<img src="pictures/messages.png" alt="Three messages in a list, and one of them large with buttons to open its program, take it away or have an hour of quiet" width="100%">

What other programs tell you, such as a chat or your mail, large enough to read from afar. Touch a message in the list to see all of it. **Open** brings up its program, and **Done** takes it off the list and out of the notifications of Windows. Smaller sizes show the list first and open a message in its place.

The newest message comes up by itself. **Quiet for 1 hour** stops that: new ones only join the list, until the hour is over or you touch **Tell me again**. It changes nothing in Windows, where **Do not disturb** decides about sounds and banners.

It works on Windows only, and is off until you turn it on. Windows has no question of its own for this, so Margo asks you.

**Good to know**

- It shows what stands in the notification center. A program that sends no notifications to Windows, or whose notifications you turned off, does not appear.
- A message shows up within a few seconds. Margo only looks while the widget is in view.
- What was there before you turned it on is in the list, but does not count as new. The list holds the last 30.
- Anybody who can see the display can read your messages. Put the widget on a screen of its own if others look at it too.
- Screens and profiles that come from a file always have it turned off, also those from your own backup.
- To forbid it for all programs, use **Settings › Privacy & security › Notifications** in Windows.

## Coding agents

<img src="pictures/agents.png" alt="Three coding agents. One asks whether it may run a command, with buttons to allow and deny it" width="100%">

See what Claude Code and Codex do on this computer, and answer them without going to the terminal. Touch an agent to see its last steps. When one asks for permission, the widget shows all of the command or change, with **Allow** and **Deny**. With a subscription to Claude it can also show how much of your plan is left.

Turn on each program in the settings of the widget. Margo then adds its own commands to the settings of that program, and takes them out again when you turn it off. Agents that are already running need a restart. Codex runs new commands only after you trust them: type `/hooks` there.

**Good to know**

- While the widget is on another screen, questions come up on [the card at the side](automation.md#when-something-needs-you). Turn that off in **Preferences › Displays**, and the terminal asks then. It also asks whenever Margo is closed.
- What is too long to read on the display goes back to the terminal with one touch. Questions that need words are always asked there.
- A request that needs more room can be allowed once you scrolled to its end. You can deny it at any time.
- Letters that cannot be seen are shown as numbers, so a command cannot look like another one.
- If Claude Code already has a status line of yours, Margo leaves it alone and does not show how much is left.

## Racing

<img src="pictures/race.png" alt="Lap 7 of 15, 0.284 seconds faster than the best lap, fourth gear at 187 kilometres an hour, and a front right tyre that is too hot" width="100%">

Shows how far you are ahead of or behind your best lap at every place of the track, with gear, speed, revs, tyres, fuel and position. Touch the tyres to see how much of them is left and for how many laps they are good.

**F1 25** is the only game so far, with or without its 2026 Season Pack. Open the options of the game, then its settings and the telemetry settings at the bottom. Turn on UDP telemetry with the address `127.0.0.1` and the port `20777`.

- The comparison starts after one whole lap that counts, seen from line to line. When the best lap was driven while the widget was out of view, it says which lap it compares with instead.
- The fuel is an estimate from what you used since the start, so it takes half a lap.
- Choose in its settings from which heat on a tyre is too hot. The best heat depends on the tyres.
- If the game runs on a console or another computer, choose that in its settings and type the address of this computer into the game.
- Only one program can use a port. If another one already does, choose another port in both places, or let the other program pass the data on.

## Your own widget

<img src="pictures/own.png" alt="Wind on a bridge as a graph and as a number, the minutes across it as a ring, and the name of the weather station" width="100%">

Shows one value from any web address that gives JSON, so nobody has to wait until Margo knows a service. Many services call such an address an API.

1. Add **Your own widget**, paste the address in its settings and choose **Get it**.
2. Choose one of the values that came back.
3. Choose how it looks: a number, a graph, a ring or a text. Give it a name and what stands behind the value, such as `km/h`.

Touch a number or a ring to see its graph, and to ask for a newer value.

- **Key**: some services give you one. Type it below the address. It is sent as `Authorization: Bearer`, unless you type the name of a header before it, such as `X-Api-Key: 1234`. Where the address itself wants the key, write `{key}` in its place. Margo does that by itself when it finds a key in the address you paste.
- Keys are in the password store of your system. They are only sent to the service you typed them for, even when it leads to another address. If an address has more than one, only the most private one goes there.
- The address starts with `https://`. Only devices in your home network may do without, such as `http://192.168.1.5/status`.
- Margo asks every ten minutes, or as often as you choose, and only while the widget is in view. When nothing comes back it tries again after two minutes, then less and less often. If the service refuses the key or the address, it waits a day or until you touch the widget. The graph covers up to a day and starts again when Margo does.
- **Save as a file** gives the widget to somebody else, without your keys. Look at the address yourself: some services put something else private into it. When you open a file, or bring screens back from a backup, Margo asks no address before you choose **Get it**.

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
