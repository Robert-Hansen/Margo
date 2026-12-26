"""Films a window while a script touches it. Used by showcase.py, works on Windows only.

The window gets the touches as messages, so the real pointer stays where it is.
"""
import ctypes
import subprocess
import time
from ctypes import wintypes as w

from PIL import Image, ImageDraw

import showcase as show

FPS = 20
MOVE, DOWN, UP = 0x200, 0x201, 0x202

APPS = "neptune|open-apps:0,0,26,12|shares:26,0,22,6|busiest:26,6,7,6|stuck:33,6,7,6|app-icons:40,6,8,6"
PLAYER = "cassette|music.1:0,0,28,12|lyrics:28,0,20,12"
TOUCH = "blocks|checklist:0,0,12,12|dice:12,0,10,12|counter:22,0,12,12|lights:34,0,14,12"
DRINKS = "neptune|water.1.0:0,0,12,12|water.7.3:12,0,12,12|water.13.3:24,0,12,12|water.7.2:36,0,12,12"
GAMES = "blocks|scoreboard:0,0,16,12|coin.0.2:16,0,12,12|dice.0.3:28,0,10,12|counter:38,0,10,12"
ARRANGE = "neptune|clock-face:0,0,14,6|weather:14,0,18,6|batteries:0,6,14,6|resource-trends:32,0,16,12"
# The middle stays free, because these themes have something to show there.
WIPE = "night-drive|clock-face:0,0,14,6|weather:34,0,14,6|sensors.7:0,6,27,6|timers:28,6,20,6"
TOUR = "/".join(show.THEMES[n] for n in ("neptune", "blocks", "earthrise", "cassette", "night-drive"))
LOOKS = "/".join(show.CASES[n] for n in ("case-gaming", "case-work", "case-music"))
DISPLAY, WINDOW = "1280x360", "1280x800"
TITLES = {"MARGO_TITLES": "Gaming,Work,Music"}
# Name: scene, plan, size, seconds, touches, more settings. A touch is a time, then a place in
# parts of the window. With a second place it is a drag.
FILMS = {
    "tasks": ("show", APPS, DISPLAY, 10, [(1.2, 0.08, 0.2), (5, 0.07, 0.12), (7, 0.358, 0.1)], {}),
    "music-widget": ("show", PLAYER, DISPLAY, 9, [(4.5, 0.446, 0.655)], {}),
    "touch": ("show", TOUCH, DISPLAY, 8, [(1, 0.12, 0.5), (2.2, 0.35, 0.45), (4.2, 0.617, 0.61), (4.8, 0.617, 0.61), (6, 0.85, 0.55)], {}),
    # The goal of soda and wine is one glass away, and one more has something to say.
    "drinks": ("show", DRINKS, DISPLAY, 9, [(1, 0.448, 0.33), (2.6, 0.698, 0.33), (4.2, 0.448, 0.33), (5.8, 0.698, 0.33), (7.2, 0.202, 0.163)], {}),
    "game-night": ("show", GAMES, DISPLAY, 8, [(1, 0.094, 0.43), (2.2, 0.458, 0.43), (4.6, 0.688, 0.41)], {}),
    "screens": ("show", LOOKS, DISPLAY, 8, [(1.6, 0.8, 0.95, 0.2, 0.95), (4.8, 0.8, 0.95, 0.2, 0.95)], {}),
    "music": ("show-songs", PLAYER, WINDOW, 9, [(1.2, 0.505, 0.377), (3.5, 0.944, 0.893)], {}),
    "theme-change": ("show-themes", LOOKS, WINDOW, 10, [(1, 0.562, 0.575), (2.4, 0.8, 0.568), (5, 0.355, 0.715), (6.4, 0.8, 0.568)], TITLES),
    "light-dark": ("show-prefs", LOOKS, WINDOW, 6, [(1.4, 0.734, 0.679), (4, 0.804, 0.679)], TITLES),
    "arrange": ("show", ARRANGE, WINDOW, 7, [(1.2, 0.45, 0.13, 0.45, 0.27)], TITLES),
    "profiles": ("show", LOOKS, WINDOW, 8, [], TITLES | {"MARGO_PROFILES": "Gaming,Work,Music", "MARGO_TURN": "2.6"}),
    "tour": ("show", TOUR, DISPLAY, 13, [(t, 0.8, 0.95, 0.2, 0.95) for t in (2.2, 4.8, 7.4, 10)], {}),
    "theme-wipe": ("show", WIPE, DISPLAY, 8, [], {"MARGO_THEMES": "night-drive,blocks,earthrise,horizon", "MARGO_TURN": "2"}),
}


def windows_api():
    global user, gdi
    user, gdi = ctypes.windll.user32, ctypes.windll.gdi32
    user.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))
    for f in (user.GetWindowDC, gdi.CreateCompatibleDC, gdi.CreateCompatibleBitmap, gdi.SelectObject):
        f.restype = ctypes.c_void_p
    gdi.CreateCompatibleBitmap.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_int]
    gdi.SelectObject.argtypes = [ctypes.c_void_p, ctypes.c_void_p]
    gdi.CreateCompatibleDC.argtypes = [ctypes.c_void_p]
    bits = [ctypes.c_void_p, ctypes.c_void_p, w.UINT, w.UINT, ctypes.c_void_p, ctypes.c_void_p, w.UINT]
    gdi.GetDIBits.argtypes = bits
    user.PrintWindow.argtypes = [w.HWND, ctypes.c_void_p, w.UINT]
    user.GetWindowDC.argtypes = [w.HWND]
    user.SetWindowPos.argtypes = [w.HWND, w.HWND, *[ctypes.c_int] * 4, w.UINT]
    user.PostMessageW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]


