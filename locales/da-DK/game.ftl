### Game stats.

game-none = Intet spil kører
game-none-hint = Start et for at se dets FPS
game-none-mac = macOS holder FPS for sig selv

## History of games

game-today = I dag { $time }
# Shown after a number: the frames per second that 1% of the time was below.
game-low = laveste 1 %

## On the widget

game-game = Spil
game-fps = FPS
game-low-of = { $name }  ·  Laveste 1 %: { $low }
game-no-fps = Ingen FPS her
game-no-fps-help = Kræver et skrivebord med X11 eller XWayland
game-no-permission = FPS kræver en tilladelse
game-no-permission-help = Se indstillingerne for Spilstatistik
# Under a small number, so keep these short.
game-cpu-heat = CPU-temp.
game-gpu-heat = GPU-temp.
game-cpu-load = CPU-brug
game-gpu-load = GPU-brug

## Settings

game-help-mac = macOS oplyser ikke, hvor ofte andre programmer tegner. Spil bliver stadig opdaget.
game-help-no-x11 = Tæller spil, der bruger X11, også inde i Wayland. Der er ingen X-server her.
game-help-permission = Føj din konto til gruppen Performance Log Users i Windows, og log så ind igen.
game-help-windows = Tæller spil, der bruger DirectX 10 eller nyere. Der føjes intet til spillet.
game-help-x11 = Tæller spil, der bruger X11, også inde i Wayland. Der føjes intet til spillet.
game-not-possible = Ikke muligt
game-not-allowed = Ingen tilladelse
game-cpu-temperature = CPU-temperatur
game-heat-from-monitor = Læses fra dit program til hardwareovervågning.
game-heat-from-sensors = Læses fra computerens sensorer.
game-heat-none = Denne computer oplyser den ikke.
game-heat-help = Kør Libre Hardware Monitor, og slå Options > Remote Web Server > Run til.
game-history = Historik
game-history-empty = Spil i fuld skærm bliver noteret her, når de slutter.
game-history-count =
    { $count ->
        [one] 1 spil. Tryk på widgetten for at se det.
       *[other] { $count } spil. Tryk på widgetten for at se dem.
    }
game-clear = Ryd historik
game-nothing-to-clear = Intet at rydde endnu
game-mean = gennemsnit
game-last = Sidste spil
game-average = FPS i gennemsnit
game-lowest = Laveste 1 %: { $low }
