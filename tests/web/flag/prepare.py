import sys
from pathlib import Path

ROWS = ["." * 40] * 9 + ["......o..o.o..##........................", "#" * 40, "#" * 40]
OBJECT = '\n[[object]]\nname = "{0}"\nprefab = "{0}"\npos = [{1}, 2]\n{2}'

scene = Path(sys.argv[1]) / "scenes/start.toml"
assert all(len(r) == 40 for r in ROWS)
head, rest = scene.read_text("utf8").split("rows = '''\n", 1)
tail = rest.split("\n'''", 1)[1]
things = OBJECT.format("hero", 2.5, "") + OBJECT.format("goal", 24, "goal = { coins = 3 }\n")
scene.write_text(head + "rows = '''\n" + "\n".join(ROWS) + "\n'''" + tail + things, "utf8", newline="\n")
