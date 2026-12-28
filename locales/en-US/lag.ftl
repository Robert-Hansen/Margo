### Says where the internet is slow: at home, at the provider or at the other end.

## Whose fault it is. Large, so keep it short.

lag-fine = All is well
# ping or ip is not installed. Only on Linux.
lag-helpless = Program missing
lag-offline = No network
lag-home = It is you
lag-provider = It is your provider
lag-vpn = It is your VPN
# Somewhere behind the router.
lag-outside = It is not you
lag-server = It is them
lag-silent = No answer
lag-unknown = Unknown server
# Below it. $time is such as 20:41.
lag-since = Since { $time }

## What is wrong. $lost of $asked answers did not come back.

lag-fine-about = Answers come back quickly, and none get lost.
lag-helpless-about = Install iputils-ping and iproute2, which measure the way. Then it begins by itself.
lag-offline-about = This computer is not connected. Check the cable or the WiFi.
lag-home-about =
    { $bad ->
        [slow] Your router takes long to answer.
        [both] Your router takes long to answer, and { $lost } of { $asked } answers get lost.
        [lossy] { $lost } of { $asked } answers get lost on the way to your router.
       *[gone] Your router does not answer.
    } { $link ->
        [wifi] Move closer to it, or use a cable.
        [cable] Check the cable, or restart the router.
       *[network] Try to restart it.
    }
lag-middle-about =
    Your home is fine. { $middle ->
        [vpn] The server of your VPN
       *[provider] Your provider
    } { $bad ->
        [slow] answers slowly.
        [both] answers slowly, and { $lost } of { $asked } answers get lost.
        [lossy] loses { $lost } of { $asked } answers.
       *[gone] does not answer.
    }
lag-outside-about =
    Your home is fine. Behind your router { $bad ->
        [slow] it gets slow
        [both] it gets slow and answers get lost
        [lossy] answers get lost
       *[gone] nothing answers
    }. { $middle ->
        [vpn] It can be your VPN or the server.
       *[provider] It can be your provider or the server.
    }
# $server is such as "play.example.com", or "The internet" from below.
lag-server-about =
    Your own line is fine. { $server } { $bad ->
        [slow] answers slowly.
        [both] answers slowly, and { $lost } of { $asked } answers get lost.
        [lossy] loses { $lost } of { $asked } answers.
       *[gone] does not answer any more.
    }
lag-silent-about = Your own line is fine, but { $server } does not answer. It may be down, or it never answers such questions.
lag-unknown-about = Your own line is fine, but nobody knows { $server }. Check the address in the settings of this widget.

## The way there

lag-hour = Last hour
lag-hour-title = Milliseconds in each minute
lag-way-title = The way to { $server }
lag-ms = { $count } ms
lag-computer = Computer
lag-cable = Cable
lag-wifi = WiFi
lag-router = Router
lag-provider-name = Provider
lag-vpn-name = VPN
# Stands where the name of a server would.
lag-internet = The internet
# Below a stop, in the place of the time. It answered before.
lag-gone = No answer
# It never answered, which is not a fault.
lag-mute = Stays silent
lag-hidden = Not known

## The last hour

lag-graph = How long answers took in the last hour
lag-until-provider = Until your provider
lag-until-vpn = Until your VPN
lag-slow-or-lost = Slow or lost

## Settings

lag-setting-server = Server
lag-setting-server-help = The address of a game server or a website. Leave it empty for the internet as a whole.
lag-measure = Measure this one
lag-setting-slow = Slow from
lag-setting-slow-help = In milliseconds. Fast games feel it from about 60, calls from about 150.
