#!/usr/bin/env python3
"""Weapon name sheet v2: the owner's entries kept, the rest filled in his conventions, a word-by-word
shortening ladder for every width, an ammo-types sheet, and a list of what was changed."""
import csv, re, collections
from openpyxl import Workbook
from openpyxl.styles import Font, PatternFill, Alignment
from openpyxl.utils import get_column_letter

SRC = "/root/.claude/uploads/05501718-f3ba-5300-a095-f272818898dc/6e0ececc-weapon_name_widths_-_Names_by_width.csv"
OUT = "/tmp/claude-0/s/706120231907/scratchpad/weapon_name_widths_v2.xlsx"
MIN_W = 6

# ------------------------------------------------------------------ read his sheet
rows = list(csv.reader(open(SRC, encoding="utf-8-sig")))[1:]
COMMENT = re.compile(r"repeat|\?|\.\.\.|^I don't|^Most Ammo|^This is|^also", re.I)
src = []
for r in rows:
    if not r[0]: continue
    typ, tech, full, corr, six, short, abbr = (r + [""] * 7)[:7]
    note = ""
    if COMMENT.search(corr): note, corr = corr, ""
    if re.search(r"\s{2,}\(|\(I'm", short): short = re.split(r"\s{2,}", short)[0]    # his side remark after the value
    src.append(dict(typ=typ, tech=tech, full=full.strip(), corr=corr.strip(), six=six.strip(),
                    short=short.strip(), abbr=abbr.strip(), note=note.strip()))

changes = []     # (what, why) for the "Changes" sheet
def chg(a, b): changes.append((a, b))

# ------------------------------------------------------------------ rows dropped
DROP_REPEAT = {"Heavy MG", "Light MG", "MG", "MGA"}                 # his "repeat" notes
DROP_PROTO = re.compile(r"^(SRMT1OS|SRT\d(OS)?)$")                   # his "is this a protomech weapon?" (torpedo launchers)
dropped = []
keep = []
for s in src:
    if s["typ"] == "Ammo": continue                                  # ammo is rebuilt (own sheet)
    if s["full"] in DROP_REPEAT and s["note"]:
        dropped.append((s["full"], "You marked it a repeat (the same weapon as its full-name row)")); continue
    if s["full"] == "Improved Auto Cannon/10" and "repeat" in s["note"]:
        dropped.append((s["full"], "You marked it a repeat of 'Auto Cannon 10i' (Improved Auto Cannon/10)")); continue
    if DROP_PROTO.match(s["full"]):
        dropped.append((s["full"], "You asked if it is a ProtoMech weapon; it is a torpedo-type launcher, not a 'Mech weapon")); continue
    keep.append(s)

# corrections to the names you were unsure of
FIX_FULL = {"HMGA": ("Heavy Machine Gun Array", "HMGA is MegaMek's Heavy Machine Gun Array (ISHMGA / CLHMGA)"),
            "WERPPC": ("Enhanced PPC", "WERPPC is the Clan Enhanced PPC (MegaMek CLEnhancedPPC)"),
            "Anti Missile System": ("Anti-Missile System", "hyphen restored")}
for s in keep:
    if s["full"] in FIX_FULL:
        s["corr"], why = FIX_FULL[s["full"]]; chg(f"{s['full']} -> {s['corr']}", why); s["note"] = ""

# ------------------------------------------------------------------ the final full name
def final_full(s):
    n = s["corr"] or s["full"]
    m = re.match(r"^CLi ATM(\d+)$", s["full"])
    if m and not s["corr"]: n = f"iATM{m.group(1)}"
    n = re.sub(r"^C3Master", "C3 Master", n)
    n = re.sub(r"^C3(Slave|Emergency)", r"C3 \1", n).replace("C3Boosted", "C3 Boosted")
    n = n.replace("Remote Sensor Launcher", "Remote Sensor Launcher")
    n = re.sub(r"^C3Remote", "C3 Remote", n)
    n = re.sub(r"\s+", " ", n)
    return n

