"""
tools/make_manual_dates.py - the "last updated" date of each computer player, for the Manual tab (engine/lab/web/manual.js).

    python tools/make_manual_dates.py            # prints the dates

The date is the day of the last git commit that touched the bot's own code (UTC date of the commit), so it cannot go stale: tools/build_web_lab.py
writes the result into the site as manual_dates.json on every build. A checkout with no history gives the one commit's date; no git gives nothing
(the page then says "not recorded"). A bot's files are listed in BOT_FILES: add a new bot's code here when one is added.
"""
import json, os, subprocess, sys

SRC = "engine/core/src/"
BOT_FILES = {
    "gladiator": ["gladiator.rs", "gladiator_bots.rs", "legate.rs"],
    "princess": ["princess.rs", "princess_modern.rs", "princess_fire.rs", "princess_geometry.rs", "princess_memory.rs", "princess_deploy.rs", "princess_artillery.rs"],
    "hydra": ["hydra.rs"],
    "caspar": ["caspar.rs"],
    "bttt": ["bttt.rs"],
    "duke": ["duke.rs"],
}


def dates(root):
    out = {}
    for bot, files in BOT_FILES.items():
        paths = [SRC + f for f in files if os.path.exists(os.path.join(root, SRC + f))]
        try:
            d = subprocess.check_output(["git", "log", "-1", "--format=%cs", "--"] + paths, cwd=root, text=True, stderr=subprocess.DEVNULL).strip()
        except Exception:
            d = ""
        if d:
            out[bot] = d
    return out


if __name__ == "__main__":
    print(json.dumps(dates(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))), indent=1))
