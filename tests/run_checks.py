"""
tests/run_checks.py - the project's checks in one command, chosen by WHAT CHANGED, one line each, then a one-line verdict.

    python tests/run_checks.py            # the checks this change needs (from the files changed since origin/main)
    python tests/run_checks.py --full     # every Rust and website check: ALWAYS before a merge (CLAUDE.md)
    python tests/run_checks.py --fresh    # ignore what an earlier run of this same tree already passed (runs resume by default: class Progress)
    python tests/run_checks.py --list     # print what would run and why, run nothing
    python tests/run_checks.py --print-level   # CI: full / pages / art / sounds / docs (pages = only website files changed: the targeted level)
    python tests/run_checks.py --full --only rust    # CI (checks.yml): the Rust half alone; `--only web` = the website group alone. They run on two machines at once
    python tests/run_checks.py --full --only web --build-only   # CI's cache warmer (cache-warm.yml): build what that half uses, run no check
    python tests/run_checks.py --full --web-beside   # the website group alongside the Rust checks: ~300 s faster, but timing-sensitive pages flaked (D8)

Added 2026-10-20 (Claude) after the owner: "probably need to establish a briefer way to get a clean baseline." Pruned
2026-11-17 (the owner: "probably time to prune down the suite of tests we use"):

  LEVELS. The files changed since origin/main (committed, staged, unstaged or new) pick the checks:
    docs only (*.md, trial records, licences)             -> only the keepers guard (check_keepers.py, a second)
    Combat Lab art (token / shell / reference art files)  -> the three token tests (the owner, 2026-11-04) + the low-poly
                                                            reference models and block library (test_lowpoly_ref.py)
    The sound list only (engine/lab/web/sounds/: clips, sounds.json) -> check_sounds.py alone (the owner, 2026-12-21)
    Lab pages only (engine/lab/web, engine/wasm/web, ...)  -> the website checks + the Lab server check
    anything else (the engine, tools, checks...)          -> the Rust checks + the website + the Lab server
  --full runs every Rust and website check whatever changed; it is the one to run before a merge.
  KEEPERS (the owner, 2026-12-08): tests/check_keepers.py runs on every change, whatever the level (INTEGRATION__KEEPERS.md).
  THE PYTHON ENGINE was retired (the owner, 2026-11-11) and removed (2026-11-20, "dead code the python"): its tests, its 15
  reference battles, --python and --bench (its benchmark) went with it. Its answers live on as the frozen answer key
  (engine/answer_key.tar.xz), unpacked into engine/fixtures/ by tools/unpack_answer_key.py before the Rust checks run.
  ONE RUN, TWO CHECKS - TRIED, NOT KEPT: playing the Rust reference battles under the bridge's parity check
  (check_rust_reference.py --parity) took 434 s, against 71 s for the plain reference run plus 108 s for
  check_bridge_parity.py --quick (which skips the 8 v 8 / 12 v 12 battles and stops at turn 15). The parity check is the
  costly half, so the two stay separate; --parity remains for a thorough run (every battle in full under parity).
  SMALLER COUNTS: the Lab server compares 4 battles a setup (was 8); the website parity check 4.
  FEWER AT ONCE: the heavy Rust checks (each of which already uses every core) run one after another; only the light Python
  checks run side by side, and the website group after the Rust ones (see below). Before, they all ran together and fought over the cores.

  ONE BUILD, THEN THE CHECKS (D8, 2026-12-03; --full after an engine change: 1337 s before, ~1100 s after, ~800 s with --web-beside): before any check starts,
  run_checks.py builds everything the checks use (build_everything: `btsim` + `combatlab` together, web_lab/, the cargo-test programs)
  with ONE value of COMBATLAB_BUILD in the environment. That variable is baked into the Lab's binary (runs.rs); `build_web_lab.py` set it
  and the other checks' `cargo build` did not, so the two kinds of build kept turning each other's binary stale and recompiling it (a
  full fat-LTO link, about two minutes, again and again). With one build up front every check's own `cargo build` does nothing.
  `cargo test` runs under the `checks` profile (engine/Cargo.toml: release without fat LTO): under `--release` each of its 14 test
  programs ran its own fat-LTO pass over the whole engine, ~290 s of build against ~55 s now, with the same 53 tests passing.
  THE WEBSITE GROUP RUNS AFTER THE RUST CHECKS, NOT BESIDE THEM: tried beside them (its own worker) it saved ~3 minutes but failed
  2 runs of 5 (check_web_play.py, check_web_ui.py: timing-sensitive pages starved of cores by the Rust checks). Its ten
  checks start three at a time, the longest first (web_lab/ is already fresh, so none has to go first); each one's seconds print
  on a TIMES line.

Every check runs in its own process, so how they are scheduled changes no result. A failing check's output is printed
under its line. The benchmark runs last and alone, because its time only means something on a quiet machine.
"""

