### Charts.

charts-not-saved = Could not save chart settings
charts-waiting-pairs = Waiting for paired readings
charts-samples =
    { $count ->
        [one] { $count } sample
       *[other] { $count } samples
    }
charts-waiting-cpu = Waiting for CPU readings
charts-total = { $count } total
charts-no-load = No load readings
charts-thread-count = Thread count
charts-samples-of = { $name } samples
charts-bands = { $percent }% bands
charts-full-load = 100% load
charts-load-of = { $name } load
charts-averages = 5 s averages
charts-minute-ago = 1 min ago
charts-peak = Peak
charts-average = Average
charts-low = Low
charts-range-of = { $name } range
charts-waiting-memory = Waiting for memory readings
charts-used = { $amount } used
charts-used-label = Used
charts-available = Available
charts-waiting-network = Waiting for network data
charts-average-of = { $period } s average
charts-combined = Combined
charts-peak-of = Peak { $value }
charts-peaks = 5 s peaks
charts-no-temperature = No temperature sensors
charts-temperatures = Temperatures
charts-coolest = Coolest
charts-hottest = Hottest
charts-no-gpu-temperature = No GPU temperature
charts-peak-degrees = Peak { $peak }°C
charts-seconds-ago = { $period } s ago
charts-network = Network
charts-no-data = No data
charts-space-used = Space used
charts-space-free = Space free
charts-capacity = Capacity
charts-top-of = Top { $count } of { $all }
charts-drives =
    { $count ->
        [one] 1 drive
       *[other] { $count } drives
    }
charts-no-drives = No drive data

## Views of a custom chart

charts-view-line = Line
charts-view-bars = Bars
charts-view-heatmap = Heatmap
charts-view-range = Range
charts-view-histogram = Histogram
charts-view-scatter = Scatter

## Choices of single widgets

charts-chart = Chart
charts-dots = Dots
charts-full-intensity = Full intensity
charts-first-row = First row
charts-source = Source
charts-load-bands = Load bands
charts-compare = Compare
charts-units = Units
charts-time-range = Time range
charts-direction = Direction
charts-hot-c = Hottest °C
charts-hot-f = Hottest °F
charts-cool-c = Coolest °C
charts-rank-by = Rank by
charts-used-percent = Used %
charts-free-percent = Free %
charts-top = Top { $count }
charts-band-count =
    { $count ->
        [one] { $count } band
       *[other] { $count } bands
    }

## Settings of a custom chart

charts-data-source = Data source
charts-preset = Preset
charts-readings = Readings
charts-one = One
charts-two = Two
charts-x-axis = X axis
charts-y-axis = Y axis
charts-sensor = Sensor
charts-sensor-a = Sensor A
charts-sensor-b = Sensor B
charts-label-of = { $name } label
charts-visualization = Visualization
charts-no-pairs = No pairs
charts-x-y = X · { $x }   Y · { $y }
charts-waiting-readings = Waiting for readings
charts-sample-share = Sample share
charts-low-high = Low → High
charts-lowest = Low { $value }
charts-average-high = Avg { $average }     High { $high }
charts-waiting-both = Waiting for both sensors

## Load, drives and network

charts-peak-percent = Peak { $peak }%

## Thresholds

charts-back = Back to chart
