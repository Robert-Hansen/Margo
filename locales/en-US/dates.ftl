### Names of days and months, and how dates are written.

## Days

dates-monday = Monday
dates-tuesday = Tuesday
dates-wednesday = Wednesday
dates-thursday = Thursday
dates-friday = Friday
dates-saturday = Saturday
dates-sunday = Sunday

## Short days

dates-monday-short = Mon
dates-tuesday-short = Tue
dates-wednesday-short = Wed
dates-thursday-short = Thu
dates-friday-short = Fri
dates-saturday-short = Sat
dates-sunday-short = Sun

## Months

dates-january = January
dates-february = February
dates-march = March
dates-april = April
dates-may = May
dates-june = June
dates-july = July
dates-august = August
dates-september = September
dates-october = October
dates-november = November
dates-december = December

## Short months

dates-january-short = Jan
dates-february-short = Feb
dates-march-short = Mar
dates-april-short = Apr
dates-may-short = May
dates-june-short = Jun
dates-july-short = Jul
dates-august-short = Aug
dates-september-short = Sep
dates-october-short = Oct
dates-november-short = Nov
dates-december-short = Dec

## Patterns

# Wednesday 23 December
dates-long = %A %-d %B
# Wednesday, 23 December
dates-long-comma = %A, %d %B
# Wed, 23 Dec
dates-short-comma = %a, %d %b
# Wed, Dec 23
dates-short-month-first = %a, %b %-d
# Wed 23 Dec
dates-short = %a %-d %b
# Wed 23
dates-short-day = %a %-d
# 23 December
dates-day-month = %-d %B
# 23 December, where one digit gets a zero.
dates-two-digits-month = %d %B
# 23 Dec
dates-day-month-short = %d %b
# 23 / 12 / 2026
dates-numbers = %d / %m / %Y
# 23/12/2026
dates-numbers-tight = %d/%m/%Y
# 23 / 12
dates-day-month-numbers = %d / %m
# December 2026
dates-month-year = %B %Y

# The first letter of each day, from Monday to Sunday.
dates-letters = M T W T F S S
dates-tomorrow = Tomorrow

## Choices of single widgets

dates-start-on = Start on
dates-today = Today

## On the widget

dates-days-ago =
    { $count ->
        [one] { $count } day ago
       *[other] { $count } days ago
    }
dates-days =
    { $count ->
        [one] { $count } day
       *[other] { $count } days
    }
dates-set = Set a date

## History of games

dates-yesterday = Yesterday
