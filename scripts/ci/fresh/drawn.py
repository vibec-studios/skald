import json
import os
import subprocess

import screen
from making import message, opens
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
    pressed = press(LIFT)
    screen.picture("window_old_game")
    if r.check(pressed.good, f"The window of the editor has the button {LIFT}, and it is pressed", pressed.last):
        done = press("The game is up to date", "-Look")
        screen.picture("window_lifted")
        r.check(done.good, "The window says that the game is up to date", done.last)
    editor.kill()
    editor.wait()
    if pressed.good:
        t.plays(new, game, "jumper, lifted in the window")


def windows(t):
    r, more = t.r, card()
    os.environ.update(more)
    try:
        said = t.hub("doctor")
        r.find("What the Hub says with it", str(said.json().get("says")))
        opens(t, "meadow", "editor_new_2d")
        opens(t, "walk", "editor_new_3d")
        if "jumper" in t.kept:
            lift_in_a_window(t)
        if not hasattr(t, "program"):
            return
        shown, words, alive = message(t, "finished_game_drawn", ([str(t.program), "--window", "--mute"], t.finished))
        if any(w.kind == "#32770" for w in shown):
            r.needs_card("The finished game shows a message", words)
        else:
            r.check(bool(shown) and alive, "The finished game runs outside the project", words or "no window")
    finally:
        [os.environ.pop(k) for k in more]