import importlib.util
import json
import glob
import os
import shutil
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(REPO_ROOT, "tests"))

ART_TESTS = ["test_token_shell.py", "test_token_joined.py", "test_token_volume.py", "test_lowpoly_ref.py"]


# RESUMING A RUN (the owner, 2026-12-22: "any way to have checks at least save their progress so a partial run at least saves time when it
# restarts?"; the container restarted twice in one hour and each time a half-finished --full run was lost). Every check that PASSES is written to
# trial_records/progress/run_checks_<key>.json (git-ignored, on disk, so it outlives a restart), where <key> hashes the exact tree: the commit,
# every uncommitted change, every new file's contents, and the plan flags. The next run of the same command on the SAME tree skips what already
# passed (it prints SKIP) and runs the rest; any edit changes the key, so nothing is ever skipped on a tree it did not pass on. --fresh ignores the file.
class Progress:
    def __init__(self, argv):
        import hashlib, threading
        self.lock = threading.Lock()
        self.fresh = "--fresh" in argv
        def git(*a):
            return subprocess.run(["git", *a], cwd=REPO_ROOT, capture_output=True).stdout
        h = hashlib.sha1()
        h.update(git("rev-parse", "HEAD"))
        h.update(git("diff", "HEAD", "--binary"))
        for name in sorted(git("ls-files", "--others", "--exclude-standard", "-z").split(b"\0")):
            if name:
                h.update(name)
                try:
                    h.update(open(os.path.join(REPO_ROOT, name.decode()), "rb").read())
                except OSError:
                    pass
        h.update(" ".join(a for a in argv if a not in ("--fresh",)).encode())
        self.path = os.path.join(REPO_ROOT, "trial_records", "progress", f"run_checks_{h.hexdigest()[:16]}.json")
        self.passed = set()
        if not self.fresh and os.path.exists(self.path):
            try:
                self.passed = set(json.load(open(self.path)))
            except (OSError, ValueError):
                pass

    def has(self, name):
        return name in self.passed

    def add(self, name):
        with self.lock:
            self.passed.add(name)
            os.makedirs(os.path.dirname(self.path), exist_ok=True)
            tmp = self.path + ".tmp"
            json.dump(sorted(self.passed), open(tmp, "w"))
            os.replace(tmp, self.path)


PROGRESS = None


def run_test_file(path, args=()):
    """(passed, seconds, output) for one tests/test_*.py file (or a check script, with its arguments)."""
    start = time.time()
    proc = subprocess.run([sys.executable, path, *args], cwd=REPO_ROOT,
                          capture_output=True, text=True, encoding="utf-8",
                          env=dict(os.environ, PYTHONIOENCODING="utf-8"))
    return proc.returncode == 0, time.time() - start, proc.stdout + proc.stderr


