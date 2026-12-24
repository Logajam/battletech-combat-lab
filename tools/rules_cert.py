"""
tools/rules_cert.py - the Core Rulebook certification: which rule is checked, where it lives in the code, and which rules need checking AGAIN.

The owner, 2026-12-22: "Go through the core rule book summary rule by rule and create a document certifying that rule is correct, and where in the
code its represented. Then the next time we get this bug up our butts we can skip all the parts of the code that were not changed."

    python tools/rules_cert.py --mine               # before merging a change: only the rules YOUR branch touched (compared with origin/main)
    python tools/rules_cert.py                      # a rules audit: everything that needs rechecking since each rule was certified
    python tools/rules_cert.py --rules DIR          # ... and which rules' summary text changed (DIR = a clone of the private rules library)
    python tools/rules_cert.py --rule CR-MOVE-FACING   # one rule: its entry, its code, what changed under it
    python tools/rules_cert.py --code piloting_rolls.rs::fall_damage   # the rules that rest on one piece of code (before you edit it)
    python tools/rules_cert.py --verify             # is the data sound? (every name exists, every status is known)
    python tools/rules_cert.py --stamp ID [ID ...]  # after rechecking: certify these rules at the code as it is now (--stamp all: every rule)
    python tools/rules_cert.py --render             # write INTEGRATION__CORE_CERTIFICATION.md from the data

WHEN TO RENEW a certification, and when to leave it alone: rules_cert/README.md, "When a certification is renewed". It never holds up a merge.

THE DATA (rules_cert/): one JSON file per Core chapter in rules_cert/core/, one entry per rule of the library's Core summary, in book order; the
fields are explained in rules_cert/README.md. rules_cert/snapshots/ holds, for each certification day, a fingerprint of every named piece of code.

HOW A CHANGE IS FOUND. Every function, constant, type, page function, equipment row and setting gets a fingerprint of its code with comments, spacing
and line breaks left out, so a reworded comment or a moved line changes nothing. A rule names the pieces it rests on (its "code"). Then:
  RECHECK  a piece the rule names was changed or is gone (renamed or deleted), or the rule's summary text changed (with --rules)
  LOOK     the named pieces are the same, but something one of them calls directly changed, the list of places that call one of them changed (the
           way a rule gets disconnected without being edited), or a test that is its evidence changed
           A struct (or a page object like S) that only GAINED fields does not count here: whoever uses the new field changed too.
  (deep)   something further down the chain of calls changed: counted, and listed with --deep, because nearly everything ends up there
A piece that only moved to another file with the same code is followed and counts as unchanged.

WHAT IT CANNOT CATCH: see rules_cert/README.md, "What the script cannot catch". In short: a new piece of code that breaks a rule without touching or
calling anything the rule names (a new phase step that changes a unit's state between two others, say), order of steps inside code no rule names, data
files other than the equipment table and the settings (unit files, maps), page layout, and mistakes in the certification itself.
Python only, no packages, about two seconds. It is not part of tests/run_checks.py.
"""

import argparse
import hashlib
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CERT = os.path.join(ROOT, "rules_cert")
CORE = os.path.join(CERT, "core")
SNAPS = os.path.join(CERT, "snapshots")
PAGE = os.path.join(ROOT, "INTEGRATION__CORE_CERTIFICATION.md")
RUST_DIR = os.path.join(ROOT, "engine", "core", "src")
TEST_DIR = os.path.join(ROOT, "engine", "core", "tests")
WEB_DIR = os.path.join(ROOT, "engine", "lab", "web")
EQUIPMENT = os.path.join(ROOT, "mechsim", "equipment.json")
CONFIG = os.path.join(ROOT, "engine", "defaults", "config.json")
WEB_SKIP = {"three.min.js", "mechsprites.js", "spritemap.js", "unit_models.js"}
# files that only decide what a computer player does: they call the rules, so they are left out of "who calls this" (a bot's new idea is not a rule change)
BOT_FILES = {"hydra.rs", "legate.rs", "caspar.rs", "bttt.rs", "duke.rs", "gladiator.rs", "gladiator_bots.rs", "princess.rs", "princess_modern.rs",
             "princess_fire.rs", "princess_geometry.rs", "princess_memory.rs", "princess_deploy.rs", "princess_artillery.rs", "move_eval.rs",
             "move_select.rs", "replay_bots.rs", "bridge.rs", "movement_attacks_bots.rs", "bot_targets.rs", "bot_aimed_shots.rs", "bot_heat_equipment.rs",
             "weapon_selection.rs", "expected_damage.rs", "playout.rs", "mm_line.rs"}

STATUSES = {
    "correct": "Correct",
    "wrong": "Wrong",
    "missing": "Missing",
    "partial": "Partly done",
    "ruling": "Owner's ruling",
    "na": "Not applicable",
    "unsure": "Can't be certified",
}
PROOFS = {"tested": "tested", "read": "read", "run": "run", "": ""}


