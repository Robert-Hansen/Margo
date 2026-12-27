### Weather, wind, daylight and air quality.

## Air quality

weather-air-index = { $city } · EU AQI
weather-particles = PM2.5  { $pm }    PM10  { $coarse }
weather-no-air = Air quality unavailable

## Menu and settings of a widget

weather-city = Weather city

weather-clear = Clear

## Weather

weather-no-daylight = Daylight unavailable
weather-sunrise-title = SUNRISE
weather-sunset-at = Sunset  { $time }
weather-sunset-title = SUNSET
weather-sunrise-at = Sunrise  { $time }
weather-choose-city = Choose a weather city
weather-partly-cloudy = Partly cloudy
weather-overcast = Overcast
weather-fog = Fog
weather-drizzle = Drizzle
weather-snow = Snow
weather-thunder = Thunderstorms
weather-rain = Rain
# The highest and lowest temperature of the day.
weather-high-low = H { $high }°   L { $low }°
weather-kmh = { $speed } km/h

## Settings of sensors

weather-city-shared = Shared across weather widgets
weather-source = Weather data from Open-Meteo
weather-celsius = Celsius
weather-fahrenheit = Fahrenheit
weather-size-medium = Medium

## Choices of single widgets

weather-forecast = Forecast
weather-overview = Overview
weather-hourly = Hourly
weather-particles-title = Particles
weather-highlight = Highlight
weather-sunrise = Sunrise
weather-sunset = Sunset
weather-wind-speed = Wind speed
weather-unit-kmh = km/h

## Looking for a place or a company

weather-search-city = Search for a city
weather-city-not-saved = Could not save city

## Load, drives and network

weather-no-forecast = Forecast unavailable

## Weather and uptime

weather-unavailable = Weather unavailable
weather-wind-in = { $city } · Wind

## Rain in the next two hours

weather-dry-for = Dry for
# $kind is rain or snow. A number and its unit stand below: "Rain for 40 min".
weather-rain-for =
    { $kind ->
        [snow] Snow for
       *[rain] Rain for
    }
weather-rain-minutes = min
# It stands after a large 2.
weather-rain-hours = hours
# $peak is the time when it rains most, or none.
weather-rain-then =
    { $kind ->
        [snow] Then snow
       *[rain] Then rain
    } until { $time }{ $peak ->
        [none] .
       *[other] , heaviest at { $peak }.
    }
weather-rain-past =
    { $kind ->
        [snow] Then snow
       *[rain] Then rain
    } until after { $time }{ $peak ->
        [none] .
       *[other] , heaviest at { $peak }.
    }
weather-rain-none =
    { $kind ->
        [snow] No snow
       *[rain] No rain
    } before { $time }.
weather-rain-stops =
    It stops at { $time }{ $peak ->
        [none] .
       *[other] , heaviest at { $peak }.
    }
weather-rain-goes-on =
    It goes on after { $time }{ $peak ->
        [none] .
       *[other] , heaviest at { $peak }.
    }
weather-rain-graph = Rain in the next two hours
# How hard it rains, beside two lines of the graph.
weather-rain-light = light
weather-rain-heavy = heavy
weather-rain-dry = dry
weather-rain-mm = { $amount } mm
weather-rain-no-place = Choose your city in the settings of this widget.
weather-rain-silent = The weather services do not answer. Margo keeps trying.
weather-rain-tell = Tell me before it rains
weather-rain-tells-at = Margo tells you at { $time }
weather-rain-tells = Margo tells you before it rains
# On the card that tells it.
weather-rain-in =
    { $kind ->
        [snow] Snow in { $count } min
       *[rain] Rain in { $count } min
    }
weather-rain-now =
    { $kind ->
        [snow] It snows now
       *[rain] It rains now
    }
weather-rain-missed = It was going to rain in { $city } at { $time }. Margo was not there to tell you.
weather-rain-source = Forecast from
weather-rain-source-help = MET Norway in the Nordics, Open-Meteo everywhere else and for the hours after. Times are those of your computer.
