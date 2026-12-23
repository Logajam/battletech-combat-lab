"""Which infantry and battle armor files are effectively the same unit, and what the one that stays is called (used by tools/make_unit_pack.py).

The owner, 2026-12-23: "go through the infantry and weed out units that are effectively duplicates of each other. Use the most generic descriptive name
available. Battle Armor too. Duplicates based on the number of suits in the unit can be removed. IS designs default to 4, Clan to 5, Can be configured
down to 1 and up to 6 via unit configuration."

What a file IS comes from the engine, not from its name: `engine/core/examples/unit_state.rs` prints what the engine makes of each one.
PLATOONS are twins when they move alike, their armor divides damage alike, they hide alike, have the same training, special gear and field pieces, their
attack is of the same sort and reach, and
  - the men differ by no more than 15% (30% with field guns, whose own rifles hardly matter), and
  - the damage at full strength differs by no more than 25%, or by 1 point.
BATTLE ARMOR: one design whatever the squad's size; then designs that are the same in everything the engine reads (the same notes about gear it does not
play, too: two suits that only differ in unbuilt gear are not twins)."""
import collections
import json
import re

MEN, MEN_GUNS, DAMAGE = 0.15, 0.30, 0.25
FACTIONS = r"AFFS|CCAF|DCMS|FWLM|LCAF|MHAF|TDF|WOBM?|ComGuards|ComStar|Taurian(?: \d{4}\+)?|Domini"
SPECIFIC = re.compile(rf"\b(?:{FACTIONS})\b|\bClan\b|\bPoint\b|Century|Contubernium|Level I\b|demi-I|\d{{4}}\+?|Basic|Advanced")
SIZE = re.compile(r"\s*\(?\s*Sqd?\s*\d\s*\)?", re.I)


def fields(text):
    text = re.sub(r"^#.*$", "", text, flags=re.M)
    return {k.strip().lower(): tuple(x.strip() for x in v.strip().splitlines()) for k, v in re.findall(r"<([^/>]+)>\s*(.*?)\s*</\1>", text, re.S)}


def full(f):
    return re.sub(r"\s+", " ", " ".join(f.get("name", ()) + f.get("model", ()))).strip()


def items(state):
    return {i["_addr"]: i for slots in state["crits"].values() for i in slots if isinstance(i, dict)}


# ---------------------------------------------------------------- platoons
Platoon = collections.namedtuple("Platoon", "path fields men same damage armored trained")


def platoon(path, state, f):
    """One platoon: `same` holds everything that must be equal in a twin, `damage` each attack's at full strength."""
    k, it = state["unit_kind"], items(state)
    guns = [(int(g["volley"][0] * k["strength"] + 0.5), g["volley"][1], g["against"], g["shots"], g["flame"], g["weak"], it[g["item"]]["damage_type"] == "Energy") for g in k["guns"]]
    pieces = tuple((it[a]["name"], field) for a, _, field in k["pieces"])
    trained = k["anti_mech"] and k["trained"]
    same = (k["mechanized"], k["motorized"], k["walk"], state["base_jump_mp"], json.dumps(k["craft"]), k["beast"], k["divisor"], *k["still"], *k["range"],
            k["shunt"], k["sharp"], k["myomer"], pieces, f.get("specialization", ()))
    if pieces:                       # a gun's crew: its rifles and its climbing are beside the point
        trained, damage = False, []
    else:
        same, damage = same + (k["anti_mech"], trained, tuple(g[1:] for g in guns)), [g[0] for g in guns]
    return Platoon(path, f, k["strength"], same, damage, k["divisor"] >= 2, trained)


def is_twin(a, b):
    limit = MEN if a.damage else MEN_GUNS
    return a.same == b.same and abs(a.men - b.men) <= limit * max(a.men, b.men) and all(abs(x - y) <= max(1, DAMAGE * max(x, y)) for x, y in zip(a.damage, b.damage))


USUAL = re.compile(r"(?:Foot|Jump|Motorized|Mechanized \w+|Field Gun|Field Artillery|Support|Engineer) (?:Platoon|Squad)\b|Beast Infantry \(")


def plainness(name):
    """Sorts the most generic name first: "Foot Platoon (...)" and its like before any regiment's own, then the fewest words of one realm or year, then
    the shortest."""
    return not USUAL.match(plain(name)), len(SPECIFIC.findall(name)), "Platoon" not in name and "Squad" not in name, len(name), name


def plain(part):
    """A name without its realm, year and rank words."""
    part = re.sub(rf"\((?:{FACTIONS}|Generic)\)", "", part)
    part = re.sub(r"\b(?:Duplus |Triplus )?(?:Contubernium|Century)\b|\bPoint\b|\bdemi-I\b|\bLevel I\b", "Platoon", part)
    part = re.sub(r"\bClan\b|\b\d{4}\+?|\b(?:Basic|Advanced)\b", "", part)
    return re.sub(r"\(\s*\)", "", re.sub(r"\s+\)", ")", re.sub(r"\s+", " ", part))).strip()