# ------------------------------------------------------------------ Shortest: his, else by family rules (his examples)
SZ = {"Small": "S", "Medium": "M", "Large": "L", "Micro": "Mc"}
def gen_short(full, tech):
    f = full
    # one-shot suffix: OS / IOS prefix or suffix -> lowercase o (he: the improved part doesn't matter)
    os_ = False
    m = re.match(r"^(?:I?OS) (.+)$", f)
    if m: f, os_ = m.group(1), True
    m = re.match(r"^(.*?\d)OS$", f)
    if m: f, os_ = m.group(1), True
    o = "o" if os_ else ""
    f = re.sub(r"^Advanced SRM\s?(\d)$", r"aSRM\1", f)
    if re.match(r"^aSRM\d$", f): return f + o
    m = re.match(r"^(Improved|Enhanced|Extended) (LRM|SRM) ?(\d+)$", f)
    if m: return {"Improved": "i", "Enhanced": "n", "Extended": "x"}[m.group(1)] + m.group(2) + m.group(3) + o
    m = re.match(r"^(LRM|SRM|ATM|MRM|MML|RL)[ -]?(\d+)$", f)
    if m: return m.group(1) + m.group(2) + o
    m = re.match(r"^Streak (?:LRM|SRM) ?(\d+)$", f)
    if m: return "STRK" + m.group(1) + o
    m = re.match(r"^(Auto Cannon|Ultra AC|Rotary AC|Light Auto Cannon|Improved Auto Cannon|Hyper Velocity Auto Cannon|Proto Mech AC|LBXAC)[ /]?(\d+)(i|p)?$", f)
    if m:
        pre = {"Auto Cannon": "AC", "Ultra AC": "UAC", "Rotary AC": "RAC", "Light Auto Cannon": "LAC", "Improved Auto Cannon": "iAC",
               "Hyper Velocity Auto Cannon": "HVAC", "Proto Mech AC": "PAC", "LBXAC": "LB"}[m.group(1)]
        if pre == "LB": return f"LB{m.group(2)}x"
        return ("i" if m.group(3) == "i" else "p" if m.group(3) == "p" else "") + pre + m.group(2)
    m = re.match(r"^Mech Mortar-(\d)$", f)
    if m: return f"MM-{m.group(1)}"
    m = re.match(r"^Thunderbolt (\d+)$", f)
    if m: return "Tblt" + m.group(1)
    m = re.match(r"^HAG(\d+)$", f)
    if m: return f
    # lasers: size letter + type letters
    m = re.match(r"^(ER )?(Improved )?(Heavy )?(Small|Medium|Large|Micro)( Heavy)?( Chemical| Pulse| XPulse| VSP| Re-engineered)?( Laser)?$", f)
    if m and (m.group(6) or m.group(7) or m.group(3) or m.group(5)):
        er, imp, hv1, sz, hv2, ty = m.group(1), m.group(2), m.group(3), m.group(4), m.group(5), (m.group(6) or "").strip()
        s_ = SZ[sz]
        hv = bool(hv1 or hv2)
        t = {"": "", "Pulse": "P", "XPulse": "P", "VSP": "VSP", "Chemical": "Chem", "Re-engineered": ""}[ty]
        core = (("H" if hv else "") + s_ + t + ("L" if (t in ("P", "VSP", "Chem") or ty == "" and not hv) else ""))
        if ty == "Re-engineered": return f"REN {s_}L"
        if ty == "XPulse": return "x" + s_ + "PL"
        if ty == "VSP": return f"{s_} VSPL" if s_ == "L" else f"{s_}VSPL"
        if ty == "Chemical": return f"{s_}ChemL"
        if hv: core = "H" + s_ + "L"
        core = core.replace("MPL", "MPL")
        out = (("ER " if er else "") + ("i" if imp else "") + core)
        if er and len(core) <= 3: out = "ER " + core
        else: out = out.replace(" ", "") if er and len(out) > 6 else out
        return out
    return None

