"""A faster btsim for long sets: the compiler watches a few practice battles, then builds the program again for what it saw.

    python tools/build_fast.py [--threads N]

Makes engine/target/fast/btsim (under ten minutes, once per version of the engine). Give it to any tool that takes --btsim PATH, or run it
directly. It plays every battle exactly as the ordinary btsim does (checked here at the end on battles it did not practise: a build that differs is not kept) and was
about 7 % faster on average when measured (2026-12-22: Gladiator, Princess, Duke and BTTT 9 to 14 %, Hydra about 3 % slower).
Worth it for a set that takes hours; not for a few battles. The website cannot use it: no recorder of practice battles works for its build yet.

Practice battles: a few of the reference scenarios, every bot. Needs the Rust component llvm-tools (`rustup component add llvm-tools`).
"""
import glob, json, os, shutil, subprocess, sys, tempfile, time, zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ENGINE = os.path.join(ROOT, "engine")
FAST = os.path.join(ENGINE, "target", "fast")

# (scenario, battles, extra options): every bot
PRACTICE = [
    ("team_4v4_princess_v_gladiator", 2, []),
    ("team_12v12_gladiator_v_gladiator", 1, ["--max-turns", "4"]),
    ("hy_4v4_lance_woods", 1, ["--hydra", "Red,Blue"]),
    ("hy_4v4_heavy_hills", 1, ["--hydra", "Red", "--caspar", "Blue"]),
    ("team_4v4_princess_v_gladiator", 2, ["--bttt", "Red,Blue"]),
    ("team_4v4_princess_v_gladiator", 2, ["--bot-duke"]),
]


def build(target, flags):
    env = {**os.environ, "RUSTFLAGS": (os.environ.get("RUSTFLAGS", "") + " " + flags).strip()}
    subprocess.check_call(["cargo", "build", "-q", "--release", "-p", "btsim", "--target-dir", target], cwd=ENGINE, env=env)
    return os.path.join(target, "release", "btsim")


def play(btsim, scenarios, seed, threads, env=None):
    """The practice battles; returns their records (without the times)."""
    records = []
    for n, (name, battles, extra) in enumerate(PRACTICE):
        folder = os.path.join(scenarios, name)
        if "--bot-duke" in extra:   # btsim has no option for Duke: his name goes in a copy of units.json
            folder, extra = os.path.join(scenarios, "duke_copy"), []
            if not os.path.isdir(folder):
                shutil.copytree(os.path.join(scenarios, name), folder)
                path = os.path.join(folder, "units.json")
                units = json.load(open(path))
                for u in units.values():
                    u["bot"] = "duke"
                json.dump(units, open(path, "w"))
        out = os.path.join(scenarios, f"out_{n}.jsonl")
        open(out, "w").close()
        subprocess.run([btsim, folder, "--battles", str(battles), "--seed", str(seed), "--threads", str(threads), "--stream", out, *extra],
                       check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env={**os.environ, **(env or {})})
        got = [json.loads(line) for line in open(out)]
        for r in got:
            r.pop("seconds", None)
        if not got:
            sys.exit(f"no battle was recorded for {name}")
        records.append(sorted(json.dumps(r, sort_keys=True) for r in got))
    return records


def main():
    threads = sys.argv[sys.argv.index("--threads") + 1] if "--threads" in sys.argv else str(os.cpu_count() or 1)
    sysroot = subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip()
    merge = glob.glob(os.path.join(sysroot, "lib", "rustlib", "*", "bin", "llvm-profdata*"))
    if not merge:
        sys.exit("needs the Rust component llvm-tools: rustup component add llvm-tools")
    t0 = time.time()
    say = lambda what: print(f"[{time.time() - t0:4.0f} s] {what}", flush=True)
    with tempfile.TemporaryDirectory() as tmp:
        zipfile.ZipFile(os.path.join(ENGINE, "reference", "scenarios.zip")).extractall(tmp)
        raw = os.path.join(tmp, "profile")
        say("building the program that takes notes")
        noting = build(os.path.join(FAST, "noting"), f"-Cprofile-generate={raw}")
        say("playing the practice battles")
        play(noting, tmp, 1, threads)
        notes = os.path.join(tmp, "all.profdata")
        subprocess.check_call([merge[0], "merge", "-o", notes, *glob.glob(os.path.join(raw, "*.profraw"))])
        say("building for what it saw, and the ordinary program to compare with")
        fast = build(os.path.join(FAST, "using"), f"-Cprofile-use={notes}")
        plain = build(os.path.join(ENGINE, "target"), "")
        say("checking that both play the same battles (seeds the practice did not use)")
        if play(fast, tmp, 77, threads) != play(plain, tmp, 77, threads):
            sys.exit("the fast build played a battle differently: not kept")
        shutil.copy2(fast, os.path.join(FAST, "btsim"))
    say(f"ready: {os.path.relpath(os.path.join(FAST, 'btsim'), ROOT)}")


if __name__ == "__main__":
    main()
