### Smart lights.

## State of the connection

lights-count =
    { $count ->
        [one] { $count } lampe, rum eller stik
       *[other] { $count } lamper, rum og stik
    }
lights-press-button = Tryk på knappen
lights-not-connected = Dine lamper er ikke forbundet

## On the widget

lights-title = Lys
lights-none = Ingen lys fundet
lights-connect-help = Opret forbindelse til Philips Hue eller Home Assistant.
lights-all-off = Sluk alt
lights-none-on = Alt er slukket
lights-lit = { $lit } tændt
lights-all-on = Tænd alt

## Connecting

lights-token = Adgangstoken