SINGLE = {  # one-off short forms in his style (hard cap 6)
    "Arrow IV": "ArwIV", "BPod": "BPod", "MPod": "MPod", "Flamer": "Flamer", "Fire Extinguisher": "FireEx", "Fluid Gun": "FlGun",
    "Fusillade": "Fusill", "Machine Gun": "MG", "Heavy Machine Gun": "HMG", "Light Machine Gun": "LMG",
    "Machine Gun Array": "MG-A", "Light Machine Gun Array": "LMG-A", "Heavy Machine Gun Array": "HMG-A",
    "PPC": "PPC", "ERPPC": "ERPPC", "TAG": "TAG", "Light Blazer": "LBlzr", "Light TAG": "LTAG", "Rail Gun": "RailGn",
    "RISC Hyper Laser": "RISCHL", "Sniper": "Sniper", "Thumper": "Thumpr", "SNPPC": "SNPPC", "SBGR": "SBGR",
    "Enhanced PPC": "nPPC", "Streak SRM2": "STRK2", "Gauss Rifle": "Gauss", "Large Laser": "LL", "Medium Laser": "ML", "Small Laser": "SL",
    "Large Pulse Laser": "LPL", "Medium Pulse Laser": "MPL", "Small Pulse Laser": "SPL", "Medium Pulse Laser Recovered": "rMPL",
    "Apollo": "Apollo", "Artemis IV": "ArtIV", "Artemis V": "ArtV", "Buzzsaw": "Buzzsw", "Chainsaw": "Chnsaw", "Claw": "Claw",
    "Coolant Pod": "CoolPd", "Dual Saw": "DlSaw", "Flail": "Flail", "Hatchet": "Hatchet", "Lance": "Lance", "Mace": "Mace",
    "MASC": "MASC", "Spikes": "Spikes", "Supercharger": "SpChrg", "Sword": "Sword", "Talons": "Talons",
}
def final_short(s, full):
    if s["short"]: return s["short"], "yours"
    if full in SINGLE: return SINGLE[full], "filled"
    g = gen_short(full, s["tech"])
    if g: return g, "filled"
    return None, "ladder"

# ------------------------------------------------------------------ the word-by-word ladder
LEVELS = {  # word -> forms after the full word, longest first
    "medium": ["Med", "M"], "large": ["Lg", "L"], "small": ["Sm", "S"], "heavy": ["Hvy", "H"], "light": ["Lt", "L"],
    "micro": ["Mcr", "Mc"], "pulse": ["Pls", "P"], "laser": ["L"], "rifle": ["Rfl", "R"], "cannon": ["Cn", "C"],
    "machine": ["Mach", "M"], "gun": ["Gn", "G"], "auto": ["Au", "A"], "anti-missile": ["AMS"], "anti": ["A"], "missile": ["Msl", "M"],
    "system": ["Sys", "S"], "improved": ["Imp", "i"], "advanced": ["Adv", "a"], "enhanced": ["Enh", "n"], "extended": ["Ext", "x"],
    "prototype": ["Proto", "p"], "boosted": ["Bst", "b"], "streak": ["Strk", "S"], "chemical": ["Chem", "C"],
    "thunderbolt": ["Tbolt", "T"], "hyper": ["Hyp", "H"], "velocity": ["Vel", "V"], "vehicular": ["Veh", "v"], "vehicle": ["Veh", "v"],
    "mortar": ["Mort", "M"], "mech": ["Mk", "M"], "plasma": ["Plsm", "P"], "suite": ["Ste", "S"], "probe": ["Prb", "P"],
    "active": ["Act", "A"], "shield": ["Shld", "S"], "computer": ["Comp", "C"], "capacitor": ["Cap", "C"], "dispenser": ["Disp", "D"],
    "signature": ["Sig", "S"], "retractable": ["Retr", "R"], "blade": ["Bld", "B"], "remote": ["Rem", "R"], "sensor": ["Sens", "S"],
    "launcher": ["Lnch", "L"], "polarization": ["Pol", "P"], "particle": ["Part", "P"], "field": ["Fld", "F"], "damper": ["Dmp", "D"],
    "electronic": ["Elec", "E"], "warfare": ["War", "W"], "equipment": ["Eq", "E"], "emergency": ["Emg", "E"], "master": ["Mst", "M"],
    "slave": ["Slv", "S"], "unit": ["U"], "weapon": ["Wpn", "W"], "chameleon": ["Cham", "C"], "light-polarization": ["LP"],
    "personnel": ["Pers", "P"], "point": ["Pt", "P"], "defense": ["Def", "D"], "booby": ["Boo", "B"], "chaff": ["Chf", "C"], "beacon": ["Bcn", "B"], "camera": ["Cam", "C"],
    "kinetic": ["Kin", "K"], "recovered": ["Rcvd", "R"], "repeating": ["Rep", "r"], "one-shot": ["OS", "o"], "extinguisher": ["Ext", "E"],
}
ACR = re.compile(r"^[A-Z0-9/\-\+\.]+$|\d")        # acronyms and numbers never shrink
def forms(tok):
    if ACR.search(tok) or len(tok) <= 2: return [tok]
    lv = LEVELS.get(tok.lower())
    if lv is None:
        sk = tok[0] + re.sub(r"[aeiouAEIOU]", "", tok[1:])
        mid = sk[:4] if len(sk) >= 3 else tok[:3]
        lv = ([mid, tok[0].upper()] if len(tok) > 4 else [tok[0].upper()])
    out = [tok] + [x for x in lv if len(x) < len(tok)]
    return out

