### Names of days and months, and how dates are written.

## Days

dates-monday = mandag
dates-tuesday = tirsdag
dates-wednesday = onsdag
dates-thursday = torsdag
dates-friday = fredag
dates-saturday = lørdag
dates-sunday = søndag

## Short days

dates-monday-short = man
dates-tuesday-short = tir
dates-wednesday-short = ons
dates-thursday-short = tor
dates-friday-short = fre
dates-saturday-short = lør
dates-sunday-short = søn

## Months

dates-january = januar
dates-february = februar
dates-march = marts
dates-april = april
dates-may = maj
dates-june = juni
dates-july = juli
dates-august = august
dates-september = september
dates-october = oktober
dates-november = november
dates-december = december

## Short months

dates-january-short = jan
dates-february-short = feb
dates-march-short = mar
dates-april-short = apr
dates-may-short = maj
dates-june-short = jun
dates-july-short = jul
dates-august-short = aug
dates-september-short = sep
dates-october-short = okt
dates-november-short = nov
dates-december-short = dec

## Patterns

# Wednesday 23 December
dates-long = %A den %-d. %B
# Wednesday, 23 December
dates-long-comma = %A den %-d. %B
# Wed, 23 Dec
dates-short-comma = %a %-d. %b
# Wed, Dec 23
dates-short-month-first = %a %-d. %b
# Wed 23 Dec
dates-short = %a %-d. %b
# Wed 23
dates-short-day = %a %-d.
# 23 December
dates-day-month = %-d. %B
# 23 December, where one digit gets a zero.
dates-two-digits-month = %-d. %B
# 23 Dec
dates-day-month-short = %-d. %b
# 23 / 12 / 2026
dates-numbers = %d / %m / %Y
# 23/12/2026
dates-numbers-tight = %d/%m/%Y
# 23 / 12
dates-day-month-numbers = %d / %m
# December 2026
dates-month-year = %B %Y

# The first letter of each day, from Monday to Sunday.
dates-letters = M T O T F L S
dates-tomorrow = I morgen

## Choices of single widgets

dates-start-on = Start med
dates-today = I dag

## On the widget

dates-days-ago =
    { $count ->
        [one] For { $count } dag siden
       *[other] For { $count } dage siden
    }
dates-days =
    { $count ->
        [one] { $count } dag
       *[other] { $count } dage
    }
dates-set = Vælg en dato

## History of games

dates-yesterday = I går
