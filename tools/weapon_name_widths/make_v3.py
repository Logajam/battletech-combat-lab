#!/usr/bin/env python3
"""Weapon name sheet v3: the owner's word table (Sheet1 of his updated workbook) drives the shortening ladder;
the rule for which word shortens first is written down; his ammo edits are carried over."""
import re, collections, openpyxl
from openpyxl import Workbook
from openpyxl.styles import Font, PatternFill, Alignment
from openpyxl.utils import get_column_letter

V2 = open("/tmp/claude-0/s/706120231907/scratchpad/make_v2.py").read()
MARK = "# ------------------------------------------------------------------ "
def part(a, b=None):
    i = V2.index(MARK + a); j = V2.index(MARK + b) if b else len(V2)
    return V2[i:j]
HEAD = V2[:V2.index(MARK + "the word-by-word ladder")]
HIS = "/root/.claude/uploads/05501718-f3ba-5300-a095-f272818898dc/1818f02d-weapon_name_widths.xlsx"
OUT3 = "/tmp/claude-0/s/706120231907/scratchpad/weapon_name_widths_v3.xlsx"
exec(HEAD)                                                   # his CSV rows, drops, full names, Shortest generator (as in v2)

# ------------------------------------------------------------------ his word table (Sheet1)
wbh = openpyxl.load_workbook(HIS, data_only=True)
WORDS = {}                                                   # word -> dict(forms=[his forms], alt=[...], note)
def cellstr(c):
    if c is None or c == "": return None
    if isinstance(c, float) and c == int(c): c = int(c)
    return str(c)
EXPANSIONS = {"ATM12": "ATM", "SBGR": "SBGR"}                # rows where he spelled an acronym out, word by word
EXP = {}
for r in wbh["Sheet1"].iter_rows(min_row=2, values_only=True):
    w = cellstr(r[1])
    if not w or w == "#VALUE!": continue
    cells = [x for x in (cellstr(c) for c in r[2:]) if x]
    if w in EXPANSIONS: EXP[EXPANSIONS[w]] = cells; continue
    forms, alts = [], []
    for c in cells:                                          # a form must be shorter than the one before it; an equal or longer cell is an alternative
        if not forms and len(c) < len(w): forms.append(c)
        elif forms and len(c) < len(forms[-1]): forms.append(c)
        else: alts.append(c)
    WORDS[w] = dict(forms=forms, alt=alts)
WORDS["Plasma"] = dict(forms=["Plas"], alt=[], moved="your 'Plas' sits on the row of 'Pod' in the sheet; I read it as Plasma")
WORDS["Pod"] = dict(forms=[], alt=[])

# words I filled in your style (3-5 letters, consonants kept); yellow in the Words sheet
FILL = {
 "Anti-Missile": ["Anti-Mis"], "Array": ["Arr"], "Arrow": ["Arw"], "Artemis": ["Art"], "Blade": ["Bld"], "Blazer": ["Blzr"],
 "Bombast": ["Bomb"], "Booby": ["Boo"], "Buzzsaw": ["Buzz"], "Chaff": ["Chf"], "Chainsaw": ["Chnsw"], "Chameleon": ["Cham"], "Coolant": ["Cool"],
 "Damper": ["Dmpr"], "Field": ["Fld"], "Grenade": ["Gren"], "Guardian": ["Grd"], "Light": ["Lt"], "Machine": ["Mach"], "Magshot": ["Mag"],
 "Micro": ["Mcr"], "Point": ["Pt"], "Polarization": ["Pol"], "Probe": ["Prb"], "Prototype": ["Proto"], "Pulse": ["Pls"], "Recovered": ["Rcvd"],
 "Remote": ["Rem"], "Repeating": ["Rpt"], "Rifle": ["Rfl"], "Shield": ["Shld"], "Slave": ["Slv"], "Small": ["Sm"], "Space": ["Spc"],
 "Stealth": ["Stlth"], "Streak": ["Strk"], "Suite": ["Ste"], "Supercharger": ["Spchg"], "Thumper": ["Thmp"], "Vibroblade": ["Vibro"],
 "Watchdog": ["Wtchdg"], "Weapon": ["Wpn"], "XPulse": ["XPls"], "One-Shot": ["OS"], "Bloodhound": ["Bld"], "Tactical": ["Tac"], "Silver": ["Slvr"],
 "Bullet": ["Bul"], "Defense": ["Def"], "Cannon": ["Can"], "Chemical": ["Chem"], "Vehicle": ["Veh"], "Kinetic": ["Kin"], "Recon": [],
 "Nosed": [], "Heavy-Duty": ["HD"], "Inferno": ["Inf"], "Laser": ["Las"], "Large": ["Lrg"], "Medium": ["Med"], "Anti": [],
}
# a variant marker (Improved, Advanced...) ends as one lowercase letter, but only in front of an acronym or number ("iLRM 10"), as in your Shortest column
MARKER = {"Improved": "i", "Advanced": "a", "Enhanced": "n", "Extended": "x", "Prototype": "p", "Boosted": "b", "Vehicular": "v", "Repeating": "r", "One-Shot": "o"}
ACR = re.compile(r"^[A-Z0-9/\-\+\.]+$|\d|^\(?[A-Z]{2,}\)?$")

