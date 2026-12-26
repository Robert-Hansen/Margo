### Profiles and the rules that switch them.

## Conditions

profiles-app-running = App er åben
profiles-app-focused = App er forrest
profiles-window-title = Titel på et vindue
profiles-app-not-running = App er lukket
profiles-focused-title = Titel på det forreste vindue
profiles-contains = Indeholder
profiles-starts-with = Begynder med
profiles-ends-with = Slutter med
profiles-exact-title = Præcis titel
profiles-regex = Regex

## Mistakes in an expression

profiles-regex-too-long = Forkort udtrykket til højst 1.024 byte.
profiles-regex-open-group = Tilføj en slutparentes ) for at afslutte gruppen.
profiles-regex-open-set = Tilføj en firkantet slutparentes ] for at afslutte sættet.
profiles-regex-extra = Fjern den ekstra ), eller tilføj en tilhørende (.
profiles-regex-nothing-to-repeat = Sæt tekst før * eller +, eller brug .* for vilkårlig tekst.
profiles-regex-too-hard = Udtrykket er for tungt. Gør det enklere.
profiles-regex-wrong = Tjek udtrykket.

## Menu of the tray icon

profiles-automatic-switching = Automatisk skift

## Making and removing

profiles-copy = { $name } kopi
profiles-imported = Importeret
profiles-not-created = Kunne ikke oprette profilen
profiles-no-default = Standardprofilen er ikke tilgængelig
profiles-deleted = Profilen er slettet
profiles-files-remain = Profilen er fjernet, men nogle filer er der stadig
profiles-remove-rule-question = Fjern denne regel?
profiles-remove-rule = Fjern regel
profiles-rule-removed = Reglen er fjernet
profiles-delete-question = Slet profilen?
profiles-delete-help = Dens skærme, widgets, regler og genvej bliver fjernet.
profiles-delete = Slet profil
profiles-new = Ny profil
profiles-duplicate = Duplikér profil
profiles-rename = Omdøb profil
profiles-import = Importér profil
profiles-name = Profilens navn
profiles-name-unique = Brug et navn på højst 32 tegn, som ingen anden profil har.
profiles-name-help = Vælg et navn på højst 32 tegn.
profiles-create = Opret
profiles-name-needed = Skriv et navn, som ingen anden profil har

## A rule

profiles-switch-to-profile = Skift til profil
profiles-match = Søg efter
profiles-regex-example = Eksempel: Zoom|Teams
profiles-enter-title = Skriv titlens tekst
profiles-enter-app = Navnet på appens fil
profiles-open-windows = Åbne vinduer
profiles-running-apps = Kørende apps
profiles-choose-window = Vælg vindue
profiles-choose-app = Vælg app
profiles-search-windows = Søg i vinduestitler
profiles-search-apps = Søg i kørende apps
profiles-save-rule = Gem regel
profiles-add-rule = Tilføj regel
profiles-incomplete = Udfyld betingelserne, og vælg en profil
profiles-regex-help = Zoom|Teams finder et af ordene.  .* finder vilkårlig tekst.
profiles-regex-ends = Brug ^ for begyndelsen og $ for slutningen af en titel.
profiles-try-example = Prøv et eksempel
profiles-no-window = Ingen åbne vinduer passer
profiles-windows =
    { $count ->
        [one] 1 åbent vindue passer
       *[other] { $count } åbne vinduer passer
    }
profiles-regex-invalid = Ugyldigt udtryk · { $msg }
profiles-running-help = Gælder, så længe appen kører, også når du skifter vindue.
profiles-not-running-help = Gælder, når appen er lukket. Sæt den under mere præcise regler.
profiles-focused-help = Gælder kun, når appen er forrest.
profiles-title-help = Passer til titlen på ethvert synligt vindue. Store og små bogstaver er ens.
profiles-focused-title-help = Kun det forreste vindue tæller. Forhåndsvisningen tjekker alle åbne vinduer.
profiles-edit-rule = Redigér regel
profiles-new-rule = Ny regel
profiles-match-label = Kræv
profiles-all = Alle
profiles-any = Én af dem
profiles-add-condition = +  Betingelse
profiles-condition = Betingelse { $number }
profiles-remove-condition = Fjern betingelse
profiles-needs-value = Mangler en gyldig værdi
profiles-empty-condition = Tom betingelse
profiles-edit-condition = Redigér betingelse { $number }
profiles-any-help = Mindst én betingelse skal passe.
profiles-all-help = Alle betingelser skal passe på samme tid.
profiles-other-first = Regel { $number } har forrang.
profiles-this-first = Denne regel har forrang.
profiles-same-conditions = Samme betingelser som regel { $number }. { $winner }
profiles-switch-to = Skift til
profiles-rule-moved = Reglen er flyttet

## The list of rules

profiles-priority = Prioritet { $number }
profiles-priority-help = Prioritet { $number }. Flyt reglen med pil op og ned
profiles-drag-help = Træk, eller tryk på ↑ eller ↓ for at ændre prioriteten
profiles-default-profile = { "   " }·   Standardprofil
profiles-invalid-saved = Den gemte profil er ugyldig

## Switching

profiles-not-saved = Kunne ikke gemme profilerne
profiles-not-read = Kan ikke læse profiles.json
profiles-no-layout = Profilens layout er ikke tilgængeligt
profiles-finish-editing = Afslut redigeringen, før du skifter

## Files

profiles-export = Eksportér profil

## The page

profiles-active = Aktiv profil
profiles-find = Find en profil
profiles-auto = Auto
profiles-manage = Administrér profiler
profiles-actions = Profilhandlinger
profiles-automatic-on-help = Bruger den første regel, der passer, eller går tilbage til standardprofilen.
profiles-automatic-off-help = Beholder den valgte profil, til du slår dette til.
profiles-automatic-words = skift forsinkelse sekunder
profiles-no-delay = Ingen forsinkelse
profiles-delay = Forsinkelse ved skift
profiles-words = omdøb dupliker slet importér eksportér
profiles-rules-words = automatisk skift kørende app i fokus vindue titel
profiles-resume = Genoptag automatisk skift

## The list in the main window

profiles-chosen-by-you = Valgt af dig. Automatisk lader reglerne vælge.
profiles-chosen-by-margo = Valgt af dine regler.

## A rule in words

profiles-when = Når { $what }
profiles-is-open = { $app } er åben
profiles-is-in-front = { $app } er forrest
profiles-is-closed = { $app } er lukket
profiles-window-has = et vindue har “{ $text }” i titlen
profiles-front-window-has = det forreste vindue har “{ $text }” i titlen
profiles-both = { $a } og { $b }
profiles-either = { $a } eller { $b }
profiles-to-profile = Profilen { $name }
profiles-same-above = En linje ovenfor venter på det samme
profiles-active-now = Aktiv nu
profiles-order = Når flere passer på én gang, gælder den øverste. Træk for at ændre rækkefølgen.
profiles-otherwise = Ellers
profiles-otherwise-help = Margo bliver på denne profil.
profiles-show-all = Alle profiler
profiles-rules-wait = Du har valgt profilen { $name }, så reglerne for andre profiler venter.
