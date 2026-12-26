import ctypes
import os
import subprocess
import sys
from ctypes import wintypes
from pathlib import Path

QUERY = 0x0008 | 0x0002


def surroundings():
    advapi, userenv = ctypes.WinDLL("advapi32"), ctypes.WinDLL("userenv")
    kernel = ctypes.WinDLL("kernel32")
    kernel.GetCurrentProcess.restype = wintypes.HANDLE
    token, block = wintypes.HANDLE(), ctypes.c_void_p()
    advapi.OpenProcessToken.argtypes = [wintypes.HANDLE, wintypes.DWORD, ctypes.POINTER(wintypes.HANDLE)]
    userenv.CreateEnvironmentBlock.argtypes = [ctypes.POINTER(ctypes.c_void_p), wintypes.HANDLE, wintypes.BOOL]
    if not advapi.OpenProcessToken(kernel.GetCurrentProcess(), QUERY, ctypes.byref(token)):
        sys.exit("The token of the user cannot be read")
    if not userenv.CreateEnvironmentBlock(ctypes.byref(block), token, False):
        sys.exit("Windows gives the user no environment")
    at, own = block.value, {}
    while text := ctypes.wstring_at(at):
        name, _, value = text[1:].partition("=")
        own[text[0] + name] = value
        at += (len(text) + 1) * 2
    return {k: v for k, v in own.items() if k and not k.startswith("=")}


here = Path(__file__).resolve().parent
own = surroundings() | {"PYTHONIOENCODING": "utf-8", "PYTHONUNBUFFERED": "1"}
story = [sys.executable, "-X", "utf8", str(here / "story.py")]
sys.exit(subprocess.run(story, cwd=own["USERPROFILE"], env=own).returncode)
