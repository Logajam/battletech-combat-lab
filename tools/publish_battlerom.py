#!/usr/bin/env python3
"""Releases to BattleROM, the public face and the home of battlerom.com (the owner, 2026-12-25: "Shouldn't battlerom.com come from the battlerom
repo now? ... Let them find the most public repo"; "I intend to update the battlerom repo less often then my research repo").
    python tools/publish_battlerom.py [--push] [--skip-checks]
1. Takes this checkout's program (not the research records, tests, private paths or project units), points its links at BattleROM, and
   commits it on top of BattleROM's `main` under the name "BattleROM". It stops if anything left in it points back to the owner.
2. Builds the website and the Windows download FROM THAT COPY and replaces BattleROM's `gh-pages` (GitHub Pages, with the domain).
Without --push it does everything but the two pushes. `--push` needs origin/main, clean, and runs the full checks first.
Not hidden: which GitHub account pushed. The aim is "inconvenient to find", not walled off (the owner).
"""
import os, re, shutil, subprocess, sys, tempfile
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "tools"))
from publish_public import PRIVATE_PATHS

URL = "https://github.com/BattleROM/BattleROM"
DOMAIN = "battlerom.com"
AUTHOR = ["-c", "user.name=BattleROM", "-c", "user.email=noreply@battlerom.com"]
# left out besides the private paths: the research side, the tests and what only they use, this project's own release tools and units
LEFT_OUT = ["tests/", "trial_records/", "archive/", "parked/", "rules_cert/", ".github/", "CLAUDE.md", "engine/core/tests/", "engine/reference/", "engine/answer_key.tar.xz",
            "tools/unpack_answer_key.py", "tools/duel_value", "tools/publish_", "tools/battlerom_readme.md", "data/Asymptote II iJ Mpulse.mtf"]
KEPT = ["INTEGRATION__replay_viewer.html", "INTEGRATION__stats_viewer.html"]          # the engine builds these into itself
TRACES = r"logajam|battletech-combat-lab|battletech-monte|battletech-rules|[\w.+-]+@gmail\.com|claude\.ai/code"
# lines that only serve a unit this copy does not have: (file, pattern, replacement); each must be found
CUTS = [("tools/build_web_lab.py", r'    # NOT ON THE PUBLIC LIST.*?\n(?=    playable = )', '    skip = set()\n'),
        ("tools/package_lab.py", r' *if name == "Asymptote II iJ Mpulse\.mtf":.*\n *continue\n', "")]


def git(cwd, *args):
    return subprocess.run(["git", *args], cwd=cwd, check=True, capture_output=True, text=True).stdout.strip()


def wanted(path):
    if path in KEPT:
        return True
    return not (path.startswith("INTEGRATION__") or any(path.startswith(p) for p in PRIVATE_PATHS + LEFT_OUT))


def export(to):
    """Replaces everything in the clone `to` with this checkout's public program."""
    for name in os.listdir(to):
        if name != ".git":
            p = os.path.join(to, name)
            shutil.rmtree(p) if os.path.isdir(p) else os.remove(p)
    for path in git(ROOT, "ls-files", "-z").split("\0"):
        if path and wanted(path):
            os.makedirs(os.path.dirname(os.path.join(to, path)), exist_ok=True)
            shutil.copy(os.path.join(ROOT, path), os.path.join(to, path))
    shutil.copy(os.path.join(ROOT, "tools", "battlerom_readme.md"), os.path.join(to, "README.md"))
    for path, pattern, new in CUTS:
        text = open(os.path.join(to, path), encoding="utf-8").read()
        text, n = re.subn(pattern, new, text, flags=re.S if "NOT ON" in pattern else 0)
        if n != 1:
            raise SystemExit(f"NOT RELEASED: {path}: the lines to cut were not found (changed?)")
        open(os.path.join(to, path), "w", encoding="utf-8").write(text)
    found = []
    for dp, dirs, files in os.walk(to):
        dirs[:] = [d for d in dirs if d != ".git"]
        for f in files:
            p = os.path.join(dp, f)
            data = open(p, "rb").read()
            if b"\0" in data[:4096]:
                continue
            text = data.decode("utf-8", "replace")
            new = text.replace("Logajam/battletech-combat-lab", "BattleROM/BattleROM")
            if new != text:
                open(p, "wb").write(new.encode("utf-8"))
            if re.search(TRACES, new, re.I):
                found.append(os.path.relpath(p, to))
    if found:
        raise SystemExit(f"NOT RELEASED: these still point back to the owner: {found[:10]}")


def main(argv):
    push = "--push" in argv
    if push:
        git(ROOT, "fetch", "-q", "origin", "main")
        if git(ROOT, "rev-parse", "HEAD") != git(ROOT, "rev-parse", "origin/main") or git(ROOT, "status", "--porcelain", "--untracked-files=no"):
            raise SystemExit("NOT RELEASED: this checkout is not origin/main as it is: git checkout --detach origin/main, then release")
        if "--skip-checks" in argv:
            print("WARNING: --skip-checks: the full suite was NOT run by this release")
        elif subprocess.run([sys.executable, os.path.join(ROOT, "tests", "run_checks.py"), "--full"], cwd=ROOT).returncode:
            raise SystemExit("NOT RELEASED: the full checks failed")
    work = tempfile.mkdtemp(prefix="battlerom_")
    src = os.path.join(work, "src")
    git(work, "clone", "-q", URL, src)
    export(src)
    git(src, "add", "-A", "-f", ".")
    if git(src, "status", "--porcelain"):
        git(src, *AUTHOR, "commit", "-q", "-m", "Release")
    else:
        print("the code is unchanged since the last release")
    stamp = git(src, "rev-parse", "--short", "HEAD")
    # built from the copy, so the pages and the download carry its links and its version
    subprocess.check_call([sys.executable, os.path.join(src, "tools", "build_web_lab.py")])
    subprocess.check_call([sys.executable, os.path.join(src, "tools", "package_lab.py"), os.path.join(work, "pkg"), "--version", stamp])
    site = os.path.join(src, "web_lab")
    shutil.copy(os.path.join(work, "pkg", f"BattleROM-{stamp}.zip"), os.path.join(work, "download.zip"))
    pages = os.path.join(work, "pages")
    shutil.copytree(site, pages, ignore=shutil.ignore_patterns("*.b64.txt"))
    shutil.copy(os.path.join(work, "download.zip"), os.path.join(pages, "BattleROM-windows.zip"))
    open(os.path.join(pages, ".nojekyll"), "w").close()
    with open(os.path.join(pages, "CNAME"), "w") as f:
        f.write(DOMAIN + "\n")                  # the branch is replaced at every release, so the domain goes with it
    git(pages, "init", "-q", "-b", "gh-pages")
    git(pages, "add", "-A", "-f", ".")
    git(pages, *AUTHOR, "commit", "-q", "-m", f"BattleROM web build, {stamp}")
    if push:
        git(src, "push", "-q", URL, "HEAD:main")
        git(pages, "push", "-q", "--force", URL, "gh-pages:gh-pages")
        shutil.rmtree(work)
        print(f"released {stamp}: https://{DOMAIN}/")
    else:
        print(f"ready, nothing pushed: {work} (code in src/, site in pages/)")


if __name__ == "__main__":
    main(sys.argv[1:])
