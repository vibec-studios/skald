import functools, http.server, os, sys, tempfile, threading, time
from pathlib import Path

import look
import watch
from kept import READY, asked, begin
from trouble import Page
from watch import tell

BOT = Path("crates/skald-start/games/platformer2d/bots/finish.luau")
LONGEST = 600
DRIVE = """
const [bot, many] = arguments;
const [stage, held] = [window.stage, new Set()];
const step = stage.step.bind(stage);
const run = window.run = { secs: 0, presses: 0, told: "" };
const press = (code, down) => {
  if (held.has(code) === down) return;
  if (down) run.presses += 1;
  down ? held.add(code) : held.delete(code);
  dispatchEvent(new KeyboardEvent(down ? "keydown" : "keyup", { code, cancelable: true }));
};
stage.ask(`_told = nil
  local function pass(text) _told = "won: " .. text end
  local function fail(text) _told = "lost: " .. text end
  _bot = (function() ${bot}
  end)()`);
const wish = "local i = _bot(1 / 60) return `{i.x or 0} {i.y or 0} {i.jump and 1 or 0} {i.dodge and 1 or 0}`";
stage.step = () => {
  for (let k = 0; k < many && !run.told; k += 1) {
    const [x, y, jump, dash] = stage.ask(wish).match(/-?\\d[\\d.]*(?:e-?\\d+)?/g).map(Number);
    press("KeyA", x < -0.15);
    press("KeyD", x > 0.15);
    press("KeyS", y < -0.3);
    press("ArrowUp", y > 0.3);
    press("Space", jump === 1);
    press("ShiftLeft", dash === 1);
    step(1 / 60);
    run.secs += 1 / 60;
    if (stage.ask("return _told ~= nil").includes("true")) run.told = stage.ask("return _told");
  }
  if (run.told) {
    [...held].forEach((code) => press(code, false));
    delete stage.step;
  }
};
"""


def plays(base, files):
    with Page(f"{base}jumper/", look.WAYS[0], files) as tab:
        tab.wait(lambda: tab.run(READY), bool, watch.PATIENCE)
        begin(tab)
        tab.run(DRIVE, BOT.read_text("utf8"), 12)
        from_, places = time.time(), {30: "forest", 60: "water", 90: "raft"}
        run = tab.run("return window.run")
        while not run["told"] and not tab.seen().get("error") and time.time() - from_ < LONGEST:
            time.sleep(0.5)
            run = tab.run("return window.run")
            for x in [x for x in places if tab.hero()[0] > x]:
                tab.page(f"jumper_{places.pop(x)}")
        took = f"{run}, {time.time() - from_:.0f} s in the browser, hero at {tab.hero()}"
        tell("Jumper is played with keys from the start to the open gate", "won: " in run["told"], took)
        time.sleep(6)
        tab.page("jumper_won")
        tab.key("e", True)
        time.sleep(1)
        tab.key("e", False)
        at = tab.wait(tab.hero, lambda p: p[0] < 10, 30)
        tell("After the end the key E begins again", at[0] < 10, str(at))
        asked(tab, "settings:listen('keys') return 1")
        time.sleep(1)
        tab.key("j", True)
        tab.key("j", False)
        heard = tab.wait(lambda: asked(tab, "return settings:heard()"), lambda t: "KeyJ" in t, 10)
        tell("The settings hear a new key", "KeyJ" in heard, heard)
        bad = [c for c in tab.console() if c.startswith("SEVERE")] or tab.seen().get("error")
        tell("No errors on the way", not bad, f"{bad or 'nothing on the console'}")


def main():
    watch.OUT.mkdir(parents=True, exist_ok=True)
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(look.Quiet, directory=look.FOLDER))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as files:
        plays(f"http://localhost:{server.server_port}/", Path(files))
    if out := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(out, "a", encoding="utf8") as f:
            f.write("\n".join(["### Jumper from the start to the end", *(n[1] for n in watch.NOTES), ""]))
    sys.exit(not all(n[0] for n in watch.NOTES))


if __name__ == "__main__":
    main()
