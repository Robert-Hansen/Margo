### The price of electricity, and when to start something that needs a lot of it.

## The price now

power-now = Power now
# It stands beside a large number, below the unit such as "kr" or "ct".
power-per-kwh = per kWh
# $level is how the price compares with the rest of the day, $turn what comes next.
power-level =
    { $level ->
        [below] Below zero.
        [cheap] Cheap.
        [high] Expensive.
       *[usual] As usual.
    } { $turn ->
        [cheaper] It gets cheaper after { $time }.
        [dearer] It gets more expensive after { $time }.
       *[none] { "" }
    }
# The same when that is tomorrow.
power-level-far =
    { $level ->
        [below] Below zero.
        [cheap] Cheap.
        [high] Expensive.
       *[usual] As usual.
    } { $turn ->
        [cheaper] It gets cheaper after { $time } tomorrow.
        [dearer] It gets more expensive after { $time } tomorrow.
       *[none] { "" }
    }
power-flat = The price stays the same.
power-lowest = Lowest
power-lowest-at =
    { $price } { $day ->
        [tomorrow] tomorrow at
       *[today] at
    } { $time }
# A sign before or after an amount, such as £2.30.
power-sign = { $sign }{ $amount }

## What is in the price. It has to be true: a market price has neither tax nor transport.

power-adds =
    { $adds ->
        [tax] With tax, without transport
        [transport] With transport, without tax
        [both] With tax and transport
        [own] Your own prices
       *[nothing] Without tax and transport
    }
# Above the graph. $unit is such as "kr" or "ct".
power-adds-unit =
    { $unit } per kWh, { $adds ->
        [tax] with tax, without transport
        [transport] with transport, without tax
        [both] with tax and transport
        [own] your own prices
       *[nothing] without tax and transport
    }

## The graph

# How far the prices are known.
power-until =
    { $day ->
        [tomorrow] Until tomorrow at { $time }
       *[today] Until { $time }
    }
power-until-midnight =
    { $day ->
        [tomorrow] Until midnight tomorrow
       *[today] Until midnight
    }
power-graph = The price of power, hour by hour

## When to start something

power-job =
    { $job ->
        [wash] Washing machine
        [car] Electric car
       *[dish] Dishwasher
    }
# Such as "Dishwasher, 2 hours".
power-job-long =
    { $job ->
        [wash] Washing machine
        [car] Electric car
       *[dish] Dishwasher
    }, { $long }
power-start-now = Start now
power-start =
    Start { $day ->
        [tomorrow] tomorrow at
       *[today] at
    } { $time }
power-less = About { $sum } less than now
power-best-now = It does not get cheaper soon
power-too-long = Prices are not known for that long yet
power-remind = Remind me
power-reminds =
    Margo tells you { $day ->
        [tomorrow] tomorrow at
       *[today] at
    } { $time }

## On the card and the message that tell it

power-tell =
    { $job ->
        [wash] Start the washing machine now
        [car] Charge the car now
       *[dish] Start the dishwasher now
    }
power-tell-about = Power is cheapest from { $from } until { $until }
power-missed =
    The cheapest time for { $job ->
        [wash] the washing machine
        [car] the car
       *[dish] the dishwasher
    } began at { $time }. Margo was not there to tell you.

## Why there is no price

power-no-place = Choose your city in the settings of this widget.
power-silent = The service with the prices does not answer. Margo keeps trying.
power-outside = Margo finds no hourly prices for { $city }. Type your own price and cheap hours in the settings of this widget, and it still tells you when to start.
power-outside-short = No hourly prices for { $city }. Type your own in the settings.
power-untyped = Type your price in the settings of this widget.

## Settings

power-source = Prices from
power-source-own = My own prices
power-source-search = Search for a country
# $area is a country or a part of it, $source a company or a website.
power-source-now = { $area }, from { $source }.
# The conditions of the service for some countries.
power-source-private = { $area }, from { $source }. They let you use these prices only for yourself.
power-source-where = Prices come by themselves in 30 countries of Europe. Everywhere else, choose “My own prices”.
power-source-outside = Nobody publishes prices for { $city } that Margo can read. They come by themselves in 30 countries of Europe. Everywhere else, choose “My own prices”.
power-has-all = These prices already have tax and transport in them.
power-add = Transport and fees
# $unit is such as "kr" or "ct".
power-add-help = Added to each kWh, before tax, in { $unit }. Your bill has the amount.
power-tax = Tax
power-tax-help = In percent, on the price and the fees.
power-currency = Currency
power-currency-search = Search for a currency
power-usual = Normal price
power-usual-help = What one kWh costs you, in { $unit }.
power-cheap = Cheap price
power-cheap-help = Leave it empty if it always costs the same.
power-cheap-from = Cheap from
power-cheap-until = Cheap until
# How long something runs, and how much it uses.
power-job-hours = Hours
power-job-energy = kWh

## Countries with prices of their own

power-in-at = Austria
power-in-be = Belgium
power-in-bg = Bulgaria
power-in-ch = Switzerland
power-in-cz = Czechia
power-in-de = Germany
power-in-dk = Denmark
power-in-ee = Estonia
power-in-es = Spain
power-in-fi = Finland
power-in-fr = France
power-in-gb = Great Britain
power-in-gr = Greece
power-in-hr = Croatia
power-in-hu = Hungary
power-in-ie = Ireland
power-in-it = Italy
power-in-lt = Lithuania
power-in-lu = Luxembourg
power-in-lv = Latvia
power-in-me = Montenegro
power-in-ni = Northern Ireland
power-in-nl = Netherlands
power-in-no = Norway
power-in-pl = Poland
power-in-pt = Portugal
power-in-ro = Romania
power-in-rs = Serbia
power-in-se = Sweden
power-in-si = Slovenia
power-in-sk = Slovakia
