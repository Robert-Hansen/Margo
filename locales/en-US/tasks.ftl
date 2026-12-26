### Open apps and what they use.

tasks-file-explorer = File Explorer
tasks-rest-windows = Windows and the rest
tasks-others =
    { $many ->
        [one] 1 other
       *[other] { $many } others
    }
tasks-rest-system = The system and the rest
tasks-open-for = Open for { $time }
tasks-legend-size = Bigger block, more memory
tasks-legend-color = Warmer block, more CPU
tasks-apps-open =
    { $count ->
        [one] 1 app open
       *[other] { $count } apps open
    }
tasks-show-more = Show more apps
tasks-rest = The rest
tasks-down = Down
tasks-up = Up
tasks-all-together = All apps together
tasks-looking = Looking at your apps
tasks-disk = Disk
# Above a narrow column, so keep it short.
tasks-memory = Memory

## One app

tasks-of-processor = of the processor
tasks-of-graphics = of the graphics card
tasks-of-memory = of memory
tasks-not-open = It is not open
tasks-choose-another = Choose another app
tasks-not-open-help = Its use shows here when it is open again.
tasks-keep = Keep the app
tasks-which = Which app?

## Apps that stopped responding

tasks-is-stuck = is not responding
tasks-for = For { $time }
tasks-more-stuck = { $more } more not responding
tasks-unsaved = Unsaved work may be lost
tasks-hold-to-close = Hold to close
tasks-not-known = Not known here
tasks-not-known-help = This system does not tell other programs which apps stopped responding.
tasks-waiting-for = Waiting for { $name }
tasks-more-time = It gets some more time.
tasks-all-respond = All apps are responding
tasks-count-open = { $count } open

## List of apps

tasks-state = State
tasks-sort-by = Sort by { $what }
tasks-network = Whole PC network: { $down } down, { $up } up

## Details of an app

tasks-all = All apps
tasks-back = Back to all apps
tasks-running-for = Running for { $time }
tasks-stuck-for = Not responding for { $time }
tasks-state-open-for = { $state }, open for { $time }
tasks-minute-ago = 1 minute ago
tasks-top-line = Top line is { $top }%
tasks-to-front = Bring to front
tasks-less-power = Give it less power
tasks-full-power = Give it full power
tasks-others-first = Other apps go first now
tasks-has-full-power = It has full power again
tasks-keep-holding = Keep holding to close it
tasks-asked = Asked it to close

## State of an app

tasks-minimized = Minimized
tasks-background = In background

## How long

tasks-under-minute = less than a minute
tasks-the-system = The system
tasks-not-allowed = { $system } did not allow that
