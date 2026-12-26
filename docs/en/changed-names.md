# Changed names in 0.3.0

The engine began in German, and some names in files and scripts stayed that way until 0.3.0. Now all of them are English. The engine no longer knows the old ones, with a single exception: a saved game of a player is found under its old name and goes on under the new one.

A game from before is converted with one command, in its folder. [From 0.2 to 0.3](upgrade-to-0-3.md) goes through it step by step:

```sh
skald upgrade
```

In the editor the button *Bring the game up to date* does the same when it opens such a game. If the game also uses something that is a [package](packages.md) now, `skald upgrade --packages` adds that too, and so does the button.

It changes only places where the word has the meaning below, and renames files in `effects/` and `sounds/`. What it is not sure about is in `look_at` of the answer. Every file as it was goes to `cache/upgrade/`. Look at the difference, then run `skald check` and `skald test`. Until a game is converted, `skald check`, `skald play`, `skald dev` and `skald build` say so.

| Where | Old | New |
|---|---|---|
| `ease` of a key in `anims/` | `weich`, `rein`, `raus`, `halt` | `smooth`, `in`, `out`, `hold` |
| Markers of a clip, `name` in `event`, also `until` and `clip:` | `an`, `aus`, `frei`, `drehen_aus` | `on`, `off`, `free`, `turn_off` |
| `state` of a fighter in `skald/combat` | `frei`, `angriff`, `taumeln`, `tot`, `szene` | `free`, `attack`, `stagger`, `dead`, `scene` |
| Effects, `kind` in `fx:burst` and `fx:emitter` | `staub`, `glut`, `brocken`, `funke`, `flamme`, `gischt` | `dust`, `cinders`, `chunks`, `sparks`, `flames`, `spray` |
| Sound of a blow where a script names none | `hieb` | `swing` |
| `entity:attach`, bone of a thing in the hand | `hand_links` | `hand_left` |
| Name of the weapon in a hand | `<name>_waffe` | `<name>_weapon` |
| `crowd.walk` | `punkte`, `halt`, `blick`, `ende` | `points`, `stops`, `look`, `done` |
| `skald/crowd` | `crowd.linse` | `crowd.lens` |
| First lines of a bot | `-- szene:`, `-- zeit:` | `-- scene:`, `-- time:` |
| Name of the main figure that `skald inspect`, `skald playtest` and the editor look for | `held` | `hero` |
| `skald look --side` | `drei` | `oblique` |
| File with the saved game of a player | `spielstand.json` | `save.json` |

A mistake shows itself: an unknown `ease` or `side` is an error that lists the allowed words, and `skald check` names effects and sounds that do not exist. Only a marker is a free word, and `skald check` gives a hint where a script waits for one that no clip has.

## Markers that your scripts read

The engine reads markers only for the fighters of `skald/combat`, `skald/ai`, `skald/ability` and `skald/shooter`. A game that uses none of these keeps all its markers as they are, they are words of its own.

In the other games `skald upgrade` renames all markers or none. It renames them if it finds every place in the scripts that asks for one: `ev.name == "an"`, `local n = ev.name` and then `n == "an"`, `on("clip:an", …)`, `["until"] = "an"`. If a script takes the name elsewhere, for example into a function of yours or as the key of a table, the scripts stay as they are, and each clip gets the new marker beside the old one, at the same time. The game goes on as before, and one line in `look_at` says so. To tidy up, use the new names in the scripts, then delete the old markers. `skald check` names what you missed.

## The main figure

`skald upgrade` calls a figure with the name `held` `hero` in scenes, cutscenes, dialogues and scripts, and leaves files, models, teams and tags of that name alone. It does so only if every place is clear. If a script uses `"held"` in another way, for example as a key of a table, nothing is renamed and `look_at` names these places. The game works on either way: the commands still find `held`, and say what the name is now.

A saved game keeps things under their names. If players have saved games of yours in which the figure was `held`, let `scripts/migrate.luau` [lift them](saving.md#a-new-version-of-the-game).
