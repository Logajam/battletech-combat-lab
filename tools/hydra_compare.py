"""What a Hydra trial says so far, with its error (2026-12-22): reads the records tools/hydra_gauntlet.py keeps.

    python tools/hydra_compare.py LABEL [LABEL ...] [--by-scenario]

For each label and opponent: the candidate's wins - losses - no winner, its share of the decided battles, and its mean
strength-left margin (its share of armor + structure left minus the enemy's), each with a standard error. The margin's error
comes from PAIRS (the same battle number with the seats swapped), so what a seat or a board is worth cancels out; it
settles sooner than the wins do. z is the margin over its error: under about 2 a difference is within the noise.
"""
import collections, glob, json, math, os, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def lines(label):
    for f in sorted(glob.glob(os.path.join(ROOT, "trial_records", f"*_round_robin_{label}.jsonl"))):
        for l in open(f, encoding="utf-8"):
            yield json.loads(l)


def table(label, by_scenario):
    battles = collections.defaultdict(dict)  # (group, scenario, sim, seed of the set) -> {seat: (won, margin)}
    for r in lines(label):
        red = r["red"].startswith("hydra") and (r["red"].endswith("*") or r["blue"] != "hydra*")
        cand, foe = ("Red", r["blue"]) if red else ("Blue", r["red"])
        other = "Blue" if cand == "Red" else "Red"
        for x in r["results"]:
            if "left" not in x:
                continue
            part = lambda t: x["left"][t][0] / max(x["left"][t][1], 1)
            key = (foe.rstrip("*"), r["scenario"], x["sim"], r["seed"])
            battles[key][cand] = (1 if x["winner"] == cand else -1 if x["winner"] == other else 0, part(cand) - part(other))
    groups = collections.defaultdict(list)
    for (foe, sc, _, _), seats in battles.items():
        groups[(foe, "all")].append(seats)
        if by_scenario:
            groups[(foe, sc)].append(seats)
    for (foe, sc), rows in sorted(groups.items()):
        flat = [s for seats in rows for s in seats.values()]
        w, l = sum(s[0] == 1 for s in flat), sum(s[0] == -1 for s in flat)
        p = w / max(w + l, 1)
        pairs = [sum(s[1] for s in seats.values()) / 2 for seats in rows if len(seats) == 2] or [0.0]
        m = sum(pairs) / len(pairs)
        se = math.sqrt(sum((x - m) ** 2 for x in pairs) / max(len(pairs) - 1, 1) / len(pairs))
        print(f"{label:22s} v {foe:10s} {sc:28s} {w:4d} - {l:4d} - {len(flat) - w - l:3d}  {100 * p:5.1f}% +/- {100 * math.sqrt(p * (1 - p) / max(w + l, 1)):4.1f}   margin {m:+.3f} +/- {se:.3f}  z {m / se if se else 0:+.1f}")


if __name__ == "__main__":
    for lab in [a for a in sys.argv[1:] if not a.startswith("--")]:
        table(lab, "--by-scenario" in sys.argv)
