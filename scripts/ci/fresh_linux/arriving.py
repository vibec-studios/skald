from box import libraries, steps

FILES = "$(find ~/Skald -type f \\( -perm -u+x -o -name '*.so*' \\) ! -name '*.sh')"


def lacks(t):
    said = t.box.ada(f"for f in {FILES}; do ldd \"$f\" 2>/dev/null | grep 'not found' | sed \"s|^|$f|\"; done")
    return sorted({" ".join(x.split()) for x in said.out.splitlines() if x.strip()})


def arrive(t):
    r, all = t.r, steps()
    for step in all[:-1]:
        said = t.box.ada(step)
        r.check(said.good, "`" + "`, `".join(step.splitlines()) + "`", said.last)
    said = t.box.ada("cat ~/Skald/COMMIT.txt; ls ~/Skald; stat -c '%A %n' ~/Skald/skald ~/Skald/player/*")
    r.find("What is in the folder", said.out[:600])
    r.find("Libraries that an empty Ubuntu lacks", "; ".join(lacks(t)) or "none")
    said = t.box.ada(all[-1])
    r.find(f"`{all[-1]}` in an empty Ubuntu, without what a desktop brings along", f"{said.code}: {said.last}")
    line = libraries("Ubuntu 24.04")
    said = t.box.ada(line)
    r.check(said.good, f"`{line}`", said.last)
    left = lacks(t)
    r.check(not left, "Every program finds its libraries now", "; ".join(left))
    said = t.box.ada(all[-1])
    told = said.json()
    r.check(said.good and bool(told), f"`{all[-1]}` answers", said.last)
    r.find("Card and warnings", f"{told.get('card')}: {told.get('warnings')}")
    r.find("Shader compiler", str(told.get("shader_compiler")))
    for name in ("docs getting-started", "recipe water", "--help"):
        said = t.box.ada(f"skald {name}")
        r.check(said.good and len(said.out) > 200, f"`skald {name}`", said.last)