def window_of(process):
    found = []

    @ctypes.WINFUNCTYPE(ctypes.c_bool, w.HWND, w.LPARAM)
    def each(h, _):
        owner, r = w.DWORD(), w.RECT()
        user.GetWindowThreadProcessId(h, ctypes.byref(owner))
        user.GetWindowRect(h, ctypes.byref(r))
        if owner.value == process.pid and user.IsWindowVisible(h) and r.right - r.left > 300:
            found.append(h)
        return True

    end = time.time() + 15
    while not found and time.time() < end:
        time.sleep(0.2)
        user.EnumWindows(each, 0)
    return found[0]


class Camera:
    def __init__(self, h):
        self.h = h
        q, c, at = w.RECT(), w.RECT(), w.POINT(0, 0)
        user.GetWindowRect(h, ctypes.byref(q))
        user.GetClientRect(h, ctypes.byref(c))
        user.ClientToScreen(h, ctypes.byref(at))
        self.size = (q.right - q.left, q.bottom - q.top)
        self.inner = (c.right, c.bottom)
        x, y = at.x - q.left, at.y - q.top
        self.box = (x, y, x + c.right, y + c.bottom)
        dc = user.GetWindowDC(h)
        self.mem = gdi.CreateCompatibleDC(dc)
        self.bmp = gdi.CreateCompatibleBitmap(dc, *self.size)
        gdi.SelectObject(self.mem, self.bmp)
        self.head = (ctypes.c_byte * 40)()
        ctypes.memmove(self.head, (ctypes.c_int32 * 3)(40, self.size[0], -self.size[1]), 12)
        ctypes.memmove(ctypes.addressof(self.head) + 12, (ctypes.c_int16 * 2)(1, 32), 4)

    def shot(self):
        width, height = self.size
        user.PrintWindow(self.h, self.mem, 2)
        data = ctypes.create_string_buffer(width * height * 4)
        gdi.GetDIBits(self.mem, self.bmp, 0, height, data, self.head, 0)
        return data.raw

    def touch(self, message, place):
        x, y = (int(p * n) for p, n in zip(place, self.inner))
        user.PostMessageW(self.h, message, 0 if message == UP else 1, y << 16 | x)


def finger(touches, t):
    """Where the finger is at `t`, or nothing."""
    for at, x, y, *to in touches:
        lasts = 0.45 if to else 0.12
        if at <= t < at + lasts:
            part = min((t - at) / (lasts - 0.05), 1)
            return (x + (to[0] - x) * part, y + (to[1] - y) * part) if to else (x, y)
    return None


def still(touches, t):
    """Whether the touch at `t` is a tap."""
    return any(at <= t < at + 0.12 and not to for at, _, _, *to in touches)


def one(name):
    scene, plan, size, seconds, touches, more = FILMS[name]
    env = dict(more, MARGO_SHOW=plan)
    show.prepare()
    command, how = show.start(name, env)
    command[command.index("--scene") + 1] = scene
    command[command.index("--size") + 1] = size
    if size == WINDOW:
        command[1] = "--window-preview"
    process = subprocess.Popen(command, **how)
    shots, places = [], []
    try:
        h = window_of(process)
        # A window below others is not drawn. This keeps it on top and leaves the focus alone.
        user.SetWindowPos(h, w.HWND(-1), 0, 0, 0, 0, 0x13)
        camera = Camera(h)
        time.sleep(3)
        begun, before = time.time(), None
        for n in range(int(seconds * FPS)):
            while time.time() < begun + n / FPS:
                time.sleep(0.004)
            now = finger(touches, time.time() - begun)
            if now and not before:
                camera.touch(MOVE, now)
                camera.touch(DOWN, now)
                start = now
            elif now and now != start:
                camera.touch(MOVE, now)
            if before and not now or now and before is None and still(touches, time.time() - begun):
                # Windows notices that the real pointer is elsewhere, so a tap is over at once.
                camera.touch(MOVE, now or before)
                camera.touch(UP, now or before)
            before = now
            shots.append(camera.shot())
            places.append(now)
        took = time.time() - begun
    finally:
        process.terminate()
    pictures, trail = [], None
    for data, place in zip(shots, places):
        picture = Image.frombuffer("RGB", camera.size, data, "raw", "BGRX", 0, 1).crop(camera.box)
        picture = picture.resize((1280, round(picture.height * 1280 / picture.width)), Image.LANCZOS)
        # The touch stays to be seen for a moment.
        trail = (place, 1.0) if place else (trail and trail[1] > 0.2 and (trail[0], trail[1] - 0.2))
        if trail:
            (x, y), strength = trail
            x, y, r = x * picture.width, y * picture.height, 20 + 10 * (1 - strength)
            layer = Image.new("RGBA", picture.size)
            circle = ImageDraw.Draw(layer)
            alpha = int(150 * strength)
            circle.ellipse((x - r, y - r, x + r, y + r), (255, 255, 255, alpha), (20, 20, 20, alpha), 2)
            picture = Image.alpha_composite(picture.convert("RGBA"), layer).convert("RGB")
        width = 1100 if size == WINDOW else 1280
        pictures.append(picture.resize((width, round(picture.height * width / 1280)), Image.LANCZOS))
    print(f"{len(shots)} pictures in {took:.1f} s")
    show.gif(name, pictures, FPS)


def record(names):
    windows_api()
    for name in names or FILMS:
        one(name)
