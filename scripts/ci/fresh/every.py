import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from tell import differences, files


def trip(t, place, kind):
    old, new = t.plan["old"], t.plan["new"]
    game = place / kind
    made = t.skald(old, "new", kind, "--kind", kind, at=place)
    if not made.good:
        return kind, [f"new: {made.last}"]
    before, wrong = files(game), []
    for args in (("--packages",), ("--packages", "--objects")):
        up = t.skald(new, "upgrade", *args, at=game)
        if not up.good:
            wrong.append(f"upgrade {' '.join(args)}: {up.last}")
            continue
        count = 0
        while count < 9 and t.skald(new, "upgrade", "--undo", at=game).good:
            count += 1
        if left := differences(before, files(game)):
            wrong.append(f"{' '.join(args)} and back: {', '.join(left)[:200]}")
    return kind, wrong


def there_and_back(t):
    kinds = [k["name"] for k in t.hub("kinds", "--version", t.plan["old"]).json()["kinds"]]
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as at, ThreadPoolExecutor(4) as pool:
        done = list(pool.map(lambda kind: trip(t, Path(at), kind), kinds))
    for kind, wrong in done:
        t.r.check(not wrong, f"{kind}: there and back, byte for byte", " / ".join(wrong))
