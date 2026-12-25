"use strict";
// THE MANUAL TAB (the owner, 2026-12-19: "Put it to the left of units. 'Manual' Gives a description of the features in BattleROM, how they're supposed
// to work. Controls, and descriptions and sources for the bots (Including the last time they were updated.)"; then "Build it that way": one page of
// short sections, each a heading that opens on tap, all closed but a short overview). Native <details>, so the browser's find-in-page searches the
// closed sections too. Features and controls only: the page teaches no rules (players know the rules; the Core Rulebook is the authority).
// The bots' "last updated" dates are not typed here: the build writes manual_dates.json (tools/build_web_lab.py, tools/make_manual_dates.py) from the
// date of the last change to each bot's code, so a date cannot go stale. A page served without a build (the developer's Lab) says so.
(function () {
  const root = document.getElementById("manual"); if (!root) return;
  const P = (s) => `<p>${s}</p>`, UL = (a) => `<ul>${a.map((x) => `<li>${x}</li>`).join("")}</ul>`;
  const SECTIONS = [
    { id: "overview", title: "Overview", open: true, html: P("BattleROM plays BattleTech battles on a hex board under the Core Rulebook, in the browser. Its motto is <b>Research. Observe. Meddle.</b>")
      + UL(["<b>Research:</b> set up two or more teams, press Run, and let the computer players fight the same setup many times; the Results tab summarises how it went.",
        "<b>Observe:</b> watch a battle between computer players, one action at a time, on the tabletop.",
        "<b>Meddle:</b> take a team yourself (set its player to Human) and play against a computer player or another person online."])
      + P("Tabs, left to right: <b>Manual</b> (this page), <b>Units</b> (teams and units; the page opens here), <b>Map</b>, <b>Options</b>, <b>Results</b>. Tap a heading below to open it.") },
    { id: "units", title: "Units tab: teams, units and starting a battle", html:
      UL(["<b>Teams:</b> the strip at the top shows one team at a time; the arrows step between teams, and more teams can be added.",
        "<b>Player of a team:</b> each team has a player: Gladiator, Princess, Hydra, Caspar, BTTT, Duke (computer players, see Bots), or Human.",
        "<b>Unit Browser:</b> search by name, and filter by source library and weight class. Select units and use Add to put them in a team, or load a unit from a file. Advanced search narrows by more fields, and can show only units the engine can load.",
        "<b>Windows:</b> panels can be dragged out by their title bar into floating windows, resized at the corner, and put back by double-clicking the title.",
        "<b>The big button at the bottom:</b> press and <b>hold</b> it to start. It reads <i>Run N</i> for a batch of computer-only battles, <i>Watch</i> for one battle you only watch, and <i>Play</i> when a team is Human. The Runs box beside it sets N (a game with a person in it is one battle). Estimate plays a few test battles to guess the run time.",
        "<b>Host / Join:</b> play a network game (see Online play)."]) },
    { id: "map", title: "Map tab: boards and starting zones", html:
      UL(["<b>Boards stitched together</b> (the grid starts at one board; choose across and down, then place boards in the grid; <b>Save this grid as a map</b> keeps it at the head of the board list), or a <b>map list</b> the battles cycle through (in order or shuffled; a saved map can be one of its maps). Random map fills every place with boards of one size.",
        "Click a board to preview it; double-click to choose it. Colours in the preview show height.",
        "<b>Starting zones:</b> Core Rulebook (walk on from each team's side), switch sides each battle, fixed zones, rotate through zones, or a random zone each battle. 'Keep teams opposite' is for two teams only."]) },
    { id: "options", title: "Options tab: rules switches, bot features, run settings", html:
      UL(["<b>Game setup</b> holds the rule choices and the Run settings; <b>Bot features</b> holds the tuning switches of each computer player. A search box looks through all of it, and 'Reset all options to defaults' puts everything back.",
        "<b>Run:</b> CPU threads (0 chooses automatically and leaves room for other programs; Full power uses every core and makes the rest of the computer slow until the run is done), random seed (empty = a new one each run; the same seed repeats a run), and the turn cap (a battle that reaches it is a draw).",
        "A rule with only one working value is shown greyed out."]) },
    { id: "results", title: "Results tab: what happened", html:
      UL(["After a run it shows the summary of the battles, and statistics for every unit (how they died, what was left, kills, each weapon).",
        "<b>Results by map</b> and <b>by starting side</b> split the same battles, to show whether one map or side decides the result. <b>Strength left when it won</b> shows whether the wins were narrow or easy.",
        "<b>Copy summary</b> puts the teams, bots, map, result and seed in a few lines of text; <b>Export for a spreadsheet</b> saves one row a battle.",
        "<b>How sure is it?</b> Each win rate comes with its range: where it could plausibly lie, allowing for luck. More battles narrow it. \"Too close to call\" means the lead could be chance. The result also belongs to the bots named under <b>Played by</b>: another bot can turn it round.",
        "<b>Find battles</b> filters by winner, whether the turn cap was reached, how many turns, who won initiative on the opening turns, and conditions on single units. <b>Save listed battles</b> makes a run file of just those, and ticked battles can be replayed together on one board.",
        "Choose a battle in the list to watch it again in the Viewer, log and all; Back returns to the list.",
        "A run can be saved to a file and opened again (Menu, Files)."]) },
    { id: "play", title: "Playing and watching a battle", html:
      P("Hold the big button on the Units tab. The battle opens on the play page.")
      + UL(["<b>Your turn:</b> the page asks for each decision in turn (movement, then weapon and physical attacks, then the end-of-turn steps). Tap a unit or hex to choose it; the panels show the unit, its weapons and the numbers. Actions that cannot be undone are made by pressing and holding <b>Commit</b>.",
        "<b>Declarations play out:</b> every action, yours too, is shown one at a time. Moves hop hex by hex; an attack draws an arrow towards its target with the weapon list and to-hit numbers; area-effect weapons add an explosion. What the attacks did is shown at the end of the phase.",
        "<b>Playback bar:</b> Pause / Play, Step (one action at a time while paused), speed (0.5x to 4x), Skip, and 'Camera follows' (the camera turns to the other side's actions and returns to your view afterwards).",
        "<b>Watching:</b> a team with no units set to Human only watches. Everything plays the same way, with no questions.",
        "<b>Reports and logs:</b> the battle report lists what happened, with the dice. Saved games and the Viewer can replay a battle later."]) },
    { id: "controls", title: "Controls: desktop and phone", html:
      P("<b>Desktop (mouse and keyboard)</b>")
      + UL(["Click a unit or a hex to select it. Clicking a unit also centres the camera on it. In the attack phases, clicking the same hex again steps through the enemy units there, then a building, then the ground.",
        "Drag with the left button to pan; the wheel zooms. Keys <b>W A S D</b> pan the map.",
        "3D view: drag with the <b>right</b> button to turn and tilt, with <b>both</b> buttons to move the camera up and down.",
        "Press and hold a button about half a second (a long press) for more detail: on a unit, a weapon or a number it opens the inspector. A long press on <b>Menu</b> opens the game options.",
        "<b>Commit</b> and the Lab's start button need a press-and-hold, so a stray click does nothing.",
        "<b>Esc</b> closes the open window, menu or inspector, and otherwise undoes the last step."])
      + P("<b>Phone and tablet (touch)</b>")
      + UL(["Tap to select; drag one finger to pan.",
        "Two fingers: pinch to zoom, twist to turn, and move up or down together to tilt (3D view).",
        "A tap with two fingers resets the controls (also in Menu, Game).",
        "Press and hold for the inspector, as with a long press on the desktop; hold Commit to commit.",
        "On a narrow screen the side panels open and close from their edges, and the inspector closes with a tap outside it."]) },
    { id: "view", title: "The map: 3D tabletop, flat view, looks and overlays", html:
      UL(["<b>Menu, View</b> (play page): switch between the tabletop (3D) and the flat top-down map, and turn on colour-blind mode, range rings for the selected weapon, the line-of-sight shade, hex numbers, attack lines of the latest turn, field effects (ECM, probes, network waves) and help notes on the panels.",
        "<b>Menu, Look:</b> the play page offers several colour looks (SL-HIS dark and light, Windows 95, Modern).",
        "<b>Menu, Sound:</b> sound on or off and its volume; the game remembers the choice on this device. Movement, clicks and explosions have sounds; most are placeholders.",
        "<b>Menu, Weapons in the fire phase:</b> the weapons are shown in a ring around the target or as a list."]) },
    { id: "online", title: "Online play and watching", html:
      UL(["<b>Host / Join</b> on the Units tab: one player hosts and shares a short room code, the other joins with it. Both see the same Units tab and each fills in their own team. Both press Ready (hold) to start.",
        "<b>Watching:</b> others can join a room as watchers and follow the battle live; one who joins late is brought up to date.",
        "If the link drops, the page tries to reconnect by itself. Menu, Online has Reconnect, Download the online log and Leave. Leaving tells the other player; you can come back to the game afterwards.",
        "A saved game (Menu, Game, Save game to a file) can be opened from the Units tab by both players to continue where it stopped."]) },
    { id: "files", title: "Saving, files, custom units and accounts", html:
      UL(["<b>Menu, Files:</b> open a game file, open a run file, save a run to a file.",
        "<b>Menu, App and accounts:</b> add the page to the home screen (phones), accounts and custom units, and About (credits and licences).",
        "<b>Custom units:</b> see the next section."]) },
    { id: "custom", title: "Custom units: your own 'Mechs, Mordel.Net and MekBay", html:
      P("A custom unit is one that is not in the built-in unit library. It goes into a team like any other unit.")
      + UL(["<b>From a file:</b> in the Unit Browser press <i>From file&hellip;</i>, or open <i>Menu, App and accounts, Accounts and custom units</i> and press <i>Pick .mtf files&hellip;</i>. The files are MegaMek-style unit files (.mtf). It works on a phone too.",
        "<b>Mordel.Net:</b> in <i>Accounts and custom units</i>, paste your own Mordel.Net API key (on your Mordel.Net profile, API Key) and press Link. Your own units, private ones included, load by themselves when the page opens (at most once a day; <i>Refresh now</i> loads them at once). BattleMechs and industrial mechs are read; combat vehicles and ProtoMechs too, with Combined Arms on (Options tab). A single unit, even someone else's, can be added by its web address (or, a BattleMech, by its Mordel.Net id). Mordel.Net limits how fast units can be fetched; if it says to wait, wait.",
        "<b>MekBay:</b> in the same window, paste your MekBay user id and press Link. Your custom units and your saved Classic BattleTech forces load the same way. A force comes in with its units and pilot skills (4 and 5 when the force gives none). Alpha Strike forces are left out. Vehicles, infantry, battle armor and ProtoMechs come with Combined Arms on. Custom units are made on mekbay.com itself. If MekBay does not answer, the window says so.",
        "<b>Where they show up:</b> in the Unit Browser, the <i>Source</i> menu lists Library, All (the library and your accounts), <i>Mordel.Net: my units</i>, <i>MekBay: my custom units</i> and <i>MekBay: my saved forces</i> once the account is linked. Select units and press Add, as with the library.",
        "<b>Editing a unit:</b> a unit that is on a team opens its sheet with the values editable. The edit is temporary: it belongs to that team and is never added to the library. The editor makes sure equipment fits the critical slots; it does not check that a design is legal.",
        "<b>They travel with the game:</b> a custom or edited unit is stored inside the team, so a saved run or saved game holds it, and in an online game it is sent to the other player so both play the same unit.",
        "<b>Your keys:</b> the Mordel.Net key and the MekBay id stay in this browser only and are sent only to Mordel.Net and MekBay. <i>Forget key</i> and <i>Forget id</i> remove them. The window's 'Trust but verify' note says exactly what is stored and where; the MekBay id works like a password for your MekBay account, so treat it like one."]) },
    { id: "help", title: "Troubleshooting and reporting problems", html:
      UL(["<b>Report a problem or suggest something</b> is in the Menu on every page. It collects what the page has been doing so a problem can be understood.",
        "<b>Menu, Diagnostic log</b> saves or copies the page's log as text.",
        "<b>Troubleshooting</b> (play page Menu): Debug info (a small box of sizes, speed and camera numbers), labels on the widgets, and a performance recorder. They are off by default; turn them on only when asked."]) },
    { id: "bots", title: "The computer players (bots)", bots: true },
    { id: "credits", title: "Credits and licence", html:
      P("BattleROM is free software, GNU GPL v3 or later. Units and boards are MegaMek data (&copy; The MegaMek Team, CC BY-NC-SA 4.0, non-commercial). The Princess and Caspar bots follow MegaMek's; Duke follows MakaMek's. The About window (Menu, App and accounts) lists every credit.") },
  ];
  // the bots: what each is, where it comes from (the code's own header says so), and the build's date of the last change to its code
  const BOTS = [
    { key: "gladiator", name: "Gladiator", from: "Written for this project. The default computer player.",
      what: "Chooses where to move by scoring every spot it could end in: the damage it deals now plus how long it expects to live times the damage it then deals each turn, with armour thinness and the risk of a fall counted. Picks the weapons that deal the most expected damage within its heat limit, and takes the best physical attack. <b>Legate</b> (on by default) is its battlefield memory: it lets Gladiator know the whole enemy force, not only what it sees." },
    { key: "princess", name: "Princess", version: "MegaMek 0.51.01.14 (checked up to date against it on 2026-11-25)", from: "A translation of MegaMek's Princess bot (MegaMek Team, GPL), onto this project's engine.",
      what: "Ranks movement paths the way MegaMek does (including its heat map of where the fight is), picks targets by the utility of the whole firing plan with friends' damage counted, and chooses weapons and physical attacks as MegaMek's calculators do. Also fires distant artillery." },
    { key: "hydra", name: "Hydra", from: "Designed for this project (no outside source).",
      what: "One planner for a whole team. Every decision is scored in one currency, the price of a point of damage, and the prices come from a small forecast of how the battle will end. It asks the engine what each move or fire plan would cost and gain, and multiplies by those prices." },
    { key: "caspar", name: "Caspar", version: "MegaMek 0.51.01.14 (checked up to date against it on 2026-11-25)", from: "A translation of MegaMek's CASPAR bot (MegaMek Team, GPL), which is Princess with parts swapped.",
      what: "Princess with MegaMek's Mutual Support movement (units keep a formation and stay in range of friends), formation deployment, and facing the enemy's zone at deployment. Target choice, fire control and physical attacks are Princess's." },
    { key: "bttt", name: "BTTT", from: "Written from the study of the computer opponent of BTTT: BattleTech TableTop by Raptor007. BTTT has no licence, so nothing is copied.",
      what: "A simple baseline opponent: it walks toward the nearest enemy one step at a time, thinks one turn ahead, and has no team play. Use it as a yardstick for the others." },
    { key: "duke", name: "Duke", from: "A translation of the rule-based bot of MakaMek by Anton Makarevich (GPL-3.0), used with the author's permission; the author named it Duke.",
      what: "Scores every reachable spot against every enemy as MakaMek's bot does, then chooses targets and weapons with MakaMek's rules of thumb; it also shuts down and restarts as MakaMek's bot does. Its tuning switches are in Options, Bot features." },
  ];
  const html = SECTIONS.map((s) => {
    const body = s.bots
      ? P("Set a team's player on the Units tab. All of them play by the same rules engine; they differ only in how they decide. <b>Human</b> means a person plays the team on the play page.")
        + `<div class="man-bots">${BOTS.map((b) => `<div class="man-bot" data-bot="${b.key}"><h4>${b.name}</h4>${P(`<b>Source:</b> ${b.from}`)}${P(b.what)}${(b.version ? P(`<b>Follows:</b> ${b.version}`) : P(`<b>Last updated:</b> <span class="man-date">&hellip;</span>`))}</div>`).join("")}</div>`
        + P("The last-updated date is the date of the last change to that bot's code, taken when the site was built. Princess and Caspar are copies of MegaMek's bots, so they show the MegaMek version they follow instead (written by hand: it changes only when someone checks them against a newer MegaMek).")
      : s.html;
    return `<details class="man-sec" id="man-${s.id}"${s.open ? " open" : ""}><summary>${s.title}</summary><div class="man-body">${body}</div></details>`;
  }).join("");
  root.innerHTML = html;
  // the build's dates: {bot: "2026-12-19"}; a page without a build has no file, and says so
  fetch("manual_dates.json", { cache: "no-cache" }).then((r) => (r.ok ? r.json() : Promise.reject(r.status))).then((d) => {
    root.querySelectorAll(".man-bot").forEach((el) => { const v = d[el.dataset.bot], slot = el.querySelector(".man-date"); if (slot) slot.textContent = v ? new Date(v + "T12:00:00Z").toLocaleDateString(undefined, { year: "numeric", month: "long", day: "numeric" }) : "not recorded"; });
  }).catch(() => { root.querySelectorAll(".man-date").forEach((e) => (e.textContent = "shown in the built site")); });
})();
