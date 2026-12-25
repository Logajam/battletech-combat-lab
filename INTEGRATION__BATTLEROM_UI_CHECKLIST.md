# BattleROM front page: the feature checklist (2026-12-02)

**Open items moved 2026-12-03 to `INTEGRATION__BACKLOG.md` (the one list); this file is now a record.**

The owner's worry (2026-12-02): "you'll just copy and paste the current mock up, which would break some of the very functional wiring in the
current model. The Mockup is only a guide." This file is the guard. It lists what the current Lab page does, WHY (the owner's words where the
code or the notes keep them), where the wiring lives, what the new layout does with it, and which check covers it. Nothing on it is dropped
without the owner's word. The preview (artifact "BattleROM Preview") is the real Lab code with canned answers; the real work is EDITS to
`engine/lab/web/*` and `tools/build_web_lab.py`-built pages, never a rewrite from the mockup.

## Rules for the build

1. Keep element ids and function names unless a row below says "moves" or "ends". The pages, `lab_online.js`, `custom_units.js` and the
   five website checks find things by id.
2. Change one area at a time, then run the checks for it (`python tests/run_checks.py`; the website checks need
   `rustup target add wasm32-unknown-unknown`). A page that passes by skipping is not a pass: read the NOTE lines.
3. The old behaviour of every row marked KEEP stays exactly as it is. The look (CSS) may change freely; wiring may not.
4. A feature that has no home in the new layout gets the owner's call before it goes (Section "Open calls").
5. Every long-press and hold uses `onLongPress` / `HOLD_MS` (650 ms), the Viewer's number. The tap-vs-hold cue is the tint plus a one-time hint.

## A. Units page (setup)

| Feature | Why | Wiring (ids, functions) | New layout | Status | Covered by |
|---|---|---|---|---|---|
| Teams: name, colour, bot, "Configure team" (bot settings) | each team can use a different bot and settings | `teamPanel`, `tname-i`, `tcol-i`, `tbot-i`, `tcfg-i`, `openTeamConfig` | same panel, one team at a time (chips and arrows) or all side by side when wide | KEEP | check_web_ui (partly) |
| Number of teams | any number (the owner: "any number of teams") | `setTeamCount`, `#team-count` (now hidden), chips "+" | Add team = the "+" chip or the arrow at the last team; Remove team button (new) | CHANGED | none yet: add |
| An empty bot team is left out; an empty human team stays (observer) | The owner 2026-12-02 | `liveTeams`, `setup()`, `commitMode` | as described | NEW (UI half). The engine still refuses an empty human team ("team X has no units"): observer seats are engine work | none: add |
| Unit rows: tons, BV (with C3 bonus), gunnery, piloting | BV by skill is the balance measure | `unitBv`, `c3Increase`, `g-i-j`, `p-i-j` | table kept; Tons and the class icon are hidden on a phone (width) | KEEP | check_web_ui |
| Unit details and editing (pilot, ammo, equipment sheet) | The owner 2026-11-15 "unit sheet and editor" | `openUnitConfig` (gear button), `openSheet` (eye), `showCritMap` | gear button stays; press and hold a row opens the same dialog | KEEP, ADDED the hold | check_web_ui (eye) |
| Add units: filter by name and class, sort, advanced search (Mekbay-style), saved searches | the unit list is 3,900 long | `drawBrowser`, `buildAdvanced`, `adv`, `passes`, `ub-name`, `ub-class`, `ub-adv-btn` | the old Unit Browser as a top sheet (the "picker"); the force list stays visible under it | MOVED, wiring kept | check_web_ui |
| Add several at once, "Add to" team | speed | `ub-add`, `ub-addto`, `lab.picked`, `drawAddTo` | "Add to" is hidden (the chip choice and the sheet title name the team); the select stays in the DOM | MOVED | check_web_ui |
| Drag a unit onto a team; drop a .mtf file on a team | The owner 2026-11-14 | dragover / drop in `teamPanel` | still works on a wide screen; no longer the main way (the owner: "we lose the drag and drop, but oh well") | KEPT (free) | none |
| From file (.mtf) | custom units, phones too | `ub-file`, `addFiles`, `customFromText` | in the picker | KEEP | check_web_custom |
| Custom units: Mordel.Net, MekBay units and saved forces, files | The owner 2026-12-01 "Phones need custom mechs" | `custom_units.js`, `#cu-open` and the `custom` dialog | the button is in the Menu ("Accounts and custom units"); the dialog is unchanged (its long layout needs a phone pass) | MOVED | check_web_custom |
| Starting-zone mini grid per team ("Start: NW N NE ...") | The owner 2026-11-15 | `zoneGrid(ti, true)`, `paintZoneGrids` | still in each team panel (cluttered on a phone: a design question) | KEEP, restyle later | check_web_ui (indirect) |
| Settings are remembered between visits | a returning player expects it | `save()`, `restore()`, localStorage `STORE` | untouched | KEEP | check_web_ui |
| Windows: float, resize, dock, "Reset layout", column grips, browser size | The owner 2026-11-15/17/21 | `applyFloat`, `wireWindow`, `dockSize`, `dockWidth`, `deskColumns`, `wireColumnGrips`, `lockBrowserList`, `wireBrowserList`... | ENDS (the owner: "we'll drop the windows"). The functions are dead code now: delete them in one cleanup step; column-width memory for tables (`colResize`, `lab.layout.cols`) stays | ENDS | `grip-left` in check_web_ui must be removed |