# the integration tests of btsim_core that the `cargo test` check runs, by name (ammo_options.rs rejoined 2026-12-12, T1: its hex shots ported to hex_attack.rs).
# `--profile checks` (engine/Cargo.toml): release code without fat LTO, so the 14 test programs do not each spend a minute linking.
CARGO_TEST_ARGS = ["cargo", "test", "--profile", "checks", "-q", "-p", "btsim_core", "--lib", "--test", "cl1_setup", "--test", "stage6_attach", "--test", "cl2_history",
                   "--test", "bv_skills", "--test", "multi_slot_items", "--test", "building_entry", "--test", "hardened_plasma", "--test", "quadvee_out", "--test", "clan_case", "--test", "partial_wing", "--test", "heavy_flamer_ammo", "--test", "fall_from_above", "--test", "superheavy_terrain", "--test", "quad_tables", "--test", "chain_whip_grapple", "--test", "shield_wear", "--test", "charge_targets", "--test", "zone_entry", "--test", "human_bots", "--test", "play_session", "--test", "seat_link", "--test", "jump_entry", "--test", "step_walk", "--test", "drawn_route", "--test", "bttt", "--test", "duke", "--test", "hex_attack", "--test", "homing_hex", "--test", "keepers", "--test", "c3_master_tag", "--test", "c3_rules", "--test", "c3_nova_bv", "--test", "tc_aim", "--test", "equipment_modes", "--test", "mine_clear", "--test", "drawn_stand_charge", "--test", "start_states", "--test", "ecm_by_radius", "--test", "apollo_saturation", "--test", "bombast_charge", "--test", "inarc_pods", "--test", "entry_route", "--test", "narc_indirect", "--test", "initiative_die", "--test", "forced_withdrawal", "--test", "ammo_options", "--test", "to_ammo", "--test", "component_explosions", "--test", "ams_wipeout", "--test", "building_target", "--test", "blast_events", "--test", "mine_replan", "--test", "distant_secret", "--test", "owner_reports_1220", "--test", "simultaneous_attacks", "--test", "stand_mode", "--test", "names_inside", "--test", "hydra_gear", "--test", "hydra_range", "--test", "blk_reader", "--test", "field_guns", "--test", "flying_swimming_infantry", "--test", "large_vehicles", "--test", "platoon_extras", "--test", "protomechs", "--test", "quadvees", "--test", "submarines", "--test", "suit_weapons", "--test", "suit_count", "--test", "trailers", "--test", "lams", "--test", "tw_review", "--test", "vehicles_switch", "--test", "to_munitions", "--test", "core_cert", "--", "--skip", "gap_"]   # core_cert's gap_ runs show what is NOT right yet: they fail when a gap is closed, and hold nothing up

# the website checks, the longest first so the long ones start at once (D8, 2026-12-03: their seconds on a quiet machine: online ~385, play ~330,
# ui ~135, lab ~55, tabletop ~30, the other five ~15 each). Each has its own server on its own port; web_lab/ is made fresh BEFORE they start (build_everything).
WEB_CHECKS = (("check_web_online.py", []), ("check_lab_online.py", []), ("check_web_csp.py", []), ("check_web_manual.py", []), ("check_web_play.py", []), ("check_web_ui.py", []), ("check_web_lab.py", ["--battles", "4"]), ("check_web_tabletop.py", []), ("check_web_warbook.py", []), ("check_web_custom.py", []), ("check_web_boost.py", []), ("check_web_stand.py", []), ("check_web_fireui.py", []), ("check_web_view.py", []), ("check_web_hexfire.py", []), ("check_web_buildings.py", []), ("check_web_flyers.py", []), ("check_web_arms.py", []), ("check_web_spot.py", []), ("check_web_fireorder.py", []), ("check_web_replayfx.py", []), ("check_web_c3.py", []), ("check_web_fx.py", []), ("check_web_watch.py", []), ("check_web_rec.py", []), ("check_web_declplay.py", []), ("check_web_perf.py", []))
WEB_WORKERS = 3   # browser checks at once (the machine has 4 cores)


# A check allowed ONE retry (the owner, 2026-12-18, "I'd be happy to include 4 and 5 too"): check_web_online.py plays a whole online game between two
# pages in one browser and failed under load on a busy machine (three times in a day), then passed alone. The first failure is NEVER hidden: its last
# lines are printed on every run as "NOTE: RETRY ..." lines (a passing check prints its NOTE lines), so an intermittent real bug shows up as a count.
RETRIED = ("check_web_online.py",)


def _web_run(script, args):
    proc = subprocess.run([sys.executable, os.path.join(REPO_ROOT, "tests", script), *args], cwd=REPO_ROOT,
                          capture_output=True, text=True, encoding="utf-8", env=dict(os.environ, PYTHONIOENCODING="utf-8"))
    return proc.returncode, proc.stdout + proc.stderr


def _web_one(script, args):
    t0 = time.time()
    code, text = _web_run(script, args)
    if code not in (0, 77) and script in RETRIED:
        tail = [l for l in text.strip().splitlines() if l.strip()][-12:]
        code2, text2 = _web_run(script, args)
        notes = [f"NOTE: RETRY {script} FAILED the first time (exit {code}); the second run {'PASSED' if code2 == 0 else 'FAILED too'}. First failure, last lines:"]
        notes += ["NOTE: RETRY   | " + l for l in tail]
        code, text = code2, "\n".join(notes) + "\n" + text2
    return script, code, text, time.time() - t0


