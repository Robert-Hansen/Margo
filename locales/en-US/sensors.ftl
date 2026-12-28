### Names of sensors, and the widgets that show them.

## Names of sensors

sensors-cpu-load-long = { $cpu } · CPU load
sensors-cpu-load = CPU load
sensors-memory-long = Physical memory · Used
sensors-memory-available = Available memory
sensors-memory-used = Used memory
sensors-swap-used = Swap used
sensors-thread = Thread { $number }
sensors-battery-long = Battery charge
sensors-weather-temperature = Weather · Outdoor temperature ({ $city })
sensors-outdoor = Outdoor
sensors-weather-wind = Weather · Wind speed ({ $city })
sensors-air = Air quality · { $name }
sensors-microphone-level = Mic level

sensors-gpu-load = GPU load
sensors-memory-load = Memory load
sensors-vram-used = VRAM used
sensors-vram-total = VRAM total
sensors-power = Power
sensors-fan = Fan
sensors-graphics-clock = Graphics clock
sensors-memory-clock = Memory clock
sensors-power-limit = Power limit
sensors-cpu-average = CPU average
sensors-temperature-of = { $name } (Temperature)
sensors-hardware = Hardware
sensors-graphics = Graphics
sensors-select = Select a sensor
sensors-search = Search sensors
sensors-no-match = No matching sensors
sensors-no-readings = No readings available
sensors-memory-of = { $used } of { $total } GiB
sensors-space-used = { $path } space used

## Media keys

sensors-threads =
    { $count ->
        [one] { $count } thread
       *[other] { $count } threads
    }
sensors-cores =
    { $count ->
        [one] { $count } core
       *[other] { $count } cores
    }
sensors-uptime = Uptime  { $hours }h { $minutes }m

## Settings of sensors

sensors-free-area = Free an area of { $width } × 4 or remove a nearby widget, then try again.
sensors-add = Add sensor
sensors-gauge = Gauge
sensors-value = Value
sensors-grows = { $count } of { $max }. The widget grows when it needs to.
sensors-full = { $count } of { $max }. Remove one to add another.
sensors-remove-one = Remove sensor
sensors-shown-as = Shown as
sensors-color-at = Change color at

## Choices of single widgets

sensors-memory-usage = Memory usage
sensors-percent = Percent
sensors-threads-title = Threads
sensors-cores-title = Cores
sensors-cpu-ram = CPU & RAM

## Choosing a sensor or drive

sensors-local = Local
sensors-drive-free = { $path }   { $kind }  ·  { $free } free
sensors-drive = Drive
sensors-search-drives = Search drives
sensors-no-drives = No matching drives
sensors-drive-help = Local and mapped network drives
sensors-label-of = Label of { $name }
sensors-own-name = Use the name of the sensor

## Load, drives and network

sensors-no-drive = Drive unavailable
sensors-drive-gone = { $drive } is not connected
sensors-no-graphics = No graphics sensor
sensors-free-on = { $drive } · { $free } free
sensors-used-on = { $drive }   ·   { $percent }% used
sensors-free-of = Free of { $total }
sensors-measuring = Measuring
sensors-reading-processors = Reading processors
sensors-cpu-threads =
    { $count ->
        [one] { $count } CPU thread
       *[other] { $count } CPU threads
    }
sensors-peak-per = Peak per { $group } threads

## Thresholds

sensors-thresholds = Thresholds
sensors-thresholds-count = Thresholds · { $n }
sensors-threshold-numeric = Enter a numeric threshold
sensors-threshold-finite = Enter a finite number
sensors-threshold-distinct = Choose a value that is not used yet, and keep low limits below high ones
sensors-back = Back to sensors
sensors-above = At or above
sensors-below = At or below
sensors-threshold-value = Threshold value
sensors-color = Color
sensors-threshold-add = Add threshold
sensors-threshold-colors = Threshold colors
sensors-show-thresholds = Show thresholds
sensors-show-arrows = Show arrows
sensors-thresholds-help = The closest crossed threshold sets the color. Other readings use the widget style.
sensors-thresholds-empty = Enter a value and choose a color to add your first threshold.
sensors-warm = Warm
sensors-high = High