## B. Map and deployment (the Map tab)

| Feature | Why | Wiring | New layout | Status | Covered by |
|---|---|---|---|---|---|
| One board / boards stitched / map list | The owner's map plans; stitched maps are 4x4 splices | `map-one`, `map-stitch`, `map-playlist`, `lab.map`, `boardOfSetup` | unchanged | KEEP | check_web_ui, check_web_lab |
| Click previews a board, double-click chooses it | The owner 2026-11-17: "sometimes I want to see the preview of a map" | `drawBoards`, `lab.peek` | unchanged | KEEP | check_web_ui |
| Random map; search; size filter | | `board-random`, `board-search`, `board-size` | unchanged | KEEP | |
| Preview of the whole map | | `map-preview`, `paintMap`, `drawPreview` | on a phone the preview is a sheet opened by "Preview map" (`map-peek`) | CHANGED | none: add |
| Deployment: rulebook / fixed / rotating / random zones, keep teams opposite; the highlighted entry boxes match the real deployment area | The owner 2026-11-17 | `zone-mode`, `zone-opposite`, `drawZones`, `zonesProblem`, `entryHexes` | unchanged | KEEP | check_web_lab (zones) |
| The page says when the map is not ready and blocks the start | no silent bad runs | `mapCheck`, `zonesProblem`, `#where`, `#run-error` | the info area above the action bar | KEEP | |

## C. Options tab

| Feature | Why | Wiring | Status |
|---|---|---|---|
| Game setup and Bot features sub-tabs, folders, search across all, reset all | every rule switch is an option (CLAUDE.md "Optional rules") | `loadOptions`, `drawOptions`, `filterOptions`, `opt-search`, `opt-reset-all`, `options.json` | KEEP, unchanged |
| Run folder: CPU threads (0 = automatic, leaves a quarter of the cores free), Full power, seed (empty = fresh), turn cap (100) | The owner 2026-11-17: another program crashed when a run took every cycle; 2026-11-14 fresh seed: "starter seed + time is a more random plan" | `threads`, `full-power`, `seed`, `max-turns` | KEEP. These ids are in the Options page, not the action bar |

## D. Starting something (the action bar and the info area)

| Feature | Why | Wiring | New layout | Status |
|---|---|---|---|---|
| Run N battles | the Monte Carlo | `runBatch`, `run`, `progress`, `lab.poll` | the central button reads "Run N"; press and hold | CHANGED: `#run-btn` ends. check_web_ui clicks it: change the check to press and hold |
| Play (a person plays a team) | BattleROM | `playGame`: `play_check`, localStorage `bm_play_setup`, opens `play.html` in a new tab | the same button reads "Play" when any team's bot is Human, "Watch" when the human team has no units | CHANGED: `#play-btn` ends. check_web_play starts the game "the way the Lab page starts it": keep that hand-off exactly |
| Runs counter | The owner 2026-12-02: greys out and shows 1 with a human | `battles`, `runs-btn`, `drawCommit` | in the action bar; the number box floats | NEW wiring over the old `battles` field |
| Estimate | The owner's runtime estimate | `estimate`, `#estimate` | action bar button; text in the info area | KEEP |
| Progress bar, ETA, "Cancel run" (twice: by the bar and in the status line) | The owner 2026-11-17 and 11-20 | `bar`, `progress-text`, `cancel-btn`, `cancel-btn-2` | Results tab keeps the bar; the status line keeps the second cancel | KEEP |
| Resume game; Open game file; Open run file; Save run | P15: a game survives the page closing; run files carry bug reports | `resume-btn`, `open-game-btn`, `open-run`, `save-run`, `refreshResume`, `resumeGame`, `bm_save` | in the Menu; ids kept. Open call: should a saved game open by itself on arrival? | MOVED |
| Host / Join, Ready | online play (P6) | `lab_online.js`: `online-btn`, `ready-btn` (new), `online-leave`, `online-status`, `user-name` | Host/Join becomes "Lobby" once connected; Ready is the spare slot | CHANGED: check_web_online presses `#online-btn` for Ready: change the check |

## E. Results tab and the Viewer