# ---- reading code -------------------------------------------------------------------------------------------------------------------------
RUST_TOKEN = re.compile(r'''
    (?P<ws>\s+)
  | (?P<lc>//[^\n]*)
  | (?P<raw>b?r(?P<h>\#*)".*?"(?P=h))
  | (?P<str>b?"(?:\\.|[^"\\])*")
  | (?P<char>b?'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F]+\}|.)|[^'\\])')
  | (?P<life>'[A-Za-z_]\w*)
  | (?P<id>[A-Za-z_]\w*!?)
  | (?P<num>\d[\w.]*)
  | (?P<p>::|->|=>|.)
''', re.X | re.S)


def rust_tokens(src):
    """The code as a list of tokens, comments and white space left out."""
    out, i, n = [], 0, len(src)
    while i < n:
        if src.startswith("/*", i):          # nested block comments
            depth, i = 1, i + 2
            while i < n and depth:
                if src.startswith("/*", i):
                    depth, i = depth + 1, i + 2
                elif src.startswith("*/", i):
                    depth, i = depth - 1, i + 2
                else:
                    i += 1
            continue
        m = RUST_TOKEN.match(src, i)
        kind = m.lastgroup if m.lastgroup != "h" else "raw"
        text = m.group(0)
        i = m.end()
        if kind in ("ws", "lc"):
            continue
        if kind == "id" and text.endswith("!") and src.startswith("=", i):   # `x!= y`
            out.append(text[:-1])
            out.append("!")
            continue
        if kind == "num" and text.endswith(".") and src.startswith(".", i):  # `0..9`
            text = text[:-1]
            i -= 1
        out.append(text)
    return out


def close_of(tok, i):
    """The index of the bracket that closes the one at i."""
    pair = {"{": "}", "(": ")", "[": "]"}
    depth = 0
    for j in range(i, len(tok)):
        t = tok[j]
        if t in pair:
            depth += 1
        elif t in ("}", ")", "]"):
            depth -= 1
            if depth == 0:
                return j
    return len(tok) - 1


ITEM_WORDS = {"fn", "const", "static", "struct", "enum", "type", "trait", "impl", "mod", "macro_rules!", "union"}


def rust_items(src):
    """({name: tokens}, {imported short name: module or None for a glob}) of a Rust file: `f`, `Type::method`, `CONST`, `Type`."""
    tok = rust_tokens(src)
    items, uses = {}, []

    def add(name, body):
        k, n = name, 2
        while k in items:
            k, n = f"{name}#{n}", n + 1
        items[k] = body

    def walk(i, end, prefix):
        while i < end:
            attrs = []
            start = i
            while i < end and tok[i] == "#":
                j = close_of(tok, i + 1 if tok[i + 1] == "[" else i + 2)
                attrs.append("".join(tok[i:j + 1]))
                i = j + 1
            if i >= end:
                return
            word, j = tok[i], i
            while j < end and tok[j] not in ITEM_WORDS and tok[j] not in ("use", ";", "{", "="):
                j = close_of(tok, j) + 1 if tok[j] == "(" else j + 1
            if j >= end:
                return
            word = tok[j]
            if word == "const" and j + 1 < end and tok[j + 1] in ("fn", "unsafe", "extern"):
                j += 1
                while tok[j] != "fn":
                    j += 1
                word = "fn"
            if word == "use":
                k = j
                while tok[k] != ";":
                    k += 1
                uses.append(tok[j + 1:k])
                i = k + 1
                continue
            if word in ("fn", "struct", "enum", "trait", "impl", "mod", "macro_rules!", "union", "const", "static", "type"):
                k = j
                while k < end and tok[k] not in ("{", ";"):
                    if tok[k] in ("(", "["):
                        k = close_of(tok, k)
                    elif word in ("const", "static") and tok[k] == "=":
                        while tok[k] != ";":
                            k = close_of(tok, k) + 1 if tok[k] in ("(", "[", "{") else k + 1
                        break
                    k += 1
                stop = close_of(tok, k) if k < end and tok[k] == "{" else k
                body = tok[start:stop + 1]
                test = any("cfg(test)" in a for a in attrs)
                if word == "impl":
                    head = tok[j + 1:k]
                    depth, names, last = 0, [], None
                    for t in head:                      # the implemented type: the last plain name outside <...>, after `for` if there is one
                        if t == "<":
                            depth += 1
                        elif t == ">":
                            depth -= 1
                        elif depth == 0 and t == "for":
                            names, last = [], None
                        elif depth == 0 and t == "where":
                            break
                        elif depth == 0 and re.match(r"[A-Za-z_]\w*$", t):
                            names.append(t)
                    if names and not test:
                        walk(k + 1, stop, prefix + names[-1] + "::")
                elif word == "mod":
                    if tok[k] == "{":
                        walk(k + 1, stop, "test::" if test else prefix)
                elif word == "trait":
                    walk(k + 1, stop, prefix + tok[j + 1] + "::")
                elif not test:
                    name = tok[j + 1] if tok[j + 1] != "mut" else tok[j + 2]
                    add(prefix + name, body)
                i = stop + 1
                if word in ("struct", "union") and i < end and tok[i] == ";":
                    i += 1
                continue
            i = (close_of(tok, j) if tok[j] == "{" else j) + 1

    walk(0, len(tok), "")
    return items, uses


