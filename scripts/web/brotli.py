import subprocess, sys

WAY = """
const { brotliCompressSync, brotliDecompressSync, constants: c } = require("node:zlib");
const all = require("node:fs").readFileSync(0);
const params = { [c.BROTLI_PARAM_QUALITY]: 11, [c.BROTLI_PARAM_LGWIN]: 24, [c.BROTLI_PARAM_SIZE_HINT]: all.length };
process.stdout.write(process.argv[1] === "pack" ? brotliCompressSync(all, { params }) : brotliDecompressSync(all));
"""


def run(what, data):
    try:
        return subprocess.run(["node", "-e", WAY, what], input=data, check=True, capture_output=True).stdout
    except FileNotFoundError:
        sys.exit("Node.js is missing, it packs the player for browsers. Install it from https://nodejs.org")


def pack(data):
    return run("pack", data)


def unpack(data):
    return run("unpack", data)