def word_forms(tok, nxt_acr):
    """[full, his/filled forms (strictly shorter each), initial]"""
    paren = tok.startswith("(") and tok.endswith(")")
    key = tok[1:-1] if paren else tok
    if ACR.search(key) or len(key) <= 3: return [tok]
    f = [key]
    ent = WORDS.get(key) or WORDS.get(key.title())
    his = list(ent["forms"]) if ent else []
    if not his and key in FILL: his = list(FILL[key])
    for x in his:
        if len(x) < len(f[-1]): f.append(x)
    if key in MARKER:
        if nxt_acr: f.append(MARKER[key])
    elif len(f[-1]) > 1 and f[-1] != key[0].upper() and len(key) >= 5 and len(f) > 1 and not paren:
        f.append(key[0].upper())                             # the initial: the last step before a name's own Shortest
    elif len(key) >= 8 and len(f) == 1 and not paren:
        sk = key[0] + re.sub(r"[aeiouAEIOU]", "", key[1:])
        if 3 <= len(sk) < len(key): f.append(sk[:5]); f.append(key[0].upper())
    return [("(" + x + ")" if paren else x) for x in f]

PHRASES = {"Auto Cannon": ["Auto Cannon", "Auto Can", "AC"], "Machine Gun": ["Machine Gun", "Mach Gun", "MG"], "Anti-Missile System": ["Anti-Missile System", "Anti-Mis Sys", "AMS"], "Gauss Rifle": ["Gauss Rifle", "Gauss Rfl", "GR"]}

def tidy(parts):
    out = []
    for p in parts:
        if out and len(out[-1]) == 1 and out[-1].islower() and out[-1] not in "0123456789": out[-1] += p; continue          # marker letter glues to the next word
        if out and len(p) == 1 and p.isupper() and out[-1].isupper() and len(out[-1]) <= 3 and out[-1].isalpha() and run_ok(out, p): out[-1] += p; continue
        out.append(p)
    return " ".join(out)
def run_ok(out, p): return all(len(x) == 1 or (x.isupper() and len(x) <= 3 and x.isalpha() and getattr(out, "_r", True)) for x in out[-1:]) and (len(out[-1]) == 1 or out[-1].isupper())

def expand_full(full):
    if full == "SBGR": return "Silver Bullet Gauss Rifle"
    return full

def ladder(full):
    """The states from the full name down: modifiers shorten before the last word (the head), longest word first, leftmost on a tie."""
    base = full
    work = re.sub(r"(?<=[A-Za-z])/(?=\d)", " ", full)
    for ph in PHRASES: work = work.replace(ph, ph.replace(" ", "\x00"))
    toks = re.split(r"\s+", work)
    steps = []
    for i, t in enumerate(toks):
        if "\x00" in t: steps.append(PHRASES[t.replace("\x00", " ")]); continue
        nxt = toks[i + 1] if i + 1 < len(toks) else ""
        steps.append(word_forms(t, bool(nxt) and bool(ACR.search(nxt))))
    idx = [0] * len(toks)
    words = [i for i, t in enumerate(toks) if not re.search(r"\d", t)]
    head = max([i for i in words if len(steps[i]) > 1] or [-1])
    render = lambda: tidy([steps[i][idx[i]] for i in range(len(toks))])
    states = [render()]
    while True:
        can = [i for i in range(len(toks)) if idx[i] + 1 < len(steps[i])]
        if not can: break
        mods = [i for i in can if i != head]
        pool = mods or can
        i = max(pool, key=lambda k: (len(steps[k][idx[k]]), -k))          # longest first, leftmost on a tie
        idx[i] += 1; states.append(render())
    extra = [re.sub(r"(?<=[A-Za-z]) (?=\d)", "", x) for x in states]
    return list(dict.fromkeys([base] + states + extra))