def run_web_checks():
    """The browser build's checks (WEB_CHECKS), WEB_WORKERS at a time (the owner, 2026-12-03: "way longer than checks should take"; one after the
    other they took 18 minutes). web_lab/ is already fresh (build_everything), so none of them rebuilds it and none has to run first. Each
    one's seconds are returned (the TIMES line) so the slow one shows. Exit code 77 = skipped (no node / Playwright / wasm32 target here):
    reported as a NOTE, not a failure."""
    start, out, ok = time.time(), [], True
    todo = [sa for sa in WEB_CHECKS if not (PROGRESS and PROGRESS.has("web:" + sa[0]))]
    if PROGRESS and len(todo) < len(WEB_CHECKS):
        out.append("NOTE: SKIP " + ", ".join(sa[0] for sa in WEB_CHECKS if sa not in todo) + " (passed earlier on this exact tree)")
    def one(sa):
        r = _web_one(*sa)
        if r[1] == 0 and PROGRESS:
            PROGRESS.add("web:" + r[0])
        return r
    with ThreadPoolExecutor(WEB_WORKERS) as pool:
        results = list(pool.map(one, todo))
    for script, code, text, secs in results:
        if code == 77:
            out.append(f"NOTE: {script} skipped - " + (text.strip().splitlines() or ["?"])[-1])
            continue
        ok = ok and code == 0
        out.append(f"[{script}: {'ok' if code == 0 else 'FAILED'}, {secs:.0f}s]\n{text}")
    out.append("TIMES: " + ", ".join(f"{r[0].replace('check_web_', '').replace('.py', '')} {r[3]:.0f}s" for r in results))   # main() prints this line even on a pass
    return ok, time.time() - start, "\n".join(out)


def run_command(cmd, cwd):
    """(passed, seconds, output) for any command."""
    start = time.time()
    proc = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, encoding="utf-8")
    return proc.returncode == 0, time.time() - start, proc.stdout + proc.stderr


def build_everything(with_tests=True, with_site=True):
    """Builds, once and before any check starts, everything the Rust and website checks use, so each check's own `cargo build` finds it fresh
    and does nothing (D8). Returns (passed, seconds, output). COMBATLAB_BUILD is set in os.environ first: the Lab binary bakes it in (runs.rs),
    so every later build, tools/build_web_lab.py's included, must see the same value or it recompiles the binary (a fat-LTO link, ~2 min).
    Two chains run side by side, because cargo locks one build folder at a time: `target/release` (A) and `target/checks` (B) are two folders.
      A. `btsim` + `combatlab` in one cargo call (their two links run side by side), then web_lab/ (the browser module and its pages) when it
         is out of date; the site is skipped here when the wasm32 target is missing (its checks then say so themselves).
      B. the `cargo test` programs, compile only (CARGO_TEST_ARGS runs them later).
    `with_tests` / `with_site` leave out chain B / the browser module for a CI job that runs only the other half (`--only`, below)."""
    start = time.time()
    try:
        stamp = subprocess.check_output(["git", "rev-parse", "--short", "HEAD"], cwd=REPO_ROOT, text=True).strip()
    except Exception:
        stamp = "unknown"
    os.environ["COMBATLAB_BUILD"] = stamp
    engine = os.path.join(REPO_ROOT, "engine")

    def chain_a():
        ok, _, text = run_command(["cargo", "build", "--release", "-q", "-p", "btsim", "-p", "combatlab"], engine)
        if not ok:
            return ok, text
        installed = subprocess.run(["rustup", "target", "list", "--installed"], capture_output=True, text=True).stdout if shutil.which("rustup") else ""
        if with_site and "wasm32-unknown-unknown" in installed and shutil.which("node"):
            import check_web_ui                    # tests/ is on sys.path: its stale() is the rule for "web_lab/ is out of date"
            if check_web_ui.stale():
                ok, _, more = run_command([sys.executable, os.path.join(REPO_ROOT, "tools", "build_web_lab.py")], REPO_ROOT)
                text += more
        return ok, text

    def chain_b():
        if not with_tests:
            return True, ""
        ok, _, text = run_command(CARGO_TEST_ARGS[:4] + ["--no-run"] + CARGO_TEST_ARGS[4:], engine)
        return ok, text

    with ThreadPoolExecutor(2) as pool:
        a, b = pool.submit(chain_a), pool.submit(chain_b)
        (ok_a, text_a), (ok_b, text_b) = a.result(), b.result()
    return ok_a and ok_b, time.time() - start, text_a + "\n" + text_b


