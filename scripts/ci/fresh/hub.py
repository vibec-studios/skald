import hashlib
import os
import shutil
import subprocess
import time
import urllib.request
import winreg
from contextlib import contextmanager
from pathlib import Path

import screen
from runtime import starts
from tell import HERE, OUT, run

PAGES = ("OK", "Next", "Install", "Finish")


class Trip:
    def __init__(self, r, plan, home):
        self.r, self.plan, self.home = r, plan, home
        self.local, self.roaming = Path(os.environ["LOCALAPPDATA"]), Path(os.environ["APPDATA"])
        self.app = self.local / "Programs/Skald Hub"
        self.data = self.local / "Skald Hub"
        self.command = self.app / "skald-hub.exe"
        self.games = home / "Documents/Skald"
        self.before = self.everything()
        self.path_before = user_path()
        self.kept = {}

    def hub(self, *args, limit=1500, more=None):
        return run(self.command, *args, limit=limit, more=more)

    def projects(self):
        return self.hub("projects").json().get("projects", [])

    def skald(self, version, *args, at=None, limit=900, more=None):
        return run(self.data / "versions" / version / "skald.exe", *args, at=at, limit=limit, more=more)

    def plays(self, version, game, what, more=None):
        checked = self.skald(version, "check", at=game, more=more)
        self.r.check(checked.good, f"{what}: `skald check` of {version}", checked.last)
        played = self.skald(version, "test", at=game, more=more)
        self.r.check(played.good, f"{what}: the bot of the game wins with {version}", played.last)
        return checked.good and played.good

    def everything(self):
        roots = [self.local, self.roaming, self.home / "Desktop", self.home / "Documents"]
        return {p for root in roots if root.is_dir() for p in root.iterdir()} | set(entries())


def user_path():
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, "Environment") as key:
            return winreg.QueryValueEx(key, "Path")[0]
    except FileNotFoundError:
        return ""


def entries():
    place = r"Software\Microsoft\Windows\CurrentVersion\Uninstall"
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, place) as key:
            return [rf"HKCU\{place}\{winreg.EnumKey(key, i)}" for i in range(winreg.QueryInfoKey(key)[0])]
    except FileNotFoundError:
        return []


def listed():
    with winreg.OpenKey(winreg.HKEY_CURRENT_USER, entries()[0].removeprefix("HKCU\\")) as key:
        return winreg.QueryValueEx(key, "DisplayVersion")[0]


@contextmanager
def drawn_hub(t):
    names = ("opengl32.dll", "libgallium_wgl.dll")
    for name in names:
        shutil.copy(HERE / "mesa" / name, t.app)
    with open(OUT / "hub_window.txt", "ab") as log:
        more = os.environ | {"GALLIUM_DRIVER": "llvmpipe"}
        process = subprocess.Popen([t.app / "skald-hub-app.exe"], stdout=log, stderr=log, env=more)
    try:
        yield process
    finally:
        subprocess.run(["taskkill", "/IM", "skald-hub-app.exe", "/F"], capture_output=True)
        process.wait(30)
        time.sleep(1)
        for name in names:
            (t.app / name).unlink()


def wizard(r, process, name):
    done, last, end = [], "", time.monotonic() + 180
    while time.monotonic() < end and process.poll() is None:
        for w in screen.windows(lambda w: "Setup" in w.text):
            words = w.words()
            button = w.button(*PAGES)
            if button and words != last:
                last = words
                done.append(button.text.replace("&", "").strip(" >"))
                screen.picture(f"{name}_{len(done)}")
                print(f"{done[-1]}: {words[:600]}")
                button.click()
        time.sleep(0.5)
    r.check(process.poll() == 0, f"The setup goes through with {', '.join(done)}", f"exit code {process.poll()}")


def signed(file):
    ask = "(Get-AuthenticodeSignature -LiteralPath $env:FILE).Status"
    return run("powershell", "-NoProfile", "-Command", ask, more={"FILE": str(file)}).out.strip()


def load(t, setup):
    file = t.home / "Downloads" / setup["url"].rsplit("/", 1)[1]
    file.parent.mkdir(exist_ok=True)
    urllib.request.urlretrieve(setup["url"], file)
    sum = "sha256:" + hashlib.sha256(file.read_bytes()).hexdigest()
    t.r.check(sum == setup["sum"], f"{file.name} is loaded whole", sum)
    return file


def setup(t):
    r = t.r
    r.find("The user", f"{t.home}, language of Windows {os.environ.get('LANG', 'English')}")
    file = load(t, t.plan["setup"])
    r.find("Signature of the setup", f"{signed(file)}, so the blue warning of Windows comes before it. Not seen here")
    wizard(r, subprocess.Popen([file]), "setup")
    r.check(t.command.is_file(), "The Hub is installed for this user only")
    starts(t, t.command, "The Hub", old=bool(t.plan.get("over")))
    link = t.roaming / "Microsoft/Windows/Start Menu/Programs/Skald Hub.lnk"
    r.check(link.is_file(), "The start menu has an entry")
    r.check(str(t.app) in user_path().split(";"), "A new terminal knows `skald-hub`", user_path())
    r.check(len(entries()) == 1, "Windows lists it among the apps", str(entries()))
    look_at_window(t)
    said = t.hub("settings").json()
    r.check(Path(said.get("projects", ".")) == t.games, "Projects go to Documents\\Skald", str(said))
    card = t.hub("doctor")
    r.check(card.good, "`skald-hub doctor` answers", card.last)
    r.find("What the Hub says about this computer", str(card.json().get("says")))


def look_at_window(t):
    own = screen.wait(lambda: screen.windows(lambda w: "Skald Hub" in w.text), 20)
    time.sleep(4)
    screen.picture("hub_after_setup")
    shown = [f"{w.kind}: {w.words()[:300]}" for w in own or []]
    if any(w.kind == "#32770" for w in own or []):
        t.r.needs_card("The window of the Hub shows only a message here", " / ".join(shown))
    else:
        t.r.check(bool(own), "The window of the Hub opens after the setup", "no window")
    for w in screen.windows(lambda w: "Skald Hub" in w.text):
        w.close()
    screen.wait(lambda: not screen.windows(lambda w: "Skald Hub" in w.text), 10)
