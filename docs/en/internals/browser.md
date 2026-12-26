# The program for browsers

What was measured and tried when the program of a 2D game in the browser got small. How it is built is in [Architecture](../architecture.md).

## Size

| State | gzip | Brotli |
|---|---|---|
| Everything of the engine | 10.6 MB | 6.7 MB |
| `FLAT` in what a picture and a step call | 8.6 MB | 5.5 MB |
| `FLAT` also in what reads files and saves | 7.2 MB | 4.65 MB |

- A `return` in the first line is enough, but it has to stand where all ways meet. One call is enough to keep everything behind it: `phys/car/trip.rs` alone held the whole 3D physics, a single `OnceLock` of a kneeling pose held the animations.
- Such a call is found with the names in the `.wasm` file: build the graph of calls, take the dominators, and sum up what each function holds. `tests/web/weigh.py` only says how large the parts are.
- Forms of files are what is left: every form that is read costs code once for TOML, once for a script and once for a save.

Tried and dropped:

| What | Result |
|---|---|
| `wasm-opt` with `-Os`, `-Oz`, `-O2` | 6 to 15 % fewer bytes, but 7 to 9 % more after Brotli |
| `opt-level = "z"` in all crates that do not count | 1 % less |
| One reader for all forms through `erased-serde` | 1.5 % less, and mistakes lose their line |

## Unpacking

- `new Uint8Array(memory.buffer, room(n), n)` breaks when `room` makes the memory grow: the buffer is read before, and is gone after. Ask for the room first. It worked with small pieces and failed only when a fast line delivered a large one, `tests/web/unpack.test.mjs` sends one.

## Pictures of a page as a phone

- ChromeDriver gives a screenshot 10 seconds and then asks for the next one, while the first still runs. With a phone imitated, the screen stays wrong after that: the page is drawn four times, or fingers miss every button until the phone is turned. `tests/web/thumb.py` therefore asks Chrome itself, once. `0 button down` in the test of the phone means that a finger did not arrive, not that the game ignored it.

## A smaller picture on a slow device

- Change the size of the canvas before drawing, never after: a new size empties it, and the page showed black until the next picture came.
