import functools, http.server, json, os, statistics, sys, tempfile, threading, time
from pathlib import Path

import look
import watch
from thumb import SIDEWAYS, Phone

OLD, NEW = (Path(p).resolve() for p in sys.argv[1:3])
GAMES, RATES = sys.argv[3:], (1, 4, 6)
LINE = {"offline": False, "latency": 60, "downloadThroughput": 20e6 / 8, "uploadThroughput": 5e6 / 8}
SPY = """
window.marks = { frames: [] };
let own;
Object.defineProperty(window, "seen", { configurable: true, get: () => own, set: (to) => {
  own = to;
  const kept = { ...to };
  for (const name of ["stage", "load_ms", "open_ms", "warm_ms", "sound_ms"]) {
    Object.defineProperty(to, name, { get: () => kept[name], set: (value) => {
      kept[name] = value;
      if (name === "sound_ms") marks.frames.push([to.step_ms, to.draw_ms, value]);
      else marks[name === "stage" ? value : name] ??= performance.now();
    } });
  }
} });
"""
SEEN = """
const files = performance.getEntriesByType("resource").filter((r) => /program\\.bin|shaders\\.bin|\\.skp/.test(r.name));
return { files: files.map((r) => [r.name.split("/").pop(), r.requestStart, r.responseEnd, r.encodedBodySize]),
  marks: { ...marks, frames: [] }, stage: seen.stage, error: seen.error };
"""
FRAMES = "return marks.frames.splice(0)"
HEAD = ["Page", "CPU", "Download", "MB", "Compiled after", "Opened after", "Ready after", "Step", "Draw", "Sound",
        "Slowest 5 %"]


class Slow(Phone):
    def __init__(self, url, files, rate):
        self.rate = rate
        super().__init__(url, files)

    def cdp(self, cmd, **params):
        if cmd == "Page.addScriptToEvaluateOnNewDocument":
            params["source"] += SPY
            super().cdp("Network.enable")
            super().cdp("Network.emulateNetworkConditions", **LINE)
            super().cdp("Emulation.setCPUThrottlingRate", rate=self.rate)
        return super().cdp(cmd, **params)


def frames(tab, secs):
    tab.run(FRAMES)
    time.sleep(secs)
    return tab.run(FRAMES)


def one(base, name, rate, files):
    with Slow(f"{base}{name}/", files, rate) as tab:
        got = tab.wait(lambda: tab.run(SEEN), lambda s: s["stage"] == "ready" or s["error"], 240)
        if got["stage"] != "ready":
            sys.exit(f"{name}: {json.dumps(got)}")
        marks, loaded = got["marks"], got["files"]
        tab.turn(SIDEWAYS)
        tab.run("document.getElementById('play').click()")
        tab.until(lambda s: s["pictures"] > 10)
        time.sleep(2)
        tab.key("d", True)
        all_ = frames(tab, 8)
        tab.key("d", False)
        middle = [statistics.median(f[k] for f in all_) for k in range(3)]
        slowest = sorted(sum(f) for f in all_)[int(len(all_) * 0.95)]
        begun = min(f[1] for f in loaded)
        said = [max(f[2] for f in loaded) - begun, sum(f[3] for f in loaded) / 1e6]
        after = [marks[k] - begun for k in ("load_ms", "open_ms", "ready")]
        print(name, rate, json.dumps(got), len(all_), flush=True)
        return [*said, *after, *middle, slowest]


def main():
    watch.OUT.mkdir(parents=True, exist_ok=True)
    rows, kept = [f"| {' | '.join(HEAD)} |", "|" + "---|" * len(HEAD)], {}
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as files:
        for what, top in (("before", OLD), ("now", NEW)):
            server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(look.Quiet, directory=top))
            threading.Thread(target=server.serve_forever, daemon=True).start()
            for name in GAMES:
                for rate in RATES:
                    row = one(f"http://localhost:{server.server_port}/", name, rate, Path(files))
                    kept[f"{name} {what} {rate}"] = row
                    cells = [f"{row[0]:.0f} ms", f"{row[1]:.1f}", *(f"{v:.0f} ms" for v in row[2:5]),
                             *(f"{v:.1f} ms" for v in row[5:])]
                    rows.append(f"| {name}, {what} | {rate}x | {' | '.join(cells)} |")
                    print(rows[-1], flush=True)
    (watch.OUT / "speed.json").write_text(json.dumps(kept, indent=1))
    if out := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(out, "a", encoding="utf8") as f:
            f.write("\n".join(["### Start and pictures on slow phones", "", *rows, ""]))


if __name__ == "__main__":
    main()