# ------------------------------------------------------------------ assemble (as v2) with the spelled-out names
exec(part("assemble weapon / equipment rows", "pick per width"))
for m in items:                                              # ATM / iATM / SBGR show their spelled-out names (your word table)
    e = expand_full(m["full"])
    if e != m["full"]: chg(f"{m['full']} -> {e}", "your word table spells ATM and SBGR out; the old name stays as the 6-column form"); m["orig_full"] = m["full"]; m["full"] = e
for m in items:
    if m["full"] == "Silver Bullet Gauss Rifle" and not m["abbr"]:
        m["abbr"] = "Silver Bullet GR"; chg("Silver Bullet Gauss Rifle: Abbreviated 'Silver Bullet GR'", "from your note that it is usually called by name; put in as its mid form")
exec(part("pick per width", "AMMO TYPES"))

# ------------------------------------------------------------------ ammo: your edited sheet, tidied
am_in = [tuple(c if c is not None else "" for c in r) for r in wbh["Ammo types"].iter_rows(values_only=True)]
AMMO_ROWS = []
THUNDER = [("Thunder - Active", "T-Act"), ("Thunder - Augmented", "T-Aug"), ("Thunder - Vibro", "T-Vib"), ("Thunder - Inferno", "T-Inf")]
for r in am_in[1:]:
    if r[1] in ("Thunder - Active", "Thunder - Augmented", "Thunder - Viboro", "Thunder - Inferno"): continue
    r = list(r)
    if r[1] == "Caseless":
        r[3] = "(none)"; r[5] = "Never: caseless is the only choice when it is used"
    if r[1] == "Thunder" and r[0].startswith("LRM"): r[3] = "T-Std"
    AMMO_ROWS.append(r)
GUESS = set()                                                # (row index) cells that are mine

# ------------------------------------------------------------------ WRITE
wb = Workbook()
bold = Font(bold=True)
hdrfill = PatternFill("solid", fgColor="DDE6F0")
yours = PatternFill("solid", fgColor="E7F3E1"); filled = PatternFill("solid", fgColor="FFF6D6")
secfill = {"Weapon": "FFFFFF", "Equipment": "F4F8EC"}

ws = wb.active; ws.title = "Weapons & Equipment"
labels = [str(w) if w != longest else f"{w} (full)" for w in WIDTHS]
ws.append(["Type", "Tech", "Full name", "Abbreviated", "Shortest", "Notes for you"] + labels)
for m in items:
    line = [m["typ"], "/".join(sorted(m["tech"])), m["full"], m["abbr"] or "", m["short"], m["note"]]
    for W in WIDTHS: line.append(table[(id(m), W)])
    ws.append(line)
    r = ws.max_row
    ws.cell(r, 5).fill = yours if m["how"].startswith("yours") else filled
    if m["abbr"]: ws.cell(r, 4).fill = yours
    for c in range(1, 4): ws.cell(r, c).fill = PatternFill("solid", fgColor=secfill[m["typ"]])
for c in ws[1]: c.font = bold; c.fill = hdrfill; c.alignment = Alignment(horizontal="center")
ws.freeze_panes = "D2"
for col, w in zip("ABCDEF", (10, 9, 38, 16, 10, 30)): ws.column_dimensions[col].width = w
for j in range(7, 7 + len(WIDTHS)): ws.column_dimensions[get_column_letter(j)].width = max(8, int(re.match(r"\d+", labels[j - 7]).group()) + 2)
ws.auto_filter.ref = ws.dimensions

# the Words sheet: every word in the names, its forms, who wrote them
used = collections.Counter()
for m in items:
    for t in re.split(r"\s+", re.sub(r"(?<=[A-Za-z])/(?=\d)", " ", m["full"])): used[t] += 1
