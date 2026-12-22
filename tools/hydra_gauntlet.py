"""Hydra against every other bot, same seeds, sides swapped (2026-12-19).

    python tools/hydra_gauntlet.py SCENARIO_DIR [SCENARIO_DIR ...] [--opponents gladiator,princess,caspar,bttt,duke]
                                   [--battles 20] [--seed 1] [--threads N] [--btsim PATH] [--set KEY=VALUE ...]
                                   [--cand KEY=VALUE ...] [--cand-unit FIELD=VALUE ...]
                                   [--json OUT.json] [--label NAME | --records FILE | --no-records]

Each scenario folder (a mirror match-up from tools/hydra_scenarios.py is best: the same 'Mechs on both sides) is played
twice per opponent: Hydra drives Red and the opponent Blue, then the other way round, on the same seeds, so the 'Mechs
and the starting edge cancel out. Unlike tools/round_robin.py it plays only Hydra's pairings (no opponent v opponent, no
Hydra v Hydra), which is what judging a Hydra change needs.

`--set KEY=VALUE` goes to btsim for every battle, both sides; Hydra's switches (HYDRA_*) only change Hydra's play.

`--cand KEY=VALUE` (any number) is a CANDIDATE change: a setting for the Hydra team only (the scenario's TEAM_SETTINGS,
team_settings.rs), so the opponent "hydra" in the list is today's Hydra playing the candidate. That head to head is the
most sensitive test of a change: it asks directly whether the new Hydra beats the old one.
`--cand-unit FIELD=VALUE` (any number) does the same for a field of each of the Hydra team's units in units.json (e.g.
max_heat=7: the weapon heat a unit plans to end its turn under).

Printed: one line per seating, then per opponent and in all: Hydra's wins - losses - no winner, Hydra's share of the
decided battles with its standard error (binomial; two results whose shares differ by less than about twice the larger
error are within the noise), and Hydra's mean strength-left margin (its surviving armor + structure share minus the
enemy's).
"""
import json, math, os, sys, tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import round_robin  # noqa: E402  seat() and play(): the same seating and records as the round robin

DEFAULT_OPPONENTS = "gladiator,princess,caspar,bttt,duke"


def value(text):
    try:
        return json.loads(text)
    except ValueError:
        return text


def candidate(argv, flag="--cand"):
    """{KEY: value} of every --cand KEY=VALUE (or another flag's)."""
    out = {}
    for i, a in enumerate(argv):
        if a == flag:
            k, v = argv[i + 1].split("=", 1)
            out[k] = value(v)
    return out


def with_candidate(seated, team, cand, cand_unit=None):
    """The seated scenario with the candidate's settings (and unit fields) on the Hydra team only."""
    if cand_unit:
        upath = os.path.join(seated, "units.json")
        units = json.load(open(upath))
        for u in units.values():
            if u["team"] == team:
                u.update(cand_unit)
        json.dump(units, open(upath, "w"))
    if not cand:
        return seated
    path = os.path.join(seated, "config.json")
    cfg = json.load(open(path))
    teams = cfg.get("TEAM_SETTINGS") or {}
    teams[team] = {**teams.get(team, {}), **cand}
    cfg["TEAM_SETTINGS"] = teams
    json.dump(cfg, open(path, "w"))
    return seated


def share(w, l):
    """Hydra's share of the decided battles and its standard error."""
    n = w + l
    if n == 0:
        return 0.0, 0.0
    p = w / n
    return p, math.sqrt(p * (1 - p) / n)


def main(argv):
    opponents = round_robin.option(argv, "--opponents", DEFAULT_OPPONENTS).split(",")
    battles = int(round_robin.option(argv, "--battles", "20"))
    seed = int(round_robin.option(argv, "--seed", "1"))
    threads = round_robin.option(argv, "--threads", None)
    btsim = round_robin.option(argv, "--btsim", round_robin.BTSIM)
    json_out = round_robin.option(argv, "--json", None)
    takes_value = {"--opponents", "--battles", "--seed", "--threads", "--btsim", "--json", "--set", "--cand", "--cand-unit", "--label", "--records", "--max-turns"}
    cand = candidate(argv)
    cand_unit = candidate(argv, "--cand-unit")
    folders = [a for i, a in enumerate(argv) if not a.startswith("--") and (i == 0 or argv[i - 1] not in takes_value)]
    # per opponent: [Hydra wins, Hydra losses, no winner, margin sum, seatings]
    totals = {o: [0, 0, 0, 0.0, 0] for o in opponents}
    record = []
    with tempfile.TemporaryDirectory() as tmp:
        for folder in folders:
            name = os.path.basename(folder.rstrip("/"))
            print(f"{name}: {battles} battles a seating", flush=True)
            for opp in opponents:
                for hydra_red in (True, False):
                    red, blue = ("hydra", opp) if hydra_red else (opp, "hydra")
                    seated = round_robin.seat(folder, os.path.join(tmp, f"{name}_{red}_{blue}"), red, blue)
                    seated = with_candidate(seated, "Red" if hydra_red else "Blue", cand, cand_unit)
                    # the records name the candidate apart ("hydra*"), so the two seatings of a Hydra v Hydra pairing are never taken for one
                    star = "*" if (cand or cand_unit) else ""
                    red_label, blue_label = (red + star, blue) if hydra_red else (red, blue + star)
                    red_wins, blue_wins, turns, secs, margin = round_robin.play(btsim, seated, battles, seed, threads, name, red_label, blue_label)
                    hw, hl = (red_wins, blue_wins) if hydra_red else (blue_wins, red_wins)
                    hm = margin if hydra_red else -margin
                    none = battles - red_wins - blue_wins
                    t = totals[opp]
                    t[0] += hw
                    t[1] += hl
                    t[2] += none
                    t[3] += hm
                    t[4] += 1
                    seat_name = "Hydra Red " if hydra_red else "Hydra Blue"
                    print(f"  {seat_name} v {opp:9s}  {hw:3d} - {hl:3d} - {none:3d}   mean turns {turns:5.1f}   {secs:.2f} s/battle   Hydra margin {hm:+.3f}", flush=True)
                    record.append({"scenario": name, "opponent": opp, "hydra_red": hydra_red, "hydra_wins": hw, "hydra_losses": hl, "none": none,
                                   "turns": turns, "seconds_per_battle": secs, "hydra_margin": hm})
    print("\nHydra against each bot (both seatings, all scenarios): wins - losses - no winner, share of decided +/- error, mean margin")
    all_w = all_l = all_n = 0
    for opp in opponents:
        w, l, n, m, s = totals[opp]
        p, e = share(w, l)
        all_w, all_l, all_n = all_w + w, all_l + l, all_n + n
        print(f"  v {opp:9s}  {w:4d} - {l:4d} - {n:3d}   {100 * p:5.1f}% +/- {100 * e:4.1f}   margin {m / max(s, 1):+.3f}")
    p, e = share(all_w, all_l)
    print(f"  all          {all_w:4d} - {all_l:4d} - {all_n:3d}   {100 * p:5.1f}% +/- {100 * e:4.1f}")
    if json_out:
        with open(json_out, "w") as f:
            json.dump({"argv": argv, "seatings": record, "totals": totals}, f, indent=1)


if __name__ == "__main__":
    main(sys.argv[1:])