# ---------------------------------------------------------------- what changed
def changed_files():
    """Paths changed since origin/main: committed on this branch, staged, unstaged, or new. None when git can't say."""
    def git(*a):
        p = subprocess.run(["git", *a], cwd=REPO_ROOT, capture_output=True, text=True)
        return p.stdout.splitlines() if p.returncode == 0 else None
    base = git("merge-base", "HEAD", "origin/main")
    if not base:
        return None
    files = set()
    for args in (("diff", "--name-only", base[0], "HEAD"), ("diff", "--name-only", "HEAD"), ("ls-files", "--others", "--exclude-standard")):
        got = git(*args)
        if got is None:
            return None
        files.update(f for f in got if f)
    return sorted(files)


def kind_of(path):
    """docs / art / pages / engine for one changed path."""
    name = os.path.basename(path)
    if path.startswith(("trial_records/", "licenses/")) or path.endswith(".md") or name in ("LICENSE", "THIRD_PARTY_LICENSES.txt"):
        return "docs"
    if path.startswith(("reference_art/", "tools/token_", "tools/lowpoly_")) or name in ART_TESTS \
            or name.startswith(("INTEGRATION__token", "INTEGRATION__shell", "INTEGRATION__structure_table")) or name == "test_lowpoly_ref.py":
        return "art"
    # THE SOUND LIST (the owner, 2026-12-21: "Swapping out one sound file for another shouldn't really require full checks. Its kind of the same thing as loading a
    # different mech"): the clips and sounds.json are data, checked by tests/check_sounds.py alone
    if path.startswith("engine/lab/web/sounds/") or path == "tests/check_sounds.py":
        return "sounds"
    if path.startswith(("engine/lab/web/", "engine/wasm/web/")) or path in (
            "tools/build_web_lab.py", "tools/make_lab_demo.py", "tools/publish_web_lab.py", "tests/check_web_ui.py", "tests/check_web_lab.py", "tests/check_web_play.py", "tests/check_web_flyers.py", "tests/check_web_custom.py", "tests/check_web_boost.py", "tests/check_web_stand.py", "tests/check_web_fireui.py", "tests/check_web_view.py", "tools/web_wiring.py", "tests/check_web_hexfire.py", "tests/check_web_buildings.py", "tests/check_web_arms.py", "tests/check_web_spot.py", "tests/check_web_fireorder.py", "tests/check_web_replayfx.py", "tests/check_web_tabletop.py", "tests/check_web_warbook.py", "tests/check_web_online.py", "tests/check_web_c3.py", "tests/check_web_fx.py", "tests/check_web_watch.py", "tests/check_web_rec.py", "tests/check_web_declplay.py", "tests/check_web_perf.py"):
        return "pages"
    return "engine"


# Files whose change can move a Battle Value. check_bv_megamek.py (2.5 minutes, not a critical feature; the owner, 2026-12-01: "cut out the BV vs
# megamek test unless we're actually messing with that system") runs only when one of these changed, or with --bv.
BV_PATHS = ("engine/core/src/battle_value.rs", "engine/core/src/mtf_parser.rs", "engine/core/src/mech_state.rs", "engine/core/src/equipment.rs",
            "mechsim/", "engine/reference/megamek_bv.tsv", "tests/check_bv_megamek.py")


def bv_touched(argv):
    """True when --bv was given or a changed file can move a Battle Value."""
    if "--bv" in argv:
        return True
    return any(f.startswith(BV_PATHS) for f in (changed_files() or []))