def weapon(name):
    """The last bracket of a plain name: what the platoon carries."""
    return (re.findall(r"\(([^()]*)\)", plain(name)) or [""])[-1]


def platoons(units):
    """units: [(path, state, fields)]. Returns [(kept path, new name, new model, [the others' paths])]."""
    groups, shelf = [], collections.defaultdict(list)
    for p in (platoon(*u) for u in sorted(units, key=lambda u: (plainness(full(u[2])), u[0]))):
        for g in shelf[p.same]:
            if is_twin(g[0], p):
                g.append(p)
                break
        else:
            shelf[p.same].append([p])
            groups.append(shelf[p.same][-1])
    # which of a group stays: one that is a twin of all the others, carrying what most of them carry, with the plainest name
    chosen = []
    for g in groups:
        arms = collections.Counter(weapon(full(x.fields)) for x in g if USUAL.match(plain(full(x.fields))))
        best = min((x for x in g if all(is_twin(x, y) for y in g)), key=lambda x: (plainness(full(x.fields))[0], -arms[weapon(full(x.fields))], plainness(full(x.fields)), x.path))
        chosen.append((best, [x.path for x in g if x is not best]))
    # its name: a unit with no twin keeps its own (less "Generic" and its year); one that stands for several loses its realm too. Where two units would
    # then have the same name, the armor, the anti-'Mech training, the men and at last the damage tell them apart
    rename = lambda c: bool(c[1]) or "Generic" in full(c[0].fields)
    taken = {full(c[0].fields).lower() for c in chosen if not rename(c)}
    out = []
    for best, others in sorted(chosen, key=lambda c: (c[0].armored, c[0].trained, plainness(full(c[0].fields)))):
        name, model = " ".join(best.fields.get("name", ())), " ".join(best.fields.get("model", ()))
        if rename((best, others)):
            name, model = plain(name), plain(model)
            words = (["Armored"] if best.armored else []) + (["Anti-'Mech"] if best.trained and "Anti-'Mech" not in name + model else [])
            tries = [words[:n] for n in range(len(words) + 1)] + [words + [f"{best.men} men"], words + [f"{best.men} men", f"{sum(best.damage)} damage"]]
            tag = next(t for t in tries if f"{name} {model}{' (' + ', '.join(t) + ')' if t else ''}".strip().lower() not in taken)
            model = f"{model} ({', '.join(tag)})".strip() if tag else model
            assert f"{name} {model}".strip().lower() not in taken
            taken.add(f"{name} {model}".strip().lower())
        out.append((best.path, name, model, others))
    return out


# ---------------------------------------------------------------- battle armor
def suit(state, notes):
    """What one suit is, and the squad's weapons: everything but how many there are."""
    k = {x: v for x, v in state["unit_kind"].items() if x not in ("strength", "base_value", "guns", "tools")}
    it = items(state)
    gun = lambda g: {**{x: v for x, v in g.items() if x not in ("item", "carriers")}, "name": it[g["item"]]["name"]}
    return json.dumps([state["base_walk_mp"], state["base_jump_mp"], state["locations"]["Trooper 1"], state["armor_type"]["Trooper 1"], k,
                       sorted(json.dumps(gun(g), sort_keys=True) for g in state["unit_kind"]["guns"]), len(state["unit_kind"]["tools"]), notes], sort_keys=True)


def suits(units):
    """units: [(path, state or None, fields, notes)]. Returns [(kept path, new name, new model, suits it starts with, [the others' paths])].
    The file kept of a design is its largest squad's (it has a line for every trooper)."""
    count = lambda f: int(f["trooper count"][0])
    design = collections.defaultdict(list)
    for u in units:
        design[SIZE.sub("", full(u[2])).strip().lower()].append(u)
    kept = collections.OrderedDict()
    for name, files in sorted(design.items(), key=lambda d: (len(d[0]), d[0])):
        files.sort(key=lambda u: (-count(u[2]), u[0]))
        path, state, f, notes = files[0]
        key = suit(state, notes) if state else path
        if key in kept:
            kept[key][1].extend(u[0] for u in files)
            # the Inner Sphere's standard suit is the plainest name there is
            if name.startswith("is standard"):
                kept[key][0], others = files[0], kept[key][1]
                others.append(kept[key][2])
                others.remove(path)
            continue
        kept[key] = [files[0], [u[0] for u in files[1:]], path]
    out = []
    for (path, _, f, _), others, _ in kept.values():
        clan = re.match(r"Clan|Mixed \(Clan", " ".join(f.get("type", ())))
        alone = count(f) == 1        # one person's own suit
        out.append((path, " ".join(f.get("name", ())), SIZE.sub("", " ".join(f.get("model", ()))).strip(), 1 if alone else 5 if clan else 4, others))
    return out
