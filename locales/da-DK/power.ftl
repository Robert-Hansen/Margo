### The price of electricity, and when to start something that needs a lot of it.

## The price now

power-now = Strøm nu
# It stands beside a large number, below the unit such as "kr" or "ct".
power-per-kwh = pr. kWh
# $level is how the price compares with the rest of the day, $turn what comes next.
power-level =
    { $level ->
        [below] Under nul.
        [cheap] Billig.
        [high] Dyr.
       *[usual] Som normalt.
    } { $turn ->
        [cheaper] Den bliver billigere efter kl. { $time }.
        [dearer] Den bliver dyrere efter kl. { $time }.
       *[none] { "" }
    }
# The same when that is tomorrow.
power-level-far =
    { $level ->
        [below] Under nul.
        [cheap] Billig.
        [high] Dyr.
       *[usual] Som normalt.
    } { $turn ->
        [cheaper] Den bliver billigere efter kl. { $time } i morgen.
        [dearer] Den bliver dyrere efter kl. { $time } i morgen.
       *[none] { "" }
    }
power-flat = Prisen er den samme hele tiden.
power-lowest = Laveste
power-lowest-at =
    { $price } { $day ->
        [tomorrow] i morgen kl.
       *[today] kl.
    } { $time }
# A sign before or after an amount, such as £2.30.
power-sign = { $amount } { $sign }

## What is in the price. It has to be true: a market price has neither tax nor transport.

power-adds =
    { $adds ->
        [tax] Med afgift, uden transport
        [transport] Med transport, uden afgift
        [both] Med afgift og transport
        [own] Dine egne priser
       *[nothing] Uden afgift og transport
    }
# Above the graph. $unit is such as "kr" or "ct".
power-adds-unit =
    { $unit } pr. kWh, { $adds ->
        [tax] med afgift, uden transport
        [transport] med transport, uden afgift
        [both] med afgift og transport
        [own] dine egne priser
       *[nothing] uden afgift og transport
    }

## The graph

# How far the prices are known.
power-until =
    { $day ->
        [tomorrow] Indtil i morgen kl. { $time }
       *[today] Indtil kl. { $time }
    }
power-until-midnight =
    { $day ->
        [tomorrow] Indtil midnat i morgen
       *[today] Indtil midnat
    }
power-graph = Prisen på strøm, time for time

## When to start something

power-job =
    { $job ->
        [wash] Vaskemaskine
        [car] Elbil
       *[dish] Opvaskemaskine
    }
# Such as "Dishwasher, 2 hours".
power-job-long =
    { $job ->
        [wash] Vaskemaskine
        [car] Elbil
       *[dish] Opvaskemaskine
    }, { $long }
power-start-now = Start nu
power-start =
    Start { $day ->
        [tomorrow] i morgen kl.
       *[today] kl.
    } { $time }
power-less = Cirka { $sum } mindre end nu
power-best-now = Det bliver ikke billigere foreløbig
power-too-long = Priserne er ikke kendt så længe endnu
power-remind = Påmind mig
power-reminds =
    Margo siger til { $day ->
        [tomorrow] i morgen kl.
       *[today] kl.
    } { $time }

## On the card and the message that tell it

power-tell =
    { $job ->
        [wash] Start vaskemaskinen nu
        [car] Oplad bilen nu
       *[dish] Start opvaskemaskinen nu
    }
power-tell-about = Strøm er billigst fra kl. { $from } til { $until }
power-missed =
    Den billigste tid for { $job ->
        [wash] vaskemaskinen
        [car] bilen
       *[dish] opvaskemaskinen
    } begyndte kl. { $time }. Margo var ikke i gang og kunne ikke sige til.

## Why there is no price

power-no-place = Vælg din by i widgettens indstillinger.
power-silent = Tjenesten med priserne svarer ikke. Margo bliver ved med at prøve.
power-outside = Margo finder ingen timepriser for { $city }. Skriv din egen pris og de billige timer i widgettens indstillinger, så siger den stadig, hvornår du skal starte.
power-outside-short = Ingen timepriser for { $city }. Skriv dine egne i indstillingerne.
power-untyped = Skriv din pris i widgettens indstillinger.

## Settings

power-source = Priser fra
power-source-own = Mine egne priser
power-source-search = Søg efter et land
# $area is a country or a part of it, $source a company or a website.
power-source-now = { $area }, fra { $source }.
# The conditions of the service for some countries.
power-source-private = { $area }, fra { $source }. Du må kun bruge disse priser til dig selv.
power-source-where = Priserne kommer af sig selv i 30 lande i Europa. Alle andre steder vælger du “Mine egne priser”.
power-source-outside = Ingen udgiver priser for { $city }, som Margo kan læse. De kommer af sig selv i 30 lande i Europa. Alle andre steder vælger du “Mine egne priser”.
power-has-all = Disse priser er allerede med afgift og transport.
power-add = Transport og gebyrer
# $unit is such as "kr" or "ct".
power-add-help = Lægges til hver kWh, før moms, i { $unit }. Beløbet står på din elregning.
power-tax = Moms
power-tax-help = I procent, af prisen og gebyrerne.
power-currency = Valuta
power-currency-search = Søg efter en valuta
power-usual = Normal pris
power-usual-help = Hvad en kWh koster dig, i { $unit }.
power-cheap = Billig pris
power-cheap-help = Lad feltet være tomt, hvis den altid koster det samme.
power-cheap-from = Billig fra
power-cheap-until = Billig indtil
# How long something runs, and how much it uses.
power-job-hours = Timer
power-job-energy = kWh

## Countries with prices of their own

power-in-at = Østrig
power-in-be = Belgien
power-in-bg = Bulgarien
power-in-ch = Schweiz
power-in-cz = Tjekkiet
power-in-de = Tyskland
power-in-dk = Danmark
power-in-ee = Estland
power-in-es = Spanien
power-in-fi = Finland
power-in-fr = Frankrig
power-in-gb = Storbritannien
power-in-gr = Grækenland
power-in-hr = Kroatien
power-in-hu = Ungarn
power-in-ie = Irland
power-in-it = Italien
power-in-lt = Litauen
power-in-lu = Luxembourg
power-in-lv = Letland
power-in-me = Montenegro
power-in-ni = Nordirland
power-in-nl = Holland
power-in-no = Norge
power-in-pl = Polen
power-in-pt = Portugal
power-in-ro = Rumænien
power-in-rs = Serbien
power-in-se = Sverige
power-in-si = Slovenien
power-in-sk = Slovakiet