def plan(argv):
    """(what to run: a set of 'art' / 'pages' / 'engine', the reasons in words)."""
    want, why = set(), []
    if "--full" in argv:
        want |= {"engine", "pages"}
        why.append("--full: every Rust and website check")
    else:
        files = changed_files()
        if files is None:
            want |= {"engine", "pages"}
            why.append("git could not compare with origin/main: every Rust and website check")
        elif not files:
            why.append("nothing changed since origin/main")
        else:
            kinds = {}
            for f in files:
                kinds.setdefault(kind_of(f), []).append(f)
            for k, fs in sorted(kinds.items()):
                why.append(f"{k}: {len(fs)} file(s), e.g. {', '.join(fs[:3])}")
            want |= set(kinds) - {"docs"}
    if "engine" in want:
        want.add("pages")          # an engine change reaches the Lab and the website too
    return want, why


def print_level():
    """What kind of change this is, for CI (checks.yml): `full` when anything but the website files, art or documents changed (the engine, tools,
    checks: the whole suite), `pages` when only website files changed (the targeted level: the website checks and the Lab server, no reference
    battles or cargo tests), `art`, or `docs`. The owner, 2026-12-18: web-only changes run the targeted level; the engine and every publish run --full."""
    files = changed_files()
    if files is None:
        return "full"
    kinds = {kind_of(f) for f in files}
    for k in ("engine", "pages", "art", "sounds"):
        if k in kinds:
            return "full" if k == "engine" else k
    return "docs"