| Feature | Why | Wiring | Status |
|---|---|---|---|
| Win bar, statistics per team, "All battles" | | `drawResults`, `winbar`, `stats` | KEEP |
| Find battles (winner, turn cap, turn range, per-unit conditions) | The owner's analysis loop | `drawFilterForm`, `readFilter`, `f-*` | KEEP |
| Click a unit's "How it ended" row to filter to those battles | The owner 2026-11-17 | `filterByCause`, `unit-stats` | KEEP, check_web_ui item 5 |
| Unit statistics folders, critical-slot survival diagram | The owner 2026-11-20 | `loadUnitStats`, `showCritMap` | KEEP |
| Crashed battles list, "Suggestion / bug report" that flashes on a crash | a crash is data: seeds go with the report | `drawCrashes`, `reportFlag`, `openReport` | KEEP (the button is in the Menu: the flash must move to the Menu button) |
| Battle list: choose a battle to watch | | `openReplay` | CHANGED: opens the Viewer layer (`#page-replay`, Back button). Today it still shows the old replay page in a frame; sending run battles to `play.html`'s viewer needs a check that it can show a bot against bot record (open) |
| Replay by seed | | `replay-seed`, `replay-sim`, `replay-seed-btn` | KEEP (hidden on a narrow phone for now) |
| "Get Results" after a played game; Watch replay of a played game | The owner 2026-11-22 (B21), 2026-11-27 | `openPlayedGame`, `openStoredReplay`, `bm_play_result`, `bm_replay`, `play.html?replay=1` | KEEP: these hand-offs use `show("results")` and `show("replay")` |

## F. Online lobby (lab_online.js)

| Feature | Why | Notes | Status |
|---|---|---|---|
| Two browsers trade setup, press Ready, share a seed made from both players' commit-reveal, play ONE battle | The owner 2026-12-01 | the check plays two pages end to end | KEEP the protocol untouched |
| The other player's team is locked; the guest cannot change the Map and Options pages; team count is fixed at 2 | fairness | `applyLocks` finds `wt-i` panels (kept) and `#team-count`'s `fieldset` (GONE: that lock no longer works) | **REGRESSION TO FIX:** disable the chips' "+", Remove team and the arrow-plus while online; show the player's own team when the lobby opens |
| Reconnect; invite link `?join=CODE` | The owner's first real test (PC and phone) | `reconnect`, the invite code in the URL | KEEP |

## G. Housekeeping

| Feature | Why | Status |
|---|---|---|
| About: credits and licences (MegaMek data, CC BY-NC-SA; GPL v3) | a legal requirement of the licences (CLAUDE.md "Licence") | KEEP, must stay one tap from the Menu |
| Alpha notice | The owner 2026-11-14: "the program should probably be considered as Alpha status" | KEEP, now one line with Hide; the "ALPHA" tag stays in the title bar |
| Demo mode (`window.LAB_DEMO`, `tools/make_lab_demo.py`) | how the owner looks at the pages without the program | KEEP, it is how the preview is made |
| Reload when the window crosses 900 px (`narrow()` in `start()`) | it existed for the floating windows | **CAN GO**: the layout is CSS now, and the reload would drop an online lobby when a phone turns. Remove it |
| Phone safe areas, 44 px tap targets, no page-level scroll bug | The owner 2026-12-02: could not scroll to the teams or the login fields on a phone | KEEP and test on a real phone |

## Open calls for the owner

1. Should a saved game open by itself when the site is reopened (now it is a Menu item, "Resume game")?
2. Observer seats (an empty human team) are engine work: schedule it, or keep "Watch" as a label only until then?
3. The Viewer: confirm that `play.html`'s viewer shows a bot-against-bot battle before Results is wired to it (a check, not a decision).
4. The Accounts / custom units dialog and the Options and Results pages need their own phone pass after the front page lands.

## Build order (each step ends with its checks green and a commit)

1. Shell and look: title bar, menu, tabs, fixed action bar (done in the preview; re-do with the checklist above, then fix the checks).
2. Units: chips, arrows, Remove team, picker sheet, hold cue; fix the online lock regression; remove the dead window code and the 900 px reload.
3. Map preview sheet and the Options page re-colour.
4. Results opens the Viewer.
5. Accounts dialog phone pass; then the long-press demo and the rest of the wishlist.

## Status after the build (2026-12-02)

The owner's answers to the open calls: (1) an abandoned game comes back automatically (built: first page of a visit, once per tab session);
(2) observer seats: the label only, for now; (3) the Viewer must open Results battles in REC mode with the turn and phase sliders open
(it already does: `play.html?replay=1` opens with the log open; the Viewer layer wraps it); (4) the Accounts, Options and Results phone
passes come after. The regression and leftovers listed above are fixed: the online team lock, the 900 px reload, the dead window code.
Checks updated: check_web_ui (new chips, Remove team, picker, hold, auto-resume, Viewer checks), check_web_online (Ready from the spare slot,
the lock), check_web_custom (through the Menu).

## Status after the second build (2026-12-02)

Built from the owner's nit list: the title bar lockup, Preview map in the spare slot, the picker above its team at the team's width, the welcome-back
card, the eliminated-team notice, two account sections that both load at start-up, the Source choice in the picker, add-one Mordel unit, and the
online Return to game. Checklist rows that changed: A (the Accounts rows: the dialog is now the two sections; the picker lists the linked units),
D (Host / Join, Ready, Return to game; the spare slot is contextual), F (online: the lock and the return). Still open: observer seats (engine),
"Trust but verify", the paranoia check, phone passes for Options and Results, the real logo, the "Combat Lab" and "Meddle" clean-up.