def tidy(parts):
    """glue a lowercase marker letter to the next word; glue adjacent single capitals ('M L' -> 'ML')."""
    out = []
    for i, p in enumerate(parts):
        if out and ((len(out[-1]) == 1 and out[-1].islower() and not out[-1].isdigit())):
            out[-1] += p; continue
        if out and len(p) == 1 and len(out[-1]) <= 3 and out[-1].replace("-", "").isalpha() and out[-1].isupper() and p.isupper() and len(out[-1]) == 1:
            out[-1] += p; continue
        out.append(p)
    return " ".join(out)

PHRASES = {"Auto Cannon": ["Auto Cannon", "AC"], "Machine Gun": ["Mach Gun", "MG"], "Anti-Missile System": ["Anti-Missile Sys", "AMS"]}
_forms = forms
def forms(tok):
    return PHRASES[tok.replace("\x00", " ")] if "\x00" in tok else _forms(tok)

def ladder(full):
    base = full
    work = re.sub(r"(?<=[A-Za-z])/(?=\d)", " ", full)
    for ph in PHRASES: work = work.replace(ph, ph.replace(" ", "\x00"))
    toks = re.split(r"\s+", work)
    steps = [forms(t) for t in toks]
    idx = [0] * len(toks)
    render = lambda: tidy([steps[i][idx[i]] for i in range(len(toks))])
    states = [render()]
    last = len(toks) - 1
    order = list(range(last)) + [last] if len(toks) > 1 else [0]
    for level in (1, 2, 3):                                  # the descriptor words one level at a time, left to right
        for i in order[:-1] if len(toks) > 1 else order:
            if idx[i] + 1 < len(steps[i]) and idx[i] < level:
                idx[i] = min(level, len(steps[i]) - 1); states.append(render())
    for i in ([last] if len(toks) > 1 else []):              # then the last word
        while idx[i] + 1 < len(steps[i]):
            idx[i] += 1; states.append(render())
    extra = [re.sub(r"(?<=[A-Za-z]) (?=\d)", "", x) for x in states]
    ini = "".join(steps[i][-1] for i in range(len(toks)))
    return list(dict.fromkeys([base] + states + extra + [ini]))

# ------------------------------------------------------------------ assemble weapon / equipment rows
merged = {}
for s in keep:
    full = final_full(s)
    key = (s["typ"], re.sub(r"[\s-]", "", full).lower())
    sh, how = final_short(s, full)
    if key in merged:
        m = merged[key]; m["tech"] |= set(s["tech"].split("/")); continue
    merged[key] = dict(typ=s["typ"], tech=set(t for t in s["tech"].split("/") if t), full=full, short=sh, how=how, abbr=s["abbr"], note=s["note"], orig=s["full"])

for k in [k for k in merged if k[1].startswith("ios")]:
    twin = ("Weapon", "os" + k[1][3:])
    if twin in merged and merged[twin]["short"] == merged[k]["short"]:
        merged[twin]["tech"] |= merged[k]["tech"]; chg(f"{merged[k]['full']} merged into {merged[twin]['full']}", "same short form: you said the improved part of a one-shot does not matter"); del merged[k]
