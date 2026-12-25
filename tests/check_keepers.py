"""
tests/check_keepers.py - the KEEPERS guard: features the owner asked for must not quietly disappear (the owner, 2026-12-08: "features that seem to
disappear ... Do you have a method to avoid mutation like that?"). The list is INTEGRATION__KEEPERS.md; this script checks it in about a second.

    python tests/check_keepers.py                 # check the list (run_checks.py runs this on EVERY change, docs included)
    python tests/check_keepers.py --run           # also run the Rust keeper tests now (cargo test, the keepers' names only)
    python tests/check_keepers.py --stamp K12     # write the fingerprint of a NEW keeper (its line says "Fingerprint: new")
    python tests/check_keepers.py --stamp K1 --owner "2026-12-09: TAG may now also ..."   # re-stamp a CHANGED keeper: only with the owner's word

WHAT IT CHECKS
  1. Every keeper (### K<n>) names at least one test, and each test exists:
       rust <file>::<fn>       a #[test] function in a Rust test file (engine/core/tests/...)
       web <file>::K<n>        a section of a website check between the lines "KEEPER K<n> begin" and "KEEPER K<n> end"
  2. The test is in the suite that actually runs: a Rust file is one of run_checks.py's CARGO_TEST_ARGS, a website check one of WEB_CHECKS.
  3. FINGERPRINT: the keeper's tests' code, white space ignored, hashed. A changed body fails here until it is re-stamped; the stamp needs
     the owner's word (--owner), which is written into the keeper's history. A session may never loosen or re-stamp a keeper on its own.
  4. No keeper dropped: every K id on origin/main is still in the list, either live or under "## Retired keepers" with the owner's word.
  5. TOMBSTONES (### T<n>): methods the owner replaced must not come back. "Never again: `TEXT` in PATH" fails when TEXT appears in a file
     under PATH; "Never again: file PATH" fails when the file exists.
A failing keeper TEST (the feature is broken) shows in the ordinary run (cargo test / the website checks); --run runs just the Rust keepers.
"""

import glob
import hashlib
import os
import re
import subprocess
import sys

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
KEEPERS = os.path.join(REPO_ROOT, "INTEGRATION__KEEPERS.md")
sys.path.insert(0, os.path.join(REPO_ROOT, "tests"))


def parse(text):
    """{'keepers': {id: {...}}, 'retired': set(ids), 'tombstones': {id: [(kind, a, b)]}} from INTEGRATION__KEEPERS.md."""
    keepers, retired, tombs = {}, set(), {}
    section, cur = None, None
    for line in text.splitlines():
        if line.startswith("## "):
            section = "retired" if "Retired keepers" in line else "tomb" if "Tombstones" in line else "keepers" if "Keepers" in line else None
            cur = None
            continue
        m = re.match(r"### ([KT]\d+)\b", line)
        if m:
            cur = m.group(1)
            if section == "retired":
                retired.add(cur)
            elif section == "tomb" and cur.startswith("T"):
                tombs[cur] = []
            elif section == "keepers" and cur.startswith("K"):
                keepers[cur] = {"tests": [], "fingerprint": None, "title": line[4:].strip()}
            continue
        if cur in keepers and section == "keepers":
            t = re.match(r"- Test: (rust|web) (\S+?)::(\S+)", line)
            if t:
                keepers[cur]["tests"].append((t.group(1), t.group(2), t.group(3)))
            f = re.match(r"- Fingerprint: (\S+)", line)
            if f:
                keepers[cur]["fingerprint"] = f.group(1)
        if cur in tombs and section == "tomb":
            n = re.match(r"- Never again: `(.+)` in (\S+)", line)
            if n:
                tombs[cur].append(("text", n.group(1), n.group(2)))
            n = re.match(r"- Never again: file (\S+)", line)
            if n:
                tombs[cur].append(("file", n.group(1), None))
    return {"keepers": keepers, "retired": retired, "tombstones": tombs}


