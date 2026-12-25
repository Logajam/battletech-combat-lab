#!/usr/bin/env python3
"""Write engine/lab/web/weapon_names.js from the owner's weapon name width sheet (weapon_name_widths_v3.xlsx).

The sheet gives every weapon and equipment name at each width from 35 characters down to 6 (its own shortening
rules, on the sheet's "Shortening rules" tab). The web pages use those forms wherever a name is cramped: the
weapon boxes, the record sheet's lists, the crit slots. This script only copies the sheet; it invents no form.

Each sheet row is tied to its equipment entries (mechsim/equipment.json), so every spelling the unit files use
("ISERLargeLaser", "IS ER Large Laser", "ER Large Laser") finds the row. One-shot launchers the sheet has no row for
take their base weapon's forms with the sheet's one-shot marker (rule 6: " (OS)", "OS", then the "o" letter).

    python tools/weapon_name_widths/make_web_names.py          # write the file
    python tools/weapon_name_widths/make_web_names.py --check  # fail if the file is out of date
"""
import json, os, re, sys
import openpyxl

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SHEET = os.path.join(ROOT, "tools", "weapon_name_widths", "weapon_name_widths_v3.xlsx")
EQUIP = os.path.join(ROOT, "mechsim", "equipment.json")
OUT = os.path.join(ROOT, "engine", "lab", "web", "weapon_names.js")
WIDTHS = list(range(35, 5, -1))          # the sheet's columns: 35 (full) .. 6
# rows whose sheet name is not one the equipment list knows (looked up by hand, 2026-12-15)
MANUAL = {"Advanced Point Defense System": "isapds", "C3 Master": "isc3masterunit", "C3 Master (Boosted)": "isc3masterboostedsystemunit",
          "Enhanced PPC": "clwerppc", "Prototype Auto Cannon 2": "autocannon/2p"}
OS_RE = re.compile(r"(?:\((?:i-?)?os\)|(?:i-?)?os)$")

norm = lambda s: re.sub(r"\s+", "", str(s)).lower()


def sheet_rows():
    ws = openpyxl.load_workbook(SHEET, data_only=True)["Weapons & Equipment"]
    head = [c.value for c in ws[1]]
    first = head.index("35 (full)")
    rows = []
    for r in ws.iter_rows(min_row=2, values_only=True):
        if not r[2]: continue
        forms = [str(x) for x in r[first:first + len(WIDTHS)]]
        # ROTARY AUTOCANNONS ARE "RAC 5" AT EVERY WIDTH (the owner, 2026-12-24: 'I would just call it a "RAC 5" regardless of available space for words.
        # Rotary AC5 would also be accepted'): the sheet's middle widths said "Rot AC5"
        rac = re.fullmatch(r"Rotary (?:AC|Auto ?Cannon)\s*/?\s*(\d+)", str(r[2]), re.I)
        if rac: forms = [f"RAC {rac.group(1)}"] * len(WIDTHS)
        rows.append(dict(tech=r[1], full=str(r[2]), forms=forms))
    return rows


def entries_for(row, equip):
    """the equipment entries a sheet row names: the Inner Sphere one, the Clan one, or both for a "Clan/IS" row"""
    am, ents = equip["alias_map"], equip["entries"]
    if row["full"] in MANUAL: return [MANUAL[row["full"]]]
    names = {row["full"], row["full"].replace("Auto Cannon/", "AC/"), row["full"].replace("Auto Cannon", "Autocannon")}
    out = []
    for side, pre in (("IS", ["", "IS ", "IS"]), ("Clan", ["CL", "CL ", "Clan "])):
        if side not in str(row["tech"]): continue
        hit = next((am.get(norm(p + n)) or (norm(p + n) if norm(p + n) in ents else None)
                    for p in pre for n in sorted(names) if am.get(norm(p + n)) or norm(p + n) in ents), None)
        if hit is None and side == "Clan":          # a Clan row the list keeps without a Clan prefix
            hit = next((am.get(norm(n)) for n in sorted(names) if am.get(norm(n))), None)
        if hit and hit not in out: out.append(hit)
    return out


def os_forms(base):
    """a one-shot launcher's forms from its base weapon's, by the sheet's rule 6 (" (OS)", then "OS", then the o letter)"""
    by = dict(zip(WIDTHS, base)); short = base[-1].replace(" ", ""); out = []
    for w in WIDTHS:
        f = None
        if w > 6:
            for cand in ([by[w - 5] + " (OS)"] if w - 5 >= 6 else []) + ([re.sub(r" (?=\d+$)", "", by[w - 2]) + "OS"] if w - 2 >= 6 else []):
                if len(cand) <= w: f = cand; break
        out.append(f or short + "o")
    return out