items = sorted(merged.values(), key=lambda m: (m["typ"] != "Weapon", m["full"].lower()))
for m in items:
    if m["short"] is None:                                  # fall back to the ladder's best fit for 6
        c = [x for x in ladder(m["full"]) if len(x) <= MIN_W]
        m["short"] = max(c, key=len) if c else ladder(m["full"])[-1][:MIN_W]
        m["how"] = "filled"
    FORCE = {"Streak SRM2": ("STRK2", "your 'Streak2' is 7 characters; STRK matches your STRK2o"),
             "Magshot GR": ("MagGR", "your 'Magshot' is 7 characters"), "Hatchet": ("Htcht", "7 characters")}
    if m["full"] in FORCE:
        new, why = FORCE[m["full"]]
        if m["short"] != new: chg(f"{m['full']}: Shortest '{m['short']}' -> '{new}'", why); m["short"] = new; m["how"] = "yours (changed)"
    # a Shortest longer than 6 breaks the 6-character floor: trim and note it
    if len(m["short"]) > MIN_W:
        old = m["short"]
        new = old.replace("STRK", "STK") if len(old.replace(" ", "")) > MIN_W else old     # your own STK10o form
        new = new.replace(" ", "")
        if len(new) > MIN_W:                                                                # cut letters, keep the number and the o
            tail = re.search(r"\d+o?$", new); tail = tail.group() if tail else ""
            new = new[:MIN_W - len(tail)] + tail
        m["short"] = new
        chg(f"{m['full']}: Shortest '{old}' -> '{m['short']}'", "was longer than the 6-character floor"); m["how"] = "yours (trimmed)"
    m["abbr_how"] = "yours" if m["abbr"] else "ladder"

# ------------------------------------------------------------------ pick per width
longest = max(len(m["full"]) for m in items)
WIDTHS = list(range(longest, MIN_W - 1, -1))
def cands(m):
    # ladder states of 6 or fewer characters are not used: that room belongs to the Shortest form (your 6-column rule)
    c = [x for x in ladder(m["full"]) if len(x) > MIN_W or x == m["full"]] + [m["short"]] + ([m["abbr"]] if m["abbr"] else [])
    anchors = {m["short"], m["abbr"]}
    return sorted(set(c), key=lambda x: (-len(x), x != m["full"], x not in anchors, x))
def pick(m, W):
    fit = [c for c in cands(m) if len(c) <= W]
    # never fall below his Shortest before the floor (6): at any W >= 6 prefer the longest candidate that fits
    return fit[0] if fit else m["short"]

# uniqueness per width within a type: a clash moves the later item down its own ladder
table = {}
for typ in ("Weapon", "Equipment"):
    sub = [m for m in items if m["typ"] == typ]
    for W in WIDTHS:
        taken = {}
        for m in sorted(sub, key=lambda m: -len(m["full"])):
            cs = [c for c in cands(m) if len(c) <= W] or [m["short"]]
            p = next((c for c in cs if c not in taken), None)
            if p is None: p = cs[0]; m.setdefault("clash", set()).add(W)
            taken[p] = m
            table[(id(m), W)] = p

# ------------------------------------------------------------------ AMMO TYPES
# (weapon family, [(type full, abbreviated, tag)], always_flag, how the family decides)
STD = ("Standard", "Standard", "Std")
T = lambda a, b, c: (a, b, c)
LRM_IS = [STD, T("Narc-capable", "Narc", "Narc"), T("Semi-guided", "Semi-guided", "SemiG"), T("Heat-seeking", "Heat-seeking", "Heat"),
          T("Anti-radiation", "ARAD", "ARAD"), T("Follow-the-leader", "FTL", "FTL"), T("Magnetic pulse", "MagPulse", "MagP"),
          T("Incendiary", "Incen", "Incen"), T("Mine clearance", "MineClr", "MineC"), T("Swarm", "Swarm", "Swarm"), T("Swarm-I", "Swarm-I", "SwrmI"),
          T("Thunder", "Thunder", "Thndr"), T("Artemis IV capable", "Artemis IV", "ArtIV"), T("Artemis V capable", "Artemis V", "ArtV")]
