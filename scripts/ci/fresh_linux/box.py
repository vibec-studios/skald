import re
import subprocess
from pathlib import Path

from tell import OUT, run

GUIDE = Path(__file__).resolve().parents[3] / "docs/en/getting-started.md"
READY = {
    "apt": "apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq sudo ca-certificates"
           " && echo 'APT::Get::Assume-Yes \"true\";' > /etc/apt/apt.conf.d/90yes",
    "dnf": "dnf install -y -q sudo && echo assumeyes=1 >> /etc/dnf/dnf.conf",
    "pacman": "pacman -Syu --noconfirm --noprogressbar sudo",
}


def quiet(text):
    return "\n".join(x for x in text.splitlines() if not x.startswith(("bash: cannot set term", "bash: no job")))


class Box:
    def __init__(self, name, image, tool="apt"):
        self.name, self.image = name, image
        give = OUT.parent / "give"
        shares = ["-v", "/tmp/.X11-unix:/tmp/.X11-unix", "-v", f"{give}:/give:ro", "--ipc=host"]
        run("docker", "run", "-d", "--init", "--name", name, *shares, image, "sleep", "infinity")
        self.root(READY[tool])
        self.root("useradd -m -s /bin/bash ada && echo 'ada ALL=(ALL) NOPASSWD: ALL' > /etc/sudoers.d/ada"
                  " && install -d -o ada -m 700 /run/user/ada && install -d -o ada /home/ada/Downloads /home/ada/games"
                  " && cp /give/*.tar.gz /home/ada/Downloads/ && chown ada /home/ada/Downloads/*")

    def root(self, line, limit=900):
        return run("docker", "exec", self.name, "sh", "-c", line, limit=limit)

    def call(self, line, at, more, limit):
        env = {"XDG_RUNTIME_DIR": "/run/user/ada", "LANG": "C.UTF-8", "HOME": "/home/ada", "USER": "ada"} | (more or {})
        given = [x for k, v in env.items() for x in ("-e", f"{k}={v}")]
        inside = ["timeout", "-k", "5", str(limit), "bash", "-ic", line]
        return ["docker", "exec", "-u", "ada", "-w", at, *given, self.name, *inside]

    def ada(self, line, at="/home/ada", more=None, limit=900):
        said = run(*self.call(line, at, more, limit), limit=limit + 30)
        said.err = quiet(said.err)
        return said

    def begin(self, line, at="/home/ada", more=None, limit=600):
        print(f"$ {line} &")
        return subprocess.Popen(self.call(line, at, more, limit), stdout=subprocess.PIPE, stderr=subprocess.STDOUT)

    def end(self, *programs):
        for p in programs:
            run("docker", "exec", self.name, "sh", "-c", f"for p in /proc/[0-9]*; do case \"$(readlink $p/exe)\" in "
                f"*/{p}*) kill -KILL ${{p#/proc/}};; esac; done")


def section():
    text = GUIDE.read_text("utf8")
    return text.split("\n### On Linux\n")[1].split("\n### ")[0]


def steps():
    return [s.strip() for s in re.findall(r"```sh\n(.*?)```", section(), re.S)]


def libraries(system):
    row = next(line for line in section().splitlines() if line.startswith("|") and system in line)
    return re.search(r"`(sudo [^`]+)`", row)[1].replace("pacman -S ", "pacman -S --noconfirm ")
