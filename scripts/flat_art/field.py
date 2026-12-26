import sys
from pathlib import Path

import numpy as np

import hero
import loot
import rock
from cave import clip_text
from core import blend, fbm, grid, image, noise, pick, ramp, rgb, save_color, sheet, smooth
from folk import DARK
from glade import text
from grove import Paper, merge
from hamlet import IRON
from rock import S

EARTH = ramp("3a2230 57333a 7a4a42 9c6549 bd8856 dcb072")
GRASS = ramp("1f4a3c 2f7046 4d9a48 82c04c bfe060 e8f598")
WOOD = ramp("3a2030 5b3338 8a5440 b87c4c dca866 f4d592")
FAR = ramp("7fb4d2 92c4da a6d3e0")
HILL = ramp("4f9a9c 62ada0 7cc0a2 98d0a6")
CLOTH = ramp("8a1c3a c8343c f0603c ffa050")

TILES = """# Grass, earth and planks. The picture was made with code, see scripts/flat_art in the repository of Skald
size = 16                  # edge of a tile in points of the picture

[tile.earth]
key = "#"                  # its sign in the rows of a map
at = [0, 0]
auto = "blob"              # edges and corners come by themselves
fill = { at = [2, 0], size = [4, 4] }
solid = true
[[tile.earth.deco]]        # blades of grass where nothing stands on it
near = "?.?/###/???"
at = [[3, 4], [4, 4], [5, 4]]
offset = [0, 1]
chance = 0.5
sway = 0.05

[tile.plank]
key = "="
at = [1, 4]
solid = true
one_way = true             # one jumps through it from below, and falls through with the key for down
[[tile.plank.rule]]
near = "???/.##/???"
at = [[0, 4]]
[[tile.plank.rule]]
near = "???/##./???"
at = [[2, 4]]
"""


def tiles(folder):
    out = np.zeros((5 * S, 6 * S, 4))
    out[: 3 * S, : 2 * S] = rock.block(EARTH, GRASS, 1, 0.3)[0]
    out[: 4 * S, 2 * S :] = rock.inside(EARTH, 4, 1, 0.3)[0]
    out[4 * S :, : 3 * S] = rock.planks(WOOD, 3)[0]
    out[4 * S :, 3 * S :] = rock.tufts(GRASS, 5, 3)
    save_color(folder / "field.png", out)
    text(folder / "field.toml", TILES)


def hills(w, h, colors, seed, low, tall, wide):
    x, y = grid(w, h)
    zero = np.zeros_like(x)
    top = h * (1 - low - tall * fbm(x / wide, zero + 0.5, 3, w // wide, seed))
    d = y - top
    leaf = noise(x / 2, y / 2, w // 2, seed + 1)
    tone = 0.75 - d / h * 0.8 + (leaf - 0.5) * 0.10
    tone = np.where(d < 1.5, 0.95, tone)
    return image(pick(colors, np.clip(tone, 0, 0.99)), d > 0)


def cloud(w, h, seed):
    x, y = grid(w, h)
    rng = np.random.default_rng(seed)
    d = np.full(x.shape, -9.0)
    for i in range(7):
        r = rng.uniform(0.16, 0.30) * h * (1.5 - abs(i - 3) * 0.3)
        d = np.maximum(d, r - np.hypot(x - w * (0.17 + 0.11 * i), (y - h * 0.62)))
    on = (d > 0) & (y < h * 0.8)
    v = 0.95 - y / h * 0.5 + (d < 1.2) * 0.1
    return image(blend(ramp("a9cbe6 d8ebf6 ffffff"), v), on)


def flag(frames=6):
    out = []
    for i in range(frames):
        p = Paper(32, 40)
        x, y = p.x, p.y
        p.put((np.abs(x - 8) < 1.1) & (y > 3) & (y < 40), IRON, 0.85 - (x - 7) * 0.25, 3)
        p.put(np.hypot(x - 8, y - 3) < 2.1, loot.GOLD, 0.95 - (y - 2) * 0.1, 4)
        wave = np.sin((x / 9 - i / frames) * 2 * np.pi) * smooth(8, 22, x) * 1.8
        k = (x - 9) / 19
        on = (k > 0) & (k < 1) & (np.abs(y - 11 - wave) < 6 * (1 - k * 0.45))
        shade = np.cos((x / 9 - i / frames) * 2 * np.pi) * 0.22 * smooth(8, 18, x)
        p.put(on, CLOTH, 0.66 + shade - (y - 11) * 0.02, 3)
        out.append(p.done(0.6, DARK))
    return merge(out)


def rimmed(frames):
    out = []
    for f in frames:
        color = f[0].copy()
        a = np.pad(color[..., 3] > 0.5, 1)
        near = a[:-2, 1:-1] | a[2:, 1:-1] | a[1:-1, :-2] | a[1:-1, 2:]
        color[near & ~a[1:-1, 1:-1]] = [*rgb("1a1836"), 1]
        out.append(color)
    return out


def main(game):
    out, tile = Path(game) / "sprites", Path(game) / "tiles"
    for folder in (out, tile):
        folder.mkdir(parents=True, exist_ok=True)
    tiles(tile)
    poses, clips = hero.all_poses()
    names = ["idle", "run", "jump", "fall", "land"]
    last = max(int(str(clips[n]["frames"]).split("-")[-1]) for n in names)
    save_color(out / "hero.png", sheet(rimmed(poses[: last + 1]), 8))
    text(out / "hero.toml", "cell = [32, 32]\nfoot = [16, 31]\n" + clip_text({n: clips[n] for n in names}) + "\n")
    save_color(out / "coin.png", loot.coin()[0])
    text(out / "coin.toml", 'cell = [12, 12]\n[clip.idle]\nframes = "0-5"\nspeed = 9\n')
    save_color(out / "goal.png", flag()[0])
    text(out / "goal.toml", 'cell = [32, 40]\nfoot = [8, 40]\n[clip.idle]\nframes = "0-5"\nspeed = 8\n')
    save_color(out / "far.png", hills(320, 96, FAR, 4, 0.35, 0.6, 80))
    save_color(out / "hills.png", hills(320, 80, HILL, 9, 0.15, 0.7, 64))
    for i, (w, h) in enumerate(((64, 28), (44, 20), (84, 34))):
        save_color(out / f"cloud_{i + 1}.png", cloud(w, h, i + 5))


if __name__ == "__main__":
    main(sys.argv[1])
