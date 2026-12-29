"""Build the P38 tabs mockup: the REAL play page (engine/lab/web) with a canned engine and the P38 changes laid on top.

    python tools/make_tabs_mockup.py [OUT_DIR]        (default: build/tabs_mockup, git-ignored by build/)

The page files are copied UNCHANGED; play.html only gets two script tags added before the page's scripts: recording.js (a recorded game,
window.MOCK_RECORDING) and mock_engine.js (answers the page's engine calls from it). The P38 tabs, first built here as p38.js / p38.css, are live
code since 2026-12-09 (engine/lab/web/play_panels.js, its styles in play.html).
The sources are in reference_art/battlerom_ui/tabs_mockup/ (PRIVATE). index.html there is the host page (step and screen-size buttons around an
iframe of play.html). The recording is made by tools/record_play_game.py. Publish OUT_DIR as a claude.ai Artifact (publish_files).
"""
import json, os, shutil, sys

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
WEB = os.path.join(REPO, "engine", "lab", "web")
SRC = os.path.join(REPO, "reference_art", "battlerom_ui", "tabs_mockup")
PAGE_FILES = ["play.html", "weapon_names.js", "boardart.js", "mapview.js", "online_safe.js", "online.js", "play.js", "play_map.js", "play_fx.js", "play_panels.js", "play_questions.js", "play_playback.js", "play_sound.js",
              "play_controls.js", "play_report.js", "tt_layer.js", "perf_rec.js", "three.min.js", "tabletop.js", "mechsprites.js", "spritemap.js"]
SPRITES = ["Rakshasa.png", "Shadowhawk.png", "CREDITS.txt"]   # the two recorded units (MegaMek images, CC BY-NC-SA 4.0)
COLOURS = {"Red": "#4b8fd8", "Blue": "#d86a4b"}             # the recording's set-up colours


def main():
    out = sys.argv[1] if len(sys.argv) > 1 else os.path.join(REPO, "build", "tabs_mockup")
    os.makedirs(os.path.join(out, "sprites"), exist_ok=True)
    for f in PAGE_FILES:
        shutil.copy(os.path.join(WEB, f), os.path.join(out, f))
    for f in SPRITES:
        p = os.path.join(WEB, "sprites", f)
        if os.path.exists(p):
            shutil.copy(p, os.path.join(out, "sprites", f))
    for f in ["mock_engine.js", "index.html"]:
        shutil.copy(os.path.join(SRC, f), os.path.join(out, f))
    rec = json.load(open(os.path.join(SRC, "recording.json"), encoding="utf-8"))
    with open(os.path.join(out, "recording.js"), "w", encoding="utf-8") as fh:
        fh.write("// a recorded game (tools/record_play_game.py): every engine call the play page made, with the engine's answer\n")
        fh.write("window.MOCK_COLOURS = " + json.dumps(COLOURS) + ";\nwindow.MOCK_RECORDING = " + json.dumps(rec, separators=(",", ":")) + ";\n")
    html = open(os.path.join(WEB, "play.html"), encoding="utf-8").read()
    first, last = '<script src="boardart.js"></script>', '<script src="tt_layer.js"></script>'
    assert first in html and last in html, "play.html's script list changed: update make_tabs_mockup.py"
    html = html.replace(first, '<script src="recording.js"></script>\n<script src="mock_engine.js"></script>\n' + first)
    open(os.path.join(out, "play.html"), "w", encoding="utf-8").write(html)
    print("tabs mockup ->", out)


if __name__ == "__main__":
    main()
