### The page Backup: saving screens and profiles to a file, and bringing them back.

## What to save

backup-question = Hvad vil du gemme?
backup-everything = Alt
backup-some = Kun nogle skærme
backup-save = Gem sikkerhedskopi
backup-save-screens =
    { $count ->
        [one] Gem 1 skærm
       *[other] Gem { $count } skærme
    }
# A number of screens, such as "5 screens, in use now".
backup-in-use = { $text }, i brug nu
backup-open-now = Åben nu
backup-unreadable = Kan ikke læses
backup-about-profiles =
    { $count ->
        [one] Din profil med dens skærme og regler, dine indstillinger og genveje.
       *[other] Alle { $count } profiler med deres skærme og regler, dine indstillinger og genveje.
    }
backup-about-one = Alle skærme samt indstillinger, udseende og genveje.
backup-no-passwords = Adgangskoder og logins er aldrig i filen.
backup-chosen = { $chosen } af { $count } skærme valgt
backup-part = { $chosen } af { $count }
backup-choose-all = Vælg alle
backup-about-screens = Kun disse skærme, til at dele eller bruge på en anden computer.
backup-left-out = Dine egne billeder, videoer, noter, lister, timere og links er ikke med.
backup-saved = Sikkerhedskopien er gemt
backup-no-dialog = Kunne ikke åbne vinduet til at vælge en fil

## Bringing back

backup-bring-back = Hent tilbage
backup-open = Åbn en fil
backup-open-help = Se først, hvad der er i den. Vælg så, hvad du vil tilføje, eller erstat alt.
backup-copies-help = Margo kopierer alt før hver opdatering, og før du erstatter alt. De nyeste to bliver.
backup-no-copies = Ingen kopier endnu. Den første bliver lavet ved næste opdatering, eller når du erstatter alt.

## What is inside a file

backup-take = Hvad skal Margo tage fra filen?
backup-file = { $name }, gemt { $day } { $year }.
backup-file-undated = { $name }.
backup-profiles =
    { $count ->
        [one] 1 profil
       *[other] { $count } profiler
    }
# Both are numbers, such as "3 profiles, 14 screens."
backup-holds = { $profiles }, { $screens }.
backup-holds-screens = { $screens }.
backup-from-one = { $screens } fra én profil.
backup-add-profiles = Tilføj profiler
backup-add-screens = Tilføj skærme
backup-replace = Erstat alt
backup-replace-profile = Erstat en profil
backup-replace-named = Erstat { $name }
backup-add-profiles-help = De bliver nye profiler, og dine egne forbliver, som de er. Deres regler for skift følger med, under dine egne. Et navn, du allerede bruger, får et tal, for eksempel Arbejde 2.
backup-add-count =
    { $count ->
        [one] Tilføj 1 profil
       *[other] Tilføj { $count } profiler
    }
backup-choose-profile = Vælg en profil
backup-add-screens-help = De kommer ind i { $name }, som er profilen i brug nu, efter de skærme, du har der. Intet af dit eget bliver ændret.
backup-add-screens-one = De kommer efter de skærme, du har. Intet af dit eget bliver ændret.
backup-add-screens-count =
    { $count ->
        [one] Tilføj 1 skærm
       *[other] Tilføj { $count } skærme
    }
backup-replaces =
    { $mine ->
        [one] Dette erstatter din profil
       *[other] Dette erstatter alle dine { $mine } profiler
    } { $count ->
        [one] med den ene i filen,
       *[other] med de { $count } i filen,
    } herunder skærme, regler, indstillinger og genveje. Margo genstarter, og dine widgets er skjult, indtil du viser dem igen. Gendan kun sikkerhedskopier, du stoler på.
