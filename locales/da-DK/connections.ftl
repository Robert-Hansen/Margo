### Connections: accounts and services.

connections-open-on-display = Åbn på displayet
connections-overlay-off = Dine widgets er skjult
connections-overlay-help = Vis widgets på displayet for at oprette forbindelse.
connections-signed-in = Logget ind
connections-saved = Gemt
connections-not-signed-in = Ikke logget ind
connections-music-help = Musik kan også afspilles uden en konto.
connections-not-open = Ikke åben
connections-music-open = Åbn Musik på displayet for at logge ind.
connections-paused = Slået fra i Forbindelser
connections-connection = Forbindelse
connections-open = Åbn Forbindelser
connections-calendar-help = Google: Hemmelig adresse i iCal-format. Outlook: Udgiv kalender, ICS-link.

## The list

connections-help = Sæt dem op én gang. Alle widgets, knapper og scener kan bruge dem.
connections-add = Tilføj forbindelse
connections-empty = Få det med, du bruger
connections-empty-help = Se dine opkald, din kalender og dit lys på displayet. Margo opretter kun forbindelse til det, du tilføjer.
connections-use = Brug { $name }
connections-change = Skift { $name }
connections-not-saved = Kunne ikke gemme dine forbindelser
connections-looking = Ikke fundet. Margo leder videre.
connections-stopped = Ikke fundet. Margo er holdt op med at lede.
connections-enter-password = Indtast adgangskode
connections-enter-token = Indtast adgangstoken
connections-change-link = Skift link
connections-sign-in = Log ind
connections-overlay-on = Vis widgets
connections-overlay-waits = Venter, til widgets vises.

## Adding one

connections-pick = Tilføj en forbindelse
connections-search = Søg i forbindelser
connections-search-hint = Søg efter navn, eller hvad den skal bruges til, f.eks. lys
connections-added = Tilføjet
connections-instead = I stedet for { $name }.
connections-nothing = Intet fundet for “{ $text }”
connections-nothing-help = Tjek stavningen, eller søg efter, hvad den gør. Margo understøtter den måske ikke endnu.
connections-group-calls = Opkald og streaming
connections-group-lights = Lys og hjem
connections-group-work = Arbejde
connections-group-music = Musik

## Setting one up

connections-all = Alle forbindelser
connections-connect-title = Forbind { $name }
connections-fill-in = Der sker intet, før du udfylder dette.
connections-kept = Gemmes i dit systems adgangskodelager.
connections-saved-help = Lad feltet være tomt for at beholde den, du har.
connections-replaces = Du bruger { $old } nu. Margo har ét lyssystem ad gangen, så { $new } tager over, når der er forbindelse.

## Removing one

connections-remove = Fjern { $name }
connections-remove-help = Glemmer adresse, adgangskode og login. Widgets, der bruger den, bliver, men viser intet.
connections-remove-question = Fjern { $name }?
connections-remove-uses =
    { $widgets ->
        [0] { $scenes ->
            [one] 1 scene bruger den. Den bliver, hvor den er, og virker igen, når du tilføjer den.
           *[other] { $scenes } scener bruger den. De bliver, hvor de er, og virker igen, når du tilføjer den.
        }
        [one] { $scenes ->
            [0] 1 widget bruger den. Den bliver, hvor den er, og virker igen, når du tilføjer den.
            [one] 1 widget og 1 scene bruger den. De bliver, hvor de er, og virker igen, når du tilføjer den.
           *[other] 1 widget og { $scenes } scener bruger den. De bliver, hvor de er, og virker igen, når du tilføjer den.
        }
       *[other] { $scenes ->
            [0] { $widgets } widgets bruger den. De bliver, hvor de er, og virker igen, når du tilføjer den.
            [one] { $widgets } widgets og 1 scene bruger den. De bliver, hvor de er, og virker igen, når du tilføjer den.
           *[other] { $widgets } widgets og { $scenes } scener bruger den. De bliver, hvor de er, og virker igen, når du tilføjer den.
        }
    }
connections-remove-detail = Margo glemmer adresse, adgangskode og login.
connections-remove-pause = Slå den fra på listen, hvis den kun skal holde pause.
connections-keep = Behold den

## Errors

connections-overlay-why = Den forbinder gennem displayet, så dine widgets skal vises der.
connections-save-help = Margo kunne ikke gemme sine indstillinger. Tjek, at disken ikke er fuld, og prøv igen.
connections-no-answer = Intet svar
connections-no-answer-help = Tjek, at den kører, og prøv igen.

## Discord

connections-discord-about = Se dit opkald, slå mikrofonen fra, og deltag i kanaler.
connections-discord-words = stemme chat mikrofon venner opkald
connections-discord-step1 = Start Discord på denne computer.
connections-discord-step2 = Tryk på Forbind her.
connections-discord-step3 = Vælg Godkend i Discords vindue.
connections-discord-busy = Venter på dig i Discord
connections-discord-closed = Discord er lukket
connections-discord-open = Åbn Discord på denne computer, og prøv igen.
connections-discord-stopped = Discord er lukket. Åbn det først.
connections-discord-denied = Discord gav ikke tilladelse
connections-discord-denied-help = Tryk på Forbind igen, og vælg Godkend i Discords vindue.

## OBS

