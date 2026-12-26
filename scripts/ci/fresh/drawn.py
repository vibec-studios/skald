import json
import os
import shutil
import subprocess

import screen
from making import finished, opens
from over import nobody_waits
from tell import HERE, OUT, run

LIFT = "Bring the game up to date"


def card():
    file = next((HERE / "mesa").glob("lvp_icd*.json"))
    told = json.loads(file.read_text("utf8"))
    told["ICD"]["library_path"] = str(HERE / "mesa/vulkan_lvp.dll")
    file.write_text(json.dumps(told), "utf8")
    return {"VK_DRIVER_FILES": str(file), "VK_ICD_FILENAMES": str(file)}


def press(name, *more, seconds=120):
    call = ["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", HERE / "press.ps1"]
    return run(*call, "-Window", "Skald", "-Name", name, "-Seconds", seconds, *more, limit=seconds + 60)


def lift_in_a_window(t):
    r, new = t.r, t.plan["new"]
    game = t.games / "jumper im Fenster"
    for name, held in t.kept["jumper"].items():
        (game / name).parent.mkdir(parents=True, exist_ok=True)
        (game / name).write_bytes(held)
    with open(OUT / "window.txt", "wb") as log:
        call = [t.data / "versions" / new / "skald.exe", "edit", "--mute"]
        editor = subprocess.Popen(call, cwd=game, stdout=log, stderr=log, creationflags=0x08000000)
    pressed = press(LIFT, seconds=60)
    screen.picture("window_old_game")
    if not pressed.good:
        r.check(False, "The window says at once that the game is old", "only on the tab Scene")
        press("  Scene", seconds=10)
        pressed = press(LIFT, seconds=30)
        screen.picture("window_old_game_scene")
    if r.check(pressed.good, f"The window of the editor has the button {LIFT}, and it is pressed", pressed.last):
        done = press("The game is up to date*", "-Look")
        screen.picture("window_lifted")
        r.check(done.good, "The window says that the game is up to date", done.last)
    editor.kill()
    editor.wait()
    if pressed.good:
        t.plays(new, game, "jumper, lifted in the window")


def window_of_the_hub(t):
    names = ("opengl32.dll", "libgallium_wgl.dll")
    for name in names:
        shutil.copy(HERE / "mesa" / name, t.app)
    with open(OUT / "hub_window.txt", "wb") as log:
        more = os.environ | {"GALLIUM_DRIVER": "llvmpipe"}
        process = subprocess.Popen([t.app / "skald-hub-app.exe"], stdout=log, stderr=log, env=more)
    shown = press("New project", "-Look", seconds=40)
    screen.picture("hub_drawn")
    seen = [w.words()[:300] for w in screen.windows() if w.who == process.pid]
    more = f"{shown.last}. Its windows: {seen}. Its end: {process.poll()}"
    t.r.check(shown.good, "The window of the Hub shows the projects", more)
    process.kill()
    process.wait()
    for name in names:
        (t.app / name).unlink()


def windows(t):
    r, more = t.r, card()
    window_of_the_hub(t)
    os.environ.update(more)
    try:
        said = t.hub("doctor")
        r.find("What the Hub says with it", str(said.json().get("says")))
        nobody_waits(t, "meadow")
        opens(t, "meadow", "editor_new_2d")
        opens(t, "walk", "editor_new_3d")
        opens(t, "quest", "editor_old_3d")
        if "jumper" in t.kept:
            lift_in_a_window(t)
        finished(t)
    finally:
        [os.environ.pop(k) for k in more]
