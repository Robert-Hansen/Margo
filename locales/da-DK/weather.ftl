### Weather, wind, daylight and air quality.

## Air quality

weather-air-index = { $city } · EU AQI
weather-particles = PM2.5  { $pm }    PM10  { $coarse }
weather-no-air = Ingen data om luftkvalitet

## Menu and settings of a widget

weather-city = By for vejret

weather-clear = Klart

## Weather

weather-no-daylight = Ingen data om dagslys
weather-sunrise-title = SOLOPGANG
weather-sunset-at = Solnedgang  { $time }
weather-sunset-title = SOLNEDGANG
weather-sunrise-at = Solopgang  { $time }
weather-choose-city = Vælg en by til vejret
weather-partly-cloudy = Delvist skyet
weather-overcast = Overskyet
weather-fog = Tåge
weather-drizzle = Støvregn
weather-snow = Sne
weather-thunder = Tordenvejr
weather-rain = Regn
# The highest and lowest temperature of the day.
weather-high-low = Maks { $high }°   Min { $low }°
weather-kmh = { $speed } km/t

## Settings of sensors

weather-city-shared = Gælder for alle vejrwidgets
weather-source = Vejrdata fra Open-Meteo
weather-celsius = Celsius
weather-fahrenheit = Fahrenheit
weather-size-medium = Mellem

## Choices of single widgets

weather-forecast = Vejrudsigt
weather-overview = Oversigt
weather-hourly = Time for time
weather-particles-title = Partikler
weather-highlight = Fremhæv
weather-sunrise = Solopgang
weather-sunset = Solnedgang
weather-wind-speed = Vindhastighed
weather-unit-kmh = km/t

## Looking for a place or a company

weather-search-city = Søg efter en by
weather-city-not-saved = Kunne ikke gemme byen

## Load, drives and network

weather-no-forecast = Ingen vejrudsigt

## Weather and uptime

weather-unavailable = Ingen vejrdata
weather-wind-in = { $city } · Vind

## Rain in the next two hours

weather-dry-for = Tørt i
# $kind is rain or snow. A number and its unit stand below: "Rain for 40 min".
weather-rain-for =
    { $kind ->
        [snow] Sne i
       *[rain] Regn i
    }
weather-rain-minutes = min
# It stands after a large 2.
weather-rain-hours = timer
# $peak is the time when it rains most, or none.
weather-rain-then =
    { $kind ->
        [snow] Derefter sne
       *[rain] Derefter regn
    } til { $time }{ $peak ->
        [none] .
       *[other] , kraftigst { $peak }.
    }
weather-rain-past =
    { $kind ->
        [snow] Derefter sne
       *[rain] Derefter regn
    } til efter { $time }{ $peak ->
        [none] .
       *[other] , kraftigst { $peak }.
    }
weather-rain-none =
    { $kind ->
        [snow] Ingen sne
       *[rain] Ingen regn
    } før { $time }.
weather-rain-stops =
    Det stopper { $time }{ $peak ->
        [none] .
       *[other] , kraftigst { $peak }.
    }
weather-rain-goes-on =
    Det fortsætter efter { $time }{ $peak ->
        [none] .
       *[other] , kraftigst { $peak }.
    }
weather-rain-graph = Regn de næste to timer
# How hard it rains, beside two lines of the graph.
weather-rain-light = let
weather-rain-heavy = kraftig
weather-rain-dry = tørt
weather-rain-mm = { $amount } mm
weather-rain-no-place = Vælg din by i indstillingerne for denne widget.
weather-rain-silent = Vejrtjenesterne svarer ikke. Margo bliver ved med at prøve.
weather-rain-tell = Sig til, før det regner
weather-rain-tells-at = Margo siger til { $time }
weather-rain-tells = Margo siger til, før det regner
# On the card that tells it.
weather-rain-in =
    { $kind ->
        [snow] Sne om { $count } min
       *[rain] Regn om { $count } min
    }
weather-rain-now =
    { $kind ->
        [snow] Det sner nu
       *[rain] Det regner nu
    }
weather-rain-missed = Der var regn på vej i { $city } { $time }. Margo var ikke i gang og kunne ikke sige til.
weather-rain-source = Vejrudsigt fra
weather-rain-source-help = MET Norway i Norden, Open-Meteo alle andre steder og for timerne efter. Tiderne er din computers.