def rust_body(path, name):
    """The text of `fn name` (attributes above it included) in a Rust file, or an error string."""
    src = open(path, encoding="utf-8").read()
    m = re.search(r"\bfn " + re.escape(name) + r"\s*\(", src)
    if not m:
        return None, f"no fn {name} in {path}"
    head = src[:m.start()].rstrip().splitlines()[-3:]
    if not any("#[test]" in h for h in head):
        return None, f"fn {name} in {path} is not a #[test]"
    i = src.index("{", m.end())
    depth = 0
    for j in range(i, len(src)):
        if src[j] == "{":
            depth += 1
        elif src[j] == "}":
            depth -= 1
            if depth == 0:
                return src[m.start():j + 1], None
    return None, f"fn {name} in {path}: unbalanced braces"


def web_section(path, kid):
    """The lines between 'KEEPER <kid> begin' and 'KEEPER <kid> end' in a website check, or an error string."""
    lines = open(path, encoding="utf-8").read().splitlines()
    begin = [i for i, l in enumerate(lines) if f"KEEPER {kid} begin" in l]
    end = [i for i, l in enumerate(lines) if f"KEEPER {kid} end" in l]
    if len(begin) != 1 or len(end) != 1 or end[0] <= begin[0] + 1:
        return None, f"{path}: needs exactly one 'KEEPER {kid} begin' ... 'KEEPER {kid} end' section with code in it"
    return "\n".join(lines[begin[0] + 1:end[0]]), None


def test_text(kind, rel, name):
    path = os.path.join(REPO_ROOT, rel)
    if not os.path.exists(path):
        return None, f"no file {rel}"
    return rust_body(path, name) if kind == "rust" else web_section(path, name)


def fingerprint(texts):
    joined = "\n--\n".join(re.sub(r"\s+", "", t) for t in texts)
    return hashlib.sha256(joined.encode("utf-8")).hexdigest()[:12]


def keeper_print(k):
    """(fingerprint now, errors) of one keeper's tests."""
    texts, errs = [], []
    for kind, rel, name in k["tests"]:
        t, e = test_text(kind, rel, name)
        if e:
            errs.append(e)
        else:
            texts.append(t)
    return (fingerprint(texts) if not errs else None), errs


def in_suite(kind, rel):
    """Is the test file run by run_checks.py?"""
    import run_checks
    if kind == "rust":
        stem = os.path.splitext(os.path.basename(rel))[0]
        args = run_checks.CARGO_TEST_ARGS
        return any(args[i] == "--test" and args[i + 1] == stem for i in range(len(args) - 1))
    return any(s == os.path.basename(rel) for s, _ in run_checks.WEB_CHECKS)


def main_ids():
    """The keeper ids of origin/main's list (empty when there is none yet)."""
    p = subprocess.run(["git", "show", "origin/main:INTEGRATION__KEEPERS.md"], cwd=REPO_ROOT, capture_output=True, text=True, encoding="utf-8")
    return set(parse(p.stdout)["keepers"]) if p.returncode == 0 else set()


def tomb_hits(tombs):
    out = []
    me = os.path.relpath(__file__, REPO_ROOT)
    for tid, rules in tombs.items():
        for kind, a, where in rules:
            if kind == "file":
                if os.path.exists(os.path.join(REPO_ROOT, a)):
                    out.append(f"{tid}: the retired file {a} is back")
                continue
            base = os.path.join(REPO_ROOT, where)
            files = [base] if os.path.isfile(base) else [f for f in glob.glob(os.path.join(base, "**", "*"), recursive=True) if os.path.isfile(f)]
            for f in files:
                rel = os.path.relpath(f, REPO_ROOT)
                if rel == me or rel.endswith(".md"):
                    continue
                try:
                    if a in open(f, encoding="utf-8").read():
                        out.append(f"{tid}: `{a}` is back in {rel}")
                except (UnicodeDecodeError, OSError):
                    pass
    return out