LRM_CL = [x for x in LRM_IS if x[0] not in ("Semi-guided", "Swarm-I")]
SRM_IS = [STD, T("Narc-capable", "Narc", "Narc"), T("Inferno", "Inferno", "Inf"), T("Acid (AX)", "Acid", "Acid"), T("Heat-seeking", "Heat-seeking", "Heat"),
          T("Anti-radiation", "ARAD", "ARAD"), T("Magnetic pulse", "MagPulse", "MagP"), T("Mine clearance", "MineClr", "MineC"),
          T("Tandem-charge", "Tandem", "Tndm"), T("Artemis IV capable", "Artemis IV", "ArtIV"), T("Artemis V capable", "Artemis V", "ArtV")]
SRM_CL = [x for x in SRM_IS if x[0] not in ("Acid (AX)", "Tandem-charge")]
AC_T = [STD, T("Armor-piercing", "AP", "AP"), T("Precision", "Precision", "Prec"), T("Caseless", "Caseless", "Csls"), T("Flak", "Flak", "Flak")]
ATM_T = [STD, T("Extended range", "ER", "ER"), T("High explosive", "HE", "HE")]
IATM_T = ATM_T + [T("Inferno (IIW)", "Inferno", "Inf"), T("Magnetic pulse (IMP)", "MagPulse", "IMP")]
FAMILIES = [
    ("LRM 5 / 10 / 15 / 20 (Inner Sphere)", LRM_IS, False, "ammo.rs bin_choices"),
    ("LRM 5 / 10 / 15 / 20 (Clan)", LRM_CL, False, "ammo.rs bin_choices"),
    ("SRM 2 / 4 / 6 (Inner Sphere)", SRM_IS, False, "ammo.rs bin_choices"),
    ("SRM 2 / 4 / 6 (Clan)", SRM_CL, False, "ammo.rs bin_choices"),
    ("MML 3 / 5 / 7 / 9, LRM bin", [x for x in LRM_IS if x[0] not in ("Artemis V capable",)], False, "ammo.rs bin_choices (MML = LRM or SRM bin)"),
    ("MML 3 / 5 / 7 / 9, SRM bin", [x for x in SRM_IS if x[0] not in ("Artemis V capable",)], False, "ammo.rs bin_choices (MML = LRM or SRM bin)"),
    ("ATM 3 / 6 / 9 / 12", ATM_T, True, "your example; ATMs always show the tag"),
    ("iATM 3 / 6 / 9 / 12", IATM_T, True, "your example; ATMs always show the tag"),
    ("Auto Cannon /2 /5 /10 /20, Light AC /2 /5", AC_T, False, "ammo.rs bin_choices"),
    ("Rotary AC 2 / 5", [STD, T("Caseless", "Caseless", "Csls")], False, "ammo.rs bin_choices"),
    ("LB-X AC 2 / 5 / 10 / 20", [T("Slug (AC)", "Slug", "Slug"), T("Cluster", "Cluster", "Clstr")], False, "two ammo bins in the unit file"),
    ("Arrow IV", [STD, T("Homing", "Homing", "Home"), T("Smoke", "Smoke", "Smoke"), T("Inferno", "Inferno", "Inf"), T("Thunder", "Thunder", "Thndr")], True, "ammo.rs bin_choices; artillery always shows the tag"),
    ("Sniper, Thumper (artillery)", [STD, T("Copperhead", "Copperhead", "CprHd")], True, "ammo.rs bin_choices; artillery always shows the tag"),
    ("Long Tom (artillery)", [STD], True, "one round built; artillery always shows the tag"),
    ("Mech Mortar 1 / 2 / 4 / 8", [T("Shaped charge", "Shaped chg", "SC"), T("Airburst", "Airburst", "AB"), T("Anti-personnel (not built)", "Anti-pers", "AP"),
                                    T("Flare (not built)", "Flare", "Flare"), T("Semi-guided (not built)", "Semi-guided", "SG"), T("Smoke (not built)", "Smoke", "Smoke")], True,
     "ammo.rs mortar_munition; mortars always show the tag. Shaped charge is the basic round (you: need not show as special)"),
    ("Narc Beacon (Inner Sphere)", [T("Homing", "Homing", "Home"), T("Explosive", "Explosive", "Expl"), T("Bola", "Bola", "Bola")], False, "ammo.rs bin_choices"),
    ("Narc Beacon (Clan)", [T("Homing", "Homing", "Home"), T("Explosive", "Explosive", "Expl")], False, "ammo.rs bin_choices"),
    ("Improved Narc", [T("Homing", "Homing", "Home"), T("Explosive", "Explosive", "Expl"), T("ECM", "ECM", "ECM"), T("Haywire", "Haywire", "Hywr"), T("Nemesis", "Nemesis", "Nems")], False, "ammo.rs bin_choices"),
    ("Heavy Flamer", [STD, T("Coolant", "Coolant", "Cool")], False, "your rows: 'Coolant Heavy Flamer Ammo'"),
]
# (a second table of weapons whose ammo is always "Ammo": no type words needed)
SINGLE_TYPE = ["Gauss rifles (all), HAG 20 / 30 / 40, Streak SRM / LRM, MRM, Thunderbolt, Rocket Launcher RL, Ultra AC, Light AC, HVAC, Improved AC, "
               "Machine guns (Full / Half is a bin size, not a type), Chemical lasers, Plasma, Nail / Rivet, Taser, TSEMP, AMS, Magshot, Silver Bullet, Fluid gun, BPod, MPod"]

