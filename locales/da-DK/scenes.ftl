### What happens by itself, and when.

scenes-not-saved = Kunne ikke gemme automatiske scener
scenes-switch-profile = Skift profil for en app

## What a line waits for, as the start of a sentence

scenes-when-game = Når et spil starter
scenes-when-call = Når et opkald i Discord begynder
# Times such as 08:00 and 16:00
scenes-when-time = Fra { $from } til { $to }
scenes-when-night = Ved solnedgang
scenes-when-day = Ved solopgang
scenes-when-home = Når nogen kommer hjem
scenes-when-away = Når alle er gået
scenes-when-app = Når en app er åben
# $name is a sensor, $level such as 85 °C
scenes-when-above = Når { $name } er over { $level }
scenes-when-below = Når { $name } er under { $level }
scenes-a-sensor = en sensor
scenes-when-meeting =
    { $count ->
        [0] Når et møde starter
        [one] { $count } minut før et møde
       *[other] { $count } minutter før et møde
    }
# $when is such as: At sunset. $what is such as: someone is home
scenes-if = { $when }, hvis { $what }
scenes-if-home = nogen er hjemme
scenes-if-weekday = det er en hverdag
scenes-if-calm = intet spil kører

## What to wait for, in the settings

scenes-when-words = automatisk regel udløser betingelse
scenes-kind-time = Et tidspunkt
scenes-kind-sun = Solnedgang eller solopgang
scenes-kind-people = Nogen kommer eller går
scenes-kind-game = Et spil
scenes-kind-app = En app
scenes-kind-call = Et opkald
scenes-kind-sensor = En sensor
scenes-kind-meeting = Et møde
scenes-game-help = Lægger mærke til spil, der fylder et display.
scenes-call-help = Lægger mærke til opkald i Discord. Forbind det først i Discord-widgetten.
scenes-from = Fra
scenes-until = Til
scenes-sun-help = Varer, til solen står op eller går ned igen på stedet for dit vejr.
scenes-comes = Kommer hjem
scenes-goes = Alle er gået
scenes-people-help = Personerne fra widgetten “Hvem er hjemme”.
scenes-app-help = Varer, så længe appen er åben. Åbn den nu for at finde den på listen.
scenes-side = Begynder, når den er
scenes-side-help = Slutter lidt senere, så det ikke skifter frem og tilbage.
scenes-above = Over
scenes-below = Under
scenes-level = Denne værdi
scenes-early = Hvor længe før
scenes-early-help = Varer, til mødet slutter.
scenes-less = Mindre
scenes-more = Mere

## What is missing before a line can work

scenes-needs-sun = Vejrtjenesten svarer ikke, så Margo ved endnu ikke, hvornår solen står op og går ned.
scenes-needs-place = Vælg først dit sted i vejr-widgetten.
scenes-needs-people = Vælg først, hvem der bor her, i widgetten “Hvem er hjemme”. Den kræver en UniFi-konsol.
scenes-needs-calendar = Forbind først din kalender under Forbindelser.

## Only if

scenes-only = Kun hvis
scenes-only-home = Nogen er hjemme
scenes-only-weekdays = Det er en hverdag
scenes-only-calm = Intet spil kører

## What happens then

scenes-then = Så
scenes-keep = Behold
scenes-open-screen = Åbn en skærm
scenes-lights-help = Sæt dem først op under Forbindelser.
scenes-which-light = Hvilket lys
scenes-all-lights = Alt lys
scenes-tell = Sig til
scenes-tell-help = Et kort ved siden af på displayet.
scenes-theme-help = På alle skærme, til det er forbi.
# A button
scenes-dim = Dæmp
scenes-dim-display = Dæmp displayet
scenes-touch-display-help = Et tryk vækker det.
scenes-button-help = Gør det, som knappen gør, én gang.
scenes-house = Scene derhjemme
scenes-house-help = Starter den én gang i Home Assistant.
scenes-back = Sæt alt tilbage bagefter
scenes-back-help = Skærmen, lydstyrken og lyset.

## The same, short

scenes-to-screen = Skærmen { $name }
scenes-to-volume = Lydstyrke { $level } %
scenes-to-dim = Mørkt display
scenes-to-lights = Lys { $level } %