def check():
    if not os.path.exists(KEEPERS):
        print("FAIL: INTEGRATION__KEEPERS.md is missing")
        return 1
    data = parse(open(KEEPERS, encoding="utf-8").read())
    problems = []
    for kid, k in sorted(data["keepers"].items(), key=lambda kv: int(kv[0][1:])):
        if not k["tests"]:
            problems.append(f"{kid}: names no test")
            continue
        now, errs = keeper_print(k)
        problems += [f"{kid}: {e}" for e in errs]
        for kind, rel, _ in k["tests"]:
            if not in_suite(kind, rel):
                problems.append(f"{kid}: {rel} is not run by tests/run_checks.py (add it there)")
        if now and k["fingerprint"] == "new":
            problems.append(f"{kid}: not stamped yet (python tests/check_keepers.py --stamp {kid})")
        elif now and now != k["fingerprint"]:
            problems.append(f"{kid}: its test CHANGED (fingerprint {k['fingerprint']} -> {now}). A keeper may not be loosened: put it back, or ask "
                            f"the owner and re-stamp with --stamp {kid} --owner \"<date>: <his words>\"")
    dropped = main_ids() - set(data["keepers"]) - data["retired"]
    problems += [f"{kid}: on main but gone from the list (a keeper is retired only under '## Retired keepers', with the owner's word)" for kid in sorted(dropped)]
    problems += tomb_hits(data["tombstones"])
    for p in problems:
        print("FAIL: " + p)
    print(f"{len(data['keepers'])} keepers, {len(data['tombstones'])} tombstones: " + ("all kept" if not problems else f"{len(problems)} problem(s)"))
    return 1 if problems else 0


def stamp(kid, owner):
    text = open(KEEPERS, encoding="utf-8").read()
    data = parse(text)
    k = data["keepers"].get(kid)
    if not k:
        sys.exit(f"no keeper {kid}")
    now, errs = keeper_print(k)
    if errs:
        sys.exit("; ".join(errs))
    if k["fingerprint"] not in ("new", None) and k["fingerprint"] != now and not owner:
        sys.exit(f"{kid} changed since it was stamped: re-stamping needs the owner's word (--owner \"<date>: <his words>\")")
    start = text.index(f"### {kid} ")
    nxt = re.search(r"\n(### |## )", text[start + 4:])
    end = start + 4 + nxt.start() if nxt else len(text)
    block = re.sub(r"- Fingerprint: \S+", f"- Fingerprint: {now}", text[start:end])
    if owner and k["fingerprint"] != now:
        block = block.rstrip("\n") + f"\n- Re-stamped ({k['fingerprint']} -> {now}): the owner, {owner}\n"
        if not text[end:].startswith("\n"):
            block += "\n"
    open(KEEPERS, "w", encoding="utf-8").write(text[:start] + block + text[end:])
    print(f"{kid}: fingerprint {now}")


def run_rust():
    data = parse(open(KEEPERS, encoding="utf-8").read())
    by_file = {}
    for k in data["keepers"].values():
        for kind, rel, name in k["tests"]:
            if kind == "rust":
                by_file.setdefault(os.path.splitext(os.path.basename(rel))[0], []).append(name)
    ok = True
    for stem, names in sorted(by_file.items()):
        cmd = ["cargo", "test", "--profile", "checks", "-q", "-p", "btsim_core", "--test", stem, "--", "--exact", *names]
        p = subprocess.run(cmd, cwd=os.path.join(REPO_ROOT, "engine"))
        ok = ok and p.returncode == 0
    return 0 if ok else 1


if __name__ == "__main__":
    a = sys.argv[1:]
    if "--stamp" in a:
        kid = a[a.index("--stamp") + 1]
        owner = a[a.index("--owner") + 1] if "--owner" in a else None
        stamp(kid, owner)
        sys.exit(0)
    code = check()
    if "--run" in a and code == 0:
        code = run_rust()
    sys.exit(code)