JS_TOKEN = re.compile(r'''
    (?P<ws>\s+)
  | (?P<lc>//[^\n]*)
  | (?P<bc>/\*.*?\*/)
  | (?P<str>"(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])*')
  | (?P<id>[A-Za-z_$][\w$]*)
  | (?P<num>\d[\w.]*)
  | (?P<p>=>|\?\.|.)
''', re.X | re.S)
JS_REGEX = re.compile(r"/(?:\\.|\[(?:\\.|[^\]\\\n])*\]|[^/\\\n\[])+/[a-z]*")
JS_BEFORE_REGEX = {"(", ",", "=", ":", "[", "!", "&", "|", "?", "{", "}", ";", "=>", "return", "typeof", "case", "+", "-", "*", "%", "<", ">", "~", "^", None}


def js_template_end(src, i):
    """src[i] is a backtick: the index just past the closing one (nested ${...} and templates followed)."""
    i += 1
    while i < len(src):
        c = src[i]
        if c == "\\":
            i += 2
        elif c == "`":
            return i + 1
        elif src.startswith("${", i):
            depth, i = 1, i + 2
            while i < len(src) and depth:
                c = src[i]
                if c == "`":
                    i = js_template_end(src, i)
                    continue
                if c in "\"'":
                    j = i + 1
                    while j < len(src) and src[j] != c:
                        j += 2 if src[j] == "\\" else 1
                    i = j + 1
                    continue
                depth += (c == "{") - (c == "}")
                i += 1
        else:
            i += 1
    return i


def js_tokens(src):
    out, i, prev, n = [], 0, None, len(src)
    while i < n:
        c = src[i]
        if c == "`":
            j = js_template_end(src, i)
            out.append(src[i:j])
            prev, i = "`", j
            continue
        if c == "/" and not src.startswith(("//", "/*"), i) and prev in JS_BEFORE_REGEX:
            m = JS_REGEX.match(src, i)
            if m:
                out.append(m.group(0))
                prev, i = "/re/", m.end()
                continue
        m = JS_TOKEN.match(src, i)
        i = m.end()
        if m.lastgroup in ("ws", "lc", "bc"):
            continue
        prev = m.group(0)
        out.append(prev)
    return out


def js_items(src):
    """{name: tokens} of a page script's top level: `function f`, `const f = ...`, `HANDLERS.f = ...`."""
    tok, items, i, n = js_tokens(src), {}, 0, 0
    n = len(tok)

    def statement_end(i):
        """End of the statement starting at i: the `;` at this level, or the last bracket before a new top-level word."""
        while i < n:
            if tok[i] in ("{", "(", "["):
                j = close_of(tok, i)
                if tok[i] == "{" and (j + 1 >= n or tok[j + 1] not in (".", ")", ",", ";", "(", "[", "?", ":", "+", "-", "|", "&", "=", "=>")):
                    return j
                i = j + 1
            elif tok[i] == ";":
                return i
            else:
                i += 1
        return n - 1

    while i < n:
        t = tok[i]
        if t == "async" and i + 1 < n and tok[i + 1] == "function":
            i += 1
            t = "function"
        if t == "function" and i + 1 < n:
            k = i + 2 if tok[i + 1] == "*" else i + 1
            j = k + 1
            while j < n and tok[j] != "(":
                j += 1
            j = close_of(tok, j) + 1
            j = close_of(tok, j)
            items[tok[k]] = tok[i:j + 1]
            i = j + 1
        elif t in ("const", "let", "var"):
            j = statement_end(i)
            if i + 1 < n and re.match(r"[\w$]+$", tok[i + 1]):
                items[tok[i + 1]] = tok[i:j + 1]
            i = j + 1
        elif i + 3 < n and tok[i + 1] == "." and tok[i + 3] == "=" and re.match(r"[A-Za-z_$][\w$]*$", t):
            j = statement_end(i)
            items[f"{t}.{tok[i + 2]}"] = tok[i:j + 1]
            i = j + 1
        elif t in ("{", "(", "["):
            i = close_of(tok, i) + 1
        else:
            i += 1
    return items


def mark(tokens):
    return hashlib.sha256("\x1f".join(tokens).encode("utf-8")).hexdigest()[:10]


def parts(tokens):
    """A struct's fields, or the top-level entries of a page object (`const S = {...}`), as a set of fingerprints; None for anything else."""
    at = tokens.index("{") if "{" in tokens else 0
    rust = "struct" in tokens[:at]
    if not (rust or (tokens[0] in ("const", "let", "var") and at and tokens[at - 1] == "=")) or close_of(tokens, at) < len(tokens) - 2:
        return None
    out, cur, depth = [["head"] + tokens[:at]], [], 0
    for i, t in enumerate(tokens[at + 1:close_of(tokens, at)]):
        depth += (t in ("{", "(", "[") or (rust and t == "<")) - (t in ("}", ")", "]") or (rust and t == ">"))
        if t == "," and depth == 0:
            out.append(cur)
            cur = []
        else:
            cur.append(t)
    return sorted({mark(x) for x in out + [cur] if x})