backup-replaces-one = Denne ældre fil rummer én profil. Den erstatter skærmene og udseendet i { $name }, som er profilen i brug nu. Dine andre profiler bliver. Margo genstarter, og dine widgets er skjult, indtil du viser dem igen. Gendan kun sikkerhedskopier, du stoler på.
backup-keeps-copy = Margo gemmer først en kopi af det, du har nu, under Automatiske kopier, så du kan gå tilbage.
backup-missing =
    { $count ->
        [one] 1 billede eller video er ikke på denne computer. Dets widget kommer med uden indhold, og du kan vælge en ny fil i widgettens indstillinger.
       *[other] { $count } billeder og videoer er ikke på denne computer. Deres widgets kommer med uden indhold, og du kan vælge nye filer i hver widgets indstillinger.
    }
backup-left =
    { $count ->
        [one] 1 widget kommer med uden indhold. Filer med kun nogle skærme udelader billeder, noter, lister, timere og links.
       *[other] { $count } widgets kommer med uden indhold. Filer med kun nogle skærme udelader billeder, noter, lister, timere og links.
    }
backup-buttons =
    { $count ->
        [one] 1 knap, der åbner en app, trykker på en genvej eller går ind i en kanal, skal sættes op igen. En fil tager dem aldrig med.
       *[other] { $count } knapper, der åbner apps, trykker på genveje eller går ind i kanaler, skal sættes op igen. En fil tager dem aldrig med.
    }

## Files that cannot be used

backup-bad = Margo kan ikke læse filen
backup-not-margo = { $name } er ikke en sikkerhedskopi fra Margo, eller den er beskadiget.
backup-damaged = { $name } er en sikkerhedskopi fra Margo, men en del af den er beskadiget.
backup-too-large = { $name } er for stor til at være en sikkerhedskopi fra Margo.
backup-unreadable-help = { $name } kunne ikke åbnes. Den er måske flyttet, eller et andet program bruger den.
backup-newer = Filen er fra en nyere Margo
backup-newer-help = Den er gemt med Margo { $version }, og du har { $current }. Opdatér Margo, og åbn så filen igen.
backup-newer-unnamed = Opdatér Margo, og åbn så filen igen.
backup-nothing-changed = Intet blev ændret.
backup-another-file = Vælg en anden fil
backup-go-updates = Gå til Opdateringer

## What happened

backup-not-saved = Sikkerhedskopien blev ikke gemt
backup-not-saved-help = Margo kan ikke skrive i den mappe, eller disken er fuld. Der er ikke sket noget med dine skærme.
backup-another-place = Vælg et andet sted
backup-damaged-profile = { $name } kan ikke læses
backup-damaged-profile-help = Intet blev gemt, fordi den profil ville mangle. Du kan stadig gemme skærme fra de andre eller gendanne en automatisk kopi.
backup-no-list = Listen over dine profiler kan ikke læses
backup-no-list-help = Intet blev gemt. Du kan gendanne en automatisk kopi.
backup-copy-failed-help = Intet blev ændret. Du kan stadig bruge en anden kopi eller åbne en sikkerhedskopi.
backup-not-replaced = Intet blev erstattet
backup-not-replaced-help = Alt er som før. Disken er måske fuld.
backup-busy = En opdatering kommer først
backup-busy-help = Intet blev ændret, og opdateringen venter stadig. Genstart Margo for at gøre den færdig, og prøv så igen.
backup-not-added = Intet blev tilføjet
backup-not-added-help = Margo kan ikke skrive sine indstillinger, eller disken er fuld. Alt er som før.
backup-not-undone = Ikke alt kunne fortrydes
backup-not-undone-help = Margo kan ikke skrive sine indstillinger, eller disken er fuld.
backup-profiles-added =
    { $count ->
        [one] 1 profil er tilføjet
       *[other] { $count } profiler er tilføjet
    }
backup-screens-added =
    { $count ->
        [one] 1 skærm er tilføjet
       *[other] { $count } skærme er tilføjet
    }
backup-replaced = Din sikkerhedskopi er på plads
backup-undone = Fortrudt
