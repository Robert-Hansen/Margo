### Kodeagenter som Claude Code og Codex.

## Before it is set up

agents-help = Se, hvad dine kodeagenter laver, og svar dem her.
agents-port = Agenterne kan ikke nå denne Margo. Måske kører der en anden: luk den.
agents-no-door = Agenterne kan ikke nå Margo. Der kan ikke skrives i mappen .margo i din hjemmemappe, eller også er dens sti for lang.

## The list

agents-none = Ingen agent arbejder
agents-none-help = Start en, så dukker den op her.
agents-asks-count =
    { $count ->
        [one] 1 venter på dig
       *[other] { $count } venter på dig
    }
agents-question = Spørger dig om noget
agents-calm = Intet venter
agents-working = Arbejder, { $time }
agents-done = Færdig { $ago }
agents-failed = Stoppet med en fejl { $ago }
agents-terminal = Venter på dig i terminalen

## What an agent asks

agents-asks = { $name } spørger
agents-ask-run = Må jeg køre denne kommando?
agents-ask-read = Må jeg læse dette?
agents-ask-write = Må jeg ændre denne fil?
agents-ask-search = Må jeg søge efter dette?
agents-ask-web = Må jeg åbne denne adresse?
agents-ask-other = Må jeg gøre dette?
agents-folder = i mappen { $name }
agents-allow = Tillad
agents-deny = Afvis
agents-more =
    { $count ->
        [one] 1 linje mere at læse
       *[other] { $count } linjer mere at læse
    }
agents-long = For langt til at vise her.
agents-to-terminal = Spørg i terminalen

## What an agent did

agents-read = Læste { $what }
agents-write = Ændrede { $what }
agents-search = Søgte efter { $what }
agents-web = Kiggede på { $what }
agents-no-steps = Den har ikke brugt nogen værktøjer endnu.

## Limits

agents-limits = Hvad er der tilbage
agents-hours = 5 timer
agents-week = Denne uge
agents-again = Fuld igen { $when }

## Settings

agents-claude-help = Tilføjer kommandoer til indstillingerne i Claude Code, som fortæller Margo, hvad dine agenter laver. Agenter, der allerede kører, skal genstartes.
agents-codex-help = Tilføjer kommandoer til hooks.json i Codex. Codex beder dig derefter om at stole på dem: skriv /hooks der.
agents-limits-name = Grænser i Claude Code
agents-limits-help = Læser fra statuslinjen i Claude Code, hvor meget der er tilbage af dit abonnement. Kun for abonnementer.
agents-missing = Det er ikke blevet brugt på denne computer endnu.
agents-broken = Der er en fejl i dets indstillingsfil, så Margo lod den være.
agents-save = Dets indstillinger kunne ikke gemmes.
agents-taken = Claude Code har allerede din egen statuslinje, så Margo lod den være.
