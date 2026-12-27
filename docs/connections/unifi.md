# UniFi

[All connections](../connections.md)

Do you have a UniFi console from Ubiquiti? See how fast your internet is, what is connected and who is at the door, without opening an app.

<img src="../pictures/unifi.png" alt="The speed of the internet, the devices in the network, the equipment, a new device, a picture for guests to scan and the ports of a switch" width="100%">

<div align="center"><b>Your network.</b> Speed, devices, equipment and switch ports. Guests scan a picture to join the WiFi.</div>

<br>

<img src="../pictures/unifi-home.png" alt="The front door with the last rings, four cameras, who is home, and doors and rooms" width="100%">

<div align="center"><b>Your home.</b> The doorbell, cameras, who is home, open doors and temperatures.</div>

Touch a device to see its speed, block it for an hour or disconnect it. Touch a port to see what is on it, even the virtual machines inside a server. Margo talks to your console directly, not through your Ubiquiti account.

## Connect

1. Open your UniFi console in the browser. Under **Settings › Control Plane › Integrations** make an API key.
2. Add **UniFi** in **Connections**. Enter the address of the console, such as `192.168.1.1`, and the key.
3. Choose **Connect**.

One key is enough for all ten [UniFi widgets](#widgets). It needs a console with a recent UniFi Network, and UniFi Protect for cameras and sensors.

Margo talks to the console directly, not through your Ubiquiti account. It sends the key only to an address in your own network. The key itself could do more than Margo does: Margo reads, and only when you press the button for it does it restart, disconnect or block devices, turn ports and lamps off and on, or make codes for guests. A block that you gave a time ends by itself.

> Consoles make their own certificate. Margo remembers it when you connect, and stops when another one shows up. Connect again if you reset or replaced the console.

## Widgets

| Widget | Use it to |
| --- | --- |
| Home internet | See how fast it is now and over the last hour. Touch the graph for a moment, or **connected** for everything in your network |
| Network equipment | See what is offline. Open a device to see its load and restart it |
| Devices | See everything in your network, the fastest first: which WiFi or cable, for how long, and its last hour. Block a device or disconnect it |
| New on your network | Hear about devices that you do not know yet |
| Guest WiFi | Let guests scan a picture to join, and give them a code |
| Switch ports | See what is connected and how fast. Turn the power of a port off and on |
| Doorbell | See who is at the door, and who rang before |
| Cameras | See up to four cameras. Touch one to see it large |
| Who is home | See who is there, by their phones |
| Doors and rooms | See open doors, temperatures and water |

The first six read UniFi Network, and so does **Who is home**. The doorbell, cameras, doors and rooms read UniFi Protect.

## Good to know

- Restarting a device and turning off the power of a port take a long press, because others lose their connection for a moment.
- Margo can tell you when a device is back, when somebody comes home or leaves, when a door stays open for ten minutes, or when a room gets too cold. Open it and touch the button at the bottom. A card then shows on any screen.
- When somebody rings, or a sensor finds water, a card shows on your other screens as well. This needs the widget on one of them.
- UniFi does not tell who lives with you. Choose their phones on the right side of the main window, and give them a name. A phone counts as away two to three minutes after it left the WiFi.
- A port shows the name of what UniFi finds on it. A computer with virtual machines, such as Proxmox, lists all of them, with itself on top. A name that you write in the main window comes first.
- **Devices** blocks something for an hour, until six the next morning, or always. Margo allows it again when the time is over, or at its next start. The computer with Margo cannot be blocked there.
- UniFi counts traffic about every 20 seconds, so speeds are the average of that time. The speed of a device includes traffic inside your home, such as from a server to your computer. **Home internet** only counts what goes in and out.
- A device that you disconnect may come back by itself. Only blocking keeps it out.
- Speeds, blocking and the names on ports use a part of UniFi that is not published. An update of UniFi may change it. **Devices** then lists everything without them, and a phone counts as away after five minutes.
- Everybody who sees the display can join the WiFi that **Guest WiFi** shows. Codes need a guest WiFi with a hotspot page that asks for them.
- The pictures of cameras change every three seconds. There is no sound.
- **Doorbell** lists who rang since Margo started. UniFi does not tell about earlier rings.