def build():
    equip = json.load(open(EQUIP))
    am, ents = equip["alias_map"], equip["entries"]
    rows = sheet_rows()
    by_entry, missing = {}, []
    for i, row in enumerate(rows):
        es = entries_for(row, equip)
        if not es: missing.append(row["full"]); continue
        for e in es: by_entry.setdefault(e, i)
    if missing: sys.exit("sheet rows with no equipment entry: " + ", ".join(missing))
    # the sheet's own one-shot rows, by their base row's name ("Advanced SRM2OS" -> "Advanced SRM2")
    sheet_os = {norm(r["full"][:-2]): i for i, r in enumerate(rows) if r["full"].endswith("OS")}
    forms = [r["forms"] for r in rows]
    keys = {}
    def put(k, i):
        keys.setdefault(norm(k), i)
    for e, i in by_entry.items():
        put(e, i)
        for a in ents[e].get("aliases", []): put(a, i)
        put(rows[i]["full"], i)
    for a, e in am.items():
        if e in by_entry: put(a, by_entry[e])
    # one-shot spellings the sheet has no row for: their base weapon's row, with the one-shot marker
    os_rows = {}
    for a, e in list(am.items()) + [(k, k) for k in ents]:
        k = norm(a)
        if k in keys or not OS_RE.search(k): continue
        b = OS_RE.sub("", k)
        bi = keys.get(b) if b in keys else (by_entry.get(am.get(b)) if am.get(b) in by_entry else None)
        if bi is None: continue
        si = sheet_os.get(norm(rows[bi]["full"]))
        if si is not None: keys[k] = si; continue
        if bi not in os_rows: os_rows[bi] = len(forms); forms.append(os_forms(rows[bi]["forms"]))
        keys[k] = os_rows[bi]
    # each row as its distinct forms, longest first, each with the narrowest column it is used at: [[form, width], ...]
    table = []
    for f in forms:
        out = []
        for w, s in zip(WIDTHS, f):
            if out and out[-1][0] == s: out[-1][1] = w
            else: out.append([s, w])
        table.append(out)
    return table, dict(sorted(keys.items()))


JS = """// GENERATED by tools/weapon_name_widths/make_web_names.py from the owner's weapon name width sheet (weapon_name_widths_v3.xlsx). Do not edit by hand.
// THE SHEET'S SHORT NAMES (the owner, 2026-12-15: "work on the abbreviation pass"): every weapon and equipment name at each width from 35 characters
// down to 6, by the sheet's own rules. Where a name is cramped the pages use the longest form that fits; a name the sheet has not got keeps the
// page's own short form.
const WN_FORMS = %s;
const WN_KEYS = %s;
// the sheet's row for a name as the unit files and the engine spell it ("ISERLargeLaser", "IS ER Large Laser", "CLSRM6 (OS)"); a rear mount is the same row
function wnRow(raw) {
  const k = String(raw || "").replace(/\\s*\\((?:R|Rear)\\)\\s*$/i, "").replace(/\\s+/g, "").toLowerCase(), i = WN_KEYS[k];
  return i == null ? null : WN_FORMS[i];
}
// the name in at most `w` characters (the sheet's columns run 35 to 6; below 6 its shortest form), or null when the sheet has not got it
function wnFit(raw, w) {
  const row = wnRow(raw); if (!row) return null;
  for (const [s, least] of row) if (least <= w) return s;   // each form with the narrowest column the sheet uses it at
  return row[row.length - 1][0];
}
// AN ELEMENT FITS ITS NAME: <span data-wn="raw name"> shows the longest of the sheet's forms that fits the box it sits in (the nearest box that clips),
// tried longest first. Refitted when the page adds such spans, after a click (a tab or a drawer opening) and when the window changes size; a span
// whose box has not changed width since its last fit, or is not shown, is left as it is
function wnFitEl(el) {
  const row = wnRow(el.dataset.wn); if (!row) return;
  let box = el.parentElement;
  while (box && box !== document.body && getComputedStyle(box).overflowX === "visible") box = box.parentElement;
  if (!box || box === document.body) { el.textContent = row[0][0]; return; }
  const bw = box.clientWidth; if (!bw || el.dataset.wnw === String(bw)) return;
  for (let i = 0; i < row.length; i++) {
    el.textContent = row[i][0];
    if (box.scrollWidth <= bw + 0.5) break;
  }
  el.dataset.wnw = String(bw);
}
function wnFitAll(root) { (root || document).querySelectorAll("[data-wn]").forEach(wnFitEl); }
let wnQueued = false;
function wnSoon() { if (wnQueued) return; wnQueued = true; requestAnimationFrame(() => { wnQueued = false; wnFitAll(); }); }
if (typeof MutationObserver !== "undefined" && typeof document !== "undefined") {
  new MutationObserver((ms) => { if (ms.some((m) => [...m.addedNodes].some((n) => n.nodeType === 1 && (n.matches("[data-wn]") || n.querySelector("[data-wn]"))))) wnSoon(); })
    .observe(document.documentElement, { childList: true, subtree: true });
  addEventListener("resize", wnSoon);
  addEventListener("click", () => setTimeout(wnSoon, 0), true);
}
"""


def render():
    table, keys = build()
    return JS % (json.dumps(table, separators=(",", ":"), ensure_ascii=False), json.dumps(keys, separators=(",", ":"), ensure_ascii=False))


if __name__ == "__main__":
    text = render()
    if "--check" in sys.argv:
        if not os.path.exists(OUT) or open(OUT, encoding="utf-8").read() != text:
            sys.exit("engine/lab/web/weapon_names.js is out of date: run python tools/weapon_name_widths/make_web_names.py")
        print("weapon_names.js is up to date"); sys.exit(0)
    open(OUT, "w", encoding="utf-8", newline="\n").write(text)
    print("wrote", os.path.relpath(OUT, ROOT), len(text), "bytes")
