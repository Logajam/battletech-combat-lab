#!/usr/bin/env python3
"""Publishes BATTLEROM (the game in the browser) as a public website (GitHub Pages) from this private repository (the owner,
2026-11-14: "push the website based version of the simulator onto it, and have it be accessible as a public website").

    python tools/publish_web_lab.py [--push] [--skip-build] [--skip-checks]

The site is the build tools/build_web_lab.py makes (`web_lab/`: static files). It goes to the `gh-pages` branch of the
PUBLIC repository (github.com/Logajam/battletech-combat-lab), which GitHub Pages serves at
https://logajam.github.io/battletech-combat-lab/ (Settings > Pages > Deploy from a branch: gh-pages, / (root), once).
The branch holds ONLY generated files, one commit per publish, replaced each time (force-pushed): the 7 MB module
changes with every build, so keeping every version would only grow the repository. The source of the site is `main`,
published by tools/publish_public.py: publish that FIRST so the site's code is public too.
Checks before pushing: the build holds no `rules/` text, no unit or board outside the packs, and no email address.
Without --push it builds and checks only.
SITE_DOMAIN: the site's own name (battlerom.com, 2026-12-15). Empty until the name's DNS points at GitHub Pages: then set it, and every publish
writes the CNAME file GitHub Pages needs (a publish replaces the whole branch, so a CNAME set any other way would be lost on the next one).
See INTEGRATION__BATTLEROM_DOMAIN.md.
"""
import os, re, shutil, subprocess, sys, tempfile

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PUBLIC_URL = "https://github.com/Logajam/battletech-combat-lab"
WEB = os.path.join(REPO_ROOT, "web_lab")
SITE_DOMAIN = ""          # battlerom.com moved to BattleROM on 2026-12-25 (tools/publish_battlerom.py): a CNAME written here would fight it
DOWNLOAD = "BattleROM-windows.zip"          # the desktop program, offered in the front page menu (engine/lab/web/index.html)
AUTHOR = ["-c", "user.name=Logajam", "-c", "user.email=56737113+Logajam@users.noreply.github.com"]


def run(args, cwd, **kw):
    return subprocess.run(args, cwd=cwd, check=True, capture_output=True, text=True, **kw)


# (The BTTT hold was lifted 2026-11-25: the owner, "We have permission to use BTTT live now." BTTT ships in public builds.)

