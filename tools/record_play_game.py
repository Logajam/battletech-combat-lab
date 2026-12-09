"""Record a game on the REAL play page: every engine call (play_poll / play_answer / play_query) with the engine's answer, as JSON.

    python tools/record_play_game.py [OUT.json]     (default: reference_art/battlerom_ui/tabs_mockup/recording.json)

Starts the Combat Lab server (engine/target/release/combatlab; build it first), starts a game (Rakshasa MDG-1A for Red, played by the page;
Shadow Hawk SHD-2H for Blue, Gladiator; board 16x17_Grassland_1; seed 23), and drives the page with Playwright (tools/record_play_game.js)
to turn 4. The recording feeds the tabs mockup (tools/make_tabs_mockup.py): the real page replays it with no engine. Until 2026-12-08 there
was no recording of a play-page game (saved games keep set-up, seed and orders, and need the engine to replay).
Needs engine/fixtures (python tools/unpack_answer_key.py) for the two unit files.
"""
import json, os, socket, subprocess, sys, urllib.request

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ENGINE = os.path.join(REPO, "engine")


def mtf(rel):
    return open(os.path.join(ENGINE, "fixtures", "_mtf", "meks", rel), encoding="utf-8").read()


SETUP = {"teams": [{"name": "Red", "colour": "#4b8fd8", "bot": "human", "units": [{"unit": "Rakshasa MDG-1A", "mtf_text": mtf("3055U/Rakshasa MDG-1A.mtf"), "gunnery": 4, "piloting": 5}]},
                   {"name": "Blue", "colour": "#d86a4b", "bot": "gladiator", "units": [{"unit": "Shadow Hawk SHD-2H", "mtf_text": mtf("3039u/Shadow Hawk SHD-2H.mtf"), "gunnery": 4, "piloting": 5}]}],
         "board": "16x17_Grassland_1.board", "battles": 1, "seed": 23, "max_turns": 100}


def main():
    out = os.path.abspath(sys.argv[1] if len(sys.argv) > 1 else os.path.join(REPO, "reference_art", "battlerom_ui", "tabs_mockup", "recording.json"))
    s = socket.socket(); s.bind(("127.0.0.1", 0)); port = s.getsockname()[1]; s.close()
    lab = subprocess.Popen([os.path.join(ENGINE, "target", "release", "combatlab"), "--no-browser", "--port", str(port), "--web", os.path.join(ENGINE, "lab", "web")],
                           stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, env=dict(os.environ, BTSIM_ROOT=REPO))
    try:
        print(lab.stdout.readline().strip())
        req = urllib.request.Request(f"http://127.0.0.1:{port}/api/play_start", data=json.dumps({"setup": SETUP}).encode(), method="POST")
        r = json.loads(urllib.request.urlopen(req, timeout=60).read())
        root = subprocess.run(["npm", "root", "-g"], capture_output=True, text=True).stdout.strip()
        p = subprocess.run(["node", os.path.join(REPO, "tools", "record_play_game.js"), str(port), str(r["game"]), json.dumps(r["colours"]), out],
                           capture_output=True, text=True, env=dict(os.environ, NODE_PATH=root), timeout=600)
        print(p.stdout[-3000:], p.stderr[-2000:])
    finally:
        lab.kill()
    print("recording ->", out)


if __name__ == "__main__":
    main()
