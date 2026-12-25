#!/usr/bin/env python3
"""
tools/web_wiring.py - CROSSED-WIRES CHECK AND WIRING INDEX for the Combat Lab / play page scripts (Claude, 2026-12-06; the owner: "Hopefully it proves useful
at preventing crossed wires").

    python tools/web_wiring.py --check     fast (a second): fails on a duplicate top-level name, or when INTEGRATION__WIRING.md is out of date
    python tools/web_wiring.py --write     regenerates INTEGRATION__WIRING.md
    python tools/web_wiring.py --names     prints every top-level name per page (to pick a free name before writing one)

WHY. The pages are plain <script> files sharing ONE global scope (no modules). Two files that each declare `const SQ3` make the second file fail to
load, with no message but a console error, and the whole page goes down (2026-12-06: it cost a 12-minute check run). A `function` or `var` declared
twice does not fail: the later file silently wins, which is worse. And some wiring is by NAME STRING, which no call graph shows: an engine query
("history", "los_from"), a button's `data-act`, a stored preference, an `O.` option. A new query that is not exempted from the saved record in
all four places that write one (2026-12-06) is exactly such a crossed wire.

WHAT IT READS. The scripts each page loads (`<script src>` in engine/lab/web/play.html and index.html), and the Rust sources that answer queries.
Top-level = a declaration starting in column 0 (`function`, `class`, `const`/`let`/`var` with every declarator of that line, destructuring too,
and `window.NAME =`). Inside an IIFE or a block nothing is global, so nothing is counted. LIMIT: a declarator on a continuation line of a multi-line
`const` is not seen; keep a new global on the statement's first line, or on its own line.

WHAT IT MAKES. Sections in INTEGRATION__WIRING.md: every top-level name a page defines and where; the engine QUERIES (who sends each, which Rust
lines mention it); the `data-act` ACTIONS (handler `case`, senders); the stored PREFERENCES; the `O.` OPTIONS. Generated: never edit it by hand.
INTENDED duplicates (a file that wraps an earlier one's function on purpose) are listed in ALLOWED below, each with its reason.
"""
import os, re, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
WEB = os.path.join(ROOT, "engine", "lab", "web")
DOC = os.path.join(ROOT, "INTEGRATION__WIRING.md")
PAGES = ["play.html", "index.html"]
RUST = ["engine/core/src/play_session.rs", "engine/core/src/seat_link.rs", "engine/core/src/history.rs", "engine/core/src/timeline.rs",
        "engine/lab/src/main.rs", "engine/wasm/src/lib.rs"]
# (page, name): the reason a name may be declared in more than one file of that page
ALLOWED = {}

STR = re.compile(r'"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])*\'|`(?:\\.|[^`\\])*`')
FUNC = re.compile(r"^(?:async\s+)?function\s*\*?\s*([A-Za-z_$][\w$]*)")
CLASS = re.compile(r"^class\s+([A-Za-z_$][\w$]*)")
DECL = re.compile(r"^(const|let|var)\s+(.*)$")
WINDOW = re.compile(r"^window\.([A-Za-z_$][\w$]*)\s*=[^=]")


