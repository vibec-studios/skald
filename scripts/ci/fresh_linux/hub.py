import drawn


def hub(t):
    r, box = t.r, t.box
    said = box.ada("cd ~/Downloads && tar -xzf skald-hub-*-linux-x86_64.tar.gz && cd skald-hub-*/ && ./install.sh")
    if not r.check(said.good, "The Hub is unpacked, `./install.sh`", said.last):
        return
    r.find("It says", said.last)
    call = "~/.local/bin/skald-hub"
    said = box.ada("for f in ~/.local/lib/skald-hub/skald-hub*; do ldd $f | grep 'not found'; done; true")
    r.check(not said.out.strip(), "Both programs of the Hub find their libraries", said.out[:300])
    said = box.ada(f"{call} doctor")
    r.check(said.good, "`skald-hub doctor`", said.last)
    r.find("What the Hub says about this computer", str(said.json().get("says")))
    said = box.ada(f"{call} install nightly")
    if not r.check(said.good, "`skald-hub install nightly`", said.last):
        return
    said = box.ada(f"{call} new second --kind topdown2d --version nightly")
    r.check(said.good, "`skald-hub new second --kind topdown2d`", said.last)
    said = box.ada(f"{call} open second", more=drawn.SHOW, limit=240)
    r.check(said.good, "`skald-hub open second` opens the editor", said.last)
    drawn.picture("hub_editor")
    box.root("pkill -KILL -u ada || true")
    box.root("apt-get install -y -qq libgl1 libegl1 libgl1-mesa-dri")
    drawn.watch(t, "hub_window", "~/.local/bin/skald-hub-app", t.home, 60)
    said = box.ada("cd ~/Downloads/skald-hub-*/ && ./install.sh --remove && ls ~/.local/bin ~/.local/share")
    r.check(said.good, "`./install.sh --remove`", said.last)
    r.find("What stays", " ".join(said.out.split())[:400])
