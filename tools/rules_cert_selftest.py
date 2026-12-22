"""
tools/rules_cert_selftest.py - does tools/rules_cert.py notice what it should? Each trial copies the code and the certification to a temporary folder,
changes ONE thing there, runs the script and compares the rules it names with the rules it should name. Nothing in the repo is touched.

    python tools/rules_cert_selftest.py        # about ten seconds; exit 1 when a trial fails

Run it after changing rules_cert.py. Not part of tests/run_checks.py.
"""
import concurrent.futures
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = "engine/core/src/"


def sub(path, old, new, count=1):
    def change(d):
        p = os.path.join(d, path)
        s = open(p, encoding="utf-8").read()
        if old not in s:
            raise SystemExit(f"{path}: {old!r} is not there any more: update this trial")
        open(p, "w", encoding="utf-8").write(s.replace(old, new, count))
    return change


def comment(d):
    """Comments, blank lines and line breaks everywhere: nothing may come up."""
    for f in ("combat.rs", "physical.rs", "heat.rs", "los.rs"):
        p = os.path.join(d, SRC, f)
        s = open(p, encoding="utf-8").read()
        s = re.sub(r"^(pub fn \w+)", r"// a new comment\n\n\1", s, flags=re.M)
        open(p, "w", encoding="utf-8").write(s)


def move(d):
    """A function moved to another file with the same code."""
    a, b = os.path.join(d, SRC, "combat.rs"), os.path.join(d, SRC, "heat.rs")
    s = open(a, encoding="utf-8").read()
    i = s.index("pub fn fc_to_tmm")
    j = s.index("\n}\n", i) + 3
    open(a, "w", encoding="utf-8").write(s[:i] + s[j:])
    open(b, "a", encoding="utf-8").write("\n" + s[i:j])


def equipment(d):
    p = os.path.join(d, "mechsim", "equipment.json")
    v = json.load(open(p, encoding="utf-8"))
    v["entries"]["isgaussrifle"]["heat"] = 7
    json.dump(v, open(p, "w", encoding="utf-8"))


# (what is changed, the change, rules that must be listed, the heading they must be under or None for "no rule at all")
TRIALS = [
    ("nothing", lambda d: None, [], None),
    ("only comments and blank lines", comment, [], None),
    ("a rule's own constant (the punch modifier)", sub(SRC + "physical.rs", "PUNCH_MOD: i64 = ", "PUNCH_MOD: i64 = 1 + "), ["CR-CMB2-PHYSICAL-ATTACK-MODIFIERS-TABLE"], "RECHECK"),
    ("a function renamed", sub(SRC + "combat.rs", "fn fc_to_tmm", "fn hexes_to_tmm"), ["CR-PLAY-TERM-TMM"], "RECHECK"),
    ("a function moved to another file", move, ["CR-PLAY-TERM-TMM"], "NOT RECHECK"),
    ("the unequal-numbers count", sub(SRC + "forces.rs", "self.pending_takes = take.min(n)", "self.pending_takes = 1"), ["CR-PLAY-UNEQUAL-NUMBERS"], "RECHECK"),
    ("a helper that a rule's code calls", sub(SRC + "combat.rs", "pub fn fc_to_tmm", "#[inline] pub fn fc_to_tmm"), ["CR-MOVE-IMMOBILE"], "LOOK"),
    ("a rule disconnected (its caller no longer calls it)", sub(SRC + "hazards.rs", "crate::hex_munitions::trigger(b, u, label);", ""), ["CR-STRK-MINEFIELD-TRIGGER"], "LOOK"),
    ("a weapon's row in the equipment table", equipment, ["CR-WEQ1-GAUSS-RIFLE"], "RECHECK"),
    ("a setting's default", sub("engine/defaults/config.json", '"FORCED_WITHDRAWAL": false', '"FORCED_WITHDRAWAL": true'), ["CR-MSN2-FORCED-WITHDRAWAL"], "RECHECK"),
    ("a page function a player's choice goes through", sub("engine/lab/web/play_questions.js", "HANDLERS.stand_up = (r) => {", "HANDLERS.stand_up = (r) => { S.x = 1;"), ["CR-MOVE-STANDING-UP"], "RECHECK"),
    ("a new field in the battle's own struct", sub(SRC + "battle.rs", "pub struct Battle {", "pub struct Battle { pub selftest: i64,"), [], None),
    ("a new entry in the play page's state", sub("engine/lab/web/play.js", "const S = {", "const S = { selftest: 0,"), [], None),
    ("a test that is a rule's evidence", sub("engine/core/tests/forced_withdrawal.rs", "assert!(", "assert!(true || "), ["CR-MSN2-CRIPPLED"], "LOOK"),
]


def trial(t):
    what, change, want, where = t
    with tempfile.TemporaryDirectory() as d:
        for x in ("tools", "rules_cert", "engine/core/src", "engine/core/tests", "engine/defaults", "mechsim/equipment.json"):
            a, b = os.path.join(ROOT, x), os.path.join(d, x)
            os.makedirs(os.path.dirname(b), exist_ok=True)
            shutil.copytree(a, b) if os.path.isdir(a) else shutil.copy(a, b)
        os.makedirs(os.path.join(d, "engine/lab/web"))
        for f in os.listdir(os.path.join(ROOT, "engine/lab/web")):
            if f.endswith(".js"):
                shutil.copy(os.path.join(ROOT, "engine/lab/web", f), os.path.join(d, "engine/lab/web", f))
        run = lambda *a: subprocess.run([sys.executable, os.path.join(d, "tools", "rules_cert.py"), *a], capture_output=True, text=True, encoding="utf-8")
        run("--stamp", "all", "--commit", "selftest", "--date", "2000-01-01")       # start from "nothing has changed"
        git = lambda *a: subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false", *a], cwd=d, capture_output=True)
        git("init", "-q"), git("add", "-A"), git("commit", "-q", "-m", "before")
        change(d)
        out = run().stdout
        rows = lambda text: [x for x in text.splitlines() if x.startswith(("RECHECK", "LOOK", "  CR-"))]
        if rows(out) != rows(run("--mine", "HEAD").stdout):                          # the branch's own list says the same here: only it changed anything
            return False, f"FAIL {what}: --mine lists other rules"
    part = {"RECHECK": set(), "LOOK": set()}
    now = None
    for line in out.splitlines():
        head = re.match(r"(RECHECK|LOOK):", line)
        now = head.group(1) if head else now
        m = re.match(r"  (CR-\S+)  ", line)
        if m and now:
            part[now].add(m.group(1))
    found = f"{len(part['RECHECK'])} to recheck, {len(part['LOOK'])} to look at"
    if where is None:
        ok = not part["RECHECK"] and not part["LOOK"]
    elif where == "NOT RECHECK":
        ok = not (set(want) & part["RECHECK"])
    else:
        ok = set(want) <= part[where]
    return ok, f"{'ok  ' if ok else 'FAIL'} {what}: {found}" + (f"; {', '.join(want)} {'' if ok else 'not '}{where}" if want else "")


def main():
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        got = list(pool.map(trial, TRIALS))
    for _, line in got:
        print(line)
    return 0 if all(ok for ok, _ in got) else 1


if __name__ == "__main__":
    sys.exit(main())
