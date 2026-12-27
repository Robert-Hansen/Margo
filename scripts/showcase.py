"""Makes the pictures in docs/pictures again. Everything in them is made up.

    py -3 scripts/showcase.py all               build Margo, make every picture, check the documents
    py -3 scripts/showcase.py list              the screens and films by name
    py -3 scripts/showcase.py sheet [NAME...]   one picture of each screen on a single sheet, to look at
    py -3 scripts/showcase.py still [NAME...]   pictures of the main window
    py -3 scripts/showcase.py sizes [NAME...]   screens on displays of other shapes, side by side
    py -3 scripts/showcase.py film [NAME...]    GIFs of themes and use cases, drawn picture by picture
    py -3 scripts/showcase.py live [NAME...]    GIFs filmed from a window that is touched (Windows only)
    py -3 scripts/showcase.py check             pictures that are missing or not used

Without names a command makes all of its kind. All but the first need `cargo build` before.

A screen is a theme with widgets: NAME.MODE:COLUMN,ROW,WIDTH,HEIGHT on a grid of 48 by 12.
The names of the widgets are in crates/kinds.
Needs ffmpeg, and Pillow for Python.
"""
import math
import os
import re
import shutil
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "docs/pictures"
WORK = ROOT / "target/showcase"
SETTINGS = WORK / "settings"
EXE = WORK / ("margo.exe" if os.name == "nt" else "margo")

