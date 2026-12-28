# Troubleshooting

## The display

<details>
<summary>Margo opens on the wrong display</summary>

Choose the right one in **Preferences › Displays**. **Show numbers on the displays** shows a number on each.

</details>

<details>
<summary>Touch moves the pointer on another monitor</summary>

On Windows open **Control Panel › Tablet PC Settings › Setup** and follow the steps for the touch display.

</details>

## Music

<details>
<summary>YouTube asks for confirmation, or songs do not play</summary>

A VPN is the usual cause. Exclude `margo.exe` in its split tunneling and restart Margo.

If every song fails without a VPN, YouTube has probably changed something. Look for a new version.

</details>

<details>
<summary>Lyrics are missing or do not follow the song</summary>

Not every song has lyrics with times. Without them, Margo shows plain text or nothing.

</details>

## Sensors

<details>
<summary>No processor temperature on Windows</summary>

Start [Libre Hardware Monitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor) and turn on **Options › Remote Web Server › Run**.

</details>

<details>
<summary>A headset or mouse is missing in Device batteries</summary>

Devices with a USB receiver often tell their battery only to their maker's software.

</details>

<details>
<summary>Game stats shows no frames</summary>

Your account needs administrator rights or the group **Performance Log Users**. Games with only Vulkan, OpenGL or DirectX 9 may not work.

</details>

## Linux

<details>
<summary>The window does not open</summary>

Check that Vulkan works with `vulkaninfo --summary`. On Ubuntu, `mesa-vulkan-drivers` has the driver for AMD and Intel.

</details>

<details>
<summary>Touchpad and keyboard do nothing</summary>

Install `xdotool` on X11. On Wayland install `ydotool` 1.0 or newer and start its service.

</details>

## It uses too much power

- Set themes to **Static**.
- Or keep them moving, and set **Pictures per second** to 30 or 15.
- Pause videos you do not watch.
- Task widgets look every two seconds. Put them on a screen you open when you need it.

## Margo is already open

Margo runs once. If you open it again, its window comes to the front. A message that it does not answer means that it hangs, or that it is still installing an update. Wait a moment and open it again.

## After a crash

Margo starts again by itself, up to three times in ten minutes. Music goes on and timers keep their time.

If it keeps happening, please [open an issue](../../../issues).

## Report a problem

Look in **Preferences › Log**. Use **Report a problem** for the steps to create a GitHub
issue with recent errors, system details and a copy of the log. **Preferences › About** has
the version and a **Copy** button for the computer details.

## Updates

- For a damaged download, try again and check **See log** if it fails again.
- If the installation folder is read-only, open the GitHub release and install it yourself.
- If Margo takes back an update, the previous version and its settings are restored. You can
  report the problem or explicitly try the update again.
- A file with `.broken` in its name holds settings that Margo could not read. Margo put it aside
  and started that part from the beginning. Add the file to your report if you like, but look for
  private data in it first.