# method names of the standard library too: `x.next()` says nothing about whose `next` it is, so such a call is not followed
STD_METHODS = {"next", "len", "get", "get_mut", "iter", "insert", "remove", "push", "pop", "clone", "contains", "clear", "extend", "retain", "take",
               "replace", "map", "filter", "min", "max", "abs", "first", "last", "find", "position", "any", "all", "sum", "count", "entry", "keys",
               "values", "is_empty", "split", "join", "parse", "borrow", "borrow_mut", "eq", "cmp", "hash", "fmt", "from", "into", "default"}


class Code:
    """Every named piece of the code now: `items` {name: fingerprint}, `calls` {name: names it uses}, `callers` {name: fingerprint of who uses it}."""

    def __init__(self):
        self.items, self.calls, self.tokens = {}, {}, {}
        files, uses = {}, {}
        for d, tag in ((RUST_DIR, ""), (TEST_DIR, "tests/")):
            for f in sorted(os.listdir(d)):
                if f.endswith(".rs"):
                    src = open(os.path.join(d, f), encoding="utf-8").read()
                    files[tag + f], uses[tag + f] = rust_items(src)
                    if tag:                                              # a rule may name a whole test file as its evidence
                        self.items[tag + f], self.tokens[tag + f] = mark(rust_tokens(src)), []
        web = {}
        for f in sorted(os.listdir(WEB_DIR)):
            if f.endswith(".js") and f not in WEB_SKIP:
                web["web/" + f] = js_items(open(os.path.join(WEB_DIR, f), encoding="utf-8").read())
        for f, its in list(files.items()) + list(web.items()):
            for name, tok in its.items():
                self.items[f"{f}::{name}"] = mark(tok)
                self.tokens[f"{f}::{name}"] = tok
        eq = json.load(open(EQUIPMENT, encoding="utf-8"))
        for k, row in eq["entries"].items():
            keep = {a: b for a, b in row.items() if a not in ("notes", "verified", "source")}
            self.items[f"equipment#{k}"] = mark([json.dumps(keep, sort_keys=True)])
        self.items["equipment#*"] = mark(sorted(k + v for k, v in self.items.items() if k.startswith("equipment#")))   # the whole table
        for k, v in json.load(open(CONFIG, encoding="utf-8")).items():
            self.items[f"setting#{k}"] = mark([json.dumps(v, sort_keys=True)])
        self.parts = {k: x for k, tok in self.tokens.items() if tok and not k.startswith("tests/") for x in [parts(tok)] if x}
        self._link_rust(files, uses)
        self._link_web(web)
        back = {}
        for a, bs in self.calls.items():
            f, name = a.split("::", 1)
            if f in BOT_FILES or f.startswith("tests/") or name.startswith("test::"):
                continue
            for b in bs:
                if b != a:
                    back.setdefault(b, set()).add(a)
        self.back = back
        self.callers = {k: mark(sorted(v)) for k, v in back.items()}

    def _link_rust(self, files, uses):
        by_module = {f[:-3]: f for f in files if not f.startswith("tests/")}
        methods = {}
        for f, its in files.items():
            if not f.startswith("tests/"):
                for name in its:
                    if "::" in name:
                        methods.setdefault(name.split("::")[-1], []).append(f"{f}::{name}")
        for f, its in files.items():
            short, globs, alias = {}, [f], {}
            for u in uses[f]:
                self._use(u, by_module, short, globs, alias)
            for name, tok in its.items():
                me, found = f"{f}::{name}", set()
                for i, t in enumerate(tok):
                    if not re.match(r"[A-Za-z_]\w*$", t):
                        continue
                    nxt = tok[i + 1] if i + 1 < len(tok) else ""
                    prv = tok[i - 1] if i else ""
                    if prv == "::" and i >= 2:                       # module::name or Type::name
                        q = tok[i - 2]
                        g = by_module.get(alias.get(q, q))
                        if g and t in files[g]:
                            found.add(f"{g}::{t}")
                        else:
                            for h in ([by_module[short[q]]] if short.get(q) in by_module else []) + globs + ([by_module[tok[i - 4]]] if i >= 4 and tok[i - 4] in by_module else []):
                                if f"{q}::{t}" in files[h]:
                                    found.add(f"{h}::{q}::{t}")
                                    break
                    elif prv == "." and nxt == "(":                  # a method: every one of that name, if the name is rare
                        got = methods.get(t, []) if t not in STD_METHODS else []
                        if len(got) <= 3:
                            found.update(got)
                    elif prv != ".":
                        for h in ([by_module[short[t]]] if short.get(t) in by_module else []) + globs:
                            if t in files[h]:
                                found.add(f"{h}::{t}")
                                break
                found.discard(me)
                self.calls[me] = found

    @staticmethod
    def _use(u, by_module, short, globs, alias):
        """`use crate::a::b;`, `use crate::a::{b, c as d};`, `use crate::a::*;` (and btsim_core:: in the tests)."""
        text = "".join(x if x != "as" else " as " for x in u)

        def split(s):
            out, depth, cur = [], 0, ""
            for c in s:
                depth += (c == "{") - (c == "}")
                if c == "," and depth == 0:
                    out.append(cur)
                    cur = ""
                else:
                    cur += c
            return [x for x in out + [cur] if x]

        def go(path, s):
            if s.startswith("{") and s.endswith("}"):
                for x in split(s[1:-1]):
                    go(path, x)
                return
            m = re.match(r"(\w+)::(.*)$", s, re.S)
            if m:
                go(path + [m.group(1)], m.group(2))
                return
            if s == "*":
                if path and path[-1] in by_module:
                    globs.append(by_module[path[-1]])
                return
            a, _, b = s.partition(" as ")
            if a == "self" and path:
                alias[b or path[-1]] = path[-1]
            elif a in by_module and (not path or path[-1] in ("crate", "btsim_core")):
                alias[b or a] = a
            elif path:
                short[b or a] = path[-1]

        go([], text)

    def _link_web(self, web):
        where = {}
        for f, its in web.items():
            for name in its:
                where.setdefault(name, f)
        for f, its in web.items():
            for name, tok in its.items():
                found = set()
                for i, t in enumerate(tok):
                    texts = [t] if not t.startswith("`") else re.findall(r"[A-Za-z_$][\w$]*", t)
                    for w in texts:
                        if w in where and w != name and (i == 0 or tok[i - 1] != "."):
                            found.add(f"{where[w]}::{w}")
                self.calls[f"{f}::{name}"] = found


