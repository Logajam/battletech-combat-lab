#!/usr/bin/env python3
"""tests/check_step_state.py - no unit flag sticks on the map because a step left it out (the owner, 2026-12-16: the FLIP tag stayed on
units; "Are there any other things that will bug out similarly?").

A step's unit record (engine/core/src/history.rs `unit_state`) names most fields every time, but a few only while they are on
(`out["flip"] = ...`: arms flipped), so the reference records of every other step stay as they were. The pages lay a step's
record over the unit they already hold (play_playback.js `pbApply`, tt_layer.js `enter`), so a field left out when it is off
would keep its last "on" value. This check reads the fields history.rs adds only sometimes and asserts each place that lays
a step's record over a unit first sets that field back (`field: false` before `...p`). It takes a second, needs no browser.
"""
import os, re, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
src = open(os.path.join(ROOT, "engine", "core", "src", "history.rs"), encoding="utf-8").read()
body = src[src.index("pub fn unit_state("):]
body = body[:body.index("\n}\n")]
optional = sorted(set(re.findall(r'out\["(\w+)"\]\s*=', body)))
SITES = [("engine/lab/web/play_playback.js", "pbApply"), ("engine/lab/web/tt_layer.js", "enter")]
fails = 0
if not optional:
    print("FAIL could not find the optional fields of history.rs unit_state"); fails += 1
for path, fn in SITES:
    text = open(os.path.join(ROOT, path), encoding="utf-8").read()
    i = text.index(f"function {fn}(")
    j = text.find("\nfunction ", i + 1)
    lines = [l for l in text[i:j if j > 0 else i + 3000].splitlines() if re.search(r"\{\s*\.\.\.u,", l) and re.search(r"\.\.\.p\b", l)]
    if not lines:
        print(f"FAIL {path} {fn}: no line lays a step's record (...p) over the unit"); fails += 1; continue
    for key in optional:
        good = all(re.search(rf"\.\.\.u,[^}}]*\b{key}:\s*(false|null|undefined|0)\b[^}}]*\.\.\.p\b", l) for l in lines)
        print(f"{'ok  ' if good else 'FAIL'} {path} {fn}: `{key}` (only in a step while it is on) is reset before the step's record")
        fails += not good
print("ALL PASSED" if not fails else f"{fails} FAILED")
sys.exit(1 if fails else 0)