connections-obs-about = Optag, stream og skift scener.
connections-obs-words = studio optagelse streaming video
connections-obs-step1 = Åbn Værktøjer i OBS, og derefter WebSocket Server Settings.
connections-obs-step2 = Slå serveren til, og vælg Vis forbindelsesinfo.
connections-obs-step3 = Kopiér adgangskoden til feltet her.
connections-obs-address = Lad den stå, når OBS kører på denne computer.
connections-obs-password-hint = Fra OBS
connections-obs-busy = Leder efter OBS
connections-obs-closed = OBS er ikke åbent
connections-obs-refused = OBS afviser adgangskoden.
connections-obs-refused-help = OBS afviste adgangskoden. Kopiér den igen fra forbindelsesinfo.
connections-obs-lost = OBS svarer ikke
connections-obs-lost-help = Tjek, at OBS er åbent, og at dets WebSocket-server er slået til.

## Twitch

connections-twitch-about = Se, hvem der er live, læs chats, og styr din egen stream.
connections-twitch-words = stream chat live raid afstemning reklamer klip
connections-twitch-step1 = Tryk på Forbind her. Så vises en kode.
connections-twitch-step2 = Åbn Twitchs side, og log ind dér.
connections-twitch-step3 = Tjek, at koden er den samme, og vælg Authorize.
connections-twitch-busy = Venter på dig hos Twitch
connections-twitch-code = Twitch spørger efter denne kode:
connections-twitch-open = Åbn Twitch
connections-twitch-app = Denne version kan ikke logge ind på Twitch
connections-twitch-app-help = Den er bygget uden det nummer, som Twitch giver apps. Dokumentet om forbindelser fortæller, hvordan man får et.
connections-twitch-denied = Twitch gav ikke tilladelse
connections-twitch-denied-help = Tryk på Forbind igen, og vælg Authorize på Twitchs side.
connections-twitch-late = Koden er for gammel
connections-twitch-late-help = Tryk på Forbind igen for at få en ny.

## UniFi

connections-unifi-about = Dit netværk, wi-fi til gæster, kameraer, døre og rum.
connections-unifi-words = ubiquiti netværk internet wifi wi-fi router switch kamera dørklokke protect sensor gæst
connections-unifi-step1 = Åbn din UniFi-konsol i browseren.
connections-unifi-step2 = Lav en API-nøgle under Settings, Control Plane, Integrations.
connections-unifi-step3 = Kopier den ind i feltet her.
connections-unifi-address-help = Konsollens adresse på dit eget netværk.
connections-unifi-key = API-nøgle
connections-unifi-key-help = Margo gemmer den i computerens adgangskodelager og sender den kun til denne konsol.
connections-unifi-busy = Leder efter din konsol
connections-unifi-bad-address = Skriv adressen på dit eget netværk, for eksempel 192.168.1.1.
connections-unifi-bad-key = UniFi afviste nøglen. Kopier hele nøglen, eller lav en ny.
connections-unifi-no-answer = Tjek adressen, og at computeren er på samme netværk.

## Philips Hue and Home Assistant

connections-lights-about = Tænd, sluk og dæmp dit lys.
connections-lights-words = lys lamper pærer stikkontakter smart hjem
connections-hue-step1 = Tryk på Find min bridge.
connections-hue-step2 = Tryk på den runde knap på din bridge.
connections-hue-address = Bridge-adresse
connections-hue-address-hint = Findes automatisk
connections-hue-address-help = Kun nødvendig, når Margo ikke kan finde din bridge.
connections-hue-press = Find min bridge
connections-hue-busy = Leder efter din bridge
connections-hue-button = Tryk nu på knappen på din bridge
connections-hue-removed = Din bridge kender ikke længere Margo.
connections-hue-changed = En anden enhed svarer på din bridges adresse.
connections-hue-none = Ingen bridge fundet
connections-hue-none-help = Tjek, at den har strøm og er på samme netværk som denne computer. Eller indtast dens adresse nedenfor.
connections-hue-late = Der blev ikke trykket på knappen i tide
connections-hue-late-help = Tryk på Prøv igen, og derefter på den runde knap på din bridge.
connections-home-step1 = Åbn din profil i Home Assistant, og derefter Sikkerhed.
connections-home-step2 = Lav et langtidsholdbart adgangstoken.
connections-home-step3 = Kopiér det til feltet her.
connections-home-address = Den adresse, du åbner i din browser.
connections-home-address-start = Start adressen med http:// eller https://, og brug https:// uden for dit hjem.
connections-home-token-hint = Fra din profilside
connections-home-busy = Leder efter Home Assistant
connections-home-refused = Adgangstokenet blev afvist.
connections-home-refused-help = Home Assistant afviste adgangstokenet. Lav et nyt, og kopiér det hele.
connections-home-lost = Home Assistant svarer ikke
connections-home-lost-help = Tjek adressen, og at Home Assistant kører.

## Calendar

connections-calendar-words = aftaler møder begivenheder google outlook ical
connections-calendar-step1 = Google: Åbn indstillingerne for din kalender, og kopiér den hemmelige adresse i iCal-format.
connections-calendar-step2 = Outlook: Åbn Delte kalendere, udgiv kalenderen, og kopiér ICS-linket.
connections-calendar-link = Kalenderlink
connections-calendar-link-help = Alle med dette link kan læse din kalender.
connections-calendar-busy = Læser din kalender
connections-calendar-broken = Linket er ikke længere en kalender.
connections-calendar-start = Start linket med https:// eller webcal://
connections-calendar-wrong = Linket er ikke en kalender. Google: Brug den hemmelige adresse i iCal-format.
connections-calendar-lost = Kalenderen svarer ikke. Tjek linket og din internetforbindelse.

## YouTube Music

connections-music-about = Dine egne playlister og likes.
connections-music-words = sange konto google
connections-music-step1 = Vis widgets på displayet.
connections-music-step2 = Tryk på Åbn på displayet.
connections-music-step3 = Log ind på displayet.
connections-music-busy = Venter på dig ved displayet
connections-music-signed-out = Logget ud.
connections-music-not-open = Forbinder, når Musik er åben.
