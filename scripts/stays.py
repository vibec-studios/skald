import subprocess, sys

SECONDS = 15


def main():
    if len(sys.argv) < 2:
        sys.exit("usage: python scripts/stays.py PROGRAM ARGUMENTS. Good if it still runs after 15 seconds")
    p = subprocess.Popen(sys.argv[1:])
    try:
        sys.exit(f"It ended by itself with exit code {p.wait(SECONDS)}")
    except subprocess.TimeoutExpired:
        print(f"It runs for {SECONDS} seconds, stopped", flush=True)
    finally:
        p.kill()
        p.wait()


main()