THEMES = {
    "neptune": "neptune|clock-face:0,0,13,6|weather:0,6,13,6|sensors.7:13,0,24,12|batteries:37,0,11,6|resource-trends:37,6,11,6",
    "aurora": "aurora|lyrics:0,0,26,6|weather.1:0,6,14,6|batteries:14,6,12,6|daylight:26,0,10,6|air:26,6,10,6|lights:36,0,12,12",
    "earthrise": "earthrise|clock-face:0,0,14,6|weather:33,0,15,6|sensors.7:0,6,27,6|traffic:28,6,20,6",
    "horizon": "horizon|clock-face:0,0,14,6|weather:33,0,15,6|events:0,6,17,6|week:21,6,15,6|batteries:36,6,12,6",
    "star-chart": "star-chart|clock-face:0,0,13,6|weather:0,6,13,6|sensors.7:13,0,24,12|temperature:37,0,11,6|threads:37,6,11,6",
    "blocks": "blocks|clock-face:0,0,16,6|sensors.7:0,6,27,6|weather:16,0,16,6|timers:32,0,16,12",
    "departures": "departures|clock-face:0,0,18,6|sensors.7:0,6,18,6|events:18,0,16,12|weather:34,0,14,6|network:34,6,14,6",
    "instrument": "instrument|clock-face:0,0,12,6|chronograph:0,6,12,6|sensors.7:12,0,24,12|drives:36,0,12,6|network:36,6,12,6",
    "pixel": "pixel|game:0,0,18,12|clock-face:18,0,14,6|weather:18,6,14,6|dice:32,0,8,12|rest:40,0,8,12",
    "cassette": "cassette|clock-face:0,0,16,6|sensors.7:0,6,16,6|now-playing:16,0,18,8|lyrics:16,8,18,4|lights:34,0,14,12",
    "night-market": "night-market|clock-face:0,0,16,6|sensors.7:0,6,16,6|discord:16,0,16,12|obs:32,0,16,12",
    "night-drive": "night-drive|clock-face:0,0,14,5|weather:34,0,14,5|sensors.7:0,6,27,6|batteries:29,6,18,6",
}
CASES = {
    "case-gaming": "neptune|game:0,0,14,12|discord:14,0,13,12|resource-trends:27,0,11,12|batteries:38,0,10,6|clock-face:38,6,10,6",
    "case-work": "horizon|events:0,0,16,12|weather:35,0,13,6|checklist:16,6,16,6|timers:32,6,16,6",
    "case-streaming": "night-market|obs:0,0,16,12|discord:16,0,12,12|macro:28,0,8,12|lights:36,0,12,12",
    "case-music": "cassette|music.1:0,0,20,12|lyrics:20,0,18,12|lights:38,0,10,12",
    "case-coding": "star-chart|ci:0,0,14,6|pulls:0,6,14,6|threads:14,0,14,12|releases:28,0,10,6|note:28,6,10,6|timers:38,0,10,12",
    "case-rendering": "instrument|app-details:0,0,24,12|gpu-heat:24,0,12,6|load-timeline:24,6,12,6|memory-split:36,0,12,6|timers:36,6,12,6",
    "case-home": "aurora|lights:0,0,14,12|weather.1:14,0,14,6|air:14,6,14,6|daylight:28,0,8,6|world-clock.2:28,6,8,6|events:36,0,12,12",
    "case-racing": "night-drive|clock-face:0,0,14,5|weather:34,0,14,5|sensors.7:0,6,24,6|game:24,6,13,6|network:37,6,11,6",
}
# Widgets of one kind, for the page about widgets.
KINDS = {
    "charts": "star-chart|activity:0,0,16,6|load-histogram:0,6,16,6|memory-blocks:16,0,18,12|top-threads:34,0,14,6|speed-peaks:34,6,14,6",
    "time": "aurora|focus:0,0,12,12|countdown.0.1:12,0,12,6|progress.0.1:12,6,12,6|binary-clock:24,0,12,6|deadline:24,6,12,6|calendar.1:36,0,12,12",
    "online": "departures|stock:0,0,14,6|crypto:14,0,14,6|exchange:28,0,20,6|rss:0,6,24,6|repository:24,6,12,6|npm:36,6,12,6",
    "controls": "night-drive|keyboard:0,0,22,12|touchpad:22,0,14,12|folder:36,0,12,6|transport:36,6,12,6",
}
# Screens that are still, so a picture of each is enough.
QUIET = {
    "agents": "neptune|agents:0,0,48,12",
    "house": "aurora|house:0,0,48,12",
    "messages": "night-drive|messages:0,0,48,12",
    "your-day": "horizon|day:0,0,48,12",
    "twitch": "night-market|twitch-live:0,0,16,12|twitch-chat.1:16,0,19,12|twitch-channel:35,0,13,6|twitch-channel.1:35,6,13,6",
    "twitch-stream": "night-market|twitch-stream:0,0,13,12|twitch-chat:13,0,14,12|twitch-ask:27,0,11,12|twitch-ads:38,0,10,6|twitch-events:38,6,10,6",
    "rain": "horizon|rain:0,0,48,12",
    "power": "horizon|power:0,0,48,12",
    "lag": "departures|lag:0,0,48,12",
    "race": "night-drive|race:0,0,48,12",
    "own": "neptune|own:0,0,22,12|own.1:22,0,12,12|own.2:34,0,14,6|own.3:34,6,14,6",
    "unifi": "horizon|unifi-internet:0,0,13,12|unifi-devices:13,0,12,12|unifi-equipment:25,0,8,7|unifi-new:25,7,8,5|unifi-guest:33,0,15,7|unifi-ports:33,7,15,5",
    "unifi-home": "horizon|unifi-bell:0,0,17,12|unifi-cameras:17,0,13,12|unifi-home:30,0,8,12|unifi-rooms:38,0,10,12",
}
SCREENS = THEMES | CASES | KINDS | QUIET
# Still pictures of the main window: a scene and the screens in it.
STILLS = {
    "window": "show",
    "library": "library",
    "theme-picker": "show-themes",
    "automation": "automation",
    "screens-from-others": "others",
    "equalizer": "music-equalizer",
    "log": "prefs-log",
    "report": "prefs-report",
    "updates": "prefs-updates",
    "about": "prefs-about",
}
# Displays side by side: screens with the size of each display. They get the same height.
SIZES = {
    "upright": [(n, "360x1280") for n in ("neptune", "case-work", "case-gaming", "case-home")],
    "monitors": [("neptune", s) for s in ("1280x360", "1720x720", "1280x720", "1024x768")],
    "needs": [("needs", "1280x360")],
    "stack": [("stack-timer", "1280x360")],
    **{name: [(name, "1280x360")] for name in QUIET},
}
FPS, SECONDS, MIX = 10, 4, 8
WIDTH, HEIGHT = 960, 270


def prepare():
    """A copy of the program, so that a new build does not wait for a film."""
    SETTINGS.mkdir(parents=True, exist_ok=True)
    # What the last film changed is forgotten.
    for file in SETTINGS.glob("*"):
        if file.is_file():
            file.unlink()
    shutil.rmtree(SETTINGS / "profiles", ignore_errors=True)
    (SETTINGS / "strip.json").write_text('{"minutes":0,"clock":false}')
    covers()
    built = ROOT / "target/debug" / EXE.name
    if not EXE.exists() or EXE.stat().st_mtime < built.stat().st_mtime:
        shutil.copy2(built, EXE)


