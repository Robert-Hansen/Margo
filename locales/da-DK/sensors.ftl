### Names of sensors, and the widgets that show them.

## Names of sensors

sensors-cpu-load-long = { $cpu } · CPU-belastning
sensors-cpu-load = CPU-belastning
sensors-memory-long = Fysisk hukommelse · Brugt
sensors-memory-available = Ledig hukommelse
sensors-memory-used = Brugt hukommelse
sensors-swap-used = Brugt swap
sensors-thread = Tråd { $number }
sensors-battery-long = Batteriniveau
sensors-weather-temperature = Vejr · Udetemperatur ({ $city })
sensors-outdoor = Ude
sensors-weather-wind = Vejr · Vindhastighed ({ $city })
sensors-air = Luftkvalitet · { $name }
sensors-microphone-level = Mikrofonniveau

sensors-gpu-load = GPU-belastning
sensors-memory-load = Hukommelsesbelastning
sensors-vram-used = Brugt VRAM
sensors-vram-total = VRAM i alt
sensors-power = Effekt
sensors-fan = Blæser
sensors-graphics-clock = Grafikfrekvens
sensors-memory-clock = Hukommelsesfrekvens
sensors-power-limit = Effektgrænse
sensors-cpu-average = CPU i gennemsnit
sensors-temperature-of = { $name } (Temperatur)
sensors-hardware = Hardware
sensors-graphics = Grafik
sensors-select = Vælg en sensor
sensors-search = Søg i sensorer
sensors-no-match = Ingen sensorer passer
sensors-no-readings = Ingen målinger
sensors-memory-of = { $used } af { $total } GiB
sensors-space-used = { $path } brugt plads

## Media keys

sensors-threads =
    { $count ->
        [one] { $count } tråd
       *[other] { $count } tråde
    }
sensors-cores =
    { $count ->
        [one] { $count } kerne
       *[other] { $count } kerner
    }
sensors-uptime = Oppetid  { $hours } t { $minutes } min

## Settings of sensors

sensors-free-area = Gør plads til { $width } × 4 felter, eller fjern en widget i nærheden, og prøv igen.
sensors-add = Tilføj sensor
sensors-gauge = Måler
sensors-value = Værdi
sensors-grows = { $count } af { $max }. Widgetten vokser, når den har brug for det.
sensors-full = { $count } af { $max }. Fjern en for at tilføje en anden.
sensors-remove-one = Fjern sensor
sensors-shown-as = Vises som
sensors-color-at = Skift farve ved

## Choices of single widgets

sensors-memory-usage = Hukommelsesforbrug
sensors-percent = Procent
sensors-threads-title = Tråde
sensors-cores-title = Kerner
sensors-cpu-ram = CPU og RAM

## Choosing a sensor or drive

sensors-local = Lokalt
sensors-drive-free = { $path }   { $kind }  ·  { $free } ledig
sensors-drive = Drev
sensors-search-drives = Søg i drev
sensors-no-drives = Ingen drev passer
sensors-drive-help = Lokale drev og netværksdrev
sensors-label-of = Navn på { $name }
sensors-own-name = Brug sensorens eget navn

## Load, drives and network

sensors-no-drive = Drevet er ikke tilgængeligt
sensors-drive-gone = { $drive } er ikke tilsluttet
sensors-no-graphics = Ingen grafiksensor
sensors-free-on = { $drive } · { $free } ledig
sensors-used-on = { $drive }   ·   { $percent } % brugt
sensors-free-of = Ledig af { $total }
sensors-measuring = Måler
sensors-reading-processors = Aflæser processorer
sensors-cpu-threads =
    { $count ->
        [one] { $count } CPU-tråd
       *[other] { $count } CPU-tråde
    }
sensors-peak-per = Top pr. { $group } tråde

## Thresholds

sensors-thresholds = Grænser
sensors-thresholds-count = Grænser · { $n }
sensors-threshold-numeric = Skriv en grænse som et tal
sensors-threshold-finite = Skriv et almindeligt tal
sensors-threshold-distinct = Vælg en ny værdi, og hold de lave grænser under de høje
sensors-back = Tilbage til sensorer
sensors-above = På eller over
sensors-below = På eller under
sensors-threshold-value = Grænseværdi
sensors-color = Farve
sensors-threshold-add = Tilføj grænse
sensors-threshold-colors = Farver ved grænser
sensors-show-thresholds = Vis grænser
sensors-show-arrows = Vis pile
sensors-thresholds-help = Den nærmeste overskredne grænse bestemmer farven. Andre målinger bruger widgettens stil.
sensors-thresholds-empty = Skriv en værdi, og vælg en farve for at tilføje din første grænse.
sensors-warm = Varm
sensors-high = Høj