wsw = wb.create_sheet("Words")
maxf = 5
wsw.append(["Word", "Used in", "Full", "Form 1", "Form 2", "Form 3", "Form 4", "Last step", "Source", "Note"])
for w in sorted(used, key=lambda x: x.lower()):
    if ACR.search(w.strip("()")) and not re.fullmatch(r"\(?[A-Z][a-z]+\)?", w): continue      # acronyms and numbers never shorten: not listed
    f = word_forms(w, True)
    key = w.strip("()"); ent = WORDS.get(key)
    his = bool(ent and ent["forms"])
    src = "yours" if his else ("filled" if len(f) > 1 else "no shorter form")
    last = f[-1] if len(f) > 1 and len(f[-1]) == 1 else ""
    mids = f[1:-1] if last else f[1:]
    note = []
    if ent and ent.get("alt"): note.append("unused alternative form: " + ", ".join(ent["alt"]))
    if ent and ent.get("moved"): note.append(ent["moved"])
    if key in MARKER: note.append("marker letter only before an acronym or number")
    row = [w, used[w], w] + (mids + [""] * 4)[:4] + [last, src, "; ".join(note)]
    wsw.append(row)
    if src == "filled":
        for c in range(4, 10): wsw.cell(wsw.max_row, c).fill = filled
    elif src == "yours":
        for c in range(4, 10): wsw.cell(wsw.max_row, c).fill = yours
for c in wsw[1]: c.font = bold; c.fill = hdrfill
for col, w in zip("ABCDEFGHIJ", (18, 8, 18, 10, 10, 10, 10, 10, 16, 70)): wsw.column_dimensions[col].width = w
wsw.freeze_panes = "A2"

# the rules
rl = wb.create_sheet("Shortening rules")
RULES = [
 ("Which word shortens first, when the name space runs out", ""),
 ("1. Never shortened", "Numbers, and acronyms or names that are already letters-and-digits (ER, LRM, SRM, PPC, AC, TAG, RL10, MML3, C3i, HAG20). They keep their full form to the end."),
 ("2. Modifiers before the head", "The LAST word of a name is its head (Laser, Rifle, Cannon, System, Gun, Probe...). Every word in front of it is a modifier. All modifiers shorten before the head does. (Medium Laser -> Med Laser, not Medium Las.)"),
 ("3. Among modifiers: longest first", "The modifier whose current form is the longest goes down one step; a tie goes to the leftmost. (Heavy Large Laser: Heavy -> Hvy, Large -> Lrg, then Hvy -> H, Lrg -> L.)"),
 ("4. One step at a time", "A step moves a word to its next form in the Words sheet: full word, your forms (Med, Lrg ...), then the single initial. A form must be shorter than the one before it."),
 ("5. The head goes last", "When every modifier is at its last step, the head takes its steps (Las, then L). Single capital letters then run together (M L -> ML)."),
 ("6. Marker letters", "Improved, Advanced, Enhanced, Extended, Prototype, Boosted, Vehicular, Repeating and One-Shot end as one lowercase letter (i, a, n, x, p, b, v, r, o) that joins the next word, but ONLY in front of an acronym or number (iLRM 10, aSRM2). Elsewhere they stop at their 3-letter form (Imp Heavy Gauss Rifle)."),
 ("7. Phrases that move as one", "Auto Cannon (Auto Can, AC), Machine Gun (Mach Gun, MG), Anti-Missile System (Anti-Mis Sys, AMS)."),
 ("8. Spaces before numbers close up last", "'LRM 10' becomes 'LRM10' only when the name space is one short; the spaced form is used first."),
 ("9. Room of 6 or less belongs to the name's own Shortest", "At 6 characters and below the sheet uses the name's Shortest (your column E), never a word-by-word form. That is why the last column is always your own short form (ML, LPL, aSRM2...)."),
 ("10. Where two names collide", "Within a type, if two names would read the same at one width, the longer name keeps its form and the other takes its next step down."),
 ("Names and acronyms", "ATMs keep the name ATM (their spelled-out name, Advanced Tactical Missile, is only a technicality). The Silver Bullet Gauss Rifle is called by its name, so it starts from the full name and ends at SlvBlt."),
 ("Gauss Rifle moves as one phrase", "Gauss Rifle -> Gauss Rfl -> GR (Silver Bullet GR, Magshot GR, Heavy GR)."),
]
for a, b in RULES: rl.append([a, b])
rl["A1"].font = Font(bold=True, size=13)
for r in rl.iter_rows(min_row=2):
    r[0].font = bold; r[1].alignment = Alignment(wrap_text=True, vertical="top"); r[0].alignment = Alignment(vertical="top", wrap_text=True)
