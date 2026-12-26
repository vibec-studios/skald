import os
import shutil
from pathlib import Path

from tell import HERE, run

MISSING = 0xC0000135


def starts(t, program, who, old=False):
    windows = Path(os.environ["SYSTEMROOT"])
    said = run(program, "--version", more={"PATH": f"{windows / 'System32'};{windows}"})
    if said.code != MISSING:
        return t.r.check(said.good, f"{who} starts on a Windows without the runtime of Visual C++", said.last)
    what = f"{who} needs the runtime of Visual C++, which a fresh Windows lacks. It lies beside it from here on"
    t.r.find(what) if old else t.r.check(False, what)
    for file in (HERE / "runtime").iterdir():
        shutil.copy(file, program.parent)
    return False


def take_back(folder):
    for file in (HERE / "runtime").iterdir():
        (folder / file.name).unlink(missing_ok=True)
