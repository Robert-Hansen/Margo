### Game stats.

game-none = No game running
game-none-hint = Start one to see its FPS
game-none-mac = macOS keeps the FPS to itself

## History of games

game-today = Today { $time }
# Shown after a number: the frames per second that 1% of the time was below.
game-low = lowest 1%

## On the widget

game-game = Game
game-fps = FPS
game-low-of = { $name }  ·  Lowest 1%: { $low }
game-no-fps = No FPS here
game-no-fps-help = Needs a desktop with X11 or XWayland
game-no-permission = FPS needs a permission
game-no-permission-help = See the Game stats settings
# Under a small number, so keep these short.
game-cpu-heat = CPU temp
game-gpu-heat = GPU temp
game-cpu-load = CPU load
game-gpu-load = GPU load

## Settings

game-help-mac = macOS does not report the pictures of other programs. Games are still noticed.
game-help-no-x11 = Counts games that use X11, also inside Wayland. There is no X server here.
game-help-permission = Add your account to the Performance Log Users group in Windows, then sign in again.
game-help-windows = Counts games that use DirectX 10 or later. Nothing is added to the game.
game-help-x11 = Counts games that use X11, also inside Wayland. Nothing is added to the game.
game-not-possible = Not possible
game-not-allowed = No permission
game-cpu-temperature = CPU temperature
game-heat-from-monitor = Read from your hardware monitoring program.
game-heat-from-sensors = Read from the sensors of this computer.
game-heat-none = This computer does not share it.
game-heat-help = Run Libre Hardware Monitor and turn on Options > Remote Web Server > Run.
game-history = History
game-history-empty = Games in full screen are noted here when they end.
game-history-count =
    { $count ->
        [one] 1 game. Tap the widget to see it.
       *[other] { $count } games. Tap the widget to look through them.
    }
game-clear = Clear history
game-nothing-to-clear = Nothing to clear yet
game-mean = average
game-last = Last game
game-average = FPS on average
game-lowest = Lowest 1%: { $low }
