### The pages Log and About in Preferences, and the dialog Report a problem.

## What is wrong now

support-problems =
    { $count ->
        [one] { $count } problem lige nu
       *[other] { $count } problemer lige nu
    }
support-music = YouTube Music afspiller ikke.
support-music-why = En VPN er som regel årsagen.
support-sound = Margo kan ikke styre lyden.
support-crash = Margo gik ned og startede igen.
support-crash-why = Fejlene i loggen fortæller mere.
support-what-to-do = Hvad kan jeg gøre?

## The level of a line, and of all lines like it

support-error = Fejl
support-warning = Advarsel
support-info = Info
support-debug = Debug

## Which lines

support-problem-lines = Problemer
support-timeline = Tidslinje
support-from-to = { $from } til { $to }
support-hour = Time
support-all-time = Alt
support-all-parts = Vis alle dele
support-search = Søg i loggen
support-filter = Filtrér
support-highlight = Fremhæv
support-no-lines = Ingen linjer passer.
support-lines-of = { $count } af { $total } linjer
support-matches =
    { $count ->
        [one] { $count } resultat
       *[other] { $count } resultater
    }
support-match-of = { $number } af { $count }
support-before = Forrige resultat
support-after = Næste resultat

## What the parts of Margo in the time line do

support-part-app = Margo selv og indstillingerne
support-part-displays = Displays, og hvad de viser
support-part-music = Afspilning af musik
support-part-media = Billeder og videoer
support-part-sensors = Lyd og målinger fra computeren
support-part-weather = Vejrudsigten
support-part-connections = Discord, lys og andre tjenester
support-part-updates = Nye versioner af Margo
support-part-guard = Starter Margo igen efter et nedbrud

## Below the lines

support-selected = Valgt linje
support-level-in = { $level } i { $part }
support-copy-line = Kopiér linje
support-lines = Linjer
support-resize = Tidslinjens højde
support-resize-help = Træk for at ændre højden, dobbeltklik for at nulstille
support-newest = Gå til nyeste
support-folder = Åbn mappe
support-copy = Kopiér log
support-copied = Kopieret

## The dialog that explains how to report a problem

support-report = Meld et problem
support-report-public = Det gør du i en sag på GitHub. Sagen er offentlig, og dem, der laver Margo, svarer i den.
support-report-sign-in-step = Log ind på GitHub
support-report-sign-in-help = Sager samles på GitHub, så du skal bruge en konto. Det er gratis og tager to minutter.
support-report-join = Opret en konto
support-report-sign-in = Log ind
support-report-copy-step = Kopiér loggen
support-report-copy-help = Den viser, hvad Margo gjorde før problemet. Dit navn og dine filer, links, konti og sange er fjernet.
support-report-copied =
    { $count ->
        [one] Kopieret, { $count } linje
       *[other] Kopieret, { $count } linjer
    }
support-report-read = Læs den først
support-report-open-step = Åbn sagen, og gør den færdig
support-report-open-help = Margo har udfyldt din version og din computer. Skriv, hvad der skete, indsæt loggen med { $keys }, og tryk til sidst på Create.
support-report-open = Åbn sagen på GitHub
support-report-no-project = Margo har ikke en side på GitHub endnu. Gem den kopierede log så længe.
support-report-form = Sådan ser sagen ud
support-report-title = Titel
support-report-what = Hvad skete der?
support-report-how = Hvordan kan vi få det til at ske?
support-report-computer = Din computer og Margo
support-report-errors = Seneste fejl
support-report-log = Log
support-report-write = Du skriver
support-report-filled = Udfyldt
support-report-paste = Du indsætter

## The page About

support-about-tagline = Widgets til dit andet display
support-about-version = Version { $version }, { $channel }
support-stable = Stabil
support-nightly = Natlig
support-about-this-computer = Denne computer
support-about-copy = Kopiér
support-about-build = Byggeversion
support-about-system = System
support-about-graphics = Grafik
support-about-displays = Displays
support-about-display = { $width } × { $height } ved { $scale } %
support-about-source = Bygget fra kildekoden
support-about-unknown = Ukendt
support-about-help = Hjælp og projekt
support-about-report-help = Send en rapport med loggen.
support-about-project = Vejledning og kildekode
support-about-license = Margo er fri software under GPL 3.0.
support-about-guide = Vejledning
support-about-github = GitHub
support-about-made = Lavet med
support-about-made-help = Rune, rodio, Symphonia og andre åbne projekter. Vejr fra Open-Meteo, sangtekster fra LRCLIB.
support-about-credits = Bidrag
support-about-licenses = Open source-licenser
support-about-update = Opdatér til { $version }
support-about-problem = Noget virker ikke
