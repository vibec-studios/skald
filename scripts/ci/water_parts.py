import subprocess, sys
from pathlib import Path

PARTS = {
    "caustics": ("water_light.slang", "    float2 p = at.xz + f->sun_dir.xz / max(f->sun_dir.y, .2) * deep * .75;\n", "    return 1;\n    float2 p = at.xz;\n"),
    "level_slope": ("water_light.slang", "    return s.fine ? g + level_slope(p) : g;", "    return g;"),
    "rings": ("water_light.slang", " + ring_slope(p) * 1.5", ""),
    "murky": ("water_under.slang", "    float level = pc.s->eye_level;\n    float3 sd", "    return c;\n    float level = pc.s->eye_level;\n    float3 sd"),
    "murky_shadow": ("water_under.slang", "shadowed(f, p, sd, .02, 200, 1) ? 0 : 1", "1"),
    "motes": ("water_under.slang", "    float s = 0;\n    for (int k = 0; k < 4", "    return 0;\n    float s = 0;\n    for (int k = 0; k < 4"),
    "level_near": ("water_under.slang", "    if (t != nullptr && pc.s->above", "    if (false && pc.s->above"),
    "through": ("water_under.slang", "    float3 q = refract(d, n, 1.333);", "    return 0;\n    float3 q = refract(d, n, 1.333);"),
    "alive": ("water_spot.slang", "    if (pc.s->tide != nullptr && pc.w", "    if (false && pc.w"),
    "drown": ("water_shade.slang", "if (pc.s->under > 0) drown", "if (false) drown"),
    "refraction": ("water_light.slang", "s.live ? caustics_live(f, s, rp, b.deep, ru, waves) : caustics(f, s, rp, b.deep, ru, waves)", "1"),
    "lace": ("water_shade.slang", "foam = lace_foam(s, n, s.wash + tops + re.wash, w->foam, f->time);", "foam = foam_at(s, n, 0, f->time);"),
    "mirror": ("water_shade.slang", "if (foam.cover < .92 && F > .015)", "if (false)"),
    "whole": ("water_shade.slang", "    if (any(float2(px) >= f->res)) return;", "    if (all(float2(px) >= 0)) return;"),
}


def main():
    skald, out, scenes, shaders = sys.argv[1], Path(sys.argv[2]), sys.argv[3].split(), Path(sys.argv[4])
    for name, (file, old, new) in PARTS.items():
        path = shaders / file
        text = path.read_text("utf8")
        if text.count(old) != 1:
            print("PART", name, "the text stands there", text.count(old), "times")
            continue
        path.write_text(text.replace(old, new), "utf8")
        try:
            for s in scenes:
                view = ["--cam=0,0.6,-8", "--target=6,1.2,-14"] if s == "under" else []
                shot = ["shot", "--scene", s, *view, "--size", "320x180", "--quality", "low", "--frames", "4"]
                r = subprocess.run([skald, *shot, "-o", str(out / f"part_{name}_{s}.png")], capture_output=True, text=True)
                said = "" if r.returncode in (0, -11) else (r.stdout + r.stderr)[-600:]
                print("PART", name, s, r.returncode, said, flush=True)
        finally:
            path.write_text(text, "utf8")


if __name__ == "__main__":
    main()