# ------------------------------------------------------------------ WRITE
wb = Workbook()
bold = Font(bold=True)
hdrfill = PatternFill("solid", fgColor="DDE6F0")
yours = PatternFill("solid", fgColor="E7F3E1")      # green: your entry
filled = PatternFill("solid", fgColor="FFF6D6")     # yellow: filled in by me, check it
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
for col, w in zip("ABCDEF", (10, 9, 36, 16, 10, 34)): ws.column_dimensions[col].width = w
for j in range(7, 7 + len(WIDTHS)): ws.column_dimensions[get_column_letter(j)].width = max(8, int(re.match(r"\d+", labels[j - 7]).group()) + 2)
ws.auto_filter.ref = ws.dimensions

am = wb.create_sheet("Ammo types")
am.append(["Weapon family", "Ammo type (full)", "Abbreviated", "Grid tag (shortest)", "Dropdown label", "Tag always on grid?", "Source"])
for fam, types, always, srcnote in FAMILIES:
    for full, ab, tag in types:
        am.append([fam, full, ab, tag, f"{ab if len(types) > 1 else ''} Ammo".strip(), "Yes" if always else "Only when not the loaded type", srcnote])
    am.append([])
am.append(["Everything else", "(one kind of ammo)", "", "", "Ammo", "No tag", ""])
am.append(["", SINGLE_TYPE[0]])
for c in am[1]: c.font = bold; c.fill = hdrfill
for col, w in zip("ABCDEFG", (44, 28, 14, 16, 18, 26, 60)): am.column_dimensions[col].width = w
am.freeze_panes = "A2"

dr = wb.create_sheet("Dropped")
dr.append(["Row dropped", "Why"])
for a, b in dropped: dr.append([a, b])
dr.append([]); dr.append(["Ammo rows (all)", "Replaced by the 'Ammo types' sheet: ammo is named by its weapon, so only weapons with several kinds of ammo need type names"])
dr.append(["Infantry / support ammo you flagged", "Crowdbuster, Gyrojet Gun / Rifle, Gyroslug, Laser Rifle, Sonic Stunner: not 'Mech weapons; none of their weapons are in the weapon list either"])
dr.append(["Same kind, you did not flag", "Needler, Grenade Launcher, Support Laser, Support Pulse Laser, Pulse Laser Rifle, Variable-Pulse Laser Rifle ammo: same reason"])
for c in dr[1]: c.font = bold; c.fill = hdrfill
dr.column_dimensions["A"].width = 38; dr.column_dimensions["B"].width = 120

