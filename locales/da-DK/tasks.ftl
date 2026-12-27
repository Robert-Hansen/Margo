### Open apps and what they use.

tasks-file-explorer = Stifinder
tasks-rest-windows = Windows og resten
tasks-others =
    { $many ->
        [one] 1 anden
       *[other] { $many } andre
    }
tasks-rest-system = Systemet og resten
tasks-open-for = Åben i { $time }
tasks-legend-size = Større felt, mere hukommelse
tasks-legend-color = Varmere felt, mere CPU
tasks-apps-open =
    { $count ->
        [one] 1 app åben
       *[other] { $count } apps åbne
    }
tasks-show-more = Vis flere apps
tasks-rest = Resten
tasks-down = Ned
tasks-up = Op
tasks-all-together = Alle apps tilsammen
tasks-looking = Ser på dine apps
tasks-disk = Disk
# Above a narrow column, so keep it short.
tasks-memory = RAM

## One app

tasks-of-processor = af processoren
tasks-of-graphics = af grafikkortet
tasks-of-memory = af hukommelsen
tasks-not-open = Den er ikke åben
tasks-choose-another = Vælg en anden app
tasks-not-open-help = Forbruget vises her, når den er åben igen.
tasks-keep = Behold appen
tasks-which = Hvilken app?

## Apps that stopped responding

tasks-is-stuck = svarer ikke
tasks-for = I { $time }
tasks-more-stuck =
    { $more ->
        [one] { $more } mere svarer ikke
       *[other] { $more } flere svarer ikke
    }
tasks-unsaved = Arbejde, der ikke er gemt, kan gå tabt
tasks-hold-to-close = Hold nede for at lukke
tasks-not-known = Kendes ikke her
tasks-not-known-help = Dette system fortæller ikke andre programmer, hvilke apps der ikke svarer.
tasks-waiting-for = Venter på { $name }
tasks-more-time = Den får lidt mere tid.
tasks-all-respond = Alle apps svarer
tasks-count-open =
    { $count ->
        [one] { $count } åben
       *[other] { $count } åbne
    }

## List of apps

tasks-state = Tilstand
tasks-sort-by = Sortér efter { $what }
tasks-network = Hele pc’ens netværk: { $down } ned, { $up } op

## Details of an app

tasks-all = Alle apps
tasks-back = Tilbage til alle apps
tasks-running-for = Har kørt i { $time }
tasks-stuck-for = Har ikke svaret i { $time }
tasks-state-open-for = { $state }, åben i { $time }
tasks-minute-ago = For 1 minut siden
tasks-top-line = Øverste linje er { $top } %
tasks-to-front = Vis forrest
tasks-less-power = Giv den mindre kraft
tasks-full-power = Giv den fuld kraft
tasks-others-first = Andre apps kommer først nu
tasks-has-full-power = Den har fuld kraft igen
tasks-keep-holding = Bliv ved med at holde nede for at lukke den
tasks-asked = Har bedt den om at lukke

## State of an app

tasks-minimized = Minimeret
tasks-background = I baggrunden

## How long

tasks-under-minute = under et minut
tasks-the-system = Systemet
tasks-not-allowed = { $system } tillod det ikke
