### Says where the internet is slow: at home, at the provider or at the other end.

## Whose fault it is. Large, so keep it short.

lag-fine = Alt er godt
# ping or ip is not installed. Only on Linux.
lag-helpless = Program mangler
lag-offline = Intet netværk
lag-home = Det er dig
lag-provider = Det er din udbyder
lag-vpn = Det er din VPN
# Somewhere behind the router.
lag-outside = Det er ikke dig
lag-server = Det er dem
lag-silent = Intet svar
lag-unknown = Ukendt server
# Below it. $time is such as 20:41.
lag-since = Siden { $time }

## What is wrong. $lost of $asked answers did not come back.

lag-fine-about = Svarene kommer hurtigt, og ingen går tabt.
lag-helpless-about = Installer iputils-ping og iproute2, som måler vejen. Så går den selv i gang.
lag-offline-about = Computeren er ikke forbundet. Tjek kablet eller WiFi.
lag-home-about =
    { $bad ->
        [slow] Din router er længe om at svare.
        [both] Din router er længe om at svare, og { $lost } af { $asked } svar går tabt.
        [lossy] { $lost } af { $asked } svar går tabt på vejen til din router.
       *[gone] Din router svarer ikke.
    } { $link ->
        [wifi] Gå tættere på den, eller brug et kabel.
        [cable] Tjek kablet, eller genstart routeren.
       *[network] Prøv at genstarte den.
    }
lag-middle-about =
    Dit hjem er i orden. { $middle ->
        [vpn] Serveren for din VPN
       *[provider] Din udbyder
    } { $bad ->
        [slow] svarer langsomt.
        [both] svarer langsomt, og { $lost } af { $asked } svar går tabt.
        [lossy] taber { $lost } af { $asked } svar.
       *[gone] svarer ikke.
    }
lag-outside-about =
    Dit hjem er i orden. Efter din router { $bad ->
        [slow] bliver det langsomt
        [both] bliver det langsomt, og svar går tabt
        [lossy] går svar tabt
       *[gone] er der ingen, der svarer
    }. { $middle ->
        [vpn] Det kan være din VPN eller serveren.
       *[provider] Det kan være din udbyder eller serveren.
    }
# $server is such as "play.example.com", or "The internet" from below.
lag-server-about =
    Din egen linje er i orden. { $server } { $bad ->
        [slow] svarer langsomt.
        [both] svarer langsomt, og { $lost } af { $asked } svar går tabt.
        [lossy] taber { $lost } af { $asked } svar.
       *[gone] svarer ikke mere.
    }
lag-silent-about = Din egen linje er i orden, men { $server } svarer ikke. Måske er den nede, eller også svarer den aldrig på den slags.
lag-unknown-about = Din egen linje er i orden, men ingen kender { $server }. Tjek adressen i widgettens indstillinger.

## The way there

lag-hour = Seneste time
lag-hour-title = Millisekunder i hvert minut
lag-way-title = Vejen til { $server }
lag-ms = { $count } ms
lag-computer = Computer
lag-cable = Kabel
lag-wifi = WiFi
lag-router = Router
lag-provider-name = Udbyder
lag-vpn-name = VPN
# Stands where the name of a server would.
lag-internet = Internettet
# Below a stop, in the place of the time. It answered before.
lag-gone = Intet svar
# It never answered, which is not a fault.
lag-mute = Svarer aldrig
lag-hidden = Kendes ikke

## The last hour

lag-graph = Hvor lang tid svarene tog i den seneste time
lag-until-provider = Til din udbyder
lag-until-vpn = Til din VPN
lag-slow-or-lost = Langsomt eller tabt

## Settings

lag-setting-server = Server
lag-setting-server-help = Adressen på en spilserver eller et websted. Lad feltet være tomt for internettet som helhed.
lag-measure = Mål denne
lag-setting-slow = Langsomt fra
lag-setting-slow-help = I millisekunder. Hurtige spil mærker det fra omkring 60, opkald fra omkring 150.