def covers():
    """Simple pictures for the songs that do not exist."""
    folder = SETTINGS / "covers"
    if folder.exists():
        return
    folder.mkdir()
    size = 512
    colours = [
        ("#1b1d4b", "#f2766b", "#ffd9a0"),
        ("#063b4c", "#2fa39a", "#f6e7b8"),
        ("#f3b562", "#f06060", "#fff3df"),
        ("#2a1a40", "#8a5bd6", "#e8d8ff"),
        ("#a9c8dc", "#e9f3f8", "#40607a"),
        ("#141414", "#b3262e", "#f4c95d"),
    ]
    for i, (dark, light, mark) in enumerate(colours):
        shade = Image.linear_gradient("L").resize((size, size))
        cover = Image.composite(Image.new("RGB", (size, size), light), Image.new("RGB", (size, size), dark), shade)
        draw = ImageDraw.Draw(cover)
        if i in (0, 5):
            draw.ellipse((150, 130, 362, 342), mark)
            for n in range(7):
                draw.rectangle((0, 250 + n * 34, size, 256 + n * 38), dark)
        elif i in (1, 4):
            draw.ellipse((330, 70, 420, 160), mark)
            for n in range(6):
                points = [(x, 250 + n * 42 + 16 * math.sin(x / 48 + n)) for x in range(0, size + 1, 4)]
                draw.line(points, mark, 5)
        elif i == 2:
            draw.polygon([(100, 330), (412, 330), (350, 410), (162, 410)], mark)
            draw.polygon([(256, 110), (256, 310), (130, 310)], mark)
            draw.polygon([(272, 160), (272, 310), (380, 310)], dark)
        else:
            for n in range(5):
                draw.rectangle((90 + n * 34, 90 + n * 34, 422 - n * 34, 422 - n * 34), None, mark, 5)
        cover.filter(ImageFilter.SMOOTH).save(folder / f"{i}.png")


