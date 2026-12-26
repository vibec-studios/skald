import os
import sys
import traceback
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.append(str(HERE.parent / "fresh"))

import arriving
import drawn
import hub
import making
import others
from box import Box
from tell import Report


class Trip:
    def __init__(self, r):
        self.r, self.give = r, Path(os.environ["FRESH_GIVE"])
        self.home, self.finished = "/home/ada", None
        self.box = Box("ada", "ubuntu:24.04")

    def plays(self, game, what):
        for command, says in (("check", "`skald check`"), ("test", "the bot of the game wins")):
            said = self.box.ada(f"skald {command}", at=f"{self.home}/games/{game}")
            self.r.check(said.good, f"{what}: {says}", said.last)


r = Report()
trip = Trip(r)
PARTS = [
    ("1. Skald is unpacked as the guide says", arriving.arrive),
    ("2. New games, without a window", making.games),
    ("3. The dev mode and the editor without a card", making.without_a_card),
    ("4. A finished game", making.finished),
    ("5. A window, with a card drawn by the processor", drawn.windows),
    ("6. The Hub", hub.hub),
    ("7. Other systems", others.others),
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
