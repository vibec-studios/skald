import sys, tempfile, time, urllib.request
from pathlib import Path

from PIL import Image

import look
import watch
from kept import READY, begin
from trouble import Page
from watch import tell

BASE = "https://skaldengine.github.io/play/"
GAMES = ["Meadow", "Jumper", "Lamps"]
CARDS = "return [...document.querySelectorAll('.game')].map((a) => [a.querySelector('h2').textContent, " \
    "a.querySelector('.size').textContent, a.getAttribute('href'), a.querySelector('img').naturalWidth])"
LOADED = "return performance.getEntriesByType('resource').map((r) => [r.name.split('/').slice(-2).join('/'), " \
    "r.responseStatus, r.encodedBodySize])"


def there():
    end = time.time() + 1200
    while time.time() < end:
        try:
            with urllib.request.urlopen(f"{BASE}?{time.time()}", timeout=30) as a:
                if "lamps/" in a.read().decode():
                    return True
        except OSError as e:
            print(e, flush=True)
        time.sleep(20)
    return False


def colours(name):
    picture = Image.open(watch.OUT / f"{name}.png").convert("RGB")
    return len(picture.getcolors(1 << 24))


def quiet(tab, name):
    said = tab.console()
    tell(f"{name}: the console is empty", not said and not tab.seen().get("error"), str(said or "nothing"))


def overview(files):
    with Page(BASE, look.WAYS[0], files) as tab:
        cards = tab.wait(lambda: tab.run(CARDS), lambda all_: all(c[3] > 0 for c in all_), 30)
        tab.page("live_overview")
        tell("The overview shows the three games", [c[0] for c in cards] == GAMES and all(c[3] > 0 for c in cards), str(cards))
        for title, _, link, _ in cards:
            tab.ask("url", {"url": BASE})
            tab.click(f'.game[href="{link}"]')
            now = tab.run("return [document.title, location.pathname]")
            tell(f"Its link opens {title}", now[0] == title, str(now))
        quiet(tab, "overview")


def game(name, files):
    with Page(f"{BASE}{name}/", look.WAYS[0], files) as tab:
        tab.wait(lambda: tab.run(READY), bool, watch.PATIENCE)
        tab.page(f"live_{name}_cover")
        seen = begin(tab)
        tell(f"{name}: it loads and plays", seen.get("pictures", 0) > 10 and not seen.get("error"), str(seen))
        loaded = tab.run(LOADED)
        tell(f"{name}: every file came", all(r[1] == 200 for r in loaded), str(loaded))
        time.sleep(4)
        tab.page(f"live_{name}_start")
        before, far = tab.hero(), {}
        for key in "da":
            start = tab.hero()
            tab.key(key, True)
            now = tab.wait(tab.hero, lambda p: abs(p[0] - start[0]) > 1, 40)
            tab.page(f"live_{name}_{key}")
            tab.key(key, False)
            time.sleep(2)
            far[key] = round(now[0] - start[0], 2)
        tell(f"{name}: D and A move the hero", far["d"] > 1 and far["a"] < -1, f"from {before}, {far}")
        many = [colours(f"live_{name}_{k}") for k in ("start", "d", "a")]
        tell(f"{name}: the pictures are drawn", min(many) > 1000, f"{many} colours")
        quiet(tab, name)


def main():
    watch.OUT.mkdir(parents=True, exist_ok=True)
    if not there():
        sys.exit("The new pages are not online")
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as files:
        what = sys.argv[2]
        overview(Path(files)) if what == "overview" else game(what, Path(files))
    sys.exit(not all(n[0] for n in watch.NOTES))


if __name__ == "__main__":
    main()