# ---- the certification data ----------------------------------------------------------------------------------------------------------------
def load():
    """[(chapter file name, chapter dict)] in book order; every rule entry in chapter["rules"]."""
    out = []
    for f in os.listdir(CORE):
        if f.endswith(".json"):
            out.append((f, json.load(open(os.path.join(CORE, f), encoding="utf-8"))))
    return sorted(out, key=lambda x: x[1]["order"])


def save(name, ch):
    with open(os.path.join(CORE, name), "w", encoding="utf-8") as h:
        json.dump(ch, h, ensure_ascii=False, indent=1)
        h.write("\n")


_SNAP = {}


def snapshot(sid):
    if sid not in _SNAP:
        _SNAP[sid] = json.load(open(os.path.join(SNAPS, sid + ".json"), encoding="utf-8"))
    return _SNAP[sid]


def record_marks(rules_dir):
    """{rule id: fingerprint of its record} from the library's summary (its text is private: only the fingerprint is kept here)."""
    out, d = {}, os.path.join(rules_dir, "summary", "core-rules")
    for f in sorted(os.listdir(d)):
        if not f.endswith(".yaml"):
            continue
        cur, buf = None, []
        for line in open(os.path.join(d, f), encoding="utf-8").read().splitlines() + ["- id: "]:
            m = re.match(r"- id:\s*(\S*)", line)
            if m:
                if cur:
                    out[cur] = mark([" ".join(buf)])
                cur, buf = m.group(1).strip("\"'"), []
            elif not line.lstrip().startswith("#"):
                buf.append(" ".join(line.split()))
    return out


def code_at(ref):
    """The code as it was where this branch left `ref` (origin/main): (that commit, its Code)."""
    import subprocess
    import tarfile
    import tempfile
    git = lambda *a: subprocess.run(["git", *a], cwd=ROOT, capture_output=True)
    base = git("merge-base", ref, "HEAD").stdout.decode().strip()
    if not base:
        sys.exit(f"--mine: git does not know {ref} here. Fetch it first (git fetch origin main), or name another: --mine REF.")
    dirs = {k: globals()[k] for k in ("RUST_DIR", "TEST_DIR", "WEB_DIR", "EQUIPMENT", "CONFIG")}
    with tempfile.TemporaryDirectory() as d:
        with open(os.path.join(d, "t.tar"), "wb") as h:
            h.write(git("archive", base, *[os.path.relpath(p, ROOT).replace(os.sep, "/") for p in dirs.values()]).stdout)
        with tarfile.open(os.path.join(d, "t.tar")) as t:
            t.extractall(d, filter="data") if hasattr(tarfile, "data_filter") else t.extractall(d)
        globals().update({k: os.path.join(d, os.path.relpath(p, ROOT)) for k, p in dirs.items()})
        try:
            return base[:8], Code()
        finally:
            globals().update(dirs)


