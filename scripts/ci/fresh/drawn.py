import json

import screen
from making import message, opens
from tell import HERE


def windows(t):
    r = t.r
    card = next((HERE / "mesa").glob("lvp_icd*.json"))
    told = json.loads(card.read_text("utf8"))
    told["ICD"]["library_path"] = str(HERE / "mesa/vulkan_lvp.dll")
    card.write_text(json.dumps(told), "utf8")
    more = {"VK_DRIVER_FILES": str(card), "VK_ICD_FILENAMES": str(card)}
    said = t.hub("doctor", more=more)
    r.find("What the Hub says with it", str(said.json().get("says")))
    if opens(t, "meadow", "editor_new_2d", more):
        r.find("The editor in 2D", "picture editor_new_2d.png")
    opens(t, "walk", "editor_new_3d", more)
    if not hasattr(t, "program"):
        return
    import os
    os.environ.update(more)
    shown, words, alive = message(t, "finished_game_drawn", ([str(t.program), "--window", "--mute"], t.finished))
    [os.environ.pop(k) for k in more]
    if any(w.kind == "#32770" for w in shown):
        r.needs_card("The finished game shows a message", words)
    else:
        r.check(bool(shown) and alive, "The finished game runs outside the project", words or "no window")
    screen.wait(lambda: not screen.windows(lambda w: w.at in {s.at for s in shown}), 10)
