import argparse
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HOME = ROOT / "packages"
SOURCE = "https://github.com/skaldengine/packages"
EXAMPLES = ROOT / "cache/examples"
MARK = "loaded.txt"


def git(at, *args):
    subprocess.run(["git", "-C", str(at), *args], check=True)


def load(commit, at, *folders):
    git(at, "init", "-q")
    git(at, "remote", "add", "origin", SOURCE)
    git(at, "fetch", "-q", "--depth", "1", "--filter=blob:none", "origin", commit)
    git(at, "sparse-checkout", "set", *folders)
    git(at, "-c", "core.autocrlf=false", "-c", "advice.detachedHead=false", "checkout", "-q", "FETCH_HEAD")


def packages(at):
    return sorted(p for p in (at / "packages").iterdir() if (p / "package.toml").is_file() and p.name != "test_package")


def examples(commit, names):
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as at:
        load(commit, Path(at), *(f"examples/{name}" for name in names))
        for name in names:
            if not (Path(at) / "examples" / name).is_dir():
                sys.exit(f"there is no example '{name}' in {SOURCE} at {commit}, see scripts/packages.txt")
            shutil.rmtree(EXAMPLES / name, ignore_errors=True)
            shutil.copytree(Path(at) / "examples" / name, EXAMPLES / name)
    print(f"Loaded into cache/examples/: {', '.join(names)}")


def main():
    ask = argparse.ArgumentParser(description="Loads the packages that some tests need into packages/")
    ask.add_argument("--examples", nargs="+", metavar="NAME", help="load these examples into cache/examples/ instead")
    names = ask.parse_args().examples
    commit = (ROOT / "scripts/packages.txt").read_text("utf8").strip()
    if names:
        return examples(commit, names)
    mark = HOME / MARK
    had, *ours = mark.read_text("utf8").split() if mark.is_file() else [""]
    if had == commit:
        return print(f"The packages are there: {', '.join(ours)}")
    HOME.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as at:
        load(commit, Path(at), "packages")
        new = packages(Path(at))
        foreign = [p.name for p in new if (HOME / p.name).exists() and p.name not in ours]
        if foreign:
            sys.exit(f"packages/ has {', '.join(foreign)} already, which this script did not put there. Move it away.")
        mark.unlink(missing_ok=True)
        for name in ours:
            shutil.rmtree(HOME / name, ignore_errors=True)
        for p in new:
            shutil.copytree(p, HOME / p.name)
        mark.write_text("\n".join([commit, *(p.name for p in new)]) + "\n", "utf8")
    print(f"Loaded into packages/: {', '.join(p.name for p in new)}")


if __name__ == "__main__":
    main()