def changes(rule, code, snap=None):
    """What changed under a rule since its snapshot (or since `snap`): (recheck reasons, look reasons, deep names)."""
    snap = snap or snapshot(rule["at"])
    was, was_callers = snap["items"], snap["callers"]
    homes = None

    def moved(name):
        """The same code under another name (a moved or renamed piece)."""
        nonlocal homes
        if homes is None:
            homes = code.__dict__.setdefault("_homes", {})
            if not homes:
                for k, h in code.items.items():
                    homes.setdefault(h, []).append(k)
        got = homes.get(was.get(name), [])
        return got[0] if len(got) == 1 else None

    recheck, look, here = [], [], []
    for a in rule.get("code", []):
        if a not in code.items:
            m = moved(a)
            if m:
                here.append(m)
            else:
                recheck.append(f"{a} is gone (renamed, or deleted)")
        else:
            here.append(a)
            if code.items[a] != was.get(a):
                recheck.append(f"{a} changed")
    for t in rule.get("tests", []):
        if t in was and code.items.get(t) != was[t] and not (t not in code.items and moved(t)):
            look.append(f"its test {t} changed or is gone")
    seen, first = set(here), set()
    for a in here:
        if a in was_callers and code.callers.get(a) != was_callers[a]:
            old, new = set(snap.get("back", {}).get(a, [])), code.back.get(a, set())
            look.append(f"who uses {a} changed" + (f" (no longer: {', '.join(sorted(old - new))})" if old - new else ""))
        first |= code.calls.get(a, set())

    def differs(n):
        if n not in was:
            return True
        if code.items.get(n) == was[n]:
            return False
        old, new = snap.get("parts", {}).get(n), code.parts.get(n)       # a struct that only GAINED fields: whoever uses the new field changed too
        return not (old and new and set(old) <= set(new))

    for n in sorted(first - seen):
        if differs(n):
            look.append(f"{n}, which it calls, changed")
    seen |= first
    deep, layer = [], first
    while layer:
        nxt = set()
        for a in layer:
            nxt |= code.calls.get(a, set())
        nxt -= seen
        deep += [n for n in sorted(nxt) if differs(n)]
        seen |= nxt
        layer = nxt
    return recheck, look, deep


def need(rule):
    """Is this a rule whose certification rests on code (a rule that is missing or not applicable has none)?"""
    return bool(rule.get("code")) and rule["status"] != "na"


TODO_MINE = """
What to do (rules_cert/README.md, "When a certification is renewed"). None of this holds up your merge:
  - What the rule does in play is the same (speed, names, moved code, a new field)? Renew it: --stamp ID [ID ...], and say why in the Change Record.
  - You built or fixed the rule itself? Correct its entry in rules_cert/core/ first, then --stamp it.
  - It behaves differently in some other way, or you cannot tell? Do NOT stamp it. Leave it due and name it in the Change Record.
  - LOOK is a glance. If your change does not reach the rule, there is nothing to do and nothing to stamp."""
TODO_ALL = """
This is the audit's list: everything due, whoever changed it. If you only came to change some code, run --mine instead: the rest is not yours to clear.
When to renew a certification and when to leave it: rules_cert/README.md, "When a certification is renewed"."""


def cmd_check(args, chapters, code):
    marks = record_marks(args.rules) if args.rules else {}
    red, amber, fine, deep_n, base, old, late = [], [], 0, 0, None, None, 0
    if args.mine:
        base, old = code_at(args.mine)
        base_snap = {"items": old.items, "callers": old.callers, "back": {k: sorted(v) for k, v in old.back.items()}, "parts": old.parts}
    known = {r["id"] for _, ch in chapters for r in ch["rules"]}
    for _, ch in chapters:
        for r in ch["rules"]:
            recheck, look, deep = changes(r, code) if need(r) else ([], [], [])
            if old and (recheck or look or deep):                        # only what this branch changed; a rule it stamped again is settled
                recheck, look, deep = changes(r, code, base_snap)
                if recheck and changes(r, old)[0]:
                    recheck.insert(0, "ALREADY DUE before your change: leave it due, unless you check the whole rule")
                    late += 1
            if marks:
                if r["id"] not in marks:
                    recheck.append("its summary record is gone from the library")
                elif r.get("record") and marks[r["id"]] != r["record"]:
                    recheck.append("its summary text changed in the library")
            if recheck:
                red.append((r, recheck + look))
            elif look:
                amber.append((r, look))
            else:
                fine += 1
            if deep:
                deep_n += 1
                if args.deep and not recheck:
                    amber.append((r, [f"(deep) {', '.join(deep[:6])}{' ...' if len(deep) > 6 else ''} changed"]))
    new = sorted(set(marks) - known)
    for title, rows in (("RECHECK: the rule's own code, or its text, changed", red), ("LOOK: something next to it changed", amber)):
        if rows:
            print(f"\n{title} ({len(rows)})")
            for r, why in rows:
                print(f"  {r['id']}  (p.{r['page']}, {r['name']}) - was {STATUSES[r['status']].lower()}")
                for w in why:
                    print(f"      {w}")
    if new:
        print(f"\nNEW in the library, not certified yet ({len(new)}): {', '.join(new)}")
    total = sum(len(ch["rules"]) for _, ch in chapters)
    print(f"\n{total} rules: {len(red)} to recheck, {len(amber)} to look at, {fine} " + (f"not touched by this branch (since {base})" if old else "unchanged since they were certified")
          + (f" ({deep_n} rest, further down, on something that changed: --deep lists them)" if deep_n else "") + ".")
    if red or amber:
        print(TODO_MINE if old else TODO_ALL)
    if not args.rules and not old:
        print("The rules' own text was not compared: add --rules DIR (a clone of the private rules library).")
    return 1 if args.strict and (red or new) else 0


def cmd_rule(args, chapters, code):
    for _, ch in chapters:
        for r in ch["rules"]:
            if r["id"] == args.rule:
                print(json.dumps(r, ensure_ascii=False, indent=1))
                if need(r):
                    for label, xs in zip(("RECHECK", "LOOK", "deep"), changes(r, code)):
                        print(f"{label}: {'; '.join(xs) if xs else 'nothing changed'}")
                return 0
    print("no such rule")
    return 1


