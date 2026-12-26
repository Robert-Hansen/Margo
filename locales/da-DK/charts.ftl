### Charts.

charts-not-saved = Kunne ikke gemme indstillingerne for diagrammer
charts-waiting-pairs = Venter på parvise målinger
charts-samples =
    { $count ->
        [one] { $count } måling
       *[other] { $count } målinger
    }
charts-waiting-cpu = Venter på CPU-målinger
charts-total = { $count } i alt
charts-no-load = Ingen målinger af belastning
charts-thread-count = Antal tråde
charts-samples-of = Målinger af { $name }
charts-bands = Trin på { $percent } %
charts-full-load = 100 % belastning
charts-load-of = { $name }-belastning
charts-averages = Gennemsnit over 5 s
charts-minute-ago = For 1 min siden
charts-peak = Top
charts-average = Gennemsnit
charts-low = Lavest
charts-range-of = Spænd for { $name }
charts-waiting-memory = Venter på hukommelsesmålinger
charts-used = { $amount } brugt
charts-used-label = Brugt
charts-available = Ledig
charts-waiting-network = Venter på netværksdata
charts-average-of = Gennemsnit over { $period } s
charts-combined = Samlet
charts-peak-of = Top { $value }
charts-peaks = Toppe over 5 s
charts-no-temperature = Ingen temperatursensorer
charts-temperatures = Temperaturer
charts-coolest = Køligst
charts-hottest = Varmest
charts-no-gpu-temperature = Ingen GPU-temperatur
charts-peak-degrees = Top { $peak }°C
charts-seconds-ago = For { $period } s siden
charts-network = Netværk
charts-no-data = Ingen data
charts-space-used = Brugt plads
charts-space-free = Ledig plads
charts-capacity = Størrelse
charts-top-of = De { $count } øverste af { $all }
charts-drives =
    { $count ->
        [one] 1 drev
       *[other] { $count } drev
    }
charts-no-drives = Ingen data om drev

## Views of a custom chart

charts-view-line = Linje
charts-view-bars = Søjler
charts-view-heatmap = Varmekort
charts-view-range = Spænd
charts-view-histogram = Histogram
charts-view-scatter = Punkter

## Choices of single widgets

charts-chart = Diagram
charts-dots = Prikker
charts-full-intensity = Fuld styrke
charts-first-row = Første række
charts-source = Kilde
charts-load-bands = Inddeling
charts-compare = Sammenlign
charts-units = Enheder
charts-time-range = Tidsrum
charts-direction = Retning
charts-hot-c = Varmest °C
charts-hot-f = Varmest °F
charts-cool-c = Køligst °C
charts-rank-by = Sortér efter
charts-used-percent = Brugt %
charts-free-percent = Ledig %
charts-top = Top { $count }
charts-band-count =
    { $count ->
        [one] { $count } bånd
       *[other] { $count } bånd
    }

## Settings of a custom chart

charts-data-source = Datakilde
charts-preset = Færdigt valg
charts-readings = Målinger
charts-one = En
charts-two = To
charts-x-axis = X-akse
charts-y-axis = Y-akse
charts-sensor = Sensor
charts-sensor-a = Sensor A
charts-sensor-b = Sensor B
charts-label-of = Navn på { $name }
charts-visualization = Visning
charts-no-pairs = Ingen par
charts-x-y = X · { $x }   Y · { $y }
charts-waiting-readings = Venter på målinger
charts-sample-share = Andel af målinger
charts-low-high = Lav → Høj
charts-lowest = Lav { $value }
charts-average-high = Gns. { $average }     Høj { $high }
charts-waiting-both = Venter på begge sensorer

## Load, drives and network

charts-peak-percent = Top { $peak } %

## Thresholds

charts-back = Tilbage til diagram