def main(argv):
    # ONLY MAIN, AS IT IS ON GITHUB (2026-12-09, the owner: "That branch has been problematic"): the site is built from the files of this checkout,
    # so a session branch behind main, or uncommitted edits, would go live labelled "from main". Refuse unless HEAD is origin/main and clean.
    if "--push" in argv:
        run(["git", "fetch", "-q", "origin", "main"], REPO_ROOT)
        head = run(["git", "rev-parse", "HEAD"], REPO_ROOT).stdout.strip()
        main_ = run(["git", "rev-parse", "origin/main"], REPO_ROOT).stdout.strip()
        dirty = run(["git", "status", "--porcelain", "--untracked-files=no"], REPO_ROOT).stdout.strip()
        if head != main_ or dirty:
            raise SystemExit(f"NOT PUBLISHED: this checkout is not origin/main as it is ({head[:8]} vs {main_[:8]}{', with uncommitted changes' if dirty else ''}): "
                             "git checkout --detach origin/main, then publish")
        if "--skip-build" in argv:
            raise SystemExit("NOT PUBLISHED: --push builds afresh (a kept web_lab/ may be an older build)")
        # EVERY PUBLISH RUNS THE WHOLE SUITE (the owner, 2026-12-18: web-only pull requests run the targeted level, so the full one is run here instead).
        # --skip-checks only where the same commit's full run just passed (a public `checks` run on this very main, or run_checks.py --full a minute ago).
        if "--skip-checks" in argv:
            print("WARNING: --skip-checks: the full suite was NOT run by this publish")
        else:
            print("Running the full checks before publishing (python tests/run_checks.py --full) ...", flush=True)
            if subprocess.run([sys.executable, os.path.join(REPO_ROOT, "tests", "run_checks.py"), "--full"], cwd=REPO_ROOT).returncode != 0:
                raise SystemExit("NOT PUBLISHED: the full checks failed")
    if "--skip-build" not in argv:
        subprocess.check_call([sys.executable, os.path.join(REPO_ROOT, "tools", "build_web_lab.py")])
    if not os.path.exists(os.path.join(WEB, "battlerom.wasm")):
        raise SystemExit("no build: run tools/build_web_lab.py")
    # THE WINDOWS DOWNLOAD (the owner, 2026-12-25: "Recompile the downloadable version, add a link to it in the front page menu"): built at every publish, so it is never older than the site
    packed = tempfile.mkdtemp(prefix="package_lab_")
    stamp = run(["git", "rev-parse", "--short", "HEAD"], REPO_ROOT).stdout.strip()
    subprocess.check_call([sys.executable, os.path.join(REPO_ROOT, "tools", "package_lab.py"), packed, "--version", stamp])
    shutil.copy(os.path.join(packed, f"BattleROM-{stamp}.zip"), os.path.join(WEB, DOWNLOAD))
    shutil.rmtree(packed)
    # the checks: text files carry no email address; nothing but the expected files
    expected = {"manifest.json", "icon-192.png", "icon-512.png", "logo.svg", "icon-maskable-192.png", "icon-maskable-512.png", "apple-touch-icon.png", "favicon-32.png", "index.html", "play.html", "app_height.js", "play.js", "play_map.js", "play_fx.js", "play_panels.js", "play_questions.js", "play_playback.js", "play_sound.js", "play_controls.js", "play_report.js", "tt_layer.js", "perf_rec.js", "boardart.js", "lab_log.js", "bug_report.js", "weapon_names.js", "mapview.js", "tabletop.js", "unit_figs.js", "unit_models.js", "unit_models", "warbook.html", "warbook.js", "mech_build.js", "mech_table.js", "mech_blocks.js", "unit_preview.js", "warbook_units.json", "warbook_drawn.json", "mechsprites.js", "spritemap.js", "sprites", "spritemap_units.js", "sprites_units", "units.pack.gz", "units.pack.b64.txt", "catalog_units.json", "sounds", "three.min.js", "playworker.js", "kept_runs.js", "coi.js", "coi-sw.js", "lab.css", "lab.js", "lab_types.js", "play_types.js", "lab_units.js", "lab_options.js", "lab_map.js", "lab_results.js", "lab_breakdown.js", "lab_mass.js", "lab_editor.js", "lab_start.js", "manual.js", "manual_dates.json", "custom_units.js", "online_safe.js", "online.js", "lab_online.js", "engine.js", "wasmio.js", "worker.js", "battlerom.wasm", "catalog.json", "data.pack.gz",
                "data.pack.b64.txt", "defaults.json", "options.json", "mekbay_units.json", "availability.json", "build.json", DOWNLOAD}
    names = set(os.listdir(WEB))
    if names - expected:
        raise SystemExit(f"NOT PUBLISHED: unexpected files in web_lab/: {sorted(names - expected)}")
    for n in sorted(names):
        if n.endswith((".html", ".js", ".json", ".css")):
            text = open(os.path.join(WEB, n), encoding="utf-8", errors="replace").read()
            found = [m for m in re.findall(r"[\w.+-]+@[\w-]+\.[\w.-]+", text) if not m.endswith(("users.noreply.github.com", "noreply@anthropic.com"))]
            if found:
                raise SystemExit(f"NOT PUBLISHED: {n} holds an email address: {found[:3]}")
    work = tempfile.mkdtemp(prefix="publish_web_")
    shutil.copytree(WEB, work, dirs_exist_ok=True)
    for n in ("data.pack.b64.txt", "units.pack.b64.txt"):
        os.remove(os.path.join(work, n)) if os.path.exists(os.path.join(work, n)) else None
    if not os.path.exists(os.path.join(work, "data.pack.gz")):
        raise SystemExit("NOT PUBLISHED: no data.pack.gz (build without --b64 only, or restore it)")
    open(os.path.join(work, ".nojekyll"), "w").close()          # no Jekyll processing: serve the files as they are
    if SITE_DOMAIN:
        with open(os.path.join(work, "CNAME"), "w") as f:
            f.write(SITE_DOMAIN + "\n")                          # GitHub Pages serves the site at this name
    run(["git", "init", "-q", "-b", "gh-pages"], work)
    run(["git", "add", "-A"], work)
    stamp = run(["git", "rev-parse", "--short", "HEAD"], REPO_ROOT).stdout.strip()
    run(["git"] + AUTHOR + ["commit", "-q", "-m", f"BattleROM web build, from main {stamp}"], work)
    size = sum(os.path.getsize(os.path.join(dp, f)) for dp, _, fs in os.walk(work) if ".git" not in dp for f in fs) / 1e6
    print(f"site ready in {work}: {len(os.listdir(work))} files, {size:.1f} MB")
    if "--push" in argv:
        run(["git", "remote", "add", "public", PUBLIC_URL], work)
        out = subprocess.run(["git", "push", "--force", "public", "gh-pages:gh-pages"], cwd=work, capture_output=True, text=True)
        print(out.stdout + out.stderr)
        if out.returncode:
            raise SystemExit("push failed")
        shutil.rmtree(work)
        print("published: " + (f"https://{SITE_DOMAIN}/" if SITE_DOMAIN else "https://logajam.github.io/battletech-combat-lab/"))


if __name__ == "__main__":
    main(sys.argv[1:])