def cmd_code(args, chapters, code):
    direct = [r for _, ch in chapters for r in ch["rules"] if any(args.code in c for c in r.get("code", []))]
    print(f"Rules that name {args.code} ({len(direct)}):")
    for r in direct:
        print(f"  {r['id']}  p.{r['page']}  {r['name']}")
    near = [r for _, ch in chapters for r in ch["rules"] if r not in direct and any(args.code in n for c in r.get("code", []) for n in code.calls.get(c, ()))]
    print(f"Rules whose code calls it ({len(near)}):")
    for r in near:
        print(f"  {r['id']}  p.{r['page']}  {r['name']}")
    return 0


def cmd_verify(args, chapters, code):
    bad, seen = [], set()
    marks = record_marks(args.rules) if args.rules else {}
    for f, ch in chapters:
        for r in ch["rules"]:
            i = r["id"]
            if i in seen:
                bad.append(f"{i}: listed twice")
            seen.add(i)
            if r["status"] not in STATUSES:
                bad.append(f"{i}: unknown status {r['status']!r}")
            if r.get("proof", "") not in PROOFS:
                bad.append(f"{i}: unknown proof {r['proof']!r}")
            if r["status"] in ("correct", "partial", "wrong", "ruling") and not r.get("code"):
                bad.append(f"{i}: {r['status']}, but no code named")
            if r["status"] in ("correct", "partial", "ruling", "wrong") and not r.get("proof"):
                bad.append(f"{i}: no proof kind")
            if r.get("proof") == "tested" and not r.get("tests"):
                bad.append(f"{i}: tested, but no test named")
            if r["status"] != "correct" and not r.get("note") and not r.get("gap"):
                bad.append(f"{i}: {r['status']} needs a note")
            if r["status"] in ("missing", "wrong", "partial") and not r.get("gap"):
                bad.append(f"{i}: {r['status']} needs a gap (rules_cert/gaps.json)")
            for c in r.get("code", []) + r.get("tests", []):
                if c not in code.items:
                    bad.append(f"{i}: no such code {c}")
            if r.get("at") and not os.path.exists(os.path.join(SNAPS, r["at"] + ".json")):
                bad.append(f"{i}: no snapshot {r['at']}")
    if marks:
        bad += [f"{i}: in the library, not in the certification" for i in sorted(set(marks) - seen)]
        bad += [f"{i}: not in the library" for i in sorted(seen - set(marks))]
    for b in bad:
        print(b)
    print(f"{len(seen)} rules, {len(bad)} problem(s).")
    return 1 if bad else 0


def head_commit():
    import subprocess
    p = subprocess.run(["git", "rev-parse", "--short=8", "HEAD"], cwd=ROOT, capture_output=True, text=True)
    return p.stdout.strip() or "unknown"


def cmd_stamp(args, chapters, code):
    """Certify the named rules at the code as it is now: a snapshot of today's code, and the rules point to it."""
    import datetime
    commit = args.commit or head_commit()
    sid = f"{args.date or datetime.date.today().isoformat()}-{commit}"
    marks = record_marks(args.rules) if args.rules else {}
    wanted, n = set(args.stamp), 0
    for f, ch in chapters:
        for r in ch["rules"]:
            if "all" in wanted or r["id"] in wanted:
                r["at"] = sid
                if r["id"] in marks:
                    r["record"] = marks[r["id"]]
                n += 1
        save(f, ch)
    os.makedirs(SNAPS, exist_ok=True)
    back = {k: sorted(v) for k, v in code.back.items() if any(k in r.get("code", []) for _, ch in chapters for r in ch["rules"])}
    with open(os.path.join(SNAPS, sid + ".json"), "w", encoding="utf-8") as h:
        json.dump({"commit": commit, "items": code.items, "callers": code.callers, "back": back, "parts": code.parts}, h, indent=0, sort_keys=True)
        h.write("\n")
    used = {r.get("at") for _, ch in chapters for r in ch["rules"]}
    for f in os.listdir(SNAPS):
        if f[:-5] not in used:
            os.remove(os.path.join(SNAPS, f))
    print(f"{n} rule(s) certified at {sid}.")
    return 0