def main(argv):
    if "--print-level" in argv:
        print(print_level()); return 0
    global PROGRESS
    start = time.time()
    PROGRESS = Progress(argv)
    want, why = plan(argv)
    print("Checks chosen by what changed:\n  " + "\n  ".join(why))
    light, heavy, web = [], [], []      # (label, function, args)
    if "art" in want:
        light += [(f"test       {t}", run_test_file, (os.path.join(REPO_ROOT, "tests", t),)) for t in ART_TESTS if os.path.exists(os.path.join(REPO_ROOT, "tests", t))]
    if "pages" in want:
        # crossed wires (2026-12-06): a top-level name declared twice on a page, or INTEGRATION__WIRING.md out of date; takes a second
        light.append(("wiring     tools/web_wiring.py --check", run_test_file, (os.path.join(REPO_ROOT, "tools", "web_wiring.py"), ["--check"])))
        # the weapon name width sheet's short names (weapon_names.js, 2026-12-15) match the sheet; needs openpyxl, so skipped where it is not installed
        if importlib.util.find_spec("openpyxl"):
            light.append(("wn names   make_web_names.py --check", run_test_file, (os.path.join(REPO_ROOT, "tools", "weapon_name_widths", "make_web_names.py"), ["--check"])))
        # the online relay's reconnect rooms (P31): a joined room lives on, the host's token buys a new offer, a stale reply is refused
        if shutil.which("node"):
            light.append(("relay      check_relay_reconnect.mjs", run_command, (["node", os.path.join(REPO_ROOT, "tests", "check_relay_reconnect.mjs")], REPO_ROOT)))
            # REJOIN (2026-12-12): a page that came back puts its moves back, says when the other side is ahead, keeps the room and knows when it is gone
            light.append(("rejoin     check_online_rejoin.mjs", run_command, (["node", os.path.join(REPO_ROOT, "tests", "check_online_rejoin.mjs")], REPO_ROOT)))
            # what the other player of an online game sends (2026-12-29): only known fields, of their own kind, inside their limits
            light.append(("online     check_online_safe.mjs", run_command, (["node", os.path.join(REPO_ROOT, "tests", "check_online_safe.mjs")], REPO_ROOT)))
    # the sound list's clips and sounds.json: they exist, decode, stay small, are named in the list and credited (a second; the whole check for a sounds-only change)
    if want & {"sounds", "pages"}:
        light.append(("sounds     tests/check_sounds.py", run_test_file, (os.path.join(REPO_ROOT, "tests", "check_sounds.py"),)))
    has_cargo = shutil.which("cargo") is not None
    if want & {"engine", "pages"} and not has_cargo:
        print("NOTE: no cargo on this machine - the Rust and website checks were not run")
    if "engine" in want and has_cargo:
        # the Rust engine's own reference battles (the MegaMek bridge's parity check was parked 2026-12-10, the owner: "full back
        # burner on the bridge. Remove it from the tests"; it lives in parked/megamek_bridge/)
        heavy.append(("rust       check_rust_reference.py (the reference list, 62 battles)",
                      run_test_file, (os.path.join(REPO_ROOT, "tests", "check_rust_reference.py"),)))
        # the event records and their search (INTEGRATION__EVENTS.md): events change nothing, known events appear, the search works
        heavy.append(("rust       check_events.py",
                      run_test_file, (os.path.join(REPO_ROOT, "tests", "check_events.py"),)))
        # CL1 settings, stage-6 attach, CL2 histories, BV skills, charge targets, walk-on zones
        heavy.append(("rust       cargo test hydra_gear + hydra_range + multi_slot_items + building_entry + hardened_plasma + quadvee_out + clan_case + partial_wing + heavy_flamer_ammo + fall_from_above + superheavy_terrain + quad_tables + chain_whip_grapple + shield_wear + cl1_setup + stage6_attach + cl2_history + bv_skills + charge_targets + zone_entry + human_bots + play_session + seat_link + jump_entry + step_walk + drawn_route + bttt + duke + hex_attack + homing_hex + keepers + c3_master_tag + c3_rules + c3_nova_bv + tc_aim + equipment_modes + mine_clear + drawn_stand_charge + start_states + ecm_by_radius + apollo_saturation + bombast_charge + inarc_pods + entry_route + narc_indirect + initiative_die + forced_withdrawal + ammo_options + to_ammo + the other unit types (vehicles, infantry, ProtoMechs, QuadVees, LAMs) + core unit tests",
                      run_command, (CARGO_TEST_ARGS, os.path.join(REPO_ROOT, "engine"))))
        # the Lab's deployment modes (Switch sides, Rotate, the Centre button): `runs.rs` zone_mode_tests, and the Results breakdown: breakdown_tests
        heavy.append(("rust       cargo test combatlab zone_mode + breakdown",
                      run_command, (["cargo", "test", "--profile", "checks", "-q", "-p", "combatlab", "--", "zone_mode", "breakdown_tests"], os.path.join(REPO_ROOT, "engine"))))
    if want & {"engine", "pages"} and has_cargo:
        # Combat Lab CL3: the Lab server, driven by a script, gives btsim's battles for the same setup and seed
        if bv_touched(argv):
            heavy.append(("rust       check_bv_megamek.py (Battle Value files changed, or --bv)",
                          run_test_file, (os.path.join(REPO_ROOT, "tests", "check_bv_megamek.py"), [])))
        else:
            print("NOTE: check_bv_megamek.py skipped - no Battle Value file changed (run it with --bv)")
        heavy.append(("rust       check_lab_server.py --battles 4",
                      run_test_file, (os.path.join(REPO_ROOT, "tests", "check_lab_server.py"), ["--battles", "4"])))
        # BattleROM play: the Lab's play calls, a script playing one team (INTEGRATION__PLAYER_DECISIONS.md Section 15)
        heavy.append(("rust       check_play.py",
                      run_test_file, (os.path.join(REPO_ROOT, "tests", "check_play.py"), [])))
        # a person's own choices with the other unit types: height, landing, form, passengers, close attacks (behind VEHICLES)
        heavy.append(("rust       check_play_types.py",
                      run_test_file, (os.path.join(REPO_ROOT, "tests", "check_play_types.py"), [])))
        # Combat Lab in the browser: the website clicked through, and the browser v the desktop
        web.append(("web        check_web_ui.py + check_web_lab.py --battles 4 + check_web_play.py + check_web_tabletop.py + check_web_warbook.py + check_web_online.py + check_web_custom.py + check_web_boost.py + check_web_stand.py + check_web_fireui.py + check_web_view.py + check_web_hexfire.py + check_web_buildings.py + check_web_flyers.py + check_web_arms.py + check_web_spot.py + check_web_fireorder.py + check_web_replayfx.py + check_web_c3.py + check_web_fx.py + check_web_watch.py + check_web_rec.py + check_web_declplay.py + check_web_perf.py", run_web_checks, ()))
    # THE KEEPERS GUARD (the owner, 2026-12-08: features kept disappearing): on EVERY change, docs included, about a second. It checks that every
    # keeper's test exists, is run by this suite and is unchanged since the owner's stamp, and that no replaced method has come back
    # (INTEGRATION__KEEPERS.md, tests/check_keepers.py). The keeper tests themselves run with the cargo tests and the website checks.
    light.append(("keepers    check_keepers.py", run_test_file, (os.path.join(REPO_ROOT, "tests", "check_keepers.py"),)))
    # a unit flag a step names only while it is on (history.rs unit_state, e.g. `flip`) is reset where the pages lay a step over a unit (the owner, 2026-12-16: the FLIP tag stuck); a second
    # the equipment table's slot counts against the unit files (2026-12-17: a row left at 1 slot made every line of a multi-slot item its own item); a second
    light.append(("slots      check_equipment_slots.py", run_test_file, (os.path.join(REPO_ROOT, "tests", "check_equipment_slots.py"),)))
    light.append(("step state check_step_state.py", run_test_file, (os.path.join(REPO_ROOT, "tests", "check_step_state.py"),)))
    # --only rust | web (CI, 2026-12-18, the owner: "Do 1, 2 and 3"): one half of the suite per machine, so the Rust checks and the website
    # checks run at the same time on two runners instead of one after the other on one. `web` = the website group alone; `rust` = everything else.
    only = argv[argv.index("--only") + 1] if "--only" in argv and argv.index("--only") + 1 < len(argv) else None
    if only not in (None, "rust", "web"):
        print("--only takes rust or web"); return 2
    if only == "web":
        heavy, light = [], []
    elif only == "rust":
        web = []
    if not light and not heavy and not web:
        print("\nNothing to run for this change.")
        return 0
    if "--list" in argv:
        print("\nWould run:\n  " + "\n  ".join(label for label, _, _ in heavy + web + light))
        return 0
    if want & {"engine", "pages"} and has_cargo:
        # the frozen answer key (the retired Python's recordings) must be unpacked before any Rust check reads it
        subprocess.run([sys.executable, os.path.join(REPO_ROOT, "tools", "unpack_answer_key.py")], cwd=REPO_ROOT, check=True)
    # a check that passed on this exact tree before a restart is not run again (class Progress)
    skipped = [label for label, _, _ in heavy + web + light if PROGRESS.has(label)]
    if skipped:
        print("\n".join(f"SKIP  {label}  (passed earlier on this exact tree; --fresh runs it again)" for label in skipped))
        heavy, web, light = ([x for x in lst if not PROGRESS.has(x[0])] for lst in (heavy, web, light))
    if (heavy or web) and has_cargo:
        ok, seconds, output = build_everything(with_tests=bool(heavy), with_site=bool(web))
        print(f"\n{'PASS' if ok else 'FAIL'}  {seconds:5.1f}s  build      btsim + combatlab + the cargo-test programs + web_lab/, once", flush=True)
        if not ok:
            print("    " + output.strip().replace("\n", "\n    "))
            return 1
    if "--build-only" in argv:           # CI's cache warmer (cache-warm.yml): build what the checks use, run none, so the next pull request starts warm
        return 0
    # the heavy Rust checks (each already using every core) one at a time, then the website group; the light ones side by side alongside
    failed = 0
    with ThreadPoolExecutor(max_workers=1) as one, ThreadPoolExecutor(max_workers=1) as site, ThreadPoolExecutor(max_workers=max(1, (os.cpu_count() or 2) - 1)) as pool:
        jobs = [(label, one.submit(fn, *args)) for label, fn, args in heavy]
        jobs += [(label, (site if "--web-beside" in argv else one).submit(fn, *args)) for label, fn, args in web]   # default: queued behind the Rust checks; --web-beside runs it alongside (faster, flaky)
        jobs += [(label, pool.submit(fn, *args)) for label, fn, args in light]
        print()
        for label, job in jobs:
            ok, seconds, output = job.result()
            print(f"{'PASS' if ok else 'FAIL'}  {seconds:5.1f}s  {label}", flush=True)
            if ok:
                PROGRESS.add(label)
            if not ok:
                failed += 1
                print("    " + output.strip().replace("\n", "\n    "))
            else:                                  # a reference battle that hit its turn cap, a skipped web check, each web check's seconds...
                print("\n".join(l for l in output.splitlines() if "NOTE:" in l or l.startswith("TIMES:")))
    print()
    print(f"{len(jobs) + len(skipped) - failed} of {len(jobs) + len(skipped)} checks passed in {time.time() - start:.0f} s."
          + (f"  ({len(skipped)} of them passed before a restart on this same tree.)" if skipped else "")
          + ("" if not failed else f"  {failed} FAILED."))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