def read(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


def page_scripts(page):
    """The script files a page loads, in order."""
    return re.findall(r'<script\s+src="([^"]+\.js)"', read(os.path.join(WEB, page)))


def split_top(s, sep=","):
    """Split at the separator where no bracket is open."""
    out, depth, cur = [], 0, ""
    for ch in s:
        if ch in "([{":
            depth += 1
        elif ch in ")]}":
            depth -= 1
        if ch == sep and depth == 0:
            out.append(cur); cur = ""
        else:
            cur += ch
    out.append(cur)
    return out


def pattern_names(p):
    """The names a destructuring pattern declares: {a, b: c, d = 1, ...rest} or [x, y]."""
    names = []
    for part in split_top(p[1:-1]):
        part = part.strip().lstrip(".")
        if not part:
            continue
        if ":" in part and not part.startswith(("{", "[")):
            part = part.split(":", 1)[1].strip()
        part = split_top(part, "=")[0].strip()
        if part[:1] in "{[":
            names += pattern_names(part)
        elif re.fullmatch(r"[A-Za-z_$][\w$]*", part):
            names.append(part)
    return names


def toplevel(path):
    """[(name, kind, line)] for the declarations that start in column 0 of a script."""
    out = []
    for n, raw in enumerate(read(path).splitlines(), 1):
        if not raw or raw[0] in " \t/}*)":
            continue
        m = FUNC.match(raw)
        if m:
            out.append((m.group(1), "function", n)); continue
        m = CLASS.match(raw)
        if m:
            out.append((m.group(1), "class", n)); continue
        m = WINDOW.match(raw)
        if m:
            out.append((m.group(1), "window", n)); continue
        m = DECL.match(raw)
        if m:
            kind, rest = m.groups()
            rest = STR.sub('""', rest)
            rest = re.sub(r"//.*$", "", rest)
            for d in split_top(rest):
                d = d.strip()
                if not d:
                    continue
                head = split_top(d, "=")[0].strip()
                if head[:1] in "{[":
                    for nm in pattern_names(head if head[-1] in "}]" else head[: head.rfind(head[0] == "{" and "}" or "]") + 1]):
                        out.append((nm, kind, n))
                elif re.fullmatch(r"[A-Za-z_$][\w$]*", head):
                    out.append((head, kind, n))
    return out


def page_names(page):
    """{name: [(file, kind, line)]} over the scripts of one page."""
    names = {}
    for js in page_scripts(page):
        p = os.path.join(WEB, js)
        if os.path.exists(p):
            for nm, kind, n in toplevel(p):
                names.setdefault(nm, []).append((js, kind, n))
    return names


def clashes():
    """[(page, name, sites, fatal)]: a name declared in two places of one page. Fatal (the page does not load) when a let / const / class is involved."""
    out = []
    for page in PAGES:
        for nm, sites in sorted(page_names(page).items()):
            if len(sites) > 1 and (page, nm) not in ALLOWED:
                # `window.X =` after a function X, or the same file twice, are still clashes: the later one silently wins
                fatal = any(k in ("const", "let", "class") for _, k, _ in sites)
                out.append((page, nm, sites, fatal))
    return out


# ---------------------------------------------------------------- the channels (names written as strings)
def web_files():
    return sorted(f for f in os.listdir(WEB) if f.endswith((".js", ".html")) and f not in ("three.min.js", "mechsprites.js", "spritemap.js", "unit_models.js"))


def lines_of(path):
    return read(path).splitlines()


def sites(rx, files, base=WEB):
    """{name: [(file, line)]} for every match of rx (group 1 = the name)."""
    out = {}
    for f in files:
        p = f if os.path.isabs(f) else os.path.join(base, f)
        if not os.path.exists(p):
            continue
        for n, line in enumerate(lines_of(p), 1):
            for m in rx.finditer(line):
                out.setdefault(m.group(1), []).append((os.path.relpath(p, base) if base == WEB else os.path.relpath(p, ROOT), n))
    return out


def fmt(lst, cap=10):
    seen, parts = set(), []
    for f, n in lst:
        if (f, n) not in seen:
            seen.add((f, n)); parts.append(f"{f}:{n}")
    return ", ".join(parts[:cap]) + (f" (+{len(parts) - cap})" if len(parts) > cap else "") if parts else "-"


def build_doc():
    L = ["# Wiring index of the Combat Lab / play page scripts", "",
         "GENERATED by `tools/web_wiring.py --write`: never edit by hand (`run_checks.py` fails when this file is out of date). Why it exists and what it reads: the",
         "top of that script. Use it BEFORE adding a global name (`--names`), a query, a `data-act`, a preference or an option: see who else already uses the name.", ""]
    # 1. clashes
    cl = clashes()
    L += ["## 1. Duplicate top-level names", ""]
    L += [f"- **{p}**: `{nm}` " + ", ".join(f"{f}:{n} ({k})" for f, k, n in s) + (" - FATAL" if fatal else " - the later file wins") for p, nm, s, fatal in cl] if cl else ["None."]
    L += ["", "Intended duplicates (ALLOWED in the script): " + (", ".join(f"{p} `{n}` ({why})" for (p, n), why in ALLOWED.items()) if ALLOWED else "none") + ".", ""]
    # 2. names per page
    L += ["## 2. Top-level names, by page", "", "Where each file's globals are defined (function / const / let / var / class / window.). A page's files share one scope.", ""]
    for page in PAGES:
        L += [f"### {page}", ""]
        for js in page_scripts(page):
            p = os.path.join(WEB, js)
            if not os.path.exists(p):
                continue
            ns = toplevel(p)
            L.append(f"- `{js}` ({len(ns)}): " + ", ".join(f"`{nm}`" for nm, _, _ in ns))
        L.append("")
    # 3. queries
    js_files = [f for f in web_files() if f.endswith(".js")]
    sent = sites(re.compile(r"""\bq:\s*"(\w+)\""""), js_files)
    special = sites(re.compile(r"""\.q\s*[!=]==?\s*"(\w+)\""""), js_files)
    rust_rx = re.compile(r"""\["q"\]\s*[!=]=\s*"(\w+)"|Some\("(\w+)"\)\s*=>|^\s*"(\w+)"\s*=>""")
    rust = {}
    for rf in RUST:
        p = os.path.join(ROOT, rf)
        if os.path.exists(p):
            for n, line in enumerate(lines_of(p), 1):
                for m in rust_rx.finditer(line):
                    nm = m.group(1) or m.group(2) or m.group(3)
                    rust.setdefault(nm, []).append((rf.replace("engine/", ""), n))
    L += ["## 3. Engine queries (`{q: NAME}` sent by the pages)", "",
          "SENT = where a page asks; SPECIAL = JS lines that test the name (an exemption from the save / the online send is wired by name); RUST = lines that match the",
          "name as a query (answers, exemptions from the order record `RecordingLink`, the seat link). A query that changes nothing must appear in EVERY exemption site.", ""]
    for nm in sorted(sent):
        L += [f"- `{nm}`", f"  - sent: {fmt(sent[nm])}", f"  - special-cased: {fmt(special.get(nm, []))}", f"  - rust: {fmt(rust.get(nm, []))}"]
    L.append("")
    # 4. actions
    handlers = sites(re.compile(r"""\bcase\s+"([\w-]+)":"""), ["play_controls.js"])
    senders = sites(re.compile(r"""data-act=\\?"([\w-]+)\\?\""""), web_files())
    L += ["## 4. Actions (`data-act`)", "", "HANDLER = a `case` in play_controls.js; SENT = elements that carry the action. An action with senders and no handler does nothing; a handler with no sender is dead or built by code.", ""]
    for nm in sorted(set(handlers) | set(senders)):
        h, s = handlers.get(nm, []), senders.get(nm, [])
        flag = "  **NO HANDLER**" if s and not h else ""
        L.append(f"- `{nm}`{flag}: handler {fmt(h, 3)}; sent {fmt(s, 4)}")
    L.append("")
    # 5. prefs
    prefs = sites(re.compile(r"""\b(?:set)?[Pp]ref\(\s*"([\w.]+)\""""), web_files())
    stor = sites(re.compile(r"""localStorage\.(?:get|set|remove)Item\(\s*"([\w.]+)\""""), web_files())
    L += ["## 5. Stored preferences and saves (`pref` / `setPref` / `localStorage`)", ""]
    for nm in sorted(set(prefs) | set(stor)):
        L.append(f"- `{nm}`: {fmt(prefs.get(nm, []) + stor.get(nm, []), 8)}")
    L.append("")
    # 6. options
    m = re.search(r"const O = \{(.*?)\};", read(os.path.join(WEB, "play.js")), re.S)
    keys = re.findall(r"(\w+):\s*pref\(", m.group(1)) if m else []
    use = sites(re.compile(r"\bO\.(\w+)"), [f for f in js_files if f.startswith("play")])
    L += ["## 6. Play page options (`O.NAME`, stored by `pref`)", ""]
    for k in keys:
        L.append(f"- `O.{k}`: {fmt(use.get(k, []), 8)}")
    L.append("")
    return "\n".join(L)


def main(argv):
    if "--names" in argv:
        for page in PAGES:
            print(f"== {page}")
            for nm, s in sorted(page_names(page).items()):
                print(f"{nm}\t" + ", ".join(f"{f}:{n}" for f, _, n in s))
        return 0
    cl = clashes()
    if "--write" in argv:
        open(DOC, "w", encoding="utf-8", newline="\n").write(build_doc() + "\n")
        print(f"wrote {os.path.relpath(DOC, ROOT)}")
        return 1 if cl else 0
    # --check (the default)
    bad = False
    for page, nm, s, fatal in cl:
        bad = True
        print(f"FAIL {page}: top-level name `{nm}` is declared in " + " and ".join(f"{f}:{n} ({k})" for f, k, n in s)
              + (": a let / const / class twice stops the page loading" if fatal else ": the later file silently replaces the earlier"))
    have = read(DOC) if os.path.exists(DOC) else ""
    if have.strip() != build_doc().strip():
        bad = True
        print("FAIL INTEGRATION__WIRING.md is out of date: run `python tools/web_wiring.py --write` and commit it")
    if not bad:
        print("ok   no top-level name is declared twice on a page; the wiring index is current")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
