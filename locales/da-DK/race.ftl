### The lap, the car and its tyres, while a racing game runs.

## Until a game tells something. $port is such as 20777.

race-none = Intet løb
race-none-about = Start F1 25. Åbn telemetri i spillets indstillinger, og slå UDP-telemetri til med porten { $port }.
race-none-away = Start F1 25. Åbn telemetri i spillets indstillinger, og slå UDP-telemetri til med denne computers adresse og porten { $port }.
race-taken = Et andet program lytter
race-taken-about = Kun ét program kan bruge porten { $port }. Luk det andet, eller vælg en anden port i widgettens indstillinger og i spillet.

## The lap

race-lap = Omgang { $lap }
race-lap-of = Omgang { $lap } af { $all }
# Below how far the lap is ahead of or behind another one, such as −0.284.
race-faster = Hurtigere end din bedste omgang
race-slower = Langsommere end din bedste omgang
race-faster-than = Hurtigere end omgang { $lap }
race-slower-than = Langsommere end omgang { $lap }
race-first = Kør en hel omgang at sammenligne med
race-this = Denne omgang
race-best = Bedste omgang
race-last = Seneste omgang
race-place = Placering
race-place-of = { $place } af { $cars }
race-fuel = Brændstof
# How long the fuel lasts. $laps is such as 9.2.
race-laps = { $laps } omgange

## The car

# How fast the engine turns, in turns each minute.
race-revs = { $revs } omdr./min.
race-tyres = Dæk
race-front-left = Venstre for
race-front-right = Højre for
race-rear-left = Venstre bag
race-rear-right = Højre bag
# $wheel is one of those above.
race-hot-one = { $wheel } er for varmt
race-hot-more = { $count } dæk er for varme
# How much of a tyre is not used up.
race-left = { $left } % tilbage
race-life =
    { $laps ->
        [one] Holder { $laps } omgang mere
       *[other] Holder { $laps } omgange mere
    }
race-show-car = Vis bilen
race-show-tyres = Vis dækkene

## Settings

race-setting-place = Spillet kører på
race-setting-place-help = På en anden computer eller en konsol skal du skrive denne computers adresse i spillet. Din firewall spørger måske, om Margo må lytte.
race-setting-here = Denne computer
race-setting-away = Noget andet
race-setting-port = Port
race-setting-port-help = Den samme som i spillets telemetri-indstillinger.
race-setting-hot = Dæk er for varme fra
race-setting-hot-help = I grader celsius inde i dækket. Det afhænger af dækkene og af, hvordan du kører.
race-setting-speed = Fart
