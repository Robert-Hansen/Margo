### The pages Log and About in Preferences, and the dialog Report a problem.

## What is wrong now

support-problems =
    { $count ->
        [one] { $count } problem now
       *[other] { $count } problems now
    }
support-music = YouTube Music does not play.
support-music-why = A VPN is the usual cause.
support-sound = Margo cannot control the sound.
support-crash = Margo crashed and started again.
support-crash-why = The errors in the log say more.
support-what-to-do = What to do

## The level of a line, and of all lines like it

support-error = Error
support-warning = Warning
support-info = Info
support-debug = Debug

## Which lines

support-problem-lines = Problems
support-timeline = Timeline
support-from-to = { $from } to { $to }
support-hour = Hour
support-all-time = All
support-all-parts = Show all parts
support-search = Search the log
support-filter = Filter
support-highlight = Highlight
support-no-lines = No lines match.
support-lines-of = { $count } of { $total } lines
support-matches =
    { $count ->
        [one] { $count } match
       *[other] { $count } matches
    }
support-match-of = { $number } of { $count }
support-before = Previous match
support-after = Next match

## What the parts of Margo in the time line do

support-part-app = Margo itself and its settings
support-part-displays = The displays and what they show
support-part-music = Playing music
support-part-media = Pictures and videos
support-part-sensors = Sound and readings of the computer
support-part-weather = The weather forecast
support-part-connections = Discord, lights and other services
support-part-updates = New versions of Margo
support-part-guard = Starts Margo again after a crash

## Below the lines

support-selected = Selected line
support-level-in = { $level } in { $part }
support-copy-line = Copy line
support-lines = Lines
support-resize = Height of the timeline
support-resize-help = Drag to resize, double-click to reset
support-newest = Go to newest
support-folder = Open folder
support-copy = Copy log
support-copied = Copied

## The dialog that explains how to report a problem

support-report = Report a problem
support-report-public = You do this on GitHub, in an “issue”, a public message to the people who make Margo. They answer there too.
support-report-sign-in-step = Sign in to GitHub
support-report-sign-in-help = Problems are collected there, so you need an account. It is free and takes two minutes.
support-report-join = Create an account
support-report-sign-in = Sign in
support-report-copy-step = Copy the log
support-report-copy-help = It shows what Margo did before the problem. Your name, files, links, accounts and songs are taken out.
support-report-copied =
    { $count ->
        [one] Copied, { $count } line
       *[other] Copied, { $count } lines
    }
support-report-read = Read it first
support-report-open-step = Open the issue and finish it
support-report-open-help = Margo filled in your version and computer. Write what happened, paste the log with { $keys }, then press Create.
support-report-open = Open the issue on GitHub
support-report-no-project = Margo has no page on GitHub yet. Until then, keep the copied log.
support-report-form = What the issue looks like
support-report-title = Title
support-report-what = What happened?
support-report-how = How can we make it happen?
support-report-computer = Your computer and Margo
support-report-errors = Last errors
support-report-log = Log
support-report-write = You write
support-report-filled = Filled in
support-report-paste = You paste

## The page About

support-about-tagline = Widgets for your second display
support-about-version = Version { $version }, { $channel }
support-stable = Stable
support-nightly = Nightly
support-about-this-computer = This computer
support-about-copy = Copy
support-about-build = Build
support-about-system = System
support-about-graphics = Graphics
support-about-displays = Displays
support-about-display = { $width } × { $height } at { $scale }%
support-about-source = Built from source
support-about-unknown = Unknown
support-about-help = Help and project
support-about-report-help = Send a report with the log.
support-about-project = Guide and source code
support-about-license = Margo is free software under the GPL 3.0.
support-about-guide = Guide
support-about-github = GitHub
support-about-made = Made with
support-about-made-help = Rune, rodio, Symphonia and other open projects. Weather by Open-Meteo, lyrics by LRCLIB.
support-about-credits = Credits
support-about-licenses = Open source licenses
support-about-update = Update to { $version }
support-about-problem = Something does not work