def start(name, more, size="1280x360"):
    env = dict(os.environ, MARGO_SETTINGS=str(SETTINGS), MARGO_SAMPLE="1", MARGO_HOUR="10.2")
    if name in SCREENS:
        env["MARGO_SHOW"] = SCREENS[name]
    if name == "case-rendering":
        # Instrument is dark at night.
        env["MARGO_HOUR"] = "22.2"
    if name in ("power", "your-day"):
        # The made-up prices begin in the evening, and the made-up day ends there.
        env["MARGO_HOUR"] = "17.2"
    env.update(more)
    scene = "show" if name in SCREENS else name
    command = [EXE, "--output-preview", "--scene", scene, "--size", size]
    quiet = dict(stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    return command, dict(env=env, cwd=SETTINGS, **quiet)


def snap(name, file, size="1280x360", **more):
    command, how = start(name, more, size)
    file.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run([*command, "--snap", str(file)], timeout=60, **how)
    return Image.open(file).convert("RGB")


def gif(name, pictures, fps):
    folder = WORK / name
    shutil.rmtree(folder, ignore_errors=True)
    folder.mkdir(parents=True)
    for i, picture in enumerate(pictures):
        picture.save(folder / f"{i:03}.png")
    # Soft colours need dots between them, or they turn into bands.
    soft = "aurora" in SCREENS.get(name, "")
    colours = (
        f"split[a][b];[a]palettegen=max_colors={256 if soft else 160}:stats_mode={'full' if soft else 'diff'}[p];"
        f"[b][p]paletteuse=dither={'bayer:bayer_scale=3' if soft else 'none'}:diff_mode=rectangle"
    )
    file = OUT / f"{name}.gif"
    ffmpeg = ["ffmpeg", "-y", "-loglevel", "error", "-framerate", str(fps)]
    subprocess.run([*ffmpeg, "-i", folder / "%03d.png", "-vf", colours, file], check=True)
    print(f"{name}: {len(pictures)} pictures, {file.stat().st_size / 1e6:.2f} MB")


def still(name):
    looks = "/".join(CASES[n] for n in ("case-gaming", "case-work", "case-music"))
    more = {"MARGO_SHOW": looks, "MARGO_TITLES": "Gaming,Work,Music", "MARGO_MOMENT": "20"}
    command, how = start(name, more)
    file = OUT / f"{name}.png"
    command = [EXE, "--scene", STILLS[name], "--size", "1280x800", "--snap", str(file)]
    subprocess.run(command, timeout=60, **how)
    Image.open(file).convert("RGB").quantize(256, dither=Image.Dither.NONE).save(file, optimize=True)
    print(name)


def sizes(name):
    """Displays in one row, with nothing between them, so that it fits light and dark pages."""
    gap, width = 24, 1600
    pictures = [snap(n, WORK / "raw" / f"{name}-{i}.png", size, MARGO_MOMENT="20") for i, (n, size) in enumerate(SIZES[name])]
    height = (width - gap * (len(pictures) - 1)) / sum(p.width / p.height for p in pictures)
    whole = Image.new("RGBA", (width, round(height)))
    left = 0
    for picture in pictures:
        wide = picture.width / picture.height * height
        whole.paste(picture.resize((round(wide), round(height)), Image.LANCZOS), (round(left), 0))
        left += wide + gap
    whole.save(OUT / f"{name}.png", optimize=True)
    print(name)


def film(name, pool):
    """Draws each picture for its own moment, so no picture is ever late."""
    count = 72 if name == "day" else FPS * SECONDS + MIX

    def one(i):
        more = {"MARGO_MOMENT": f"{20 + i / FPS:.4f}"}
        screen = name
        if name == "day":
            # Horizon from one morning to the next.
            screen = "horizon"
            more["MARGO_HOUR"] = f"{(6 + 24 * i / count) % 24:.3f}"
        picture = snap(screen, WORK / "raw" / f"{name}-{i:03}.png", **more)
        return picture.resize((WIDTH, HEIGHT), Image.LANCZOS)

    pictures = list(pool.map(one, range(count)))
    if name != "day":
        # The end melts into the start, so that it goes round without a jump.
        last = FPS * SECONDS
        for i in range(MIX):
            pictures[i] = Image.blend(pictures[last + i], pictures[i], (i + 1) / (MIX + 1))
        pictures = pictures[:last]
    gif(name, pictures, FPS)


def sheet(names, pool):
    def one(name):
        return snap(name, WORK / "raw" / f"{name}.png", MARGO_MOMENT="20")

    pictures = [p.resize((WIDTH, HEIGHT), Image.LANCZOS) for p in pool.map(one, names)]
    whole = Image.new("RGB", (WIDTH * 2 + 10, (HEIGHT + 10) * ((len(names) + 1) // 2)))
    for i, picture in enumerate(pictures):
        whole.paste(picture, (i % 2 * (WIDTH + 10), i // 2 * (HEIGHT + 10)))
    whole.save(WORK / "sheet.png")
    print(WORK / "sheet.png")


def check():
    """Whether the documents and the folder agree. Returns how many pictures are missing."""
    text = "".join(f.read_text("utf8") for f in [ROOT / "README.md", *(ROOT / "docs").rglob("*.md")])
    used = set(re.findall(r"pictures/([\w-]+\.\w+)", text))
    there = {f.name for f in OUT.iterdir()}
    for title, names in (("missing", used - there), ("not used", there - used)):
        print(f"{title}: {', '.join(sorted(names)) or 'none'}")
    size = sum(f.stat().st_size for f in OUT.iterdir()) / 1e6
    print(f"{len(there)} pictures, {size:.0f} MB")
    return len(used - there)


def make(do, names):
    if do == "live":
        import showcase_live

        showcase_live.record(names)
        return
    with ThreadPoolExecutor(8) as pool:
        if do == "sheet":
            sheet(names or list(SCREENS), pool)
        elif do == "still":
            list(pool.map(still, names or STILLS))
        elif do == "sizes":
            list(pool.map(sizes, names or SIZES))
        else:
            # The film of a whole day stands for Horizon.
            for name in names or [*(n for n in SCREENS if n != "horizon" and n not in QUIET), "day"]:
                film(name, pool)


def main():
    do, names = (sys.argv[1:2] or ["help"])[0], sys.argv[2:]
    if do == "list":
        print("\n".join(f"{name:18}{screen}" for name, screen in SCREENS.items()))
        import showcase_live

        print("\nstill:", ", ".join(STILLS), "\nsizes:", ", ".join(SIZES), "\nlive:", ", ".join(showcase_live.FILMS))
    elif do == "check":
        sys.exit(check() > 0)
    elif do in ("all", "sheet", "still", "sizes", "film", "live"):
        begun = time.time()
        if do == "all":
            subprocess.run(["cargo", "build", "--locked"], cwd=ROOT, check=True)
        prepare()
        for part in ["still", "sizes", "film", *(["live"] if os.name == "nt" else [])] if do == "all" else [do]:
            make(part, names)
        print(f"{time.time() - begun:.0f} s")
        if do == "all":
            sys.exit(check() > 0)
    else:
        print(__doc__)


if __name__ == "__main__":
    main()
