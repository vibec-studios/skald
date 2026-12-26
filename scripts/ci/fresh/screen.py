import ctypes
import os
import subprocess
import time
from ctypes import wintypes
from pathlib import Path

from tell import run

HERE = Path(__file__).resolve().parent
CLICK, CLOSE, TEXT = 0x00F5, 0x0010, 0x000D
user = ctypes.WinDLL("user32")
SEEN = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
user.EnumWindows.argtypes = [SEEN, wintypes.LPARAM]
user.EnumChildWindows.argtypes = [wintypes.HWND, SEEN, wintypes.LPARAM]
user.PostMessageW.argtypes = [wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM]
user.SendMessageTimeoutW.argtypes = [
    wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPVOID, wintypes.UINT, wintypes.UINT, wintypes.LPVOID,
]


class Window:
    def __init__(self, at, top=False):
        self.at = at
        kind, who = ctypes.create_unicode_buffer(256), wintypes.DWORD()
        user.GetClassNameW(wintypes.HWND(at), kind, 256)
        user.GetWindowThreadProcessId(wintypes.HWND(at), ctypes.byref(who))
        self.kind, self.who = kind.value, who.value
        said = ctypes.create_unicode_buffer(8192)
        if top:
            user.GetWindowTextW(wintypes.HWND(at), said, 8192)
        else:
            user.SendMessageTimeoutW(at, TEXT, 8192, said, 2, 500, None)
        self.text = said.value

    def seen(self):
        return bool(user.IsWindowVisible(wintypes.HWND(self.at)))

    def parts(self):
        return [w for w in found(lambda f: user.EnumChildWindows(self.at, f, 0)) if w.seen()]

    def words(self):
        inside = [w.text.strip() for w in self.parts() if w.text.strip()]
        return " | ".join([self.text, *inside])

    def button(self, *names):
        for w in self.parts():
            on = user.IsWindowEnabled(wintypes.HWND(w.at))
            if "button" in w.kind.lower() and on and w.text.replace("&", "").strip(" ><") in names:
                return w
        return None

    def click(self):
        user.PostMessageW(self.at, CLICK, 0, 0)

    def close(self):
        user.PostMessageW(self.at, CLOSE, 0, 0)


def found(enumerate, top=False):
    all = []

    def one(at, _):
        all.append(at)
        return True

    enumerate(SEEN(one))
    return [Window(at, top) for at in all]


def windows(fits=lambda w: True):
    return [w for w in found(lambda f: user.EnumWindows(f, 0), True) if w.seen() and w.text and fits(w)]


def wait(look, seconds):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        if got := look():
            return got
        time.sleep(0.25)
    return None


def press(name, *more, seconds=120):
    call = ["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", HERE / "press.ps1"]
    return run(*call, "-Window", "Skald", "-Name", name, "-Seconds", seconds, *more, limit=seconds + 60)


def picture(name):
    shell = Path(os.environ["SYSTEMROOT"]) / "System32/WindowsPowerShell/v1.0/powershell.exe"
    to = HERE / "out" / f"{name}.png"
    call = [shell, "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", HERE / "picture.ps1", to]
    done = subprocess.run(call, capture_output=True, text=True, errors="replace")
    if done.returncode or not to.is_file():
        print(f"No picture {name}: {done.stderr.strip()[:200]}")
