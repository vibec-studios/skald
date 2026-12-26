import functools, http.server, re, sys, tempfile, threading, time, urllib.error, urllib.request
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
import look
import watch
from kept import READY, asked, begin
from trouble import Page
from watch import tell

ADDRESS, GAME = sys.argv[2], Path(sys.argv[3])
TYPES = {"html": "text/html", "js": "text/javascript", "json": "application/json", "jpg": "image/jpeg",
         "bin": "application/octet-stream", "skp": "application/octet-stream", "txt": ""}
KEYS = "return document.getElementById('keys').innerText"
AFTER = "return [document.title, document.scripts[1].src, performance.getEntriesByType('resource')" \
    ".map((r) => [r.name.split('/').pop(), r.responseStatus])]"


def quiet(tab, name):
    said = tab.console()
    tell(f"{name}: the console is empty", not said and not tab.seen().get("error"), str(said or "nothing"))


def play(name, base, files):
    with Page(base, look.WAYS[0], files) as tab:
        tab.wait(lambda: tab.run(READY), bool, watch.PATIENCE)
        tab.page(f"{name}_cover")
        keys = " ".join(tab.run(KEYS).split())
        tell(f"{name}: the page is ready and names keys", tab.run(READY) and "jump" in keys.lower(), keys)
        seen = begin(tab)
        tell(f"{name}: it plays", seen.get("pictures", 0) > 10 and not seen.get("error"), str(seen))
        if seen.get("error") or not seen.get("pictures"):
            tab.page(f"{name}_wrong")
            return quiet(tab, name)
        time.sleep(4)
        tab.page(f"{name}_start")
        from_ = tab.hero()
        tab.key("d", True)
        end, last, jumps, middle, won = time.time() + 240, from_[0], 0, False, False
        while time.time() < end and not won:
            time.sleep(1.5)
            here = tab.hero()
            if not middle and here[0] > 9:
                middle = True
                tab.page(f"{name}_running")
            won = "true" in asked(tab, "local g = world:components('goal')[1] return g ~= nil and g.won == true")
            if not won and here[0] - last < 0.05:
                tab.key(" ", True)
                tab.wait(tab.hero, lambda p: p[1] > here[1] + 0.8, 20)
                time.sleep(1.5)
                tab.key(" ", False)
                jumps += 1
            last = here[0]
        coins = asked(tab, "return store.coins")
        tab.page(f"{name}_flag")
        tab.key("d", False)
        here = tab.hero()
        tell(f"{name}: D runs, Space jumps over the step", here[0] > 16 and jumps > 0, f"{from_} to {here}, {jumps} jumps")
        tell(f"{name}: the three coins are collected and the flag is reached", won and coins.startswith("3"), coins)
        loud = tab.until(lambda s: s.get("heard", 0) > 0.001, 5).get("heard", 0)
        print(f"  loudest at the end: {loud}", flush=True)
        back = tab.wait(tab.hero, lambda p: p[0] < 5, 60)
        tell(f"{name}: the level begins again after the flag", back[0] < 5, str(back))
        print(f"  {tab.run(AFTER)}", flush=True)
        quiet(tab, name)


def get(path, **head):
    try:
        with urllib.request.urlopen(urllib.request.Request(ADDRESS + path, headers=head), timeout=60) as a:
            return a.status, dict(a.headers), a.read()
    except urllib.error.HTTPError as e:
        return e.code, dict(e.headers), b""


def server(built):
    wrong = []
    names = sorted(p.relative_to(built).as_posix() for p in built.rglob("*") if p.is_file())
    for name in names:
        state, head, body = get(name)
        kind = head.get("Content-Type", "")
        good = state == 200 and body == (built / name).read_bytes() and int(head["Content-Length"]) == len(body)
        if not good or not kind.startswith(TYPES.get(name.rsplit(".", 1)[-1], "?")):
            wrong.append((name, state, kind, len(body), (built / name).stat().st_size))
        print(f"  {state} {kind} {len(body)} {name}", flush=True)
    tell("The small server gives every file of the built page, with its type", not wrong, f"{len(names)} files, {wrong}")
    state, head, _ = get("")
    fine = state == 200 and head["Content-Type"].startswith("text/html") and head["Cache-Control"] == "no-cache"
    tell("The address itself is the page, never kept by the browser", fine, str(head))
    tell("Other names than this computer are refused", get("", Host="evil.example")[0] == 403, "403")
    tell("What is not there is a 404", get("nothing.js")[0] == 404, "404")


def changed(files):
    file = GAME / "game.toml"
    with Page(ADDRESS, look.WAYS[0], files) as tab:
        tab.wait(lambda: tab.run(READY), bool, watch.PATIENCE)
        file.write_text(re.sub(r'(?m)^title = ".*"', 'title = "Another name"', file.read_text("utf8")), "utf8")
        tab.ask("refresh", {})
        tab.wait(lambda: tab.run(READY), bool, watch.PATIENCE)
        now = tab.run("return document.title")
        tell("After a change the page is new when it is loaded again", now == "Another name", now)
        quiet(tab, "After a change")


def main():
    watch.OUT.mkdir(parents=True, exist_ok=True)
    built = look.FOLDER
    own = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(look.Quiet, directory=built))
    threading.Thread(target=own.serve_forever, daemon=True).start()
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as files:
        server(built)
        play("built", f"http://localhost:{own.server_port}/", Path(files))
        play("tried", ADDRESS, Path(files))
        changed(Path(files))
    sys.exit(not all(n[0] for n in watch.NOTES))


if __name__ == "__main__":
    main()
