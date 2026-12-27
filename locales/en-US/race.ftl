### The lap, the car and its tyres, while a racing game runs.

## Until a game tells something. $port is such as 20777.

race-none = No race
race-none-about = Start F1 25. In its settings, open the telemetry settings and turn on UDP telemetry, with the port { $port }.
race-none-away = Start F1 25. In its settings, open the telemetry settings and turn on UDP telemetry, with the address of this computer and the port { $port }.
race-taken = Another program listens
race-taken-about = Only one program can use the port { $port }. Close the other one, or choose another port in the settings of this widget and in the game.

## The lap

race-lap = Lap { $lap }
race-lap-of = Lap { $lap } of { $all }
# Below how far the lap is ahead of or behind another one, such as −0.284.
race-faster = Faster than your best lap
race-slower = Slower than your best lap
race-faster-than = Faster than lap { $lap }
race-slower-than = Slower than lap { $lap }
race-first = Drive a whole lap to compare with
race-this = This lap
race-best = Best lap
race-last = Last lap
race-place = Position
race-place-of = { $place } of { $cars }
race-fuel = Fuel
# How long the fuel lasts. $laps is such as 9.2.
race-laps = { $laps } laps

## The car

# How fast the engine turns, in turns each minute.
race-revs = { $revs } revs
race-tyres = Tyres
race-front-left = Front left
race-front-right = Front right
race-rear-left = Rear left
race-rear-right = Rear right
# $wheel is one of those above.
race-hot-one = { $wheel } is too hot
race-hot-more = { $count } tyres are too hot
# How much of a tyre is not used up.
race-left = { $left }% left
race-life =
    { $laps ->
        [one] Good for { $laps } more lap
       *[other] Good for { $laps } more laps
    }
race-show-car = Show the car
race-show-tyres = Show the tyres

## Settings

race-setting-place = The game runs on
race-setting-place-help = For another computer or a console, type the address of this computer into the game. Your firewall may ask whether Margo may listen.
race-setting-here = This computer
race-setting-away = Something else
race-setting-port = Port
race-setting-port-help = The same as in the telemetry settings of the game.
race-setting-hot = Tyres are too hot from
race-setting-hot-help = In degrees Celsius, inside the tyre. It depends on the tyres and on how you drive.
race-setting-speed = Speed
