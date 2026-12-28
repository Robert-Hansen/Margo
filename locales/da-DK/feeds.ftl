### Stocks, news, GitHub and other widgets that read from the web.

feeds-choose-symbol = Vælg et symbol
feeds-stale = Forældet · Kunne ikke opdatere
feeds-remove-first = Fjern først en aktie (højst 8)

## What each widget asks for

feeds-ask-symbol = Symbol
feeds-ask-pair = Coinbase-par
feeds-ask-currencies = Valutapar
feeds-ask-rss = URL til RSS eller Atom
feeds-ask-repository = Ejer/repo
feeds-ask-package = Pakke
# Keep the signs | between the tasks.
feeds-ask-tasks = Opgaver adskilt med |
feeds-first-tasks = Planlæg | Kod | Gennemgå
feeds-ask-note = Note
feeds-first-note = Skriv en påmindelse
feeds-ask-calendar = Kalenderadresse (iCal)
feeds-ask-date = Dato ÅÅÅÅ-MM-DD

## Messages

feeds-address-start = Brug en adresse med https:// eller webcal://
feeds-check-calendar = Tjek kalenderadressen
feeds-check-format = Tjek kildens format
feeds-no-calendar = Denne adresse er ikke en kalender
feeds-invalid-rss = Ugyldig RSS eller Atom
feeds-no-headlines = Ingen overskrifter
feeds-invalid-response = Ugyldigt svar
feeds-no-data = Ingen data for denne kilde
feeds-no-answer = Intet svar. Tjek dit internet
feeds-not-found = Ikke fundet. Tjek navnet
feeds-too-often = Spurgt for ofte. Margo venter
feeds-broken = Tjenesten har et problem

## Values

feeds-delayed = Forsinket kurs
feeds-stars =
    { $count ->
        [one] { $count } stjerne
       *[other] { $count } stjerner
    }
feeds-forks =
    { $count ->
        [one] { $count } fork
       *[other] { $count } forks
    }
feeds-no-runs = Ingen kørsler
feeds-run-success = Bestået
feeds-run-failure = Fejlet
feeds-run-cancelled = Annulleret
feeds-run-skipped = Sprunget over
feeds-run-timed-out = Tog for lang tid
feeds-run-approval = Kræver godkendelse
feeds-run-done = Færdig
feeds-run-stale = Forældet
feeds-run-going = Kører
feeds-no-releases = Ingen udgivelser
feeds-no-pulls = Ingen åbne PR’er
feeds-downloads-week = Downloads  ·  Seneste uge

## Looking for a place or a company

feeds-search-company = Søg efter firma eller symbol
feeds-use-ticker = Brug symbolet { $typed }
feeds-search-unavailable = Søgning ikke tilgængelig

## Settings of a source

feeds-watchlist-empty = Føj først en aktie til listen
feeds-watchlist-search = Søg for at tilføje op til 8
feeds-watchlist-count =
    { $count ->
        [one] { $count } gemt
       *[other] { $count } gemte
    } · Tryk for at skifte
feeds-watchlist = Aktieliste
feeds-rotate = Skift mellem kurser
feeds-check = Kontrollér { $what }
feeds-other-calendar = En anden kalender
feeds-other-calendar-help = Kun til denne widget. Lad feltet stå tomt for at bruge den fra Forbindelser.
feeds-about-stocks = Yahoo Finance · Kurser kan være forsinkede
feeds-about-crypto = Coinbase · Ændring på 24 timer
feeds-about-exchange = Frankfurter · Daglige kurser
feeds-about-rss = HTTPS-feed · Tryk for at bladre
feeds-about-npm = npm · Sidste uge
feeds-about-repository = GitHub · Offentlige repositories
feeds-about-github = GitHub · Tryk for at bladre
feeds-refresh = Opdatér hver

## On the widget

feeds-stocks = Aktier
feeds-add-company = Tilføj et firma eller symbol
feeds-preview = Forhåndsvisning af kilden
feeds-state-stale = Forældet
feeds-state-updating = Opdaterer
feeds-state-fetched = Hentet
feeds-change-delayed = { $change } %  ·  Kan være forsinket
feeds-change-day = { $change } %  ·  24 t
