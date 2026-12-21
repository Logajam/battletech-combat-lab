"""
tests/check_sounds.py - the sound list's own check (the owner, 2026-12-21: "Swapping out one sound file for another shouldn't really require full checks").

    python tests/check_sounds.py

A change that touches only `engine/lab/web/sounds/` (the clips and `sounds.json`) runs this and nothing else (tests/run_checks.py level "sounds").
It checks that: the list parses; every entry names a clip that exists, is in the folder and DECODES (ffmpeg, when installed; else its header is read), is
under the size cap, and every clip in the folder is used; every entry is either a clip or `synth` with a sound of that name in play_sound.js `SND_SYNTH`;
the 50 events of INTEGRATION__SOUND_LIST.md are each listed once; an `on` names an engine record that exists (INTEGRATION__EVENTS.md); gain and rate are
sane; and CREDITS.md names every clip that is not the blank one. Exit 0 = pass.
"""
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DIR = os.path.join(REPO, "engine", "lab", "web", "sounds")
CAP_BYTES = 300_000        # one clip; a short effect is a few KB, the cap keeps a stray full-length track out of the page
BLANK_CAP = 4_000          # the silent placeholder stays tiny
failed = []


def ok(cond, msg):
    print(("  ok   " if cond else "  FAIL ") + msg)
    if not cond:
        failed.append(msg)


def decodes(path):
    """True when the clip plays: ffmpeg decodes it, or (no ffmpeg) its header is a WAV / MP3 / Ogg one."""
    if shutil.which("ffmpeg"):
        r = subprocess.run(["ffmpeg", "-v", "error", "-i", path, "-f", "null", "-"], capture_output=True, text=True)
        return r.returncode == 0 and not r.stderr.strip()
    head = open(path, "rb").read(4)
    return head[:4] == b"RIFF" or head[:3] == b"ID3" or head[:2] in (b"\xff\xfb", b"\xff\xf3", b"\xff\xf2") or head == b"OggS"


def main():
    man = json.load(open(os.path.join(DIR, "sounds.json"), encoding="utf-8"))
    ev = man["events"]
    ok(man.get("v") == 1 and ev, f"sounds.json reads: {len(ev)} entries")
    blank = man.get("blank", "blank.wav")
    files = {f for f in os.listdir(DIR) if f != "sounds.json"}
    used = {e["file"] for e in ev.values() if e.get("file")}
    ok(blank in files, f"the blank clip {blank} is there")
    for f in sorted(used):
        p = os.path.join(DIR, f)
        if not os.path.exists(p):
            ok(False, f"{f}: listed but missing"); continue
        n = os.path.getsize(p)
        ok(n <= (BLANK_CAP if f == blank else CAP_BYTES), f"{f}: {n} bytes (cap {BLANK_CAP if f == blank else CAP_BYTES})")
        ok(decodes(p), f"{f}: decodes")
    ok(files == used, f"every clip in the folder is used and every used clip is there (unused: {sorted(files - used)})")
    # names: the list's numbers 1..50 once each, plus the synthesized ones kept
    nums = sorted(e["list"] for e in ev.values() if "list" in e)
    ok(nums == list(range(1, 51)), f"the 50 events of INTEGRATION__SOUND_LIST.md are listed once each ({len(nums)} found)")
    synth_src = open(os.path.join(REPO, "engine", "lab", "web", "play_sound.js"), encoding="utf-8").read()
    block = synth_src[synth_src.index("const SND_SYNTH = {"):]
    synth_names = set(re.findall(r"^  (\w+): \(", block[:block.index("\n};")], re.M))
    for name, e in ev.items():
        if e.get("synth"):
            ok(name in synth_names, f"{name}: a synthesized sound of that name is in play_sound.js")
        else:
            ok(bool(e.get("file")), f"{name}: names a clip")
        ok(0 <= e.get("gain", 1) <= 2 and 0.25 <= e.get("rate", 1) <= 4, f"{name}: gain and rate are sane")
    kinds = set(re.findall(r"^\| `([A-Z_]+)` \|", open(os.path.join(REPO, "INTEGRATION__EVENTS.md"), encoding="utf-8").read(), re.M))
    for name, e in ev.items():
        for o in e.get("on", []):
            ok(o["k"] in kinds, f"{name}: plays on {o['k']}, an engine record kind")
    credits = open(os.path.join(REPO, "CREDITS.md"), encoding="utf-8").read()
    for f in sorted(used - {blank}):
        ok(f in credits, f"{f}: CREDITS.md names it")
    print("PASS" if not failed else f"FAILED ({len(failed)})")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
