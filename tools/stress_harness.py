"""A stress harness (backlog 2d STRESS-TEST FOLLOW-UPS (e), 2026-12-22): how long and how much memory a mirrored battle of N units a side takes.

    python tools/stress_harness.py 8 16 32 [--turns 3] [--board 32x17_Caustic_Valley_Lava.board] [--seed 1] [--bot gladiator]

For each N: builds a scenario of N 'Mechs a side (the 12-'Mech MIXED list of tools/hydra_scenarios.py repeated, the same on both sides) with
`btsim --setup ... --write-scenario`, times that (deployment is its slow start), then plays `--turns` turns and prints the time and the peak
memory of the whole run. Native Rust engine, one battle a size. Results are a table; nothing is written to the repository.
"""
import json, os, resource, subprocess, sys, tempfile, time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BTSIM = os.path.join(ROOT, "engine", "target", "release", "btsim")
MIXED = ["Atlas AS7-K.mtf", "Awesome AWS-8Q.mtf", "Archer ARC-2R.mtf", "Hunchback HBK-4G.mtf", "Griffin GRF-1N.mtf", "Dervish DV-6M.mtf",
         "Jenner JR7-D.mtf", "Commando COM-2D.mtf", "Locust LCT-1V.mtf", "Catapult CPLT-C1.mtf", "Cataphract CTF-3D.mtf", "Kintaro KTO-19.mtf"]


def run(cmd):
    """Runs a command, returns (seconds, peak MB of its children so far - a high-water mark, so run sizes smallest first)."""
    before = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
    t = time.time()
    subprocess.run(cmd, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    return time.time() - t, max(before, resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss) // 1024


def main(argv):
    opt = lambda k, d: argv[argv.index(k) + 1] if k in argv else d
    turns, board, seed, bot = opt("--turns", "3"), opt("--board", "32x17_Caustic_Valley_Lava.board"), int(opt("--seed", "1")), opt("--bot", "gladiator")
    taken = {argv[i + 1] for i, a in enumerate(argv[:-1]) if a.startswith("--")}
    sizes = sorted(int(a) for a in argv if a.isdigit() and a not in taken)
    print(f"{'a side':>7} {'setup s':>8} {'play s':>8} {'peak MB':>8}   ({turns} turns, {board}, {bot}, seed {seed}; peak is cumulative: sizes ascend)")
    for n in sizes:
        mechs = (MIXED * (n // len(MIXED) + 1))[:n]
        forces = [{"team": t, "mtf": m, "count": 1, "bot": bot} for t in ("Red", "Blue") for m in mechs]
        with tempfile.TemporaryDirectory() as d:
            spec = os.path.join(d, "settings.json")
            json.dump({"FORCES": forces, "DEFAULT_BOARD_PATH": board, "SEED": seed}, open(spec, "w"))
            setup_s, _ = run([BTSIM, "--setup", spec, "--write-scenario", os.path.join(d, "sc"), "--battles", "0"])
            play_s, mb = run([BTSIM, os.path.join(d, "sc"), "--battles", "1", "--seed", str(seed), "--max-turns", turns, "--out", os.path.join(d, "out.json")])
        print(f"{n:>7} {setup_s:>8.1f} {play_s:>8.1f} {mb:>8}", flush=True)


if __name__ == "__main__":
    main(sys.argv[1:])
