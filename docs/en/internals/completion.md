# Completion of scripts

`skald types` ([Completion in your editor](../completion.md)) writes the names an editor offers. `crates/skald-core/src/script/types/` makes them, `crates/skald-cli/src/tools/types.rs` writes the files, `addons/vscode/skald/complete.js` switches everything on.

## One source

The names and their types come from the code: `members.rs` stands in for `mlua` and lets every `UserData` register its fields and methods, so nothing can be forgotten. What the code does not know, stands in `crates/skald-core/lua/types/`:

| File | Holds |
|---|---|
| `members/*.txt` | `World.spawn(what: any): Object -- Makes a new object`: the names of the parameters, better types where Rust only says `any`, one sentence |
| `globals.txt` | Everything without a dot: `on`, `v3`, `wait`, `world` |
| `events.txt` | Every event with its fields. `function(e)` behind `on("hit"` gets them |
| `shapes.txt` | Tables that several functions share, such as `RayHit` |

The help for the modules (`skald/health`, …) comes from the tables in `docs/en/`: `modules.rs` looks for a row that begins with the function, under a heading that names the module.

**You have added a function for scripts?** Add a line to `members/<topic>.txt`. The tests in `types/tests.rs` and `types/agree.rs` fail and name it if the line is missing, has no sentence, describes something that is gone, or says another number of parameters or another type than the code. The same goes for an event that a module sends with `emit("…"`.

## The panel for scripts

The panel *Scripts* of the editor reads the same text that is written for luau-lsp: `types`, `plugin` and `modules`, in a thread when the panel opens and again when the library finds other files. `crates/skald-editor/src/code/words/`:

| File | Does |
|---|---|
| `lore.rs`, `kinds.rs` | Take the text apart: kinds with their members, globals, events, modules. A new form of a line in `types` has to be read here too |
| `bare.rs` | The script with empty comments and texts, in the same length. Finds the beginning of `world:find("a").pos` and the call around the cursor |
| `names.rs` | Which names of the script count at a place, and what they were made from |
| `ask.rs` | Follows a chain to its kind and says what fits |
| `mod.rs`, `show.rs` | Keys, when the list opens, the list |

- A component is asked for its fields by running it (`type_of_component`), with the line that is being typed left out, because `self.` alone is a mistake. If it cannot be run, the last answer counts.
- Enter goes to the text if the word is already complete, or if letters arrive in the same frame. Otherwise fast typing loses a line.
- A click on the list takes the focus from the text. It gets it back in the same frame, as long as the mouse is over the list.

## What luau-lsp wants

Tried with luau-lsp 1.71.0.

- `declare class` is gone, it is `declare extern type X with … end`. The first member needs an empty line after `with`, otherwise its help is lost.
- `--- text` in the line before a member or a function is its help. Before `declare world: World` it is not shown.
- The help of a function in a module stands at the *end of the line before it* (`end --- Heals somebody`). There it counts as well, and the lines keep their numbers, which the debugger needs: `debug/places.rs` takes a copy in `cache/types/skald/` for the module itself.
- A file of definitions needs a name: `"luau-lsp.types.definitionFiles": { "@skald": "…" }`. A list is deprecated.
- `require.directoryAliases` no longer works, the aliases in `.luaurc` do. A module that has a folder beside it (`menu.luau`, `menu/`) has to become `menu/init.luau`.
- A type with several functions for one name cannot tell the type of a parameter of a callback. That is why `script/types/plugin.luau` changes the text before the server reads it: `on("hit", function(e)` becomes `on("hit", function(e: HitEvent)`, `function Driver:tick(dt)` becomes `function Driver.tick(self: Driver, dt: number)`, and `require("skald/menu")` becomes `require("@skald/menu")`. The file on the disk stays as it is.
- Choosing by a word (`car:get("driver")`) only works on something that cannot be nil. So `world:find` says `Object`, and its help says that it may be nil.
- `languageMode` is `nonstrict`. It shows no mistakes at all in names of the engine. `strict` finds them, but gave 1236 messages in 90 scripts of `tests/lab`, nearly all of them wrong.
- A name that is both a field that can be read and a method (`slide`) is `any`. `get` and `add` stand there once for every component, one `function` line after the other.
