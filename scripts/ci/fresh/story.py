import ctypes
import json
import sys
import traceback
from pathlib import Path

import drawn
import every
import hub
import leaving
import lifting
import making
import over
from tell import HERE, Report

ctypes.WinDLL("kernel32").SetErrorMode(0x8003)
plan = json.loads((HERE / "plan.json").read_text("utf8"))
r = Report()
trip = hub.Trip(r, plan, Path.home())
PARTS = [
    ("1. The Hub is loaded and installed", hub.setup),
    (f"2. Skald {plan['old']} and the first games", making.old_games),
    ("2b. A newer Hub over the old one", over.newer_hub),
    (f"3. Skald {plan['new']} beside it", lifting.beside),
    ("4. The old game in the new editor", lifting.in_the_editor),
    ("5. The old game through the Hub", lifting.through_the_hub),
    ("5b. Every kind of old game goes there and back", every.there_and_back),
    ("6. A new game and a few clicks", making.new_game),
    ("7. With a card drawn by the processor: the windows and a finished game", drawn.windows),
    ("8. Everything is removed", leaving.leave),
]
for name, part in PARTS:
    r.part(name)
    try:
        part(trip)
    except Exception as e:
        traceback.print_exc()
        r.check(False, "This part could not go on", f"{type(e).__name__}: {e}")
    r.write()
    sys.stdout.flush()
print(f"\n{r.bad} wrong")
sys.exit(min(r.bad, 1))
