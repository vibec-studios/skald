from concurrent.futures import ThreadPoolExecutor

from box import Box, libraries, steps

SYSTEMS = (
    ("ubuntu2204", "ubuntu:22.04", "apt", "Ubuntu 22.04"),
    ("debian12", "debian:12", "apt", "Debian 12"),
    ("debian13", "debian:13", "apt", "Debian 13"),
    ("fedora", "fedora:latest", "dnf", "Fedora"),
    ("arch", "archlinux:latest", "pacman", "Arch"),
)


def one(system):
    name, image, tool, title = system
    box = Box(name, image, tool)
    all = steps()
    lines = [libraries(title), *all, "skald new small --kind topdown2d", "cd small && skald check && skald test",
             "cd small && skald build && skald pack check dist/*/"]
    done = []
    for line in lines:
        said = box.ada(line)
        done.append((line, said))
        if not said.good:
            break
    box.root("pkill -KILL -u ada || true")
    return title, done


def others(t):
    with ThreadPoolExecutor(3) as pool:
        for title, done in pool.map(one, SYSTEMS):
            for line, said in done:
                if not said.good:
                    t.r.check(False, f"{title}: `{line[:120]}`", said.last)
            if done[-1][1].good:
                t.r.check(True, f"{title}: libraries, unpacking, doctor, a new game, check, bot, build")