def cmd_render(args, chapters, code):
    """INTEGRATION__CORE_CERTIFICATION.md: the same data for a person to read."""
    out = []
    w = out.append
    count = {s: 0 for s in STATUSES}
    tested = ran = 0
    for _, ch in chapters:
        for r in ch["rules"]:
            count[r["status"]] += 1
            tested += r.get("proof") == "tested"
            ran += r.get("proof") == "run"
    total = sum(count.values())
    w("# Core Rulebook certification\n")
    w("GENERATED by `python tools/rules_cert.py --render` from `rules_cert/`: edit the data, not this page. How it works, and what the script cannot")
    w("catch: `rules_cert/README.md`. Rules are described in our own words, with the printed page; the book's text is not in this repo.\n")
    commits = sorted({snapshot(r["at"])["commit"] for _, ch in chapters for r in ch["rules"] if r.get("at")})
    w(f"**{total} rules**, certified at commit{'s' if len(commits) != 1 else ''} {', '.join(f'`{c}`' for c in commits)}. "
      f"**Before the next audit, run `python tools/rules_cert.py`**: it lists the rules whose code changed since; the rest can be skipped.\n")
    w("**Changed some code that a rule here rests on?** That never holds up your merge. Run `python tools/rules_cert.py --mine`: it lists the rules your "
      "branch touched and says what to do with them (`rules_cert/README.md`, \"When a certification is renewed\").\n")
    w("| Status | Rules | Means |")
    w("|---|---|---|")
    means = {"correct": "checked against the rule and it matches", "wrong": "built, but not as the book has it", "missing": "not in the game",
             "partial": "some of it is built; the note says what is not", "ruling": "differs from the book on purpose; the note says where the owner's word is",
             "na": "does not apply (campaign, painting, units the game does not have, definitions with nothing to build)",
             "unsure": "the book's text does not settle it, or it could not be checked"}
    for s, label in STATUSES.items():
        w(f"| {label} | {count[s]} | {means[s]} |")
    w(f"\nOf the {total - count['na'] - count['missing']} that apply and are in the game, {tested} are shown by a test (**Tested**), {ran} are tables compared cell by cell by a script, "
      "and the others were checked by reading the code against the rule (**Read**).\n")
    gaps = json.load(open(os.path.join(CERT, "gaps.json"), encoding="utf-8")) if os.path.exists(os.path.join(CERT, "gaps.json")) else {"groups": []}
    rules_by_gap = {}
    for _, ch in chapters:
        for r in ch["rules"]:
            for g in [r.get("gap")] if isinstance(r.get("gap"), str) else r.get("gap") or []:
                rules_by_gap.setdefault(g, []).append(r)
    w("## What does not match the book\n")
    for grp in gaps["groups"]:
        w(f"### {grp['title']}\n")
        w(grp["why"] + "\n")
        for g in grp["gaps"]:
            rs = rules_by_gap.get(g["id"], [])
            w(f"- **{g['id']}. {g['title']}** ({g['page']}). {g['what']} *How often:* {g['often']} *Fix:* {g['fix']}"
              + (f" *Rules:* {', '.join('`' + r['id'] + '`' for r in rs)}." if rs else ""))
        w("")
    for _, ch in chapters:
        w(f"## {ch['title']} (pp.{ch['pages']})\n")
        w("| Rule | Page | Status | Where in the code | Proof and notes |")
        w("|---|---|---|---|---|")
        for r in ch["rules"]:
            proof = {"tested": "**Tested:** " + ", ".join(f"`{t.replace('tests/', '')}`" for t in r.get("tests", [])) + ".", "read": "Read.", "run": "Compared by a script."}.get(r.get("proof", ""), "")
            gap = r.get("gap")
            gap = f" Gap {gap if isinstance(gap, str) else ', '.join(gap)}." if gap else ""
            cell = " ".join(x for x in (proof, r.get("note", "")) if x) + gap
            where = "<br>".join(f"`{c}`" for c in r.get("code", []))
            w(f"| {r['name']}<br>`{r['id']}` | {r['page']} | {STATUSES[r['status']]} | {where} | {cell.replace('|', '/')} |")
        w("")
    text = "\n".join(out).rstrip() + "\n"
    if args.check:
        same = os.path.exists(PAGE) and open(PAGE, encoding="utf-8").read() == text
        print("the page is up to date" if same else "the page is out of date: run --render")
        return 0 if same else 1
    open(PAGE, "w", encoding="utf-8").write(text)
    print(f"wrote {os.path.relpath(PAGE, ROOT)} ({len(text)} bytes)")
    return 0


def main():
    p = argparse.ArgumentParser(description="The Core Rulebook certification: what needs rechecking since each rule was certified.")
    p.add_argument("--rules", metavar="DIR", help="a clone of the private rules library: also compare the rules' summary text")
    p.add_argument("--mine", nargs="?", const="origin/main", metavar="REF", help="only what this branch changed since it left REF (default origin/main)")
    p.add_argument("--deep", action="store_true", help="also list rules touched only far down the chain of calls")
    p.add_argument("--strict", action="store_true", help="exit 1 when a rule needs rechecking")
    p.add_argument("--rule", metavar="ID")
    p.add_argument("--code", metavar="NAME")
    p.add_argument("--verify", action="store_true")
    p.add_argument("--stamp", nargs="+", metavar="ID")
    p.add_argument("--commit", help="with --stamp: the commit to name (default: HEAD)")
    p.add_argument("--date", help="with --stamp: the date to name (default: today)")
    p.add_argument("--render", action="store_true")
    p.add_argument("--check", action="store_true", help="with --render: only say whether the page is up to date")
    args = p.parse_args()
    chapters, code = load(), Code()
    for flag, f in ((args.stamp, cmd_stamp), (args.verify, cmd_verify), (args.render, cmd_render), (args.rule, cmd_rule), (args.code, cmd_code)):
        if flag:
            return f(args, chapters, code)
    return cmd_check(args, chapters, code)


if __name__ == "__main__":
    sys.exit(main())