rl.column_dimensions["A"].width = 44; rl.column_dimensions["B"].width = 130

# ammo sheet
am = wb.create_sheet("Ammo types")
am.append(["Weapon family", "Ammo type (full)", "Abbreviated", "Grid tag (shortest)", "Dropdown label", "Tag always on grid?", "Source"])
for r in AMMO_ROWS:
    if r[0] or r[1]: am.append(list(r))
    else: am.append([])
am.append([])
for typ, tag in THUNDER:
    am.append(["LRM 10 / 15 / 20 (Thunder rounds, family assumed)", typ, typ.replace(" - ", "-"), tag, typ.split(" - ")[1] + " Ammo", "Only when not the loaded type", "your rows at the bottom of the ammo sheet; the engine knows only plain 'thunder' today"])
for c in am[1]: c.font = bold; c.fill = hdrfill
for col, w in zip("ABCDEFG", (46, 28, 14, 18, 20, 44, 70)): am.column_dimensions[col].width = w
am.freeze_panes = "A2"
for row in am.iter_rows(min_row=2):
    if row[3].value == "T-Std": row[3].fill = filled
    if row[0].value and "family assumed" in str(row[0].value): row[0].fill = filled

dr = wb.create_sheet("Dropped")
dr.append(["Row dropped", "Why"])
for a, b in dropped: dr.append([a, b])
dr.append([]); dr.append(["Ammo rows (all)", "Replaced by the Ammo types sheet"])
for c in dr[1]: c.font = bold; c.fill = hdrfill
dr.column_dimensions["A"].width = 38; dr.column_dimensions["B"].width = 100

ch = wb.create_sheet("Changes")
ch.append(["What I changed", "Why"])
ex = [
 ("Words sheet (your Sheet1)", "Your word table drives the ladder. Where you left a word blank I filled it in your style (yellow)."),
 ("'Plas' read as the form of Plasma", "In your sheet it sits on the row of 'Pod' (the word list is sorted alphabetically, so 'Plasma' is the row above). Check it."),
 ("Bloodhound: 'Bld', 'Hnd'", "two cells of equal length, so the second is kept as an unused alternative"),
 ("Silver", "Slvr (your 'Sliv' was a typo)"),
 ("ATM / iATM", "stay ATM12 / iATM12 as full names; the 'Adv Tac Mis' row of your word table is not used"),
 ("Silver Bullet Gauss Rifle", "full name spelled out, as you said it is usually called by name; Gauss Rifle shortens as a phrase to GR"),
 ("'IV' -> 4", "your sheet has the number 4 for IV; shown as '4' in the Words sheet, and 'Arrow IV' keeps its own Shortest 'ArwIV'"),
 ("Ammo: 'Thunder - Viboro'", "spelled 'Vibro'"),
 ("Ammo: Caseless tag", "set to (none): you said caseless is the only choice when used"),
 ("Ammo: plain Thunder tag", "T-Std, to sit with your T-Act / T-Aug / T-Vib / T-Inf (my guess, yellow)"),
 ("Ammo: Thunder rows", "had no weapon family; I placed them under LRM 10 / 15 / 20 (yellow)"),
]
for a, b in ex + changes: ch.append([a, b])
for c in ch[1]: c.font = bold; c.fill = hdrfill
ch.column_dimensions["A"].width = 70; ch.column_dimensions["B"].width = 110

wb.save(OUT3)
over = [(m["full"], W, table[(id(m), W)]) for m in items for W in WIDTHS if len(table[(id(m), W)]) > W]
bad = []
for typ in ("Weapon", "Equipment"):
    for W in WIDTHS:
        c = collections.Counter(table[(id(m), W)] for m in items if m["typ"] == typ)
        bad += [(typ, W, k) for k, v in c.items() if v > 1]
print("rows", len(items), "clashes", len(bad), bad[:5], "over", len(over), over[:5], "words", wsw.max_row - 1)
