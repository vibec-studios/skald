# TITLE

An empty 2D game, seen from the side, made with the engine Skald: sky, grass, and everything for a first level. Start it with `skald play` in this folder.

There is nobody to play yet and nothing to win. Drag `prefabs/hero` into the scene, paint platforms and coins, and put `prefabs/goal` at the end.

| | Keyboard | Gamepad |
|---|---|---|
| Run | A D or arrows | Left stick or D-pad |
| Jump, hold for a higher one | Space, W or arrow up | A |
| Down through planks | S or arrow down | Stick or D-pad down |
| Pause, start again, settings | Esc | Start |

## What to change first

Keep `skald dev` or `skald edit` running: every file you save appears at once.

| To | Change |
|---|---|
| ground, platforms and coins | the rows in `scenes/start.toml`, one sign per metre, or paint them in `skald edit` with the tool *Tiles* |
| how fast the hero runs and how high it jumps | `hero` in `prefabs/hero.toml` |
| how many coins the flag asks for, and the scene that follows | `goal` in `prefabs/goal.toml` |
| what a hero, a coin and a flag do | `scripts/components/` |
| a number of coins on the screen | `skald screen new coins --like counter`: every coin counts in `store.coins` |
| the pictures | `sprites/` and `tiles/`: paint over them. How a picture is divided stands in the text beside it |
| other keys | `input.toml`. Players change them in the settings too |

`skald build` makes the finished game, `skald build --web` a page to play it in a browser. Everything about 2D: `skald docs 2d`.