ch = wb.create_sheet("Changes to your sheet")
ch.append(["What I changed", "Why"])
ex = [
    ("Column 'Abreviated' -> 'Abbreviated'", "spelling"),
    ("'Ligth Guass' -> 'Lt Gauss' (Light Gauss Rifle)", "typo"),
    ("Streak: 'STK10o' and 'STRK2o' both used", "one form: STRK everywhere (STRK10, STRK2o), the mid form 'Streak 10'"),
    ("'Streak2' (7 characters)", "Shortest is 6 at most: now STRK2"),
    ("IS 'LRM 10' and Clan 'LRM10' (also SRM, OS forms)", "read the same on screen, so one row with Tech = Clan/IS"),
    ("Row for 'Auto Cannon 10i' / 'Auto Cannon/2p'", "kept: full name corrected to 'Improved Auto Cannon/10' / 'Prototype Auto Cannon 2' as you wrote it"),
    ("'CLi ATM3 / 6 / 9' with no corrected name", "full name is 'iATM3' etc., like the one you wrote for ATM12"),
    ("Your Shortest 'REN LL', 'ER LL', 'L VSPL' (with a space)", "kept: the space counts as a character, all are 6 or fewer"),
    ("PAC2 (ProtoMech AC/2) and pAC2 (Prototype AC/2)", "kept as you wrote them: capital P is ProtoMech, lowercase p is prototype. Name clashes are checked case-sensitively"),
    ("Row: 'Heavy PPC' Shortest 'HPPC', 'Light PPC' 'LPPC', 'Improved PPC' 'iPPC'", "kept as you wrote them"),
    ("Tech column for ammo", "gone with the ammo rows; the Ammo types sheet names Inner Sphere and Clan families where they differ"),
]
for a, b in ex + changes: ch.append([a, b])
for c in ch[1]: c.font = bold; c.fill = hdrfill
ch.column_dimensions["A"].width = 70; ch.column_dimensions["B"].width = 100

nt = wb.create_sheet("Read me")
for t in [
    "WEAPONS & EQUIPMENT: one row per weapon or piece of equipment that can show on the weapons grid or in the Weapons tab.",
    "Green = your entry kept as given. Yellow = filled in by me in your style (check these). White = from the ladder.",
    "Abbreviated and Shortest are your two anchors. The width columns are the shortening ladder: the longest form that fits that many characters.",
    "THE LADDER goes word by word, leftmost word first: Medium Laser -> Med Laser -> M Laser -> ML. A lowercase marker (i, a, p, b, n, x, v, r) joins the next word. Acronyms and numbers never shrink.",
    "Shortest is 6 characters or fewer. Within a Type no two names are the same at one width (a clash moves the later one down its ladder).",
    "AMMO TYPES: in the Weapons tab every bin shows [location, Ammo, shots]; 'Ammo' is replaced by the type name only for weapons that take several kinds (ATM: Std Ammo, ER Ammo, HE Ammo).",
    "On the weapons grid the Grid tag (shortest) shows next to the weapon when the loaded ammo is not the standard one; for the families marked 'Yes' (ATM, mortars, artillery) it shows always.",
    "The ammo types come from the engine (ammo.rs bin_choices, mortar_munition, the LB-X Cluster bin and your Coolant rows); the short tags for types you did not give are my guesses.",
]: nt.append([t])
nt.column_dimensions["A"].width = 170

wb.save(OUT)

# ------------------------------------------------------------------ checks
bad = []
for typ in ("Weapon", "Equipment"):
    for W in WIDTHS:
        vals = collections.Counter(table[(id(m), W)] for m in items if m["typ"] == typ)
        for k, v in vals.items():
            if v > 1: bad.append((typ, W, k))
over = [(m["full"], W, table[(id(m), W)]) for m in items for W in WIDTHS if len(table[(id(m), W)]) > W]
print("rows", len(items), "widths", WIDTHS[0], "..", WIDTHS[-1], "dropped", len(dropped), "clashes", len(bad), bad[:6], "over", len(over), over[:6])
print("generated shorts:", sum(1 for m in items if m["how"] == "filled"), "yours:", sum(1 for m in items if m["how"].startswith("yours")))
