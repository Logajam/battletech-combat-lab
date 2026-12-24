# The backlog: every open bug, wish, idea and rules check in one place

Started 2026-12-03 (Daniel: "Merge then purge. Lets consolidate the lists to a specific location in the project. Then go
through the lists and purge any task that has already been completed.").

**This file is THE list.** Every to-do, bug, wish, idea, rules check and review item lives here and nowhere else.
- A new item goes into the section that fits (Bugs, Wishes, Rules, Bots, Research, Parked), under its area.
- Items keep their old labels (P20, H3, C7, CL18...): code comments, the Change Record and `INTEGRATION__HISTORY.md` cite them.
  A new item takes the next free number of its letter (the next P is P43).
- A finished item LEAVES this file: write it up in `INTEGRATION__CHANGE_RECORD.md` (marked REVIEW PENDING) and add a line to
  the REVIEW QUEUE at the end of this file. Nothing marked DONE / FIXED / BUILT stays in the lists.
- Long design records stay in their own files (pointed to from the item): `INTEGRATION__TASK_SPECS.md` (T write-ups),
  `INTEGRATION__UI_DECISION_HOMES.md`, `INTEGRATION__ORDER_FORMAT.md`, `INTEGRATION__TIMELINE_SYNC.md`, `INTEGRATION__HYDRA.md`,
  `INTEGRATION__MEGAMEK_BRIDGE.md`. Those files are records; their open items are copied here.
- Daniel's own words for a list are kept where they were written: `INTEGRATION__UI_FLAWS_2026-11-29.md` (P18),
  `INTEGRATION__PLAYER_DECISIONS.md` Section 24 (the 2026-11-22 BattleROM list), `INTEGRATION__HISTORY.md` (the old
  "Pick up here" list).
- The merge and purge of 2026-12-03 is in the Change Record ("THE BACKLOG IN ONE FILE"); the lists as they were before it are in
  git history (main at `df62a86`).

Contents: 0. NEXT (the soon list and plan). 1. Bugs. 2. Wishes and features (play page; website, online and sharing; engine rules; Lab and tools; art).
3. Rules checks and readings Daniel may overrule. 4. Bots. 5. Research. 6. Parked or waiting on Daniel. 7. REVIEW QUEUE.

---

## 0a. RELEASE PLAN for 2026-12-25 (Daniel, 2026-12-14)

The dated plan to the public release (batches, days, budgets, freeze on 12/22) is `INTEGRATION__RELEASE_PLAN_2026-12-25.md`.
Its items are worked from that file; finished items go to the Change Record as usual.

---

## 0. NEXT: the "soon" list and its build plan (2026-12-12, waiting on Daniel)

Daniel sorted the gripe list into tiers on 2026-12-12 and answered the 41 "soon" items line by line. Every item was checked
against main at `95e42dd`. The full record (answers, revised list with KEEP / DROP / MERGED / NEW statuses, the plan, the open
calls) is `INTEGRATION__SOON_PLAN_2026-12-12.md`. Daniel answered calls A-G and gave the go-ahead on 2026-12-12 (its Part 5); building goes batch by batch.
- **New from Daniel's reply:** ammo bin choice holds until empty or changed (fix: an emptied picked bin still sets the round,
  `fire_modes.rs` ~891; add a turn-to-turn keeper test); keep the crashing step and its error in the saved game (today
  `play.js` 194-197 removes it); faint moved-path lines for units that already moved, brighter when selected; Debug info
  overlay adds FPS, renderer, WebGL version and effect counts (his ECM "solid blue wall" report on a laptop).
- **Dropped in that review (purge their lines here when next touched):** B8a blind fire (the player switches rounds), AMS
  heat line (parked), superheavy split items (illegal design only), REC-d timeline reload, REC-e replay size, RECON-3 automatic
  reconnect test (exists), P17b Mordel.Net terms, P38f open questions (guesses stand), deployment open calls, DR 14 Esc, C7h
  TMM on the unit strip. Moved: B8b to Bots, P36 MegaMek comparison and S3-9 equipment reading to Research.
- **Batches:** 1 quick fixes (no rules calls); 2 firing choices; 3 movement and physical; 4 unit setup; 5 saves, online and
  the paranoia check. Order, sizes and dependencies are in the plan file, Part 3.
- **Open calls for Daniel (plan file, Part 4):** A aimed location per target or per weapon; B TC switch greying; C shield as a
  mode or a pop-up; D which weapon choice a charge needs; E C3 setup in game; F command console now or with tripod crews;
  G secret declarations per phase or per initiative step, local games too or online only.

---

## 1. Bugs (it does something wrong now)

- **A bot sometimes judges a shot by an out-of-date to-hit number (found 2026-12-23; `main` before the sideslip rolls has it too; the owner, same day: write it down, do not fix it yet).** WHAT HAPPENS: while it chooses weapons a bot keeps what each weapon is worth, and now and then a kept answer no longer fits (a target number of 6 kept where 7 is right), so it may
  fire a poorer weapon or hold a better one. The shot itself is always rolled at the right number. WHERE: `engine/core/src/fire_modes.rs`, the kept prices of a `new_shared` planner: `ordinary_price` ("kept price went stale") and `quoted` ("a kept quote went stale"). HOW TO SEE IT: `BTSIM_CHECK_CACHES=1 btsim`, four VTOLs, WiGEs or hovercraft a side, or two of them
  with two 'Mechs, Hydra against BTTT or Gladiator: about one battle in 300 stops on one of those two checks. CAUSE, as far as known: the prices are kept by weapon, distance and target number alone, so something else that the price reads changes while the planner lives. Not traced to what. It came with the price-each-shot-once speedup (11fa8c34). Only battles with vehicles were run, so
  whether 'Mechs alone meet it is not known.
- **A bot may back up and still charge at running speed (found 2026-12-23 while fixing the sideslip rolls; the owner, same day: write it down, do not fix it yet).** THE RULE: backing up is Walking (a vehicle's Cruise) movement only, and a unit that runs may not back up in that turn (Core p.46; a charge may follow a walk with steps back in it, p.78, if the whole move is a walk). WHAT HAPPENS:
  the bot picks a charge whose run-up backs up and whose whole cost is more than its walking MP, so it is a "Run" with steps back in it. SEEN: a Saladin hovercraft under Hydra backed up for 8 MP and paid a ninth for the step into the target's hex; Cruise is 8. WHERE: `engine/core/src/move_attacks.rs`, `MoverIndex::new`, "CHARGING AFTER A BACKWARD STEP". CAUSE: it adds every stop that a
  WALK with steps back reaches (walking MP are checked up to the stop), and `charge_states` then pays for the last step out of the running MP. Every bot that takes its charges from there, 'Mechs and vehicles. HOW TO SEE IT: a charge pick in mode "Run" whose route (`ranged_combat::path_to`) has a "backward" step. THE FIX: keep such a stop only where the walking MP pay for the last
  step too; it changes which charges the bots see, so measure it.
- **Atlas HD model: thumb meets the knee ring at the last degree of the elbow (82)** (found 2026-12-23 by `lowpoly_articulate.py`, which used to stop at 75). Art only. The Commando and Catapult HD models have older clips too (run the tool).
- THE MEGAMEK BRIDGE DOES NOT KNOW THE MP LEFT AFTER A MINE (found 2026-12-23, `btsim --bridge-parity`; 'Mechs too, on `main`): a unit that a mine stopped is asked for a new move with the MP it has left, and the snapshot (`bridge.rs` `state_json`) does not carry that number, so the bot in the bridge plans with the whole turn's MP. The bridge is parked.
- **An unconscious MechWarrior fires (found 2026-12-23 while building QuadVees; on `main` too).** Core p.117: a 'Mech whose crew is unconscious cannot move, fire or act. It does not move, but it still declares weapon attacks:
  `attack_resolution::prepare_declaration` asks about a shutdown and not about the crew. The fix is in and works in every battle with a vehicle, infantry, ProtoMech or QuadVee; for battles of 'Mechs alone it is held back, because it changes 20 of the 72
  reference battles. THE OWNER'S CALL: lift the condition and re-make the reference list (`check_rust_reference.py --update`).
- **Hydra charges the wrong 'Mech in team battles (found 2026-12-22 while building infantry; on `main` too).** Hydra weighs a charge or a death from
  above on every enemy and picks one, but `orchestrator::do_move` declares the attack on the target the bot was HANDED (`other`), so it often goes
  against somebody out of reach and is lost. In 30 'Mech battles of three on three: 29 of 48 such attacks. Fixed on the unit-types branch for battles
  with a unit that is no 'Mech (`Pick::on`); 'Mech-only battles keep the bug there because that branch promised not to change them. To fix: drop
  the `mechs_only` test in `do_move`, then `check_rust_reference.py --update`. Hydra's battle records so far were played with it.
- **Homing: the game goes back to the unit that just fired (Daniel, 2026-12-07; wording corrected 2026-12-09):** once a unit commits its fire plan, it is done for the phase. The bug: after a unit assigned and committed an attack with homing artillery and then picked the round's target from the list of TAG-designated targets, the game went BACK to that same unit (as if it were owed a second attack phase) instead of moving on. Not reproduced; needs his saved game from that moment (Menu > Save). Look at the re-posted declaration / further-target question after the homing answer (`play_session.rs`, `attack_resolution.rs` ~1900-1990 `ranged_acted` / `resolve_homing`, `hex_attack.rs` `fire_with`, the page's `homing` handler).
- **TN breakdowns, what is left (Daniel, 2026-12-07; the rest built 2026-12-10, P39e):** a PSR from a caller that has not named its items (rare terrain cases) shows one "modifiers for this roll" line; the Hex tab / unit card TN boxes show only the number.
- **Homing blind fire (Daniel, 2026-12-06):** when the hex has no line of sight and no spotter, the weapon grid still starts on the STANDARD round (refused with a reason); consider starting on homing there. Bots still never use hex homing (they keep the unit shortcut).
- **Arrow IV ammunition choice disappeared on the launcher's next turn (Daniel, 2026-12-06):** NOT reproduced (a Viking with 2 standard + 2 homing bins lists every round and bin at a hex); needs his saved game (Menu > Save game to a file).

**Play page**
- REC LAYER (2026-11-27, re-checked 2026-12-02 and 2026-12-12; the panels at a past step fixed 2026-12-12, CR-BETA): entering or
  leaving a candidate timeline (Modify here, Live) reloads the page (`tt_layer.js` `location.href`); the replay record travels in localStorage
  (`bm_replay`, `bm_play_result`): a very long battle may not fit (about 5 MB); IndexedDB would lift the limit.

**Online play** (Daniel, 2026-12-01, first real test, PC host + phone)
- DRIFT: the two games drifted apart in short order. Claude's fix (one line for a person's queries, only accepted queries
  sent, a fingerprint per question) is built but NOT confirmed by Daniel. If it recurs, the saved game file and what he did
  just before are the evidence.
- RECONNECT, what is left: an automatic test of the manual path (Menu, Reconnect on both sides, resend, the game goes on).
  (The lobby "waiting for your Ready" notice and resuming from the shared event record are built.)

**Known gaps from the switch prune** (Daniel, 2026-12-03)
- AMS FOR A PERSON: the on / off switch for a person is built; the heat line is not. A person's AMS still follows the bots'
  heat rule (it holds fire when engaging would leave the 'Mech's projected end-of-turn heat above max(its max heat, 13);
  `ams::AMS_HEAT_LIMIT`), with no control for the line ("that would be a pain in the butt to do correctly", Daniel).
- DEPLOYMENT, what is left: placed v walk-on is settled (2026-12-10). Open: the depth (`DEPLOYMENT_DEPTH`, Daniel's), the
  stuck-terrain depth (`DEPLOYMENT_STUCK_DEPTH`, a work-around that could be built in), and the home edge the
  deployment-roll loser picks (`HOME_EDGE_CHOICE`: the player's choice in the book, so a bot decision, but the edge-bias
  benchmarks set it).
- DOMINO DODGE FOR A PERSON: Core p.114 lets the controlling player step aside after a passed domino PSR. The bots never
  do (as MegaMek's); offering it to a person needs a hazard warning on the play page first. `DOMINO_DODGE` stays a visible
  option (off) until then.

**Engine and bots**
- DRAWN ROUTES, what is left (2026-12-13; stand-up moves and charges now take waypoints, CR-SOON4): a jump still takes the shortest path (Daniel: "for now"); a jump's choice among its equally short paths is not built.
- SPLIT ITEMS IN A SHARED LOCATION (Daniel, 2026-10-21; cleanup sweep): `mtf_parser.rs` `join_split_items` joins an item's
  parts by name and slot count; two of the same item both putting slots in one location (two Thumpers in the centre torso of
  a superheavy) run together, so both stay short (a WARNING, not a silent mix-up). The Uni ATAE-70 is an illegal design.
- CRASHED BATTLE REPLAY (E7 (b)): a crashed battle is listed in "Crashed battles" with its seed and message, but its replay
  does not play up to the crash (needs a history that survives the panic).

---

## 2. Wishes and features

- RANDOM MAP (Daniel, 2026-12-10, back burner "if its more work than its worth"): a 16x17 "Random map" entry in the map list that rolls a new map for every battle of a bot-on-bot run, or hides the map from a human player. His faster idea: set up a 2x2 grid of maps and assign Random to each place, for results from many environments. Today's "Random map" button fills the stitched grid ONCE. Needs per-battle generation from the battle's seed and the map recorded in the results.

### 2a-refine. "We have the basics but need to refine it" (Daniel, 2026-12-13)

- **Targeting computer: one aimed-shot button per weapon.** Each weapon that can make an aimed shot with the computer needs its own aimed-shot mode button in the Weapons tab (today there is one Targeting computer row that sets aim for all of them).
- **Aimed-shot button needs a Cancel.** Pressing it opens the location list, and there is no way to close it again. Add a cancel button.
- **Shield in the Movement phase (call D).** The shield question is asked only in the Weapon Attack and Physical Attack phases. A charge counts a shield only if it was raised in the Movement phase when the charge was declared (and it stays up through the ranged phase): ask there, and make "Automatic" back off when a declared action prevents it.

### 2a. Play page (BattleROM)
- **Attack lines and a flyer's height** (found 2026-12-23, CR-FLYERS-SEEN): in 3D the attack lines and arrows start and end at the hex under a VTOL, not at the VTOL up on its stand (`at(hex, unitHeight())` in `play_map.js`, `play_playback.js`, `play_questions.js`).

- P42. CONTEXT BUTTON 2 DOES A JOB (the owner, 2026-12-22: "Using 2 to open the inspector seems a waste"; Back up there: "Sure.  And maybe a short cut to the weapons tab during the firing phase.").
  After the 2026-12-25 release; not started. Today it is the three dots (`moreHtml`, `play_panels.js`), which open the inspector on the phase's tab.
  - Movement Phase: "Back up", the same switch as the Hex tab's (`data-act="opt" data-k="back"`), lit while on, grey when the unit cannot.
  - Weapon Attack Phase: "Weapons", opening the Weapons tab, as the dots already do. Physical Attack and End Phases: the dots, unchanged.
  - Press and hold opens the inspector on the phase's tab in every phase. Check both words fit the 390 px phone bar (Next target is 46 px wide, two lines); `tests/check_web_spot.py` finds the button by `data-act="more"`.
  - Later, a new unit type's rare action takes the button first (`INTEGRATION__UNIT_TYPES_PLAN.md` Section 9e).
- P35. GROUP 2 CONTROLS (from P33 (b); Daniel's design, 2026-12-08). Checked against the code 2026-12-19 (the owner: "Some of these were built I think"):
  BUILT: (a) prop arm (no question, the other arm greys out); (b) pick up a club (`sw-club` button in the Hex tab, the engine obeys it: `clubs::maybe_pick_up`);
  (c) vibroblade, retractable blade and shield modes (Weapons tab list; spikes need none: a person's spikes always count in a charge); (d) tied ammo bins
  (`pick_bin`, the `bin_tie` question); (e) command console ("Pilot (command console)" in the Weapons tab, `console_pilot`).
  STILL OPEN: (f) STARTING STATES (S4, pp.103, 180, 185, 188): the other per-unit starting settings (a charged bombast start is only the global
  `STUB_BOMBAST_START` knob) and an entry in the setup's "configure unit" option. Rules from the library, pages cited.
- P36. GROUP 1: THE DEFENDER'S MID-PHASE CHOICES (from P33 (a); Daniel, 2026-12-08: "Fairly sure megamek already has stubs that pick.
  we'll use their system (Still.)"). No question to the other player: each is decided the way MegaMek decides it, from MegaMek's
  source (cite "MegaMek" in the code). LOS exactly on a hex border R12 (Core pp.56, 73); failed-DFA displacement P10 (pp.80-81); the
  domino step H7 (p.114); which attacks AMS takes R22 (p.206). The engine already decides each one (2026-12-12 audit: `los.rs`,
  `dfa.rs`, `domino.rs`, `ams.rs`); left: check each against MegaMek's source and record where ours matches.
- P37. GROUP 3: CHOICES NOT MODELLED YET (from P33 (c); Daniel's design, 2026-12-08). Checked 2026-12-19:
  - (a) AIMED SHOTS WITH A TARGETING COMPUTER, per weapon (R10, pp.70, 200). The owner calls it built; NOT closed: the Weapons tab still has ONE targeting
    computer switch for every weapon (`play_panels.js`, and the open wish "Targeting computer: one aimed-shot button per weapon" in 2a-refine).
  - (c) CHARGE (P5, p.78): BUILT as the owner wants it, automatic (2026-12-19: "That's supposed to be auto"): `charge::declare` calls the charge off when its number is
    13+ and a person's spikes always count. Nothing left.
  - (d) RETRACTABLE BLADE: BUILT as a mode setting (the "Retractable blade" row in the Weapons tab, `blade_extend`, kept retracted = no blade critical check and
    no blade roll), set any time before the punch is committed. Nothing left.
- P39. NOTES ON THE PLAY PAGE: HELP TOGGLE + EDITING PASS (Daniel, 2026-12-09: "Most of them need to be hidden behind a help text toggle before
  Help text pass done 2026-12-12 (CR-HELP, Daniel's three rules: no page numbers, no rule "why", only how-to). Open: battle log lines still
  cite pages (Daniel's call whether they go too); F2 (tone) and F8 (drop the Bot features tab?) are still his.
  In since 2026-12-12 (CR-BETA): the play page's Menu > View > "Help notes" switch (off by default; class `hlp`) and a first wording pass on items 2, 3, 5-8, 12-16, 18, 28, 29 and two tooltips. LEFT: Daniel's editing pass on every line; the front page has no help switch yet (F1, F3, F5, F7, F9-F11 still show); F2 (tone) and F8 (the Bot features tab holds only that notice: drop the tab?) are his calls; F1's DEV sentence is gone.
  release. They'll also need an editing pass. Many of them read as reminders to yourself why a thing is the way it is."). The notes of the six
  P38 tabs (mockup + today's page), each marked: KEEP (game information, stays visible), HELP (behind the toggle), DEV (a note to ourselves:
  delete), MOCK (mockup only). The draft rewrite follows the arrow; Daniel's editing pass decides.
  Status / Armor / Crits:
   1 HELP armour diagram: "Each location: front armour, structure (grey), then rear armour on the torsos; the numbers are front / structure /
     rear. One pip is one point." -> "White: armor. Grey: internal structure. Torsos: rear armor below. Numbers: armor / structure / rear."
   2 HELP crits: "One line per item. Orange = hit (how many times); red and struck = destroyed; grey = cannot take a critical hit (Core p.94)."
     -> "Orange: damaged (hits). Red, struck through: destroyed. Grey: cannot take a critical hit."
   3 HELP physical (outside its phase): "Before actuator damage and the other modifiers; the real numbers come with the Physical Attack Phase."
     -> "Base numbers. Damaged actuators and terrain change them."
   4 KEEP heat line: "Heat 6 · cooling 30 · end of this turn 0 · now: -1 MP" (data, not a note).
   5 MOCK tooltips: armour kind "the engine does not send these yet..."; "Carrying" "a future need: units that carry others"; physical
     "today the engine sends these only in the Physical Attack Phase".
  Weapons and equipment:
   6 DEV "Its modes and ammunition show here once the engine sends them (today: only while it declares its fire)." -> gone once the engine
     sends the rows in every phase.
   7 KEEP "An enemy: nothing to set." and today's "The switches of an enemy unit are not yours to set." -> one text: "Enemy unit: view only."
   8 HELP "Greyed: set when this unit declares its fire (shown as it was last time)." -> "Set these when this unit fires."
   9 KEEP (tooltip on the greyed button) indirect: "it can see the target: indirect fire is only at a target out of sight (Core p.70)" ->
     "Target in sight: no indirect fire."
  10 KEEP (tooltip) aim: "a cluster weapon: never an aimed shot (Core p.70)" -> "Cluster weapon: cannot aim."; "needs an immobile target
     (Core p.70) or a targeting computer (p.200)" -> "Needs an immobile target or a targeting computer."
  11 DEV aim tooltip "the engine aims the whole attack today (the Aimed shot button)".
  12 HELP yield tooltip: "Dial-down (TO:AR p.100): each point of damage less is 1 heat less, never under 1 heat. An optional rule, not built."
     -> "Less damage, less heat: 1 heat per point, at least 1."
  13 HELP ammo tooltip "Ammunition: which bin feeds this shot" -> "Which ammo bin to use."
  14 HELP Activated gear: "switched in the End Phase (Core p.180, p.197)" -> "Changes in the End Phase."
  15 KEEP (turn 1 only) "Before this unit's first move is committed, a change here is its STARTING state (P35 f)." -> "Set now to start
     the battle this way."
  16 HELP today's equipment footer: "A switch stays as you set it and counts from the next Heat Phase. Switches can be set while a question is
     waiting." -> "Switches take effect in the next Heat Phase." (the second sentence is ours).
  17 KEEP "set by you" / "automatic" (heat sinks), "works on N+" (radical heat sink), "it stays down until you restart it" (power plant).
  18 DEV "Ejection is not built yet." -> hide the row until it is built (keep the head-ammunition warning).
  19 HELP MASC: "chosen with the destination: hexes that need them are tinted orange on the move screen (next roll N+)" -> "Used when the
     route needs it (orange hexes). Next roll N+."
  Actions:
  (20-24 and 26 went with the Actions tab, 2026-12-09.)
  25 KEEP "about N damage"; the distant-shot warning ("... is a distant shot: it lands next turn").
  27 KEEP empty states: "Nothing selected: tap a unit.", "Not your unit.", "No action is open for this unit now."
  Wings and inspector:
  28 DEV wing "as you left it" / "default".
  29 HELP inspector reason: "opened on Armor: an enemy in the Weapon Attack phase: where it is hurt" -> "Armor: enemy, firing phase".
  30 HELP inspector footer: "flick the header down for full screen · up, or touch the map, to close".
  Rule for the rewrite: page citations go to the help text or a tooltip, never in the always-shown line; no "today", "not built", "the
  engine", P-numbers or other notes to ourselves.
  FRONT END (the Lab pages, 2026-12-09; first list above covered only the play page's six tabs). About 70 notes and long tooltips:
  `index.html` 28, `lab_options.js` 13, `lab_results.js` 8, `lab_units.js` 8, `lab_editor.js` 10, `lab_map.js` 6, `lab_online.js` 1,
  `play.html` 1, plus every option's text on the Options tab (`engine/defaults/config_notes.json`, shown by `tools/make_options_registry.py`).
  Marked as above:
   F1 HELP map list: "Double-click boards in the list below to add them (a single click only previews one); the newest goes on top. Battle 1
      uses the first map, battle 2 the next, and so on round again." / the splice grid's "Choose a place in the grid..." / "Click a board to
      preview it; double-click to choose it." / "Colours show height... Boards from the map pack are unpacked into the project's data folder
      the first time they are used." (the last sentence is DEV).
   F2 KEEP but EDIT (tone) cores: "Every core. The fastest, but it also turns the rest of your computer into a potato until the run is done."
   F3 HELP "Battle logs: every battle can be played again, log and all, from its seed, so none are stored. Choose one on the Results page..."
   F4 KEEP empty states: "No option matches that search.", "No results yet. Set up the teams on the Units page and press Run Simulation.",
      "No battles here yet.", "No board matches", "No maps yet: double-click boards in the list.", "Not linked."
   F5 HELP account linking: the Mordel.Net API key text and the MekBay user-id text (keep the privacy sentence: "kept in this browser only
      and sent only to ..."), "From this device: Pick .mtf files... (works on a phone too)."
   F6 KEEP legal: the trademark notice, "Built with open-source Rust libraries...", the bug report's "Nothing is sent until you press
      Submit on GitHub".
   F7 HELP team bot settings: "This team's own bot settings: they leave every other team as it is. A setting not changed here plays at
      its default."; C3: "A Master controls up to three Slaves... (Core p.220)."; ammunition: "The Narc homing rule (Options, Rules) loads a
      Narc team's standard LRM / SRM bins with Narc missiles; a bin chosen here keeps its choice."
   F8 DEV "Bot settings are now set per team: on the Units page, press a team's Configure team button." (a moved-feature notice: delete).
   F9 HELP unit picker: "Pick a faction to see only the 'Mechs it could field. A year uses the nearest earlier era table; no year means any
      era. Only 'Mechs MegaMek has availability for can match."
  F10 HELP results: the weapon table's "Damage a turn = damage dealt by that weapon over every turn the unit stood."; the crit chart's
      "Each slot: the share of battles it was still working when the battle ended (empty slots are not listed as parts; a lost location
      loses all its slots)."
  F11 HELP unit editor: "Click an empty slot to place ..., or send it to 'Needs a place'. Click a placed item to take it out; drag items to
      move them."; "Items that still need a place ... wait here."; KEEP "A modified unit is temporary: it is kept in the team and saved only
      inside a saved run."
  F12 tooltips: KEEP as tooltips, EDIT for length (e.g. the log button's "Saves what this page has been doing (scrolls, redraws, messages)
      as a text file, to hand to the developer when something misbehaves"; the cores box "0 = automatic: leaves a quarter of the cores (at
      least one) free for your other programs"; the tonnage button's "Rounds the tonnage up to a multiple of 5 and fills in the internal
      structure of the nearest tonnage in the table (10-200 t); edit the points by hand after").
  STILL TO LIST (come back to it): the rest of the play page (the movement screen, action bar, placards, the questions and pop-ups, the
  combat report, the REC layer), the Options tab's option texts (config_notes.json: one per option), and the online lobby. Then the help
  toggle itself: one switch (menu + Options), every HELP note behind it, KEEP notes always on.
- P38 LEFTOVERS (the tabs are LIVE since 2026-12-09: `engine/lab/web/play_tabs.js`, Change Record; the design story is in git history,
  this item's text before that date). Split into one item each (Daniel, 2026-12-09: "add the missing items to the todo list, along with a
  pointer to where the solution already exists"):
  - P38c. ACTIVATED GEAR, STARTING STATES (Daniel, 2026-12-09: "Equipment modes that matter are ones that can be set before the game starts"; "If the
    mech has equipment that is activated it shows up at the bottom of the weapons tab so it can be controlled by the player"; timing: "During
    deployment, changes to that list are applied from the beginning of the game. Afterwards their state changes according to the timing of
    their rules"). Rule: Core p.180 (Activated: begins the game active or inactive, reversed in the End Phase; a deactivated item has no effect).
    (Setting a weapon's mode or ammo outside the fire phase is NOT wanted: only what is committed with the fire plan matters.)
    BUILT (2026-12-09, Change Record P38c and P38m): the list at the bottom of the Weapons tab, C3 by networks, AMS and Blue Shield in it.
    STILL TO DO:
    - C3 / C3i PRE-GAME SETUP: the owner, 2026-12-19: "Team configure seems fine, and non nova c3 cant connect mid game. We'll leave it as is." (The Lab's Configure team window
      stays the only place; Nova is in the Weapons tab.) Nova CEWS rule text is only the owner's paste (Interstellar Operations is not indexed): when IO is indexed, check the engine against the page.
    - Check each switched item against the bots / Hydra: bots never get a wish, so their battles are unchanged (reference battles).
    Dumping ammo before the game is a separate wish (no switch exists; ask Daniel when the rules allow it).
  - P38f. DECIDED (the owner, 2026-12-19: "lets make the switch automatic"): no indirect-fire mode button; the engine switches between direct and indirect fire by itself
    (Core p.70). Built that way already (`fire_modes`, `hex_attack`); nothing left. The tab-default guesses stand.
- P29. ARTILLERY LEFTOVERS (Daniel, 2026-12-03; the 18+ hex shot works, and artillery already fires only at hexes): the TO special case that lets artillery target a UNIT (not now); the TAG and spotting interplay Daniel started to describe.
- P22b. LATER (from P22, Daniel 2026-12-06): the target detail card as the placard's CLOSE-RANGE INSPECTION MODE (items 1-7 of P22 are built: Change Record 2026-12-06).
- P21. SPOTTING / TAG / FIRE-PHASE TODO LIST (Daniel, 2026-12-03; "We'll let Sonnet work on them later"). Rules first from
  the library (Core pp.62, 70, 198-199, 203; TO:AUE p.136), cite pages.
  - (a) ACTION BAR IDEAS: the owner (2026-12-19) says "seems fixed"; not re-checked in code (Spot is still a left context button, `play_panels.js` line 98).
  - (b) leftovers (the order itself is built, Change Record 2026-12-03 FIRE ORDER): the declared-fire arrows do not cover attacks
    aimed at a HEX (no target numbers for hex weapons); spot toggles made while looking at one unit stay if another is then picked.
  - (c) A 'MECH MORTAR THAT SEES A HEX TARGET MAY STILL USE A SPOTTER (unit targets do it since 2026-12-03, `mortar_spot`;
    `hex_attack.rs` uses a spotter only without line of sight). It takes its best shot of all its options (direct +3,
    alone +1+2, each spotter).
- P20 FOLLOW-UP, A BUILDING IS ITS OWN TARGET (the owner, 2026-12-03: "Technically a building is a different target then the hex, even though it has terrain like qualities."; 2026-12-19: "build it in to be prepared for later"). Core p.56. BUILT (CR-BUILDING-TARGET): a building hex is known as a building (`HexCtx::building`, its Construction Factor), a ranged attack from an adjacent hex always hits it, the declaration names it, and a hit logs the damage it WOULD do (a cluster weapon counts its best result). The damage itself: with `CORE_BUILDINGS` on (C2). NOT BUILT: a separate "building" Aim in split fire (it is still a hex Aim), the page's own building choice (a building hex is picked as a hex), bots targeting buildings.
- P22. SITUATIONAL AWARENESS PASS (Daniel, 2026-12-03). The owner, 2026-12-19: "Camera work is done. Still need better sounds." Left: BETTER SOUNDS (and vibration; P3d, `INTEGRATION__UI_SYNC.md` Sections 13 / 13a). The rest of the old P3d list (variable replay speed, movement animation, the line-of-sight highlight C7 (g)) was not mentioned: not re-checked.
- DESIGN-RECORD AUDIT, still open (2026-11-24, `INTEGRATION__PLAYER_DECISIONS.md` Section 25; re-checked against the page
  2026-12-12, done and stale items removed, numbers kept): (2) range display as MegaMek's: the rings are built, the translucent
  band inside the outer line is not; (3) stacks shrink the sprites; (4) hex card: the Hex tab is built, move cost and risks are
  not; (7) the three Strike steps are built, the "personality" wordings and a step indicator are not; (10) Terminal and Amber
  looks; (13) type floor 11 px, tap targets 32 px; (14) Esc falls through to deselect; (16) move by DRAGGING a 'Mech with a
  live path; (18) withdrawn: the MP counts on the turn arrows were removed (Daniel, 2026-12-15); (19) placard: G/P and movement on the map placards, heat colour steps, a
  warning mark that opens the Inspector (see P24); (22) several overlays at once with one colour scale and a legend; (23)
  keyboard shortcuts (only WASD panning and Esc exist); (24) open questions: the cut-off line for fire resolving after the
  turn, and which looks stay (the "assigned elsewhere" cue is built).
- FRONT PAGE (2026-12-02, `INTEGRATION__BATTLEROM_UI_CHECKLIST.md`): observer seats (engine work; "Watch" is a label
  only for now); "Trust but verify"; the paranoia check; phone passes for the Accounts dialog, Options and Results; the
  "Combat Lab" / "Meddle" clean-up is done on the pages (2026-12-12, CR-BETA); the save format's `meddle` key and the engine's Rust names keep the old word (renaming them breaks saved games).
- O1. A new repo for BattleROM: Daniel's decision (`INTEGRATION__BATTLEROM_UI.md` Section 8). The name is in use already.
- NOT OFFERED TO A PERSON (Daniel: skip for now): option changes mid-game; a mid-game switch of a team to hydra / caspar /
  bttt (they need per-team structures built at the start; see P15 snapshots).
- C7 (g) LINE-OF-SIGHT HIGHLIGHT: the shot line and the hexes that hurt or block it. C7 (h) TMM beside the moved
  checkbox on the unit list, and a warning mark for units that have not moved (no number for them).

### 2b. Website, online play, sharing and downloads

- P6 (rest). MULTIPLAYER ONLINE (Daniel, 2026-12-07: what is built is taken as working; new problems get reported again). Built: seats (`seat_link.rs`), the page side
  (`online.js`, `lab_online.js`), the room-code relay (deployed: `play.battlerom.com`), automatic reconnect (P31 / P39f, tested by
  `check_web_online.py`). Left: the real two-device test (the online bugs in Section 1); commit-then-reveal for simultaneous
  declarations; redeploying the relay so the live site has the reconnect (Daniel's go), then a real-device reconnect test. One team per player; bot
  allies and more than two players wait for a joint design (DECISION_HOMES Section 9a, rows O1-O9).
- P17 (rest). BRING YOUR OWN UNITS AND FORCES: the owner calls it done (2026-12-19, with the Mordel and MekBay links); NOT closed: route (b), a `.MUL` force file loader, is not built (nothing reads `.mul`), and Mordel.Net's terms were never read. Works (Daniel, 2026-12-03): `.mtf` file picks, Mordel.Net units, MekBay
  custom units and saved forces (Change Record 2026-12-01 / 2026-12-02). Left, found by a code search 2026-12-03: route (b), a
  `.MUL` FORCE FILE loader (nothing in the code reads `.mul`; MekBay forces arrive through MekBay's own service; MekBay's
  `mul-file.util.ts` is the format to read, credit MegaMek in `CREDITS.md`); Mordel.Net's terms of use were never read (ask
  the site's owner before building more). (Vehicles / infantry / aero are refused plainly; building them is C6.)
- P6b. PLAY BY EMAIL / ASYNC ONLINE PLAY: CONCEPT PLAN (Daniel, 2026-12-05; "a next week problem", when he has compute to
  spare). Idea: the live game stays peer to peer, and the relay's Durable Object becomes a facilitator that also keeps the
  game when a player is away. The model for the hard part: HAND THE PROTOCOL SPEC to Opus (Daniel asked; Claude's advice:
  the drop / reconnect races are the risky part), Sonnet builds to the spec, Opus reviews (REVIEW QUEUE).
  - MODES. (1) Both online: WebRTC as today (`online.js`), the server carries no game traffic. (2) One away: the player still
    there sends each action to the server, which stores it (numbered, as `sendGame`'s outbox is) and sends a web-push
    notification to the absent player. (3) Both away: nothing is live; the saved list is the game. (4) Return: the player
    connects, the server replays every action after the last one that player saw (the existing `sync`/`resync`), then play
    continues. Both back at once: the server passes the WebRTC handshake again and the link re-forms, saved actions first.
  - SERVER (extends `online_relay/`, `RoomDO`, SQLite Durable Object, free plan). A PRESENCE connection per player (a
    hibernating WebSocket: idle cost near zero) tells the server who is online and carries the handshake. A game is kept up
    to about 30 days idle, then deleted; it holds the setup, the seed commitments and the numbered action list, nothing else
    (no accounts). The game link carries a secret: whoever holds it is a player, so it goes only to the opponent.
  - CHECKPOINTS. Each page also saves its action list to the server at quiet moments (end of a phase or turn), a few
    requests per game, so a game survives both players vanishing at once (phones sleep).
  - AUTHORITY. The server's numbered list wins if two returning players disagree about the newest action.
  - DICE. The shared seed is agreed in the lobby by commit-reveal as today (two small messages, which can pass through the
    server whenever each player is next online); no live exchange afterwards.
  - PUSH. Standard web push (VAPID keys as Worker secrets, a service worker on the page, one permission prompt). Android
    Chrome works with the site closed; iPhone only with the site added to the Home Screen. Fallbacks: a "your turn" banner
    on reopening, and the game link sent by hand. Push itself costs nothing.
  - COST (Cloudflare free tier, figures from memory: CHECK the current limits before building). About 100,000 requests a day
    (open-connection messages count about 1 in 20); Durable Object duration about 13,000 GB-seconds a day, roughly 28 hours of
    both-connected play a day if billed throughout, far less with hibernation; storage a few hundred KB a game. Past a limit
    requests fail until the daily reset, nothing is charged; the paid plan is about 5 dollars a month. Peer-to-peer play uses
    almost none of it.
  - HARD PARTS TO SPEC AND TEST. Peer to peer failing on some mobile networks (no TURN relay): then the game uses the server
    path throughout. A switch between peer to peer and the server in the middle of an action; both players dropping together;
    one player on a slow link; an old game opened after the rules changed (store a rules/app version with the game).
  - BUILD ORDER. (1) The spec (Opus). (2) The Durable Object with presence, saved actions and the two-browser tests (drop in
    mid-action, both drop, return at once, return one after the other). (3) The Lab switches to it for online games (room codes
    kept). (4) A "start a game to play over days" lobby screen. (5) Push notifications.
  - Relation to P15 (snapshots) and P11 (one order format): the action list the server stores is the same record; a typed
    order format would make it safer to validate on the server.
- P11. ONE ORDER FORMAT (Daniel, 2026-11-24: "saving, sharing and branching for free is the winning combo"): one typed,
  versioned schema for every decision answer (move, fire with twist / flip / ammo / mode, physical, switches), used by
  live play (`play_answer`), the MegaMek bridge (`pick_json`, `decl_json`, `phys_json`, `path_steps`), bots, saved games
  and replays. First slice built (`RecordingLink` / `ReplayLink`, `INTEGRATION__ORDER_FORMAT.md`). Left: the `Choice`
  catch-all of `human_bots.rs` becomes typed fields, and input validation per answer kind; the reference battles unchanged.
  (The saved game names its order format and is refused by another; done.)
- P15 (rest). SNAPSHOTS (Daniel's idea, 2026-11-27): a per-phase snapshot of the battle state plus every bot's memory
  (`BotMemory`, INTEGRATION__STATE.md) restores a game fast; the record stays the truth. Test: resume from a snapshot and the
  rest of the battle equals the uninterrupted one (the reference battles); this is also CL6 (battle from a saved state). Also D3
  (saves inside a turn, a readable state, `--round-trip` in run_checks). PLAY BY EMAIL: see P6b (concept plan). The REC / Replay redesign hand-off: `INTEGRATION__TIMELINE_SYNC.md`.
- P19. THE ORACLE: "PLAY OUT THE GAME FROM HERE" (Daniel, 2026-12-01; IDEAS LIST, not scheduled). From any position, or a
  constructed one, hand BOTH sides to bots and play the game out many times. USES: (1) for a player, "a fast read of your
  odds right now" (bot per side, number of simulations), or a run from the end of EVERY turn drawn as a win-ratio graph,
  so the turn where the odds swung shows (this includes the older wish: after a meddle, a Monte Carlo set from that point
  compared with the original start); (2) for the checks, a scripted human-v-human game that forces the player-only choices
  (physical attacks, charges, prone and careful stand, twist, flip, drawn routes, lateral shifts, jump boosters), then
  bots play N seeds from there, compared with saved logs. Fits: `RecordingLink` / `ReplayLink`, a team handed to
  Gladiator or Princess mid-game, `tests/check_play.py`. OPEN: Hydra, CASPAR and BTTT cannot take a team mid-game until
  snapshots exist; the graph costs turns x simulations battles (about 40 a point); the odds are the bots', not the
  humans' (say so); a feature that rolls a different number of dice shifts every later battle.
- P5. KEEP THE DOWNLOAD UP TO DATE and add a download button to the website (Daniel, 2026-11-24). The newest zip is
  `CombatLab-alpha-3.zip` (2026-11-25, `downloads` branch; it includes BTTT, which may be public). Daniel, 2026-12-01: store
  the zip on the PUBLIC repo, fetched the same way as from the private one; a download button is fine if the program and
  the site stay IN SYNC (one publish step builds both from the same commit, same build stamp). E6: the public repo's
  front-page download link waits for Daniel ("Lets refine before making it too public").
  DESIGN (Daniel, 2026-12-03): a "Download desktop version" item in the Menu. It opens a pop-up that says what is being
  downloaded, where it comes from, and what it is for (mostly more simulations, faster); the pop-up's link goes to the
  GitHub download. To settle before building: the public repo's download link (E6, "Lets refine before making it too
  public"); the zip carries its source (PROJECT_MAP E5, GPL); the site and the program publish from one commit with one
  build stamp (see above); how the pop-up says what the desktop build does better (needs checking, not assumed).
- P2 / E7 (a), what is left: `btsim` cannot open a Lab run file (the file names its Lab version and build since 2026-12).
- P12. TOURNAMENT / BATTLE-SERIES PAGE in the Lab (Daniel, 2026-11-24; also E-bench's "tournament tab"): pick the pool
  (all, or by weight, era, BV band), format (round robin, or Swiss / adaptive pairing, about N log N battles), battles per
  pairing with sides swapped, bot, map, seeds; runs in the background on the resumable record path (`btsim --stream`,
  `trial_records/progress/`, the long-set SOP) and shows a live Elo table to export. Build on `tools/round_robin.py` /
  `tools/fair_duels.py`. DECIDED: every pairing swaps sides; Elo is BV-BLIND. Keep per-mech records (win / loss / draw,
  damage, turns) beside the rating: the ratings feed Daniel's valuation work (Elo v BV). Open: duels v lance fights may
  rank differently. Huge runs belong on the desktop build. P9 (the grand Elo tournament) is the first run of it.
- P40. INSTALL ICON (idea, Daniel 2026-12-11: "Create a downloadable icon to open battlerom like mekbay uses?"; NOT started): an icon
  that opens BattleROM from a phone's home screen or a computer's desktop, the way MekBay offers one (an installable web app: a manifest with
  the logo at the sizes phones ask for, and the browser's own Install / Add to Home Screen). Check against the service worker in `coi.js`
  (one worker per scope) and what an installed app does to online play and the open-in-your-browser notice. Not built yet.
- P13. JOKE: a "Pay Your Bills" button on the front page in the gold "Premium content" sheen (shimmer, bevel, glow),
  leading to a page saying the program is free (GPL v3 or later) and suggesting a donation to a charity Daniel picks (no
  payment taken, no tracking). Small, obviously a gag; check it on a phone and in the dark look.
- P14. COMMUNITY CROSS-LINKS research (feeds P13's page): charities with a BattleTech link, artists for hire, content
  creators. A short "Elsewhere in the community" page: only what a live page confirms (date and URL per entry); public
  businesses, official channels and people who advertise their work; links only; Daniel approves the final list.
- P23. GAME FRAME FOR EVERY GAME (idea, Daniel 2026-12-06, asked whether solo play could reuse the online mode; NOT started, tidy-up round, not urgent): open every game (solo Play, Resume, Open game file, replay) in the frame `lab_online.js` `openGame` already uses for online games, with the Lab page kept underneath. Then `toLab` loses its "tab" exit and the `window.opener` fallback; Watch replay / Get Results show the Lab's own pages in place (no second Lab tab, so the connection page never sits in the background); the `localStorage` handoffs `bm_play_setup`, `bm_replay`, `bm_play_result` can go (`bm_save` stays for resume after a reload). Keep `play.html` runnable on its own so the checks and direct links stay. Networking untouched. Touches every game start path: needs a full check run.

### 2c. Engine rules (to build)

- P41. CORE CERTIFICATION GAPS (2026-12-22). The seven a player would notice are fixed (CR-CORE-SEVEN, the owner: "Fix all seven"). WAITING on the owner's
  word: the rarer gaps and the two rules calls under "What does not match the book" at the top of `INTEGRATION__CORE_CERTIFICATION.md` (data:
  `rules_cert/gaps.json`), each with cause, how often it is met and the size of the fix. Found while fixing: after a mine stops a move, the new plan may
  start in any facing (`mine_replan` plans like a stand); the page has a careful-stand action (`opt careful`) with no button.
- N10 (rest), SPECIAL AMMUNITION left: the Arrow IV homing TAG surcharge in BV (Core errata v0.1). Bots choosing the rounds: Section 4 B.
- C2. BUILDINGS, WHAT IS LEFT; BRIDGES, FUEL TANKS, ELEVATORS (G22). Core's building rules for 'Mechs are in, option `CORE_BUILDINGS`, off. THE HYBRID, a house rule for every unit type (the owner, 2026-12-22: "Core/TW hybrid in the house rule section.  Turning on one turns off the other."), is in too since 2026-12-23, option `HYBRID_BUILDINGS`, off (`hybrid_buildings.rs`; `INTEGRATION__BUILDINGS_PLAN.md`, whose Section 10 lists what it lacks:
  an upper floor's way onto a hill next door, VTOL battle armor flying in, QuadVees on their tracks and large vehicles). Left for both: bots aiming at a building to bring it down, and bots still price a kick at a 'Mech half inside a one-level building as if
  it hurt the 'Mech; starting inside a building when a mission says so (Core p.132). Bridges, fuel tanks and elevators still stop
  a map loading (`terrain_rules.rs` `UNSUPPORTED_FEATURES`). Solaris arena maps are walled (their east / west edges are all
  building): arenas need a deployment zone inside (Daniel's call).
- C3. Terrain and weather beyond what is built (ice, thin snow and map fires are built, CR-GA1): deep snow (refused today), the
  snow heat bonus and avalanches, fire spreading, extreme temperatures, TO:AR optional weather; LAMs (a unit type, with C6).
- C6. Other unit types: PLANNED 2026-12-22, `INTEGRATION__UNIT_TYPES_PLAN.md` (vehicles of every motive type, battle armor, infantry, ProtoMechs, QuadVees, LAMs;
  its Section 2 holds the owner's answers to its 14 questions, `INTEGRATION__UNIT_TYPES_SPEC_1.md` is the build spec for the groundwork, tracked vehicles and hex sharing (the owner's word given 2026-12-22: "Time to start on vehicles"; his Claude Code session builds it from `INTEGRATION__UNIT_TYPES_HANDOFF.md`), its Section 9 the 74 new actions and their homes, its Section 10 the build order). Aerospace
  is not planned. Also here: scenario features (objectives, fog of war).
- C6a. Vehicles, OPEN QUESTIONS for the owner (each is built with the assumed answer):
  1. Rough and rubble for hovercraft: TW p.52 charges 1 more MP, Core's hover drone line says none. Assumed: TW. Swamp: Core +1, TO:AR says hovercraft ignore it. Assumed: +1.
  2. A sealed vehicle (environmental sealing) may drive under water in the Tech Manual's words, with no movement cost given. Assumed: water stays barred. Limited amphibious counts as able to float.
  3. Two dead rotor hits on one VTOL in one phase cost 2 Cruising MP (read as one a hit). Assumed: yes.
  4. A ship breached at one location loses what is mounted there (TW p.121). MegaMek sinks the whole ship. Assumed: the book. The breach roll follows Core's table, turned round (2, where TW says 12).
- C6c. Infantry, OPEN QUESTIONS for the owner (each is built with the assumed answer):
  - A conventional platoon shaken off by a jump or by erratic driving: TW p.222 gives every trooper a point of damage, which kills all of them (built so). MegaMek takes 3D6 troopers instead.
  - The fall of a swarm with its 'Mech is "one hit" of 2D6: on battle armor all of it goes to one trooper, as in MegaMek.
  - Troop space is what a unit file calls infantry room; general cargo holds take no infantry (as in MegaMek; TW p.223 says "dedicated cargo space").
  - A mechanized platoon with an artillery piece "counts as motorized with 1 MP" (TO:AUE p.123): built as 1 MP, still a mechanized platoon when it is hit and for its terrain. As MegaMek.
- C6d. Infantry, NOT BUILT yet: riders rolling to stay on when their carrier drives into a building (TW p.227); a swarm attacking the riders instead of the carrier (p.223); bays in support vehicles; a 'Mech dropping on purpose to crush a swarm (TW p.222); an aimed shot of a leg or swarm attack at an immobile unit (p.220); vibro-claws in the same hex (Physical Attack Phase, p.218); friendly battle armor helping against a swarm (p.222); riders on a 'Mech that goes under water; suits loading inferno or multi-purpose missiles (p.229); what a ship charges for getting on and off (p.224); a person's choice of when A-Pods and B-Pods go off (now always, when they can); infantry inside buildings; beasts, divers, implants, disposable weapons, building a bridge with a bridge kit; the bots price an artillery shell at a platoon too low (it is doubled, TW p.216); battle armor: the mine dispenser, pop-up mines, the point defense system and C3 gear are carried without effect (a NOTE says so); tube artillery (6 squads) and VTOL and underwater suits (23) are refused; a plasma rifle's heat in place of damage on a 'Mech (TW p.303); when a squad drops its weapon packs (today: an enemy within reach of a leg attack, or nothing left in them) and a person's button for it.
- C6e. ProtoMechs, OPEN QUESTIONS for the owner (each is built with the assumed answer):
  - The frenzy's "standard kick modifiers": read as the ordinary ones (movement, terrain), without a kick's own -2. MegaMek does the same.
  - The second leg box halves the Walking MP the unit was built with (6 becomes 3), not what the first box left (5 becomes 3). As MegaMek; the torso boxes and Jumping MP the same way.
  - A Point that took the field with fewer than three withdraws once all of it is crippled (TW p.258 speaks only of three or more).
- C6f. ProtoMechs, NOT BUILT yet: a machine gun array firing into the front arc only (TW p.137); gliders; electric discharge armor; the magnetic clamps by which one rides a 'Mech; the page's own rows (frenzy button, boxes on the record sheet).
- C6c. Land-Air 'Mechs (`airmech.rs`), NOT BUILT yet: flying higher than one elevation above the ground (2 MP a hex above that; bonus MP for a dive, IO p.108); the ram, and blows struck in the air (IO p.112); bomb bay loads (IO p.110); setting down in woods by choice; Fighter mode (aerospace); the second skill set in the Configure window; the bots' choice of mode is a stub (`stub_form`), and their searches keep to the turn mode of the fastest move they could make, so they turn less than they may.
- C6b. Vehicles, NOT BUILT yet (the gaps the Total Warfare review found are marked GAP in `INTEGRATION__TW_REVIEW.md`): dumping ammunition (p.104); a bulldozer blade halving a charge's damage (p.131); how many infantry units may use a carrier's doors in a turn (p.207); the average skills of support vehicle crews, Clan crews and motorized or jump troops as the starting numbers in the Configure window (p.40; every unit starts at 4 and 5 now); a QuadVee's second warrior's own skills in the Configure window; riders thrown off a QuadVee that converts; flying and swimming infantry (`craft.rs`): the person's own choice to fly, land, swim, dive or walk, leg and swarm attacks from the air or in the water (now none; suits with UMUs may only climb what stands in water, TM p.166), being carried, the micro bomb rack (listed as idle; it drops on the hex below, TW p.228), and a QUESTION: may very large beasts make leg attacks (TO:AUE p.106 and p.108 disagree; now yes, no swarms, as MegaMek); platoons with gas effusers, prosthetic limbs or the light minesweeper (one file each), a platoon's own inferno SRMs (it fires the ordinary ones, one file) and battle armor tube artillery (6); a WiGE holding its height over a drop for 2 more MP a hex, or flying over buildings; trailers: the person's own choice of who pulls what (now the lightest loss of speed) and the Unhitch button, a trailer without a tractor walking on in a zone (it never enters), a train's shared ammunition (TO:AR, optional), pushing with a front hitch; dodging a large support vehicle on a sideslip or landing; VTOLs hiding behind terrain or below treetops along a road, choosing their height by hand, ending above another unit
  (waits for hex sharing), being struck by a Death From Above; the bots do not know that any 'Mech blow kills a VTOL (a sideslip is priced: `slips.rs`); mast mounts (spotting from 1 level higher; lost with any rotor damage, TO:AUE p.162);
  the VTOL's accidental charge in a sideslip; the minesweeper; collisions with buildings; the "Weapon Destroyed" choice (the healthiest first now); vehicle routes drawn by a person; infantry-scale weapons on support vehicles; dumpers and other work gear.
- C6g. The website for the other unit types, NOT BUILT yet (2026-12-23; the rest is in Change Record CR-UNIT-TYPES-PAGE): choices the engine still makes for a person: which weapon a "Weapon Destroyed" result takes, the jet booster,
  a WiGE's take-off and landing, letting go of a swarm, and a VTOL's landing hex anywhere but the end of its move; leg, swarm and brushing-off attacks are asked on a card, not as boxes in the ring round the target; the faction filter knows only 'Mechs (it leaves the
  others in); the units have pictures, no 3D models. Switched on by "Combined Arms" on the Options tab.
- E2a (2). TacOps OPTIONAL RULES on the Options tab (floating crits is there; stackpole and the others are not; Daniel has
  the Tactical Operations options on hold).
- LATER / ONLY WITH AN OPTION: evading movement (TO:AR p.16); searchlights (with a night option); Tactical Genius (not
  in the indexed books); the TO:AR hull down (Daniel, 2026-12-02:
  the Tactical Operations options can stay on hold); auto-eject on an ammunition explosion and ejecting from a prone
  'Mech's stand question.

### 2d. Combat Lab and tools

- LONG RUNS (rest; built 2026-12-22, CR-LONG-RUNS-2): the desktop Lab does not keep a run through a restart (the browser build does); a phone that sleeps pauses the run (a screen wake lock would hold it awake, at the battery's cost: ask the owner). Speed: 2v2, 0.26 s a battle on 4 cores = about 43 minutes for 10,000; the owner, 2026-12-22: "enough 2% increases compound eventually", so small safe gains are welcome (next in the profile: list growth in `legate::half_round`, `closing_fallback`, `select_weapons_scaled`; `arm_aes_working` asked again for every shot, 3 %).
- WORKED OUT MORE THAN ONCE (rest; the four places of CR-WALK-ON-SPEED are done, CR-WORKED-OUT-ONCE): an unmoved enemy's stops for a charge (`MoverIndex::new`) are still worked out for every mover. Kept for all, they saved about 1 % of a 24 against 24 battle for 25 MB in every browser worker, so they are not. The first tap of a route that comes onto the board still makes one search for each way on (190 ms native for a Cruise 12 VTOL on a 32 x 34 map).
- STRESS-TEST FOLLOW-UPS (CR-STRESS-1, 2026-12-21): (a) battle memory grows with turns, not units (32v32: 322 MB at 3 turns, 844 MB at 10; 64v64 10 turns 1.8 GB). Traced 2026-12-21 to three speed caches (CR-STRESS-1); line shapes stored flat (CR-FLAT-LINES), the movement table flattened and its cache cut 400 -> 50 after a reuse measurement (CR-REUSE-TABLES): 16v16 at turn 6 271 -> 80 MB, same results. LOS answer cap done (CR-LOS-CAP-LEGATE). The biggest memory now is a TRANSIENT inside a turn, not what builds up: Legate's per-unit memo (`legate.rs` `Unit::rows`: unit x foe x foe position x option) peaks at 410 MB at 32v32 and over 1 GB at 64v64 (units squared times options), freed each turn. Ideas: keep only the foe positions in play (the memo is rebuilt per Legate iteration), or drop a unit's memo once it has moved; check the results stay identical. (b) deployment is the slow start (64v64: 247 s, 99x99 with 4 units: 3.3 s) and grows with board area and force size; profile it. (c) turn time grows faster than the square of the force (192v192: 444 s a turn): profile what is per-pair (line of sight, targeting, Legate). (d) a browser check that the flat map draws no hex numbers zoomed out and some zoomed in (tried by hand 2026-12-21, CR-BIG-LABELS); a 256x272 board paints in 1.2 s but draws a hit polygon per hex (70,000), so play on it may drag: try it; (e) DONE 2026-12-22: `tools/stress_harness.py` (totals, no per-turn timer yet). Turn time is dominated by Legate's per-pair memo (`Unit::rows` -> `MoveEvaluator::evaluate`; CR-TAG-SIMULTANEOUS-HARNESS); a cheaper Legate past some force size changes results, so it is the owner's call. Memo pruning done (CR-LEGATE-MEMO-PRUNE).
- CL18. USER-BUILT LIVE SEARCH CONDITIONS (`INTEGRATION__COMBAT_LAB_V2_TASKS.md`; "save for Opus to design"): conditions
  armed BEFORE a run (e.g. "3+ units lose a gyro in the same turn") that trigger as battles happen, flagging and keeping
  those battles. Design: the condition language and builder, evaluation per turn without slowing the hot path or touching
  dice, how a hit is stored (seed + turn), what a condition may see. Also from the same sheet, still to add to the per-unit
  stats (most are built): kills on the Results page (the engine has them), the entry point and map per battle, filterable.
  E1 leftovers (battle statistics stages 4-5, Change Record 2026-11-06; critical slots are built): wasted damage / overkill,
  PSR counts, BV-weighted force value by turn, paired comparisons with a confidence interval, initiative advantage, matchup
  and terrain tables, the bots' predicted v actual, outliers linked to replays.
- CL21 (rest). Replay heat maps of Gladiator's move score and Hydra's price per hex (Princess's is built); wait on CL6
  (battle restored from a saved state) and CL7 (analysis overlays, `analyze(seed, step, unit, bot, what)`); analysis must
  not draw dice.
- D8 (rest). A FASTER CHECK SUITE (ideas 1-3 done 2026-12-03, Change Record: `--full` 1337 s -> ~800 s, same checks). Still open:
  (4) DANIEL'S CALL, not to build without him: a lighter set of website checks for routine engine changes, keeping `--full` as the
  gate before a merge (the website group, ~450 s, is now the long pole; `--web-beside` saves ~300 s but flaked 2 runs in 5: `check_web_online.py` ~330-400 s plays a whole online game,
  `check_web_play.py` ~320 s of which ~270 s is one battle played through the page). If wanted without cutting coverage: split
  `check_web_play.py` into two probes run side by side (its sections 6-12 are separate games, ~17 s each).
 'MECH ON THE RESULTS TAB (2026-12-03, from the retired kill curve: Daniel, "Kill curve is only
  interesting if it has ideas that could be useful for unit stats in the results tab"): pour 5-point groups into a fresh
  copy of the 'Mech through the engine's own damage code (criticals, ammo explosions, head hits) about 100 times and report
  the damage it takes to destroy it (median, and a spread), from the front and from the rear. Measured with the real rules,
  unlike a sum of armor. Analysis only: its own dice, never the battle's. How it worked: `INTEGRATION__RETIRED_SWITCHES.md`.
- D5. Automatic checks on GitHub for every push (T10; its write-up is for the Python engine and needs rewriting for the
  Rust checks: `run_checks.py`, the WASM target, Chromium).
- E-bench LATER (Daniel, 2026-11-19): a deeper map-edge bias study; a dedicated CASPAR v Princess run. (BV as a predictor
  of win rate: first look done, `tools/benchmark_report.py`, r = 0.53; the deeper question is Section 5 R and P12 / P9.)

### 2e. Art and sound

- C7 (c) DYNAMIC REPLAY (after "3D models worth a damn"): units shooting while they move, each shot timed to the step where
  it becomes possible, misses scorching the terrain (needs a per-step line-of-sight query).
- C7 (d) SOUNDS, original only (never BTTT's): lasers, PPCs, autocannon, missiles, impacts, explosions, heat
  warning. (Clicks, switches, footsteps and jumps are built as placeholders, CR-SOUND1; the real files wait for Daniel's picks.) C7 (e) JOKE SOUNDS as an opt-in switch ("Authentic 1987 Sound Mode"), the good set the default.
- E3b. LOW-POLY REFERENCE MODELS (`reference_art/`, PRIVATE): next T15c (the per-unit pipeline) for the rest of the
  taxonomy's blocks, then retrofit the three models, then the other 31 (T15). Daniel's calls waiting: should an old unit
  look old; the 20 merges of `prune_1`; whether the common dozen look right.

---

- NEWER UNITS (2026-12-23, found while matching MekBay's list): MegaMek's data holds 82 'Mechs that `data/meks.zip` does not, about half of them the "3025 CCE" set (Charger CGR-1A2, Archer ARC-2D, UrbanMech UM-R61...); a MekBay force with one says it is missing.
- SENDING A TEAM TO MEKBAY (idea, 2026-12-23): a MekBay share link can be made from a BattleROM team, since the ids are known; not built.

## 3. Rules checks, and readings Daniel may overrule

- MINE DISPENSER TYPES (Claude, 2026-12-15; CR-TEAMLIST): Daniel asked for 2 bins so a dispenser carries more than one mine type; TO:AUE p.136
  says both shots are "of the same mine type", chosen before play. Built as the book says (one menu, Conventional only until the other mine kinds
  of the TO:AR rules are built). Waiting on Daniel's call.
- PLAY PAGE ATM KINDS (Claude, 2026-12-15): the play page's ammo choice groups a weapon's rounds by munition only (`play_session.rs`), so an ATM
  with ER and HE bins does not show the kinds apart. The engine fires the kind the plan names; the picker needs the kind added.
- AMS READINGS (Claude, 2026-10-20): p.206 "the attack direction covered by the firing arc of the location": read as the
  attacker standing inside the AMS's arc, worked out like a weapon there (twist, flipped arms, rear-mounted). "Cannot be
  engaged if the MechWarrior controlling it is unconscious": read as the whole crew; a shut-down 'Mech can't engage either
  (p.104).
- ARTEMIS / NARC / ECM READINGS (Claude, 2026-10-20): a Narc pod's worth taken as ONE turn's gain (it lasts the battle, so
  undervalued: a job for the future-capability Memo, PROJECT_MAP Section 6); stealth / Void-Signature's "as if in hostile
  ECM" read as jamming the unit's OWN Artemis; 31 units carry Artemis FCS with only standard ammo (no bonus, p.197); an FCS
  belongs to a launcher only by location, linked in slot order.
- WEAPON-USE READINGS: heat put on the target (flamers, plasma) is priced at `TARGET_HEAT_WORTH` (0.5 damage a point), a
  placeholder for Daniel; unjam attempts are declared at the start of the Movement Phase (the rule only says "during");
  the Core Ultra AC has no jam rule (only the Rotary jams), followed as written. Placeholders of the same kind for Daniel:
  `TASER_` / `TSEMP_` / `IMP_EFFECT_WORTH` (config.json), the worth of those weapons' effects.
- STUBS that pick where the book leaves the choice to the controller (`engine/core/src/stubs.rs`, knobs in
  `engine/defaults/config.json`): ammo data, Blue Shield, capacitor charge / start, charge spikes, console swap, distant
  artillery, escalating use (MASC / supercharger / radical heat sink: Daniel's 1-on / 1-off), fire TAG, heat explosion bin,
  munition choice, raise shield, rate of fire, split fire, spot, TAG aim, unconfirmed weapon data, unjam, vibroblade. Each is
  "research" until a bot decides it (some are already replaced for SOME bots: spot, unjam and the radical heat sink for the
  Princess family; Hydra plans its own spots). `stub_distant_artillery` has no caller left (dead code: remove it). TO DO (Daniel, 2026-12-03: "keep the stubs. we need them to function. Getting
  them fixed should be on the todo list"): replace each stub with a real bot decision, one at a time, A/B against the stub.
  The aimed-shot location (Center Torso, `attack_resolution::AIMED_SHOT_LOCATION`), whom a Gladiator plans against (the
  nearest foe, `forces.rs`; was `FOE_CHOICE`) and the escalating cycle's on-turns (odd, `equipment_systems::cycle_on`; was
  `ESCALATING_CYCLE_ON_ODD_TURNS`) joined this list when their settings were built in. Since 2026-12-03 the stubs, and every
  Gladiator / Legate / Hydra tuning knob, are hidden from the Lab (Daniel: "hide the stubs. Just include them in the 'We need
  to make this better' list"); they stay in `engine/defaults/config.json` for `btsim --set` A/Bs.

- **Equipment audit, Core p.182-209 (2026-12-10, Daniel asked; the engine follows the book; the fixes are in the Change Record,
  P38p / P38q / P38r).** STILL OPEN (Daniel, 2026-12-10): (1) Nemesis pod timing: the book does not say whether the redirect comes
  before or after the attack roll; Daniel is asking the community (built: at the hit); (2) the bots never charge a weapon nor fire the
  special iNarc pods ("Yes, but we'll deal with it later"); (3) Apollo saturation on a hex with a building: the building and the people
  in it are not charged (a future rules question for later). NOT YET CHECKED: armour and structure types, cockpits, pods, MML / ATM
  modes (part of the physical weapons and the composite / reinforced structure explosions were checked in CR-GB).
- **iNarc at an empty hex (2026-12-12, CR-TWIST):** the engine lets a person fire an iNarc (or a Narc) at a hex; a pod needs a unit to stick
  to, so the shot can do nothing. Daniel (2026-12-12): "Yes. weapons can fire at any target." So firing at a hex stays allowed.
  He also said Nemesis pods fired at a hex still attract fire, and a pod icon may be needed. The rules library (Core p.194, TW p.142,
  TacOps AUE) only describes Nemesis on a tagged unit, and the engine keeps no pod state on hexes. Daniel (2026-12-12): the books'
  "'Mech" wording covers any unit or target, and the hex ruling comes from a forum ruling. BUILT 2026-12-12 (Change Record CR-HEXPOD): a Nemesis
  pod lies in the hex it hits and draws fire; pod flags on units and a pod mark in hexes. Open questions for Daniel in CR-HEXPOD.

- **TO audit (2026-12-10): built, Change Record P39a / P39b / P39d.** Daniel, 2026-12-10: add NO more bot rules for these until the
  bots are taken up (maybe January); no bot uses the new rounds yet (Section 4 B). Incendiary fires use the inferno count as a stand-in
  for the TO:AR Starting Fires table (on hold).
- **REMEMBER LATER (dropped items, Daniel 2026-12-10: "put on a list so they can be remembered"):** drone operating system and console (24 units), collapsible command module (2), remote sensor dispenser (15), searchlight (42; needs night rules), lift hoist (63), cargo (26), ejection seat (26), environmental sealing (33), liquid storage / sprayer (20), industrial tools (76; Total Warfare p.134, not indexed), laser heat sink night/dusk effect (weather), and the munitions not asked for: tracer AC; mortar anti-personnel / flare / semi-guided / smoke (airburst and shaped charge built, CR-TOAMMO; these four load as named bins and fire as shaped charge, loudly); Harpoon SRM (Daniel, 2026-12-13: skip for now); fluid-gun fluids and mines other than thunder (Daniel, 2026-12-13: back burner); artillery cluster and flechette (Daniel, 2026-12-13: skip for now), Long Tom artillery (not in the engine; its Copperhead is 15); Arrow IV illumination / air-defence, and LASER-INHIBITING Arrow IV (Daniel, 2026-12-13: "can definitely get built", the next ammo item: a smoke-style hex effect, TO:AUE p.168).
- **Tactical Operations equipment / weapons / ammo audit (2026-12-10, Daniel asked; TO:AUE pp.86-187 and tables pp.216-228, TO:AR
  combat chapters).** Method: the TO:AUE combat-data table (every 'Mech-usable weapon row) compared with `equipment.json` by script, the
  4,252 library units counted by what they carry (unit counts below), the engine source searched for each rule. RESULT: every weapon's
  heat, damage, range and shots a ton match the book, with TWO exceptions found (the 12-10 Core audit missed them, because the data names
  `ISSBGR` / `ISImprovedHeavyGaussRifle`): the **Silver Bullet Gauss** has no minimum range in the data (book: 2; 11 units) and the
  **Improved Heavy Gauss** none (book: 3; 15 units). Both are Core-table rows too (Core p.248). Both are fixed (P39a). The gear and special-ammo gaps it listed are built (P39a / P39b / P39d) or on REMEMBER LATER above.
  NOT BUILT, TO:AR optional rules that touch weapons (all on hold: Daniel, 2026-12-02, "the Tactical Operations options can stay on hold"):
  hot-loading missiles (p.101), PPC overcharging and the disengage inhibitor (pp.101-102), energy dial-back / dial-down (p.100, the Lab's
  help text already says "not built"), AMS as a weapon and enhanced AMS defence (p.98), AC / MG rapid fire and multiple targets (pp.98, 100),
  linking weapons (p.83), bracing, careful aim, opportunity fire, suppressing fire, extreme range, called shots, glancing / direct blow, expanded
  critical hits and crit damage (pp.72-85), picking up and throwing physical weapons (pp.90-93), ECCM / ghost targets (pp.98-100), mine rules
  (pp.175-179), shut-off equipment (p.97), expanded heat scale and coolant rules (pp.102-105), ejection (pp.164-166), searchlights and light /
  weather conditions (pp.55-59). Out of scope (not 'Mech gear): armour BAR / vehicle / infantry / aero / naval / capital / sub-capital / satellite /
  mass driver / Sub-Compact K-F items.
  The 23 units that do not load are all LAMs ("Config 'LAM' is not yet supported"; backlog C3 holds LAMs).

---

## 4. Bots

**Gladiator (A)** (spec write-ups in `INTEGRATION__TASK_SPECS.md` were written for the Python engine; the Rust modules have
the same names)
- A1. The move score does not see a win, a clock or the walk back (review 2026-11-10): the score has no enemy HP in it,
  waiting costs nothing, a far spot keeps the full future term. Build as a switch and A/B (T1). No special last-enemy mode.
- A2. Triage knobs (the 25% share, hot x2 / cool x1.5, peak v mean) after A1 (T7).
- A3. Physical attack value in the move score looks about 2x high: probe first (T4).
- A4. Cohesion groups the force but does not win; its code was retired 2026-12-03 (design and results:
  `INTEGRATION__RETIRED_SWITCHES.md`): rebuild in Rust and re-test after A1 if wanted.
- A5. Peril leftovers: arcs for units that stand still; smoke rebuild of the visibility table; the ~2x turn cost; Legate
  reading terrain; holding back until the force can engage together; tiered movement order (retired untranslated
  2026-12-03, design in `INTEGRATION__RETIRED_SWITCHES.md`).
- A6. Team awareness (Daniel's designs, to talk through): drawing fire for a weak unit, movement order, active choices
  priced in one currency, indirect fire and spotting.
- A8. Not priced in movement scoring (terrain-entry PSRs and hazards are priced now): attack-caused PSRs and minefields (add
  expected damage to the spot's cost, as the movement PSR already does), hull-breach risk (G21: DON'T BUILD YET, Daniel; notes
  in the PROJECT_MAP Section 6 Memo). Also: aimed shots at immobile targets; the internal-structure weighting in the real weapon choice
  (movement only now).
- A9. Measurement, what is left (`tools/round_robin.py` reports a mean margin per pairing; `tools/hydra_scenarios.py` builds a
  mirror suite): a paired compare with intervals (T2) and a Gladiator A/B scenario suite (T3; its spec names Python-era tests).

**Princess and CASPAR (B)** (the MegaMek-bot work is T16, for Sonnet)
- Still to clone when the rules exist: forced withdrawal (the rule is built now, switch `FORCED_WITHDRAWAL`, off), artillery /
  TAG standoff, sprinting, multi-target fire (only for Multi-Tasker / dedicated gunner / Multi-Trac), unit orders.
- T16 (built and merged 2026-11-20: MegaMek's heat-equipment manager, RAC unjam, aimed-shot choice, the BotClient /
  Princess audit), what is left: the A/B old v new (`tools/round_robin.py --bots princess,caspar`, 20 battles) for
  Daniel; the stealth controlled test (`tools/feature_test.py`, feature "stealth"). No engine rule yet for: evade,
  searchlights, Tactical Genius.
- Bots choosing the special ammunition rounds (N10).
- Gladiator / Hydra stealth by an End Phase forecast: ON HOLD (Daniel, 2026-11-20).

**Hydra (H)** (Claude's own list; what was tried and dropped, H1 and H7 among them: `INTEGRATION__HYDRA.md` "Making the enemy come")
- H2. HIDING FOR A SPOT THAT NEVER COMES: the mover counts a hidden hex's indirect fire when a friend sees the enemy NOW;
  that friend may move away or not spot (Arrow IV lance: 796 hidden turns holding fire in 40 battles). Ideas: weigh the
  spotter by whether it has moved; let the spot plan and the mover agree (spotter moves first); count a spot only from a
  friend whose own best spot this is.
- H3. C3 STANDOFF: Hydra brawls, so the network gains only 3-6%. Ideas: move the forward node first; test on bigger maps
  (32x17); measure enemy networks from their attacks (they use the 4% prior).
- H4. STALEMATES AT THE CAP: a lone cornered Archer v two Gladiators trading lasers at 9 hexes to turn 100;
  `hydra_nowait_red__hy_8v8_valley` reaches the cap. Look at the endgame when Hydra is outnumbered: hold, close or withdraw.
- H6. Small things: the Forecast's coarse step makes even sides' margins 0; the indirect estimate takes an unmoved enemy
  at a walk; the spotter value counts only when no friend sees the enemy.
- H9. MASC / SUPERCHARGER: Hydra uses the shared rule (every other turn). Choosing them with the move lost 181 - 217 in two duels, and why
  is not known: look at battles before trying again.
- H10. ARTILLERY, the rest: a hidden launcher asking a friend to spot the HEX (it fires only where it sees or a TAG marks), special rounds, the
  other bots (Gladiator, Princess, CASPAR fired no artillery in the test battles: MegaMek's bots do).
- H11. TAKING TURNS (the owner, 2026-12-22: "fire the capacitor, then spend the next turn hiding to cool down and recharge"): alone it lost 268 - 306
  (HYDRA.md "Gear"). Next idea: pairs that trade places, one out of sight recharging and cooling while the other holds the enemy's fire.
- H8. THINKING TIME: the next turn's ground (2026-12-22) about doubles a lone unit's thinking time. Ideas: share the enemies' reachable
  states between the spots of one decision; skip the look when no enemy can reach a shot next turn.

---

## 5. Research

- R. FAIR DUELS AND THE BV QUESTION (`tools/fair_duels.py`, `tools/duel_value.py`; results so far: Change Record 2026-11-20
  "FAIR DUELS", "DUEL VALUE SYSTEM", "CONTROLLED TEST OF HARDENED ARMOR"; the duel-strength model v BV is fitted). NEXT: the
  fitted value as a per-'Mech table Daniel can read; more pools (TRO 3039, Clan; the battery was Inner Sphere only); 2 v 2 to
  see whether duel fairness carries to teams (a duel is not the battle BV was built for); CASPAR's range curve skips
  variable-damage weapons (Snub-Nose PPC, VSP, Heavy Gauss): check MegaMek's DamageProfile. CONTROLLED TESTS next: heat
  sinks, jump, targeting computer (reactive and reflective armor depend on the opponent's weapons: not tested).
- P9. THE GRAND TOURNAMENT: an Elo ranking for all the 'Mechs (needs P12, or `tools/round_robin.py` with a plan for bot,
  scenario and seeds, and a progress file per the long-set SOP).

---

## 6. Parked, or waiting on Daniel

- P33 (d) OPTIONAL RULES NOT MODELLED (Daniel, 2026-12-08: "They can sit on the to do later list"): hidden units, Edge, the
  low-visibility sensor check. (Forced Withdrawal is built, CR-GB3.)
- P7 / E4. THE MEGAMEK BRIDGE: parked 2026-12-10 in `parked/megamek_bridge/` (README and the bridge spec there; Section 8b is
  where to pick up). MegaMek added a hack that mimics walking onto the board; using the bridge again means working out how to
  deal with it. A web page cannot run the bridge (P7, from the website, stays a wish).
- N7 / T17. UNDERWATER MOVEMENT (TO:AUE 'Mech UMUs): no longer waits: the owner, 2026-12-22, has no notes, "VTOL movement solves that"
  (C7 (b)); plan in TASK_SPECS T17. It goes with submarines (stage 6 of `INTEGRATION__UNIT_TYPES_PLAN.md`), after VTOLs, on the owner's up / down arrows.
- C4. Deferred by Daniel: the chain whip grapple. ('Mech UMUs are N7; industrial tools are on REMEMBER LATER, Section 3.)
- C5 / T9 (b). THE UNIT EDITOR'S CONSTRUCTION RULES: construction numbers, MASC and armor slot rules. They waited on the
  TechManual, which the rules library now has (with Interstellar Operations, 2026-12-11): ready to build when Daniel wants it.
- C7 (a) DYNAMIC MAPS: elevators that change hex levels between turns (refused today, see C2). (C7 (b), water movement, is N7.)
  C7 (f) BTTT's optional rules to check against our switches (floating criticals and 3+ teams are built): snake-eyes always
  fails, enhanced missile defence, engine explosions on 10+, one-armed prone fire, enhanced flamers; procedural biome maps
  from a seed; step-by-step damage narration.
- TOKEN / SHELL ART (the `INTEGRATION__shell*.py` / `INTEGRATION__token*.py` modules, the `token_*` tools, `survey_mtf.py`,
  `tools/workbench_windows/`, the three token tests): SHELVED, NOT DEAD (Daniel, 2026-12-03: "a side project that we'll still
  need someday hopefully, its just been shelved" for the rules and UI work). Keep it; do not prune it in house cleaning.

---

## 7. REVIEW QUEUE (Daniel's standing order, 2026-10-28)

Work waiting for a higher-level model's review. When a review is done, remove the line and note it in the Change Record.
At the end of every session, add a line here for what was built and mark its Change Record entries "REVIEW PENDING
(higher-level model)".

- **(cr-lowpoly-3050) FIRST DRAFTS FOR TRO 3050 2026-12-24**: `tools/lowpoly_ref.py` `read_mtf` (does any other weapon line still slip through?), the new forms in `tools/lowpoly_generic.py`; Change Record CR-LOWPOLY-3050. NEXT: two blind judges, then the owner.
- **(cr-hydra-keep-range) HYDRA KEEPS THE RANGE 2026-12-23**: `hydra_range.rs` `standoff` (are `KEPT_AT`, `LEAST_FIRE` and `LEAK` fair on a small map, where there is less room to back away?) and `typical_turn`, `hydra.rs` `playout` (`fear` / `feared`); Change Record CR-HYDRA-KEEP-RANGE.
- **(cr-lowpoly-owner-review) LOW-POLY 'MECHS AFTER THE OWNER'S LOOK 2026-12-23**: `tools/lowpoly_generic.py` `rack`, `Extras`, `tipped` (is the mirroring of right-side parts sound for every form?), `lowpoly_sheet.py` (the name clash check); Change Record CR-LOWPOLY-OWNER-REVIEW.
- **(cr-lowpoly-3039) 48 MORE LOW-POLY 'MECHS 2026-12-23**: `tools/lowpoly_sheet.py` (four legs, head pairs), `tools/lowpoly_generic.py` (are the new blocks shared enough, or made for one 'Mech each?); Change Record CR-LOWPOLY-3039.
- **(cr-worked-out-once) FOUR MORE THINGS WORKED OUT ONCE 2026-12-23**: `drawn_route.rs` `Searches` (is a search with more MP right for fewer for every kind of mover it is shared for?) and `Drawing` (does a route rest on anything its key leaves out?), `move_options.rs` `ReachKey` (the same question); Change Record CR-WORKED-OUT-ONCE.
- **(cr-walk-on-speed) WALKING ON, AND THE MOVEMENT SEARCH ON ARRAYS 2026-12-23**: `move_options.rs` `WalkOnKey` (does a walk onto the board read anything about the unit that the key leaves out?), `pathfinder.rs` `Search` (`slot`: can two search states share a number?), `fasthash.rs` `finish`; Change Record CR-WALK-ON-SPEED.
- **(cr-bots-slips) BOTS COUNT SIDESLIPS 2026-12-23**: `slips.rs` (`meets` against `flight::sideslip` and `vehicle_move::sideslip`; is half its life right for a hovercraft stuck in the woods?), `pathfinder.rs` `better_way` and `TURNED_ON_THE_WAY`; Change Record CR-BOTS-SLIPS, CR-HYDRA-SLIPS (is the same weight right for Hydra?).
- **(cr-slip-rolls) EVERY RISKY TURN ROLLS 2026-12-23**: `GroundLimit::behind`, `Battle::ground_limit`, `step_walk.rs` (a drawn route's sideslip rolls), `play_session::route_rolls`; Change Record CR-SLIP-ROLLS.
- **(cr-lowpoly-process) LOW-POLY PROCESS AND JUDGES 2026-12-23**: `reference_art/PROCESS.md`; `tools/lowpoly_judge.py` `result` (is the rule for a locked unit that one judge misses fair?); Change Record CR-LOWPOLY-PROCESS.
- **(cr-mordel-vehicles) MORDEL VEHICLES, PICKER FILTERS 2026-12-23**: `custom_units.js` `pool` / `known` / `hiddenWords`, `lab_types.js` `drawBar` / `source` (does any Source still leave units out without a word?); Change Record CR-MORDEL-VEHICLES, CR-TYPE-MENU.
- **(cr-lowpoly-sizes) LOW-POLY FROM MEASURED SIZES 2026-12-23**: `tools/lowpoly_sheet.py` `study` / `build` (hidden joints dropped for the triangle budget), `lowpoly_posefit.py` (is the pose cost fair?), `reference_art/experiments/LIBRARY_RUN.md` (do the conclusions follow?); Change Record CR-LOWPOLY-SIZES.
- **(cr-tro-hd-models-2) WHITWORTH, SPIDER, STALKER, URBANMECH HD 2026-12-23**: `tools/lowpoly_hd_tro2.py`; `lowpoly_articulate.py` `overlaps` (does testing only pairs that move apart miss anything?); Change Record CR-TRO-HD-MODELS-2.
- **(cr-modify) MODIFY, AND CHANGING YOUR MIND 2026-12-23**: `tt_layer.js` `origin` / `makeBranch` / `abandon` / `backToEnd` (is there a way out of a new timeline that loses part of the battle, or a saved game?), `play.js` `api` (every query queued); Change Record CR-MODIFY.
- **(cr-private-model-scripts) MODEL SCRIPTS PRIVATE 2026-12-23**: `tools/publish_public.py` `PRIVATE_PATHS`; Change Record CR-PRIVATE-MODEL-SCRIPTS.
- **(cr-tro-hd-models) CENTURION AND HUNCHBACK HD 2026-12-23**: `tools/lowpoly_hd_tro.py`, `lowpoly_articulate.py` `rest_overlaps` (are the socket names too generous?), `lowpoly_hd.py` `_chain`; Change Record CR-TRO-HD-MODELS.
- **(cr-watch-cards) TEAM CARDS WHILE WATCHING 2026-12-23**: `play_panels.js` `teamCards`, `teamStep`, `fitTeamCards` (does a redraw ever lose a wing's scroll?), `noSeat` (is every way to watch covered, and no game with a player in it?); Change Record CR-WATCH-CARDS.
- **(cr-rec-teams) REC'S TEAMS TAB 2026-12-23**: `tt_layer.js` `needBots`, `app_height.js` `botLabel`; Change Record CR-REC-TEAMS.
- **(cr-event-lines) ONE LINE PER EVENT 2026-12-23**: `play_report.js` `eventsOf` / `eventText` (does a line of the engine's end up under the wrong event? is anything told early that the old report held back?); Change Record CR-EVENT-LINES.
- **(cr-event-flags) FLAGS 2026-12-23**: `play_report.js` `EV_FLAGS` (a wording of the engine's that they miss); Change Record CR-EVENT-FLAGS.
- **(cr-rec-meddle) MEDDLE 2026-12-23**: `tt_layer.js` `modifySpec` / `aim`, `play_questions.js` `meddleAim`; Change Record CR-REC-MEDDLE.
- **(cr-rec-bars) THE THIRD BAR 2026-12-23**: `tt_layer.js` `PHASE_BAR`, `placeOf`; Change Record CR-REC-BARS.
- **(cr-rec-play) PLAY IN REC 2026-12-23**: `tt_layer.js` `tick`; Change Record CR-REC-PLAY.
- **(cr-rec-look) REC'S LOOK 2026-12-23**: `tt_layer.js` `body.tt-on`; Change Record CR-REC-LOOK.
- **(cr-slow-drag) A DRAG ON A BUSY PAGE 2026-12-23**: `play_map.js` `hold` (does every browser hand over its waiting moves before a frame callback?); Change Record CR-SLOW-DRAG.
- **(cr-report-reopens) THE REPORT AFTER A BATTLE 2026-12-23**: `play_report.js` `outPress` (is there a press that opens the report and is still taken for one outside it?); Change Record CR-REPORT-REOPENS.
- **(cr-commander-elo) THE COMMANDER TOURNAMENT 2026-12-23**: `tools/commander_elo.py` `ratings` (maximum likelihood) and `report` (are the errors, drawn over whole match-ups, the right ones for "which bot is stronger"?); Change Record CR-COMMANDER-ELO.
- **(cr-unit-types) VEHICLES 2026-12-22**: `unit_kind.rs` (does any `match` give a vehicle a 'Mech's answer?), `vehicle_tables.rs` / `vehicle_crits.rs` against TW pp.192-198, `flight.rs` (levels, landing, crash), `pathfinder.rs` (flying cost); Change Record CR-UNIT-TYPES.
- **(cr-unit-types) TW REVIEW, INFANTRY, PROTOMECHS, QUADVEES, LAMS 2026-12-23**: `INTEGRATION__TW_REVIEW.md` against the pages (its first pass was by the session that built the units), `infantry_fire.rs`, `anti_mech.rs`, `proto.rs`, `convert.rs`, `airmech.rs`, and how the merge with the buildings option was settled (`orchestrator.rs`, `pathfinder.rs`, `mech_state.rs`).
- **(cr-mekbay-forces) MEKBAY FORCES, OLD NAMES 2026-12-23**: `custom_units.js` `forceEntries` / `parseForceLink`, `lab.js` `nameHit`, `tools/make_mekbay_units.py`; Change Record CR-MEKBAY-FORCES. Check against the real MekBay server: a force and a link to a saved force that belongs to someone else.
- **(cr-combined-arms) COMBINED ARMS OPTION, UNIT TWINS, SQUAD SIZE 2026-12-23**: `tools/unit_twins.py` (are the limits, 15% men and 25% damage, fair?), `infantry.rs` `with_suits`, `lab_types.js` `sync` / `newcomer` (does a team ever lose a unit it should keep?); Change Record CR-COMBINED-ARMS.
- **(cr-unit-types-page) THE WEBSITE FOR THE OTHER UNIT TYPES 2026-12-23**: `types_choice.rs` (a person's plan applied and taken back: does every view undo it?), `play_types.js`, `lab_types.js`, and `human_bots.rs` `choice`; Change Record CR-UNIT-TYPES-PAGE.
- **(cr-charge-run) CHARGES RUN HEX BY HEX 2026-12-22**: `ranged_combat.rs` `walked_part` / `walk_to` (a run with a step back in it takes any route of its cost: right?), `orchestrator.rs` `set_move_context`, `declare_with_move`; and look at the building pictures ("shots" of the public check run); Change Record CR-CHARGE-RUN.
- **(cr-buildings-hybrid) BUILDINGS FOR EVERY UNIT 2026-12-23**: `hybrid_buildings.rs` (new) and its hooks: `buildings.rs` `goes_in` / `walks_in` (does every caller ask the right one?), `hex_share.rs` `place` (the roof and the inside as one hex), `pathfinder.rs` (the MP down from a floor), `infantry_fire.rs` `behind_walls`, `los.rs` (one building, several floors). With the option off nothing of it runs: `Mech::indoors` is false.
- **(cr-core-buildings) BUILDINGS BY THE CORE RULES 2026-12-22**: `buildings.rs` (new), `hex_geometry.rs` `inside` / `ground` (does anything that measures a distance forget to take the mark off?), `board_parser.rs` `step_xy` / `interiors`, `los.rs` (roof and inside), `orchestrator.rs` `mine_replan`, `domino.rs` `stopped_in_occupied`, `play_session.rs` `careful_option`, `play_questions.js` `setCareful` / `stepEntry`, `play_map.js`, `mapview.js` `applyDown`, `tabletop.js` `changeBoard`; Change Record CR-CORE-BUILDINGS.
- **(cr-standard-tricks) A MEMORY MANAGER FOR THE WEBSITE, NUMBERS FOR WORDS, A FASTER DESKTOP BUILD 2026-12-22**: `small_blocks.rs` (unsafe code: is every size and alignment safe?), `state_key.rs` and `move_eval.rs` `fire_key` (can two different things share a number?), `weapon_rules.rs` `canon`, `equipment.rs` `facts`, `arcs.rs` `any_turret`, `tools/build_fast.py`; Change Record CR-STANDARD-TRICKS.
- **(cr-hydra-gladiator-repeats) HYDRA'S AND GLADIATOR'S REPEATED LOOK-UPS 2026-12-22**: `move_select.rs` `range_profiles` / `set_extra_tn`, `move_eval.rs` `out_of_arc`, `move_attacks.rs` `MoverIndex::table_worth`, `attack_resolution.rs` `arm_aes` (does anything kept outlive a change to the unit?); Change Record CR-HYDRA-GLADIATOR-REPEATS.
- **(cr-bot-repeats) THE OTHER BOTS' REPEATED LOOK-UPS 2026-12-22**: `bttt.rs` `Known`, `move_options.rs` `possible_ends` / `ReachKey` (is anything missing from the key?), `deployment.rs` `Reach`, `attack_resolution.rs` `Gunner`; Change Record CR-BOT-REPEATS.
- **(cr-princess-repeats) PRINCESS'S KEPT FIRE ESTIMATE 2026-12-22**: `princess_fire.rs` `struck` / `struck_at` / `Plan`, `weapon_selection.rs` `ordinary_shot`, `fire_modes.rs` `planned`, `princess.rs` `Footing`; Change Record CR-PRINCESS-REPEATS.
- **(cr-princess-middle) PRINCESS'S KEPT ENEMY VIEW 2026-12-22**: `princess_modern.rs` `Group::stand`, `middles` (can an enemy change during one choice?); Change Record CR-PRINCESS-MIDDLE.
- **(cr-core-seven) SEVEN CORE RULES 2026-12-22**: `orchestrator.rs` (`stand_deciding`, `after_fall_midmove`, `declare_rest`: is the mode kept everywhere?), `electronics.rs` `in_field_hostile_to`, `attack_resolution.rs` `prop_limb`, `play_questions.js` `standNext` / `standPlan`, `tools/rules_cert.py` `code_at` / `parts`; Change Record CR-CORE-SEVEN.
- **(cr-spread-numbers) HIT SPREADS WITH NUMBERS 2026-12-22**: `structure_weight.rs` `Row` / `hit_spread` (is any spread kept past damage?), `multipliers`; Change Record CR-SPREAD-NUMBERS.
- **(cr-shot-quotes) KEPT SHOT QUOTES 2026-12-22**: `fire_modes.rs` `Quote`, `quoted` / `from_quote` / `rates_of` (does anything kept there depend on distance beyond the bracket?); Change Record CR-SHOT-QUOTES.
- **(cr-widest-arc) ONLY THE ARCS THAT COULD WIN 2026-12-22**: `move_eval.rs` `FireSide::best` / `within` (is a wider choice of weapons really never worth less?), `fire_modes.rs` `decide`; Change Record CR-WIDEST-ARC.
- **(cr-weapon-choice-speed) FASTER WEAPON CHOICE 2026-12-22**: `weapon_selection.rs` `best_subset`, `fire_modes.rs` `ordinary_price` / `price_for` (does a kept price outlive what it was read from?); Change Record CR-WEAPON-CHOICE-SPEED.
- **(cr-core-certification) THE CORE CERTIFICATION 2026-12-22**: `rules_cert/` (spot-check entries marked "Read"), `tools/rules_cert.py` (how a change is found: `Code`, `changes`), `engine/core/tests/core_cert.rs`; Change Record CR-CORE-CERTIFICATION.
- **(cr-shared-labels) SHARED HEX NAMES 2026-12-22**: `move_options.rs` `Label` and the keys that use it, `move_select.rs` `closing_fallback` (skips hexes no nearer than the best), `mech_state.rs` `is_aes`, `arcs.rs` `norm_ends_with`; Change Record CR-SHARED-LABELS.
- **(cr-hydra-gear) HYDRA, GEAR 2026-12-22**: `hydra_gear.rs` (`review_stealth` weighs both turns with everyone where they stand; `raises`; `charges`; `aims`), `attack_resolution.rs` where the aim goes in, `forces::closed_xy`; Change Record CR-HYDRA-GEAR.
- **(cr-hydra-lobbed) HYDRA, FIRE FROM OUT OF SIGHT AND ARTILLERY 2026-12-22**: `hydra.rs` `possible_spot_extra`, `artillery_danger` (the share, the shell OR the other weapons), `shell_hex` (heat, arc, friends in the blast), `gladiator_bots.rs` `choose_aim`; Change Record CR-HYDRA-LOBBED.
- **(cr-hydra-come) HYDRA MAKES THE ENEMY COME 2026-12-22**: `hydra.rs` `look_ahead` / `next_exchange` / `Ground` (the coin toss for Initiative, the count of waits), `move_select.rs` `fd_fingerprint` (anything else `future_damage` reads that it misses?), `human_bots.rs` `choose_tag`; Change Record CR-HYDRA-COME.
- **(cr-long-runs-2) LONG RUNS 2026-12-22**: `run_store.rs` (`Store`, `Tally`, `add_piece`), `runs.rs` `results` / `export` / `add_pieces`, `kept_runs.js`, `engine.js` `keepNow` / `openKept`; Change Record CR-LONG-RUNS-2.
- **(cr-long-runs-1) ROUNDING WITHOUT TEXT, RESULTS WITHOUT COPIES 2026-12-22**: `move_select.rs` `round_n` (is the "certain" test right?), `runs.rs` `results`; Change Record CR-LONG-RUNS-1.
- **(cr-saved-map-list) SAVED MAPS IN A MAP LIST 2026-12-22**: `runs.rs` `scenario_of` / `board_label`, `engine.js` `idsOf`, `lab_map.js` (`gridProblem`, `gridParts`, `listedName`); Change Record CR-SAVED-MAP-LIST.
- **(cr-welcome-back) WELCOME BACK 2026-12-22**: `play_report.js` boot (`cameBack`, the address after a resume); Change Record CR-WELCOME-BACK.
- **(cr-results-breakdown) RESULTS BREAKDOWN AND SHARING 2026-12-22**: `runs.rs` `unit_teams` / `breakdown`, `lab_breakdown.js` (tables, columns, `csvCell` / `runCsv`, `runSummary`); Change Record CR-RESULTS-BREAKDOWN.
- **(cr-win-rate-range) RESULTS TAB HONESTY 2026-12-22**: `lab_results.js` `wilson95` / `leadByChance` / `leadText` / `driversText`, `play_report.js` `teamDrivers`; Change Record CR-WIN-RATE-RANGE.
- **(cr-duke) DUKE, MAKAMEK'S BOT 2026-12-19**: `duke.rs` (all of it: the departures list at its top against MakaMek's `src/MakaMek.Bots` at 17ae50d), `princess_fire.rs` `FireControl::sum_all`, the hooks in `gladiator_bots.rs`, `clubs.rs` gate, `lab_options.js` sliders; Change Record CR-DUKE; its shutdown, `heat.rs` `overheat_checks` + `duke::power_request`, CR-DUKE-SHUTDOWN.
- (cr-watch) Watching a bots' battle: `take_human_teams`, the live step feed (`feed_item`, `poll_feed`, playworker feed), `play_playback.js` (pacing, camera, bar, sound hooks): Change Record CR-WATCH; online watchers (relay watch seats, lab_online.js WATCHERS, `onlineWatchBoot`).
- (cr-sound1) Basic sounds, play_sound.js and its calls (play_map.js taps, play_controls.js toggles and Menu, play_panels.js `togglePhys`, play_playback.js hooks): Change Record CR-SOUND1.
- **(cr-sound2) SOUND WIRING 2026-12-17**: `play_sound.js` (`sndBefore`, `sndMapTap`, `SND.seq`, the button listener, select / reselect / press), `play_controls.js` (`act` wraps `act0`), `play_map.js` (one capture click listener). Look at: no press makes two sounds; a drag on the map makes none; nothing here can stop a press (all wrapped).
- **(cr-harden) CODE REVIEW FIXES 2026-12-17**: engine.js pool lock (`estimating`, `job`), `relayCall` timeout, `QUERY_LINE` stale drop, online.js `_raw` / `_part` / `brief`, handler.js watch-seat eviction (`era`) + lab_online.js `watcherFor`, play.js `saveText`, mapview.js `setLabels` and the canvas cap, play_session.rs `units_json` once: Change Record CR-HARDEN.
- **(cr-redraw-clippy) CLIPPY + ENGINE PROFILE 2026-12-17**: CI clippy step, electronics.rs `skip(0)`, move_eval.rs `unavail_hash` (Fx), hit_location.rs `leg_share` table; Change Record CR-REDRAW-CLIPPY. Joined redraws landed (PR 510; K11 re-stamped on Daniel's word). Open: `is_aes` per-mech flag (3.2%), vector growth in the move search.
- **(cr-harden2) HARDENING 2026-12-17**: meta CSP + app_height.js, online.js `relayUrl` guard, lab_online.js join prompt, tests/check_web_csp.py; Change Record CR-HARDEN2. Open: Cloudflare in front for frame-ancestors; relay response headers (a redeploy: ask the owner).
- **(cr-last-zone) 2026-12-17**: `lab_map.js` `zoneOf` / `toggleZoneBox` / `zoneGrid` (Clear removed); check_web_ui phone section; Change Record CR-LAST-ZONE.
- **(cr-hold-touch) 2026-12-17**: `lab_units.js` `wireCommit` (stray / cancel / log), the end of `lab.css` (`.commit` touch-action none); check_web_ui phone section; Change Record CR-HOLD-TOUCH.
- **(cr-status-hides-errors) 2026-12-17**: the end of `lab.css` (error toast, :has rule), `lab_units.js` `wireCommit` (toast tap), `lab_start.js`; check_web_ui phone section; Change Record CR-STATUS-HIDES-ERRORS.
- **(cr-setup-front) FRONT PAGE 2026-12-17**: `lab_units.js` `teamPanel` (title X, centred summary, th-fields), `lab_map.js` `zoneGrid` / `paintZoneGrids` (one grid for both places), `index.html` info-line, `lab.js` `setStatus` (8 s fade), the end of `lab.css` (team box, landscape, status bar); Change Record CR-SETUP-FRONT.
- **(cr-relay-headers, cr-audit-fixes) RELAY HEADERS + AUDIT FIXES 2026-12-17**: relay security headers; relay limits (12 rooms/hour/address, 3000/hour whole relay, 429 with retry); SECURITY.md, dependabot.yml, cargo-audit step; serde_json and zip bumped for 9 advisories. Change Record CR-RELAY-HEADERS, CR-AUDIT-FIXES. Open: GitHub settings (private reporting, Dependabot alerts, branch protection) the owner switches on by hand; relay redeploy.
- **(cr-multislot) MULTI-SLOT ITEMS ARE ONE ITEM 2026-12-17**: table slot counts (double sinks, Bloodhound, Beagle, C3 rows, saws, hoists), one loader list, targeting computer joined; `check_equipment_slots.py`, `multi_slot_items.rs`; Change Record CR-MULTISLOT. Open: the Beagle slot count (Core p.250 prints 1, the unit files carry 2); a site publish to ship it.
- **(cr-walkon-roof) WALK-ON ONTO A ROOF 2026-12-18**: `terrain_rules::walk_on_cost` (no building hex), used by every walk-on site; `building_entry.rs`; Change Record CR-WALKON-ROOF. Open (the owner): may a unit PLACED on a roof at the start (F31) walk roof to roof? A site publish to ship it.
- **(cr-walkon-roof-undone) WALK-ON ROOF ALLOWED AGAIN 2026-12-18**: the building block of `walk_on_cost` removed at the owner's word; `building_entry.rs` reworked; Change Record CR-WALKON-ROOF-UNDONE.
- **(cr-online-leave) LEAVE A DEAD ONLINE GAME 2026-12-18**: Return to setup with the link down offers Leave; Reconnect opens the Lobby box while the loop runs; Change Record CR-ONLINE-LEAVE. Needs a play test (kill the other player's page, Return to setup).
- **(cr-hardened-plasma) HARDENED PSR ANYWHERE + PLASMA RIFLES 2026-12-18**: `has_hardened_armor_anywhere`; Light / Heavy Plasma Rifle rows; `hardened_plasma.rs`; Change Record CR-HARDENED-PLASMA.
- **(cr-quadvee-out) QUADVEES LEFT OUT 2026-12-18**: refused at load like LAMs; `quadvee_out.rs`; Change Record CR-QUADVEE-OUT. Parked: QuadVee mode change (a Section 2 wish when the owner wants them back; asked for again 2026-12-22: stage 13 of `INTEGRATION__UNIT_TYPES_PLAN.md`).
- **(cr-ci-speed) CHECKS ON TWO MACHINES 2026-12-18**: `checks.yml` rust + web jobs, prebuilt cargo-audit, `cache-warm.yml`, `run_checks.py --only/--build-only`, tapped battle capped at 6 turns; Change Record CR-CI-SPEED. Open: the warm-cache time of the next code PR; the owner's picks 4 and 5 were not made.
- **(cr-ci-levels) WEB-ONLY LEVEL, PUBLISH RUNS --full, ONE RETRY 2026-12-18**: `run_checks.py --print-level`, `checks.yml`, `publish_web_lab.py`, `RETRIED`; Change Record CR-CI-LEVELS. Watch the `NOTE: RETRY` lines in the CI logs.
- **(cr-roof-drawn) UNITS ON A ROOF DRAWN INSIDE THE BUILDING 2026-12-18**: the 3D tabletop draws a building DOWN from its roof (`l`); `check_web_tabletop.py` section 5; Change Record CR-ROOF-DRAWN. Needs a site publish. Open: whether a walk-on from the board edge may land on a roof (CR-WALKON-ROOF; the owner is confirming).
- (cr-installfix) Add to home screen box whole on the screen (.dialog.install margin 0); one instruction line per browser; hidden in Firefox on a Mac or Linux. Check the browser tests in lab_start.js.
- (cr-hexlogo) Hex logo and app icons (tools/make_brand_icons.py), manifest start at setup, same-tab play (openPlay, lab-page), Configure help text, "Lab" wording: Change Record CR-HEXLOGO.
- (cr-toammo) 'Mech mortar ammo (the editor and configure window now find it; airburst; shaped charge as the default), MML rounds, Copperhead shells: Change Record CR-TOAMMO. Review: `ammo.rs` `parse_bin` (mortar code regex) / `bin_choices` (MML lists), `hex_munitions.rs` `airburst`, `hex_attack.rs` (the no-immobile test, airburst landing), the `is_homing_round` swaps in `hex_attack.rs` / `artillery.rs` / `fire_modes.rs`, `lab_editor.js` `ammoBase`. Check on the page: a mortar design built in the editor; an airburst volley at a hex with two units in it; a Sniper with a Copperhead bin.
- (cr-ammoui) Ammo names on the play page (Crits tab, bin lists), Configure unit without the Bin column, unit sheet picker overlap, phone team list: Change Record CR-AMMOUI. Review: `mech_state.rs` `loaded_name`, `lab.css` the `.sheet-scroll .picker` reset.
- (cr-heatcfm) Fire! asks first when the plan ends the turn in a heat roll, with the engine's own heat-roll numbers on each unit: Change Record CR-HEATCFM. Review: `heat.rs` `heat_risks` (each modifier against `check_shutdown` / `check_ammo_explosion` / `life_support_hits`), `play_questions.js` `tabHazards` / `fireHeatRisk`, `play_controls.js` `commitNow` (order with the booby trap question).
- (cr-hexpod) Nemesis pods lying in hexes (Daniel's forum ruling) and the pod flags / hex mark on the play page: Change Record CR-HEXPOD. Review: `electronics.rs` `HexPod` / `nemesis_redirect` (`NemesisPull`), `artillery.rs` `homing_payload` (the hex draw), `hex_attack.rs` `shot` (Narc at a hex), `play_map.js` `POD_FLAG` / `podsOf` / `drawHexPods`; check in a real browser.
- (cr-twist) Torso twist and arm flip kept as the unit's state on the play page, the black twist arrow taking its own taps, the rear flip arrow, the plan's twist across targets, the iNarc bin at a hex, query copies in the save: Change Record CR-TWIST. Review: `hex_attack.rs` `chosen_round` (bin first), `play_questions.js` `arrowRing` (`onNow`), `twistReq` / `twistLocked` / `planStance`, `flipArrow`, `plannedStance`; check in a real browser on a PC (far-back camera) and a phone.
- (cr-soon1) Soon plan Batch 1 (ammo bin that runs dry, mortar at a hex, weapon box names, placard boxes incl. own units, TMM colour, Debug info, install manifest and icons): Change Record CR-SOON1. Review: `fire_modes.rs` `decide` bin filter (no test yet), `play_panels.js` `drawDebug` rAF loop, the icons on the published site (a phone install).
- (cr-soon3) Soon plan Batch 3 (part): club pick-up, eject from the ground, facing MP, entry_look, minefield clearing, moved-path lines: Change Record CR-SOON3. Review: `entry_look` (new look query), `Battle.moved_route`, `clear_by_blast`.
- (cr-soon4) Soon plan Batch 3 item 1: stand-up moves and charges drawn from waypoints: Change Record CR-SOON4. Review: `drawn_route.rs` `of_standup`/`of_pick`/`finish_stand`/`finish_charge`, `play_session.rs` `charge_tail`/`way_query`, the page's `chooseAttack`/`chargeAns`. REVIEW PENDING.
- (cr-soon5) Soon plan Batch 4: starting states per unit, C3 on/off, tied ammo bins, command console crew: Change Record CR-SOON5. Review: `setup.rs` `apply_start_states`/`crew2`, `heat.rs` `choose_exploding_bin_with`, `mech_state.rs` `swap_warriors` skills, `play_session.rs` `crew_json`/`pick_bin`, page `bin_tie`, `p38crew`. REVIEW PENDING.
- (cr-soon6) Soon plan Batch 5: crash record in the save, paranoia findings (some fixed), Trust but verify panel, secret declarations option: Change Record CR-SOON6. Review: `play.js` `api1` crash record, `online.js` `inflateCapped`, `custom_units.js` `inflateB64`, `play_questions.js` secret filter. REVIEW PENDING.
- (cr-ammo1) Configure window lists every ammo bin, rounds and a half-load checkbox: Change Record CR-AMMO1. Review: `describe.rs` `unit_bins`, `ammo::halve_bin`, `setup.rs` ":half" key. REVIEW PENDING.
- (cr-soon2) Soon plan Batch 2 (part): TC aimed shots at moving targets, vibroblade / retractable blade modes, spikes on person charges, shield question and Automatic mode: Change Record CR-SOON2. Review: `declare_raise` ask-then-stub order, `Adjuster.aim_mobile`.
- (cr-beta) The immediate closed-beta items (back-turn-back routes, the report over a fire question, REC panels at a past step, `ammo_options.rs` ported, the Help notes switch, the BattleROM / Modify names): Change Record CR-BETA. Review: `drawn_route.rs` `chain_back` / `reach_back` / `finish_with` (every arrival facing kept: cost on long routes), the `TT.enter()` wrapper around `chrome()`, the browser checks (not run in the session that built it).
- (cr-pods) Ammunition names in Configure unit (Narc pods named as pods, the TAG note in a tooltip): Change Record CR-PODS. Review: `lab_options.js` `nameOf` (a pod bin is told by its "explosive" choice).
- (cr-walkon) The Core Rulebook deployment walks each team on from its own side: Change Record CR-WALKON. Review: `runs.rs` `Plan::zones` "rulebook", `lab_map.js` (zone grids live in that mode, Place off), old saved runs with no `zone_mode` (`lab_results.js` reads them as "rulebook").
- (cr-k10z) Report a problem opens above the Viewer (z-index floor): Change Record CR-K10Z. Review: `lab_units.js` `raiseWindow` and `data-z-min` on `#report` in `index.html`.
- (cr-audit) Gripe list audit and trim (docs only): Change Record CR-AUDIT. Review: a sample of the removed DONE / STALE verdicts against the code (the per-item table is in the project's shared files, `battlerom/gripe-list-audit-2026-12-12.md`).
- (cr-p34) Twist or flip just before TAG for a person's units (Core p.53), the curved arm-flip arrow wherever twists are offered, the FLIP flag on the map: Change Record CR-P34. Review: `tag::twist_stances` / `declare_stance`, `play_session.rs` `tag` (stances) and the flip in the fire declaration, `hex_attack::ARM_FLIP`, `play_questions.js` `drawTagStanceArrows` / `flipArrow`. Keeper K11's page half has not run yet (no browser in that session).
- (cr-report) Report a problem back on the front page, in the Viewer's bar and the play page's Menu, filling in the GitHub issue: Change Record CR-REPORT. Review: `web/bug_report.js` (`browser`, `url` cut order), `lab_results.js` `openReport` / `labReportFacts`, `play.js` `problemCard`; keeper K10 not yet run.
- (cr-inapp) Open-in-your-browser notice for apps' built-in browsers (Messenger link bug): Change Record CR-INAPP. Review: `web/coi.js` `inAppName` / `notice`, `web/engine.js` `playStart`. Still to try on a real phone in Messenger.
- (cr-e2) Code review group E, last four (results unchanged on all 81 reference scenarios): move-scoring planners keep the weapon list, quick AES and shield name checks, no table copy in `legate::combine`, parsed setup kept between battles, browser coordinator in its own worker (not yet checked in a real browser): Change Record CR-E2. Review: `fire_modes::Planner::weapons_of`, `scenario::parsed_parts`, `web/worker.js` "call".
- (cr-e) Code review group E (speed, results unchanged on all 81 reference scenarios): borrowed Mech in physical options, cached arc classes, allocation-free FireSide memo lookup, leg-cover setting hoisted, replay log kept once, LOS shade answers reused, board caches cleared once per ring: Change Record CR-E. Review: `physical::build_opts`, `move_eval::Classes::of`, `FireSide::score` / `unavail_hash`. E6, E7, E8, E10 done in CR-E2.
- (cr-s) Code review group S (stability): online switches wait for your own question, numbered play queries, build check in the online hello, zone walk-on, closing games, NaN-safe sorts, seed reading, relay random codes, 8 MB play stack: Change Record CR-S. Review: `play_session.rs` (`Game::close`, `query`), `fcmp.rs`, `dice::parse_seed` / `parse_sim`, `lab_online.js` `buildProblem`, `online_relay/handler.js`.
- (cr-gb3) Forced withdrawal (Core p.230) with the Core crippled list (p.228), switch FORCED_WITHDRAWAL off by default (Daniel: "Core list, switch off"): Change Record CR-GB3. Review: `withdrawal.rs`, the hook in `move_options::movement_options_snap`, `orchestrator::phase_movement` / `phase_end` / `after_phase`.
- (cr-gb) Physical weapons may use the punch or kick table at +4 (p.81); a damaged physical weapon is not offered; retractable blade punch crit check and blade loss (p.195, always extended); composite / reinforced structure in explosions (p.205): Change Record CR-GB. Review: `physical::weapon_options`, `physical_gear::blade_punch`, `damage_resolution::apply_explosion`.
- (cr-ga) Narc missiles fire indirectly at a Narc-podded target with no spotter (Core p.70, p.193); optional Initiative Die switch INITIATIVE_DIE, off (Core p.39); Core foliage and the two Gauss minimum ranges checked, nothing to change: Change Record CR-GA. Review: `attack_resolution::prepare_declaration` (Narc block), `electronics::control_for`, `fire_modes::kind_options`, `forces::turn_initiative_order`.
- (cr-ga1) Ice +1 PSR in hex, ice over water as ground, thin snow recognized and deep snow refused, map fire hexes burn and fires count as light smoke (Core pp.123-124, errata v0.1): Change Record CR-GA1. Review: `piloting_rolls::ice_modifier`, `terrain_rules::prepare_board`, `hex_attack::set_fire`, `orchestrator::start_battle_with`. Not built: Core snow heat bonus, avalanche, deep snow, open water under ice.
- (cr-a3) Level 1 Foliage switch LEVEL_1_FOLIAGE, on (TO:AR p.34; Daniel "One level, switch on"): Change Record CR-A3. Review: `los.rs` `woods_height`, `terrain_rules::prepare_board`.
- (cr-b) Code review fixes, group B (B1 PSR damage now/phase start, B2 no foot PSR modifier, B3 rear transfer, B4 DFA prone -2, B5 DFA held fall, B6 head hits from falls, B7 stand-up PSR, B8 blown-off limb not damage, B9 unconscious auto-fail, B10 floating TAC): Change Record CR-B. Review: `piloting_rolls.rs` (DamageState, psr_auto_fail, dfa_holds_fall), `damage_resolution.rs`, `dfa.rs`, `orchestrator.rs` end-of-move after standing.
- (cr-weapons-list) Weapons list (List mode) as a window in the left wing's area, wing shut while it is up (play_panels.js `#wlistbox`): Change Record CR-WEAPONS-LIST.
- (cr-2d-roads) 2D map roads joined between hexes (boardart.js): Change Record CR-2D-ROADS. Open: bridges are drawn in neither the 2D map nor the 3D tabletop; the board export sends only a feature's first parameter, so road and bridge exits (`road:1:36`) are guessed from the neighbours.
- (cr-line-width) Range rings, arc lines, reach borders, path and outlines capped at LINE_SCALE_MAX (`lsc`): Change Record CR-LINE-WIDTH.
- (cr-drawmap-governor) Map marks cheaper (drawReach as paths, off-screen hexes left out, one tap listener, cheaper projection) and the 3D quality no longer counts the page's own drawing as chip time (`MV.busy`): Change Record CR-DRAWMAP-GOVERNOR. Next step if needed: an incremental marks layer.
- (cr-rules-gaps) Seven rules gaps (shield wear, quad kick/punch tables, superheavy foliage, heavy flamer ammo 5 a shot, fall-from-above height, Partial Wing per-hit loss, chain whip grapple): Change Record CR-RULES-GAPS. Review: `physical_gear.rs` (shield_absorb, wear), `grapple.rs`, `physical.rs` quad tables, `domino.rs` fall_from_above_damage. Open: a person's button to RELEASE a grapple by spending MP; lance AP has no effect on a shield (p.196); bots ignore the grapple when picking targets.
- (cr-a) Code review fixes, group A (A1 immobile TMM added, A2 +6 band, A4 indirect fire keeps water cover, A5 water blocks at its surface): Change Record CR-A. Review: `attack_resolution::target_tmm` callers (does any caller expect the old replace?), `spotting::sight` (cover stripped for every spotter use, Hydra's included), `los.rs` surface level for a hex that has both woods and water.
- **(s43-p39a) P39a TACTICAL OPERATIONS EQUIPMENT BUILD 2026-12-10**: `chaff.rs`, `booby.rs`, `mine_dispenser.rs`, `c3em.rs` (new), `tag.rs` (`device_step`, Recon Camera), `electronics.rs` (`control_for`: heat-seeking / ftl / arad; EW equipment), `equipment_systems.rs` (`comms_tons`), `attack_resolution.rs` (chaff screen, FTL one location), `play_session.rs` (`device`, device rows, booby box), `human_bots.rs`, `orchestrator.rs`, `heat.rs`, `mechsim/equipment.json`, `play_*.js` (devices on the grid, booby confirm), tests `to_missiles.rs`, `to_devices.rs`. Change Record 2026-12-10 P39a. Check: the page itself (stripes, grid boxes, red button) has never been played.
- (s43-p39g) Start an online game from a saved game: Change Record P39g. Review: `timeline.rs` `check_resume` (the first decision after the replay; a bot team's unit deciding between the last answer and the waiting question is already the person's), `lab_online.js` saved messages, `play_report.js` `startOnline` `saved`.
- (s43-p39f) Automatic reconnect: Change Record P39f. Review: `online.js` `_auto`, `_autoHost`, `_autoGuest` (races when both sides re-offer / answer), the relay's `reoffer` and token.
- (s43-p39e) To-hit numbers in G.A.T.O.R. order: Change Record P39e. Review: the item split in `attack_resolution.rs` (does every lump have a name?), `tn_parts::letter`, the leftover line.
- (s43-p39d) C3 Remote Sensor Launcher (TO:AUE p.111): Change Record P39d. Review: the Slave room count in `c3rs::has_room`, the 3-turn life, whether the network choice should stay on the weapon grid's mode button, the sensor symbol (never seen in a browser).
- (s43-p39c) Last played game's results linger in the Lab Results tab (`bm_last_played`): Change Record P39c. Review: storage-full fallback; whether a batch run should linger too.
- (s43-p39b) Tactical Operations missile rounds (tandem, swarm, magnetic pulse, Bola, incendiary, mine clearance), the fire-phase heat widget, probe brightness, depth-0 water: Change Record P39b. Review: the swarm secondary to-hit and AMS handling, the incendiary fire stand-in.
- **(s43-p38b) P38b PHYSICAL ATTACKS AT ANY TIME 2026-12-09**: `play_session.rs` `common_tools` "phys_look" (+ the exemptions in `play_session.rs` / `seat_link.rs` / `play.js` `isLook`), `play_tabs.js` `p38phys` / `p38physLook`, test `a_units_own_physical_attacks_can_be_looked_up_at_any_time`.
- **(s43-p38i) P38i NETWORK LINES, DRAG SET-UP, ARC, PSR LABELS 2026-12-09**: `c3.rs` `map_links`, `play_session.rs` (`c3_to`, `no_arc`), `play_map.js` `drawNetLines`, `lab_options.js` `drawC3`, `play_panels.js` `isTagItem`, `battle.rs` `psr_unit`, `piloting_rolls.rs` `roll_psrs`. Change Record 2026-12-09 P38i.
- **(s43-p38l) P38l C3 TREE RULES + NOVA BV 2026-12-09**: `c3.rs` `illegal_links`, `master_computers`, `nova_bv_increase`, `degraded`; `tests/c3_rules.rs`, `tests/c3_nova_bv.rs`. Change Record 2026-12-09 P38l.
- **(s43-p38o) P38o ECM FLARE FOR ARTEMIS / NARC 2026-12-10**: `play_fx.js` (`fxHot`), `play_session.rs` (`artemis`, `narc`), `tests/check_web_fx.py`. Change Record 2026-12-10 P38o.
- **(s43-p38p) P38p APOLLO SATURATION AS A HEX ATTACK 2026-12-10**: `hex_attack.rs` (`rounds`, `saturation_hit`), `fire_modes.rs`, `attack_resolution.rs`, `tests/apollo_saturation.rs`. Change Record 2026-12-10 P38p.
- **(s43-p39) P39 DEPLOYMENT REWORK + BRIDGE PARKED 2026-12-10**: `orchestrator.rs` (`deploy_zones`, `place`), `engine/lab/src/runs.rs` (`zones`, `rotation_cycle`, `place_of`, tests), `lab_map.js`, `lab.js`, `index.html`, `config.json` (`DEPLOYMENT_PLACED` false), `parked/megamek_bridge/`, `run_checks.py`. Check: walk-on default vs the 2026-11-19 placed call; Rotate order (see Change Record P39).
- **(s43-p38r) P38r BOMBAST START-CHARGED SETTING, APOLLO AMS HEAT 2026-12-10**: `bombast.rs` (`attach`), `stubs.rs`, `hex_attack.rs` (`saturation_hit`), `battle.rs`, `attack_resolution.rs`, config + notes + options registry, tests `bombast_charge.rs`, `apollo_saturation.rs`. Change Record 2026-12-10 P38r.
- **(s43-p38q) P38q BOMBAST / CAPACITOR AUTO-CHARGE, HAG FLAK, iNARC ECM-HAYWIRE-NEMESIS PODS 2026-12-10**: `bombast.rs`, `capacitor.rs`, `fire_modes.rs`, `electronics.rs`, `ammo.rs`, `artillery.rs`, `play_session.rs`, `play_panels.js`, `play_controls.js`, tests `bombast_charge.rs`, `inarc_pods.rs`. Change Record 2026-12-10 P38q.
- **(s43-p38n) P38n FIELD EFFECTS 2026-12-10**: `play_fx.js` (new), `play_map.js` (`drawNetLines`), `play_questions.js` (`drawMap`), `play_panels.js` / `play_controls.js` / `play.js` (Options `fx`, `fxb`), `play_session.rs` (`ecm_r`, `probe_r`), `tests/check_web_fx.py`. Change Record 2026-12-10 P38n. Check: the look on a real phone, on bright and cluttered maps; effect strength; the options.
- **(s43-p38m) P38m NETWORK EDITOR + AUTO-CONFIGURE 2026-12-09**: `lab_options.js` (`drawC3`, `c3e*`), `lab.js` (`c3Increase`), `lab_units.js`, `lab.css`, `describe.rs` (`unit_c3`), `tests/check_web_c3.py`. Change Record 2026-12-09 P38m. Check: the editor on a real phone (drag inside the taller window), Auto-configure on a real company, a two-computer Master from the library.
- **(s43-p38h) C3 MASTER AS TAG 2026-12-09**: `tag.rs` `is_tag_name` (a master of either kind, not Slave / C3i / Emergency Master), keeper K9, `tests/c3_master_tag.rs`. Change Record 2026-12-09 P38h.
- **(s43-p38g) P38g ADVANCED SEARCH 2026-12-09**: `custom_units.js` (`readFacts`, `factsOf`), `lab_units.js` (`weaponLabel`, `nameKey`, `wlistHtml`, `advNeedsFacts`), `describe.rs` (canonical equipment names), `catalog.rs` list number 10. Change Record 2026-12-09 P38g.
- **(s43-p38c3) P38c NOVA CEWS 2026-12-09**: `equipment_systems.rs` (`nova_*`, `apply_wanted_nova`), `c3.rs` `Kind::Nova`, `electronics::is_ecm`, `smoke::PROBE_RANGES`, `play_session.rs` (`nova_link` / `nova_reset`, `nova` in `equipment_json`), `play_panels.js` `tabNova`, `play_controls.js` `novaSwitch`. Rules from Daniel's paste + MegaMek; check against Interstellar Operations when indexed. Change Record 2026-12-09 slice 3.
- **(s43-p38d) P38d PLAY_TABS.JS FOLDED INTO THE PAGE FILES 2026-12-09**: `play_panels.js` (tab pages, wings, inspector, `tabAct`), `play_questions.js` (`tabHazards`, `hazardList` over `routeHazards`), `play_controls.js` (`warnText` over `planWarning`; the dead `wtab` / `whead` / `itab` / `ictx` cases), deleted dead code (`TABS`, `INSP_*`, `inspHtml`, the old Unit / Target / Move / Weapons / Heat pages, `critsHtml`, `weaponModesHtml`, `weaponsTab`, `armorTab`, `ammoText`, `isDistant`). Look at: the p38 -> tab renames (53 names, `tab*` / `TAB_*`), the flick on a wing header no longer does anything (it changed a tab list nothing drew).
- **(s43-p38c) ACTIVATED GEAR, SLICE 1 2026-12-09**: `equipment_systems.rs` (`ACTIVATED`, `kind_on`, `has_activated`, `set_activated`, `apply_wanted_activated`, `ecm_live`, `end_turn`), `player_choices.rs` (`activated`), `play_session.rs` (`apply_switches` "activated", `equipment_json` `activated`), `play_panels.js` `tabActivated`, `play_controls.js` "sw-act", test `tests/activated_gear.rs`.
- **(s43-p38a) P38a WEAPON DESTROYED FROM THE ENGINE 2026-12-09**: `play_session.rs` `units_json` (`destroyed`, `jammed` on each weapon row), `play_tabs.js` `p38wDead`.
- **(s43-tabslive) THE P38 TABS LIVE 2026-12-09**: `play_tabs.js` (was the mockup's `p38.js`), its styles in `play.html`, `play_session.rs` `units_json` (`armor_kind`, `structure_kind`), the file lists (`lab/src/main.rs`, `build_web_lab.py`, `publish_web_lab.py`, `make_tabs_mockup.py`), the grips (`rgrip`, `ihead` tap), no title bars, the action bar's fit.
- **(s43-flush) FLUSH IN THE FIRING PHASE + WINGS / ACTION BAR + P30 2026-12-09**: `heat.rs` (`expected_end_heat`, `extra_cooling`, per-turn reset), `player_choices.rs` (`coolant_pod`, `heat_tolerance`, `fire_engine_hits`), `equipment_systems.rs` (`use_coolant_pod`), `attack_resolution.rs`, `play_session.rs` (`end_phase`, `equipment_json`, `apply_switches`), `play_controls.js` (`coolantRow`, `radicalRow`, `flush`), `play_questions.js` (`end_phase`), `play_panels.js`, `play_report.js`, `play.html`, `lab_start.js`, `tools/build_web_lab.py`, `tests/check_play.py`. Look at: the unforeseen-heat test (outside heat is counted for the whole turn, including the movement phase's fire / Inferno hex heat).
- **(s43-bars) PINNED UNIT BARS + TABS MOCKUP v3 2026-12-09**: `play.html` (`#selbar`, `#actbar`, `.mbar`, inspector `--ih` / `--ihf`), `play_panels.js` (`chrome`, `layoutPanels`: insets, camera widget, inspector anchor), `tt_layer.js` (`fitReport`, Inspect copy), `tests/check_web_play.py`; mockup `p38.js` / `p38.css` / `index.html` v3 (five tabs, Hex "you can also", armour chunks from the log, crit slots, heat hazards, weapon controls).
- **(s43-tabs) TABS MOCKUP v2 2026-12-08**: `reference_art/battlerom_ui/tabs_mockup/` (`p38.js`, `p38.css`, `mock_engine.js`, `index.html`, `recording.json`), `tools/make_tabs_mockup.py`, `tools/record_play_game.py` / `.js`. Mockup only (the live page is unchanged); review p38.js as the code to port.
- **(s43-keepers) KEEPERS 2026-12-08**: `INTEGRATION__KEEPERS.md`, `tests/check_keepers.py` (parse, fingerprint, suite membership, dropped ids vs origin/main, tombstones, `--stamp` / `--daniel`), `engine/core/tests/keepers.rs` (K1-K3), the K markers in `check_web_hexfire.py`, two tests made strict (`homing_hex.rs`, `hex_attack.rs`), `run_checks.py`. Check: that each keeper's test really pins Daniel's words (not a weaker reading); whether the brace-matching body extractor can be fooled by a `{` in a string; whether K5-K8 should get end-to-end tests like K1.
- **(s42-pick) PLAY TEST ROUND 2026-12-07** (homing report hold, TAG Next target, Back up, unit picker columns / account list / advanced search): `play_report.js`, `play_panels.js`, `play_controls.js`, `play_questions.js` (`pickDest`), `lab_units.js`, `custom_units.js`, `lab.css`, `describe.rs` (`chassis`, `model`). Check: Back up on a quad, the account list on a phone.
- **(s42-tagfree) TAG AT A BARE HEX 2026-12-07**: `tag.rs` (`hex_use`, `hex_targets`, `designate_hex`), `spotting.rs` (`HexSpot.tag`), `artillery.rs` (`HomingCand.hex`), `play_session.rs`, `play_questions.js`, `play_panels.js`, `play_report.js`. Check: a mined hex with LRM 20s, Thunder ammo, an online game.
- **(s42-homingq) HOMING QUESTION + BLIND FIRE** (2026-12-06): `artillery.rs` (`homing_payload`, `homing_candidates`, `resolve_homing`), `attack_resolution.rs` (`run_ranged_phase`), `hex_attack.rs` (`fire_with`, `blind_homing_weapons`), `play_session.rs` (`Screen::homing_target`), `play_questions.js` (`HANDLERS.homing`), option `HOMING_BLIND_FIRE`. Check: distant homing over a turn, the question online.
- **(s42-wiring) WIRING INDEX + CROSSED-WIRES CHECK** (2026-12-06): `tools/web_wiring.py`, `INTEGRATION__WIRING.md` (generated), `tests/run_checks.py`, `CLAUDE.md`. Open: Daniel's call whether a per-function reads / produces list is worth building.
- **(s42-view) PLAY PAGE VIEW ROUND** (2026-12-06): `play_panels.js` (`layoutPanels`, `drawSelCard`, `drawDebug`, `drawIds`), `play_questions.js` (`drawLosShade`, `drawRings`, `drawArcLines`, `drawShotLine`), `play_map.js`, `play_controls.js`, `mapview.js` (`camInfo`), `play.html`, `play_session.rs` (`los_from`), `tests/check_web_view.py`. Open: Daniel's play test of the rings and the shade.
- **(s42-bug5) BV OF CUSTOM UNITS / READY FLAG ON CHIPS** (2026-12-06): `lab_editor.js` (`askMissingBv`, `fillMissingBv`), `lab_units.js` (`drawStrip`, `paintReadyFlags`, `drawTeams`), `lab.css`. Open: Daniel's two-window play test.
- **(s42-bug4) ONLINE READY / LOBBY ROSTER / REPORT / NEXT TARGET / NEXT UNIT / STRIKE / AMMO TN** (2026-12-05): `lab_units.js`, `lab_online.js`, `index.html`, `lab.css`, `play_panels.js`, `play_controls.js`, `play_questions.js`, `play_report.js`, `tt_layer.js`, `play.html`, `fire_modes.rs` (`decide`), `play_session.rs` (`weapon_rows`, `apply_weapon_settings`), tests `check_web_fireui.py`, `check_web_online.py`, `check_web_boost.py`, `check_web_play.py`. Check: Next target's order against Daniel's meaning of "Base TN close to far"; the report's bottom edge on a real phone and a short landscape screen; the bin / mode interplay for weapons with several munitions (a mode pick clears a bin pick); the Strike twist fallback on a real game.
- **(s42-log) DIAGNOSTIC LOG + OPPONENT VIEW** (2026-12-05): `lab_log.js` (new), `lab_online.js` (`applyLocks` no longer forces the own team; add guards), `index.html` / `lab_start.js` (Menu items), `main.rs` `PAGES` 30. Open (round 3, needs Daniel's log): the Source list closing, lists springing back, a unit added by itself on the host.
- **(s42-onlinebug2) ACCOUNT-LOAD REDRAWS** (2026-12-04): `custom_units.js` (`changed`, `draw`: Source list and linked table not rebuilt per tick), `lab_units.js` (`drawAddTo`, `drawBrowser` scroll). Open: the host's main-page bounce (Units page, ~1.5 s after scrolling) is not reproduced; get Daniel's answers (Change Record).
- **(s42-onlinebug) ONLINE LOBBY BUG HUNT** (2026-12-04): `lab.css` (the Online box no longer forced open), `lab_online.js` (box closes on connect / outside click / Escape), `lab_units.js` (`drawTeams` keeps the page's scroll, `drawStrip` no longer `scrollIntoView`). Check: the Lobby status is still easy to find with the box closed.
- **(s42-playtest) PLAY-TEST FIXES** (2026-12-03): `fire_modes.rs` (no artillery plan against a unit), `hex_attack.rs` (`effective_round`, distant shot at a hex), `artillery.rs` (`announce_at`), `spotting.rs`, `play_session.rs` (Spot count, weapons tab), page `play_panels.js` (`tabHtml`, idle slots), `play_questions.js` (TAG), `tabletop.js`. Check: the three updated reference battles; bots' artillery (hex aiming for bots is open); TAG on screen; Flush colours.
- **(s40-fireorder) FIRE ORDER (P21 b)** (2026-12-03): `attack_resolution.rs` `run_ranged_phase` (lazy pick via `RangedBot::fire_slot`), `human_bots.rs` (`fire_slot`, `Decision::FireOrder`), `play_session.rs` (`fire_order` question, `fire_plan`, `declared` list), `battle.rs` (`fire_declared`), page `play_questions.js` (`foReq`, `foSelect`, `syncDeclared`), `play_controls.js`; checks `check_web_fireorder.py`, `check_play.py`. Check: the bots' order and every reference battle unchanged; the plan riding on the pick; dice still drawn at declaration (only hidden from the page).
- **(s41-d8) A FASTER CHECK SUITE** (2026-12-03): `tests/run_checks.py` (`build_everything`, `CARGO_TEST_ARGS`, the website group on its own worker, `TIMES` line), `engine/Cargo.toml` (the `checks` profile for `cargo test`: check that dropping fat LTO there loses nothing you care about, and that the two website failures seen with `--web-beside` (check_web_play, check_web_ui) were load and not real races).
- **(s40-prune2) SWITCH PRUNE, ROUND 2** (2026-12-03): the Cluster Hits Table built in (`damage_resolution::CLUSTER_SHOTS` / `CLUSTER_HITS`, generated from the old setting; `Config`'s cache removed), `FOE_CHOICE` and `ESCALATING_CYCLE_ON_ODD_TURNS` built in, the Lab's Options tab down to 11 settings (`HIDDEN_FOLDERS` in `tools/make_options_registry.py`), the seed box blank on every visit (`lab.js` restore). Check the table against Core p.74 once by eye. Change Record 2026-12-03 "SWITCH PRUNE, ROUND 2". REVIEW PENDING.
- **(s40-prune) SWITCH PRUNE, ROUND 1** (2026-12-03, Daniel's calls): 73 settings removed from `engine/defaults/config.json`; `move_select.rs` (`RATIO_EPSILON`, `SEARCH_STARTS`, fixed grid spin, no Short-Short, no if_then branch), `legate.rs` (guards gone, lifetime always), `attack_resolution.rs` (cluster pooling removed, `AIMED_SHOT_LOCATION` constant), `move_attacks.rs` / `play_session.rs` / `hydra.rs` / `clubs.rs` (charges, DFA, clubs always allowed), `setup.rs` / `ams.rs` (constants), `bridge.rs`, `tools/make_options_registry.py` (`LOCKED`), `lab_options.js` (locked rows). Check that every removed branch was dead on the defaults (reference battles unchanged) and the record `INTEGRATION__RETIRED_SWITCHES.md` against the old Python. Change Record 2026-12-03 "SWITCH PRUNE". REVIEW PENDING.
- **(s40-cleanup) HOUSE CLEANING** (2026-12-03): the page split (`play*.js`, `lab*.js`: check that no part relies on another part's function at load time beyond what the acorn check covers, e.g. a `const` used by a later part's top-level code before an event), the packed-records helpers in `tools/trial_records.py` and the tools moved onto them, the 15 removed Rust functions. Change Record 2026-12-03 "HOUSE CLEANING". REVIEW PENDING.
- **(s38-p18) PLAY PAGE FLAWS, BATCHES 1 AND 2** (2026-12-01; batch 2: `inspHtml` / `INSP_TABS`, `drawSelCard`, the action bar's scale in `layoutPanels`): `play.js` (action bar in both layouts, wings as panel columns, `strikePick` heat arithmetic, `releaseLog` movement events, WASD, map-controls toggle, black current-facing arrow, quieter arcs, report lines cleared on close), `play.html` (CSS), `mapview.js` and `tabletop.js` (camera glide). Check the wing layout at odd window shapes, and that the glide never fights a hand on the camera.
- **(s40-hexattack) A HEX IS A TARGET IN THE FIRE PHASE** (2026-12-03, P20): `hex_attack.rs` (new), `los.rs` (`trace_los_to_hex`, p.58 rule), `split_fire.rs` (`Aim`), `spotting.rs` (a spotter may spot a hex), `attack_resolution.rs` (`RangedBot::aim_of` / `next_secondary_aim` / `hex_declaration` / `choose_spot_aim`, fire at the end of the phase), `orchestrator.rs`, `human_bots.rs`, `play_session.rs`, `bridge.rs`, `play.js`; tests `engine/core/tests/hex_attack.rs`, `check_web_hexfire.py`. Check: the to-hit pieces against Core pp.58, 64, 66, 70, 182-183, 193; fire thresholds p.123 / p.136; that the bots never reach a hex (68 reference battles unchanged). Not built: damage to a building, rapid fire / capacitor shots at a hex, arc lists in the hex weapon rows.
- **(s40-spotaction) SPOTTING AS AN ACTION, TAG ONLY WHEN IT HELPS** (2026-12-03, Daniel): `spotting.rs` (person's spotting action, `tag_helps_team`), `play_session.rs` (`spotters` / `spot` queries, `spots` in the target question and preview, no spot question), `human_bots.rs` (TAG gate), `attack_resolution.rs` / `battle.rs` (`ranged_acted`), `play.js` (Spot toggle on the action bar and in the inspector; hazard-bar outline; warning; the bar's order), `play.html` (bar CSS); `attack_resolution.rs` (automatic no-fire spots; 'Mech mortar with line of sight through a spotter, `Adjuster.mortar`); tests `hex_attack.rs`, `check_play.py`, `check_web_spot.py`. Check: p.70 terms in `spot_terms`; that a person cannot get a spot's benefit without its +1 (a unit that fired cannot spot); TO:AUE p.136 mortar choice (partial cover ignored in the comparison).
- **(s39-ammo) THE REST OF THE CORE AMMUNITION OPTIONS** (2026-12-02): `hex_munitions.rs` (fire, smoke IV, inferno IV, minefields), `fire_modes.rs` (flak, hex-effect plans, thunder missile TN), `damage_resolution.rs` (acid), `electronics.rs`, `ammo.rs` (bin choices), `smoke.rs` (thinning), `heat.rs`, `hazards.rs`, `attack_resolution.rs` (landing), `bridge.rs` (state), `lab.js` (labels), test `ammo_options.rs`. Check: a person firing each round on the play page; whether bots mishandle a unit loaded with them.
- **(s39-armor) ARMOR TYPES TO THE BOOK (Core pp.201-202), REACTIVE ARMOR BUILT, JUMP TINT = MEGAMEK RED** (2026-12-02): `armor_rules.rs`, `damage_resolution.rs` (`reactive_crit_roll`), `attack_resolution.rs` (`tac_check`), `mech_state.rs` (`Impact`, `Hazard` damage types), `piloting_rolls.rs`, `hazards.rs`, `play.js`, test `armor_types.rs`. Check: the reactive critical second roll on a real battle log, and AX missiles / stealth armor / fire-hex heat (not built or not re-checked).
- **(s39-boost) MASC / SUPERCHARGER CHOSEN WITH THE DESTINATION, HAZARD POP-UP ABOVE COMMIT, LASER INSULATOR** (2026-12-02): `play_session.rs` (`move_view` / `with_boosts` / `boost_named`, `Screen::movement` + `movement_once`), `equipment_systems.rs` (`roll_chosen_boosters`, `run_mp_by_boosters`), `orchestrator.rs` (`person_boosts`, `take_boost_failures`), `human_bots.rs`, `electronics.rs` (`attach_laser_insulators`), `attack_resolution.rs`, `play.js` (`moveLuck`, `boostPlan`, `confirmMove`, orange tint), tests `boost_choice.rs`, `laser_insulator.rs`, `check_web_boost.py`. Check: a re-asked move after a failed roll on a real game, and the insulator on a real unit (none in the library).
- **(s39-fx) FIRE, MINES AND SMOKE DRAWN AND KEPT IN THE REPLAY** (2026-12-03): `history.rs` (`effects`, a step's `fx`), `play_session.rs`, `mapview.js` / `tabletop.js` / `play.js` / `tt_layer.js` (sprites, damage box, hazard sign), `check_web_hexfire.py`, `check_web_replayfx.py`, `run_checks.py` (parallel web checks). Change Record 2026-12-03. REVIEW PENDING (higher-level model).
- **(s39-teamui) TEAM-BUILDING DETAILS** (2026-12-03): `lab.js`, `custom_units.js`, `lab.css` (All source, lit rows, rows stay ticked, Previous / Next unit, packed lists), `play.js` / `play.html` (JUMP chip on the MP widget). Change Record 2026-12-03. REVIEW PENDING (higher-level model).
- **(s39-screens) COOLING = TOTAL DISSIPATION, OUTLINED REPORT NAMES, LOADED AMMO ON THE WEAPON LIST, P20 HEX TARGETING PARKED** (2026-12-03): `play_session.rs`, `history.rs` (`sinks` = total dissipation), `play.js`, `play.html`, `check_web_hexfire.py`. Change Record 2026-12-03. REVIEW PENDING (higher-level model).
- **(s38-frame2) FRONT PAGE, SECOND BUILD** (2026-12-02): `custom_units.js` (two accounts, picker Source), `lab.js`, `lab_online.js`, `online.js` (`rewindTo`), `play.js` (answer order in `api1`, online save and return, `gseq`), tests `check_web_custom.py` / `check_web_online.py` / `check_web_ui.py`. Check on real devices: the online return (a phone with the screen off, a browser that drops the game tab), the window where an answer is saved but not yet sent, MekBay start-up loading beside an open MekBay tab, and the Mordel once-a-day refresh against the rate limit.
- **(s38-frame) BATTLEROM FRONT PAGE** (2026-12-02; no new capabilities): `index.html`, `lab.css`, `lab.js`, `lab_online.js`, `tools/make_lab_demo.py`, the checklist `INTEGRATION__BATTLEROM_UI_CHECKLIST.md`, `tests/check_web_ui.py` / `check_web_online.py` / `check_web_custom.py`. Check on a real phone: scrolling, the picker, landscape, the action bar, the Menu; the automatic resume of an abandoned game (once per tab session) against "Resume game"; the online lock (two teams, fixed); that every KEEP row of the checklist still works. Not built: observer seats (engine), Viewer playback speed, the long-press demo, phone passes for Accounts / Options / Results, the real logo.
- **(s38-custom) CUSTOM UNITS A + B** (2026-12-01): `custom_units.js`, `lab.js` (`modifiedEntry` custom mark, `addFiles` fallback, `setup()` / `restore` / `applySetup`), `tests/check_web_custom.py`. Check: Battle Value of many Mordel units against the site's number (the 2% note), the unit sheet's editor on a custom unit, that an online guest with the SAME custom unit text gets identical battles (the text rides in the setup; a hash check is not built), and the IndexedDB cache when storage is blocked (private window). MEKBAY C1 BUILT 2026-12-02 (own units from the player's MekBay id; tried on the real server). Check: the warning text, whether a second session on the same id disturbs the player's MekBay tab, and that the `next`-only protocol still matches when MekBay's main site gets custom units. MEKBAY SAVED FORCES (C2) BUILT 2026-12-02 (`mekbay_units.json` from `tools/make_mekbay_units.py`; tried on the real server with a custom-design force, stock units only against the scripted server): check a real force with stock 'Mechs and pilot skills, the 877 MekBay units the Lab's pack lacks, and re-make the table when MekBay's catalog changes. Mordel has no saved forces in its API.
- **(s38-online) ONLINE PLAY STEP 2** (2026-12-01): `online.js`, `lab_online.js`, `play.js` router (`remoteWait`, `reqTeam`, `startOnline`), `tests/check_web_online.py`. Check the resend after a dropped connection (written, never exercised), the Ready flow when a pop-up is blocked, and that no Lab edit path bypasses `save()` (the lobby sends on `save()`).
- **(s38-seats) ONLINE PLAY STEP 1, TWO SEATS** (2026-12-01): `engine/core/src/seat_link.rs` and `tests/seat_link.rs`. Check that a rejected answer (asked again with an error) stays in step on both machines, and what happens when a seat leaves mid-question (the battle panics with a message today).
- **(s37-play-b4) PLAY PAGE BATCH 4** (2026-11-28): `damage_resolution.rs` `get_case_tier` (Clan CASE everywhere; two reference battles updated on purpose), `play_session.rs` `route_rolls` + `way` `rolls` query, `drawn_route.rs` `route_path`, `play.js` (`attacksOfLatestTurn`, `luckLines`, `drawTnPill`, `drawArcLines`, `layoutPanels`), `tabletop.js` `frontFace` (chevron band), `mapview.js` / `tabletop.js` `top`. Look at: the rolls list matches `orchestrator::walk_path` cause for cause; the level arc lines. Change Record 2026-11-28.
- **(s37-uiframe) THE OVERLAY UI DESIGN: LAYOUT TABLE, FRAME MOCKUP 2.5, BUILD CHECKLIST** (2026-11-26): `INTEGRATION__UI_SYNC.md` Sections 10-14 (Daniel's rulings round by round, the layout table, the checklist), `reference_art/battlerom_ui/battlerom_frame_mockup.html` and `frame_build/` (design only, sample data). Look at: whether the checklist (Section 14) captures every ruling in Sections 10-12e; the physical-attack rules cited (Core pp.77, 81-83) and the open punch-target question (12c); the camera view offset used to centre the clear area (`build.py`).
- **(s37-uibuild) THE OVERLAY UI ON THE LIVE PLAY PAGE + ITS ENGINE CHANGES** (2026-11-26): `engine/lab/web/play.html`, `play.js` (rewritten UI layer: panels, action buttons, press system, inspector, wings, weapon / physical boxes), `mapview.js` / `tabletop.js` (insets, view offset, base front panel, grid fade); engine: `orchestrator.rs` (`stand_deciding`, `prone_mp_left`, `decides_each_stand`), `piloting_rolls.rs` (`resolve_stand_attempt`), `physical.rs` (`PhysOption::target`), `play_session.rs` (physical `attacks` / `blocked`, `physical_blocked_why`, aimed shot queries, `sinks`), `attack_resolution.rs` (`person_aim`), `player_choices.rs` (`aimed`); `tests/check_web_play.py` part 3 rewritten. Look at: the stand bookkeeping after a fall partway through a move (MP left when the move had started with a stand); the blocked-reason order against Core pp.77, 81-83; split physical targets in the resolution loop (side and base TN per target).
- **(s36-units3d) P10 BUILD STEP 3, UNITS AND OVERLAYS IN 3D** (2026-11-25): `play.js` (the draw functions converted to `at / P / HP / sc`; `drawMap` split from `redraw`; `syncTabletop`; `onCamera`), `mapview.js` (`at`, `pt`, `hexPts`, `scale`, `order`, `syncView`, `setUnits`, `setOccupied`, `setFocus`), `tabletop.js` (`setUnits`, `unitHeight`, cheaper `applyCam`), `mechsprites.js`, `tools/make_mechsprites.py`, `main.rs`, the build scripts, `check_web_tabletop.py`. Look at: that the flat drawing is unchanged (33 screenshots: a few edge pixels differ from rounding in the new arithmetic, nothing visible); the facing / twist triangles (`tri` in `drawUnits`); placard sizing `cardF`; the cost of `setOccupied` (rebuilds the board's static group each time unit hexes change); that every `MV.order` call keeps the flat order.
- **(s36-tabletop) P10 BUILD STEP 2, THE 3D BOARD** (2026-11-25): `engine/lab/web/tabletop.js` (new, about 290 lines, mostly the mockup's board code), `three.min.js` (vendored), `mapview.js` (the mode switch, `pinch`, `hexAt`, `project`), `play.js` (the Menu item, `?view=3d`, gestures through `MV`, right-drag, the long press on a hex in 3D), `play.html`, `main.rs` (`PAGES`, 11), the two web build scripts, `tests/check_web_tabletop.py`, `tests/run_checks.py`, `CREDITS.md`. Look at: that `tabletop.js` is the mockup's `buildStatic` / `applyGhost` / `computeGhost` moved with only the data source changed (`normalise`); the two-finger solver (`pinch`: ground pinned at touch-down, four iterations a move); `hexAt` retrying at a fraction of a pixel (a ray through a hex centre slips between the fan triangles); that the flat view is untouched (33 screenshots the same, `tests/play_page_visual.js`); lazy loading.
- **(s36-mapview) P10 BUILD STEP 1, THE MAP VIEW** (2026-11-25): `engine/lab/web/mapview.js` (new), `play.js` (geometry, layers and camera now through `MV`), `play.html`, `engine/lab/src/main.rs` (`PAGES`, 9 files), `tools/build_web_lab.py`, `tools/publish_web_lab.py`, `tests/play_page_visual.js`, `tests/compare_shots.py`. Look at: that `mapview.js` is the old code moved, not rewritten (`setBoard` = old `buildMap`, `focusOn` / `fit` / `zoom` word for word, `panBy` = the old pan); the `rescale` hook that redraws the placards; that nothing in `play.js` reads `svg.viewBox` or `S.view` any more.
- **(s36-map3d) 3D TABLETOP MAP MOCKUPS** (2026-11-25): `reference_art/battlerom_ui/battlerom_tabletop_mockup.html` and `battlerom_holotable_mockup.html` (design only, no
  engine code, no `play.js` change; sample forces and numbers). Look at: the two-finger gesture solver (the ground pinned under the fingers at touch-down, four
  iterations a frame; `twoTick`), the cut-away test (`computeGhost`), the drop-lines, that trees and buildings use the map's own `foliage_elev` / `bldg_elev` levels,
  the splice rule (copied from `lab.js` `mapParts`), and the credits for the sprites and boards embedded in the page.
- **(s36-bttt) BTTT'S BOT, RE-IMPLEMENTED** (2026-11-25): `engine/core/src/bttt.rs` (`choose_movement`, `plan_move`, `walk_toward`, `Limits`, `value_at`, `position_bonus`, `psr_modifiers`, `wants_boost`, `choose_weapons`, `choose_target`, `choose_declaration`, `choose_tag`, `choose_spot`, `move_pick`), `equipment_systems::resolve_movement_boosters` (asks `bttt::wants_boost` for a BTTT unit), the TAG and spot dispatch in `gladiator_bots.rs`, the dispatch in `gladiator_bots.rs`, `drawn_route::route_gate`,
  the route in the bridge's pick JSON (`bridge.rs` `pick_json` / `pick_back`; routes now survive a replayed answer), `Scenario::bttt_teams`, `btsim --bttt`, `lab/src/runs.rs` BOTS, `lab.js` (`botLabel`), `tests/bttt.rs`, the three `bttt_*` reference battles and their
  `check_rust_reference.py` variants. Look at: whether the position bonus's units (a level 0.01, woods +1 or +2, cover 0.5 / 1.25) mean here what they meant there; that damage per hit is the engine's expected value, not BTTT's 0.6 x cluster size; the hash that stands in for
  "random" unit order; the jump landing (a position past the running MP, valued by the engine's own jump rules); the arc edges (60 degrees counts as front, exactly 120 as side). BTTT against each bot, both seatings of two mirror scenarios (`hy_duel_griffin`, `hy_4v4_lance_woods`), 20 battles a seating, seed 1, `tools/round_robin.py --bots bttt,gladiator,princess,hydra,caspar` (records `bttt_baseline_2026-11-25`): BTTT wins 18% of the decided battles against Gladiator (14 - 63, 3 undecided), 31% against Princess (25 - 55), 11% against Hydra (9 - 70, 1 undecided), 39% against CASPAR (31 - 49), and 19 - 21 against itself (Red - Blue); its strength-left margin is -0.12, -0.15, -0.18 and -0.07 against them. Two scenarios and 80 battles a pair: a first look, not a ranking (Daniel: 40 a seating for a decision, 400 a match-up for a fluke).
- **(s36-drawn) ROUTES WALKED AS DRAWN** (2026-11-25): `engine/core/src/drawn_route.rs` (`chain`, `reach`, `finish`, `replay`, `path_of_steps`), `ranged_combat::Pick.route`, `play_session.rs` (`way_query` rebuilt on it; the
  movement answer's `waypoints`; `Chosen::Drawn`), `orchestrator.rs` (`walk_path` and `move_route` take `pick.route`), `engine/lab/web/play.js` (`doCommit` sends the waypoints; the waypoint texts), `tests/drawn_route.rs`,
  `check_play.py` ("drawn"). Look at: the route is the cheapest way to each waypoint in turn, then turns, so a player's "detour" is only as detailed as their waypoints; a drawn route is saved in the decision list
  with the pick (`Decision::Movement`), not yet in a typed order format (P11); backward steps are not drawable; the way entries' TMM / heat come from `move_options::prepare_options` on the route's (hexes, mode, MP).
- **(s36-stepwalk) STEP WALKER AND MOVE_PATH** (2026-11-24): `engine/core/src/step_walk.rs`, `engine/core/tests/step_walk.rs`, `orchestrator.rs` (`move_route`, `emit_move_path`; the route is found BEFORE the unit
  moves, only with events on, and cut where a move stopped early), `events.rs` (MOVE_PATH, `EVENT_VERSION` 2), `INTEGRATION__EVENTS.md`, `check_events.py` (MOVE_PATH follows its MOVE), the 62 reference event
  files re-saved (logs unchanged; the only change is the added MOVE_PATH lines). Look at: whether `step_walk`'s backward-step rule (the DP's PSR builder's, a superset of its plain builder's) is the one
  to keep; MOVE_PATH shows the engine's best route, not a route a unit "walked" (the rules check only a move's two ends, and plain-ground moves are never walked); charges and jumps have none;
  the `Err` kinds are coarse (a finer "why not" for the UI would need reasons from `terrain_rules::step_cost`).
- **(s36-reference) REFERENCE LIST BY EVENT COVERAGE; ANSWER KEY RETIRED** (2026-11-24): `tools/event_coverage.py`, `tools/choose_reference_set.py`, `tools/make_event_scenarios.py` (the `ev_*` scenarios), `engine/reference/battles.txt`,
  `check_rust_reference.py` (list, coverage rule, `--all --out`, `--times`, `--history`), `stage6_battles.rs` removed, the docs that called the answer key the standard. Look at: whether the safeguards (every Hydra / CASPAR
  variant on a small scenario, every weapon fired, every piece of gear fielded) are the right ones or too many (62 battles; the event-only minimum with the long battles is 24); whether N = 3 should count battles or events;
  the dropped battles' list in the Change Record (Hydra on 12 v 12 and CASPAR on 8 v 8 are no longer played).
- **(s36-events) EVENT RECORDS AND SEARCH, PART 1** (2026-11-24): `events.rs` and every hook (grep `b.ev(`; orchestrator, attack_resolution, damage_resolution, piloting_rolls, physical, charge, dfa, tag, spotting,
  hazards, heat), `btsim --events / --events-out / --events-list`, `scenario::run_events`, `history.rs` (events in the record), `trial_records.py` sidecars, `check_rust_reference.py` (events compared), `search_events.py`,
  `events_query.js` + the replay viewer's panel and `sync_events_query.py`, `check_events.py`. Look at: whether each hook writes what its kind says in every path that reaches it (HIT's `d` is the
  damage the location took, not the weapon's; CRIT misses a component lost with a destroyed location; MOVE's water / building comparison sees only a move's two ends); the cost of events on Hydra playouts (they are dropped on clone).
- **(s35-work) SESSION 35 WORK ORDER** (2026-11-24): the engine pass (`attack_resolution` at_hex -4 and terrain, `orchestrator` prone_turn / drop_to_ground /
  eject_pilot and their `BotSet` hooks, heat.rs voluntary shutdown with `player_choices` power_request / held_off), the report (`[Resolve]` and `Slot roll` lines,
  play.js `reportHtml` / `fmtDamage`, Dice details option), Get Results (`results::battle_line` moved from lab/src/runs.rs; lab.js `openPlayedGame`), physical.rs
  `tally_physical`, play.js awareness (moved marks, `turnStatus`, twist arrow, `drawAttackLines` / `attackCard`, jump toggle) and the left / right placard bars
  (`sideFrac`). Look at: the eject landing modifiers (planetary conditions not modelled); whether a charge's "hit" in the statistics should come from the roll
  (today: damage dealt > 0); the attack lines' parsing of the report lines.
- **(s35-bugs2) INITIATIVE DICE AND TAG REPORT** (2026-11-24): `forces::initiative_order` (`Battle::initiative_throws`), `orchestrator::log_initiative`, `attack_resolution::weapon_attack_parts`
  (the parts must sum to the TAG number: the leftover goes to "other"), tag.rs `roll_designation`'s line, `stage6_battles.rs` `known_changes`, play.js report section "tag". Reference logs updated
  (only those two kinds of line changed, checked line by line).
- **(s35-bugs) PLAY BUG HUNT** (2026-11-24): bugs B10 / B15, A2, B11, B13 of PLAYER_DECISIONS Section 24. `play.js`: the Fire! plan's `at` / `scriptLive` (answers only the
  question after its own), `standPlan` and the stand_up handler (stand planned with the move), turning in place (`onUnitTap` on the mover, the ring in `drawTurnArrows` with nothing chosen),
  `inspect` / `DOCK.unit` and `HOLD_SLOP` (long press opens the Inspector). `play_session.rs`: `Screen::stand_plan`, the stand_up question's reach / path queries and "plan" answer,
  TAG out of `weapon_rows`. Look at: the stand plan assumes a first-try stand (a later success re-asks the move with the reason); whether the plan's `at` check holds on the browser
  build's question numbers (it passed `check_web_play.py`). Tests: `check_web_play.py` part 5, `check_play.py` (stand plan, no TAG row).
- **(s34-ui) PLAY UI DESIGN SESSION, DOCS AND SKETCH ONLY** (2026-11-24): `INTEGRATION__UI_DECISION_HOMES.md` (about 115 rows; Section 12 = what the MegaMek bridge expects, items marked verify come from memory, NOT from MegaMek's source), `INTEGRATION__UI_DESIGN_NOTES.md` (second-hand Gemini and GPT summaries), `reference_art/battlerom_ui/weapon_grid_sketch.html` (live sketch, v3), backlog items P1-P14 in Section 0. Look at: the slot-row reading of "legs go in the arm columns" (checked against no unit file), the 26 px one-slot button size, the MegaMek rows marked verify, and whether the sketch's drag rules (paint inside the overlay, carry outside) survive a real phone.
- **(s33-play) BATTLEROM FIRST PLAYABLE SLICE** (2026-11-21; 2026-11-22 second round: `DeployHook`, `MoveView`, `boardart.js`, Section 19 of PLAYER_DECISIONS; browser build 2026-11-22: `Link` trait in `play_session.rs`, `PageLink` and `play_run` in `engine/wasm/src/lib.rs`, `engine/wasm/web/playworker.js` / `coi.js` / `coi-sw.js`, the play calls in `engine.js`, `tests/check_web_play.py`. Look at: that blocking a worker on `Atomics.wait` is safe if the tab is hidden or throttled for hours; the service-worker reload on first visit; the localStorage hand-over from the Lab page to the play page): `engine/core/src/human_bots.rs`, `play_session.rs` (+ tests `human_bots`, `play_session`), Lab calls in `engine/lab/src/main.rs`, pages `engine/lab/web/play.html` / `play.js`, `tests/check_play.py`. Look at: that a Human unit's decisions never reach the normal bots' state (the pass-through test covers only a controller that forwards everything); the friend-occupied-hex filter in the movement query (a crash was found and fixed there); the automatic twist choice (first arc action that lets every picked weapon fire; assumes the engine lists "no change" first); the physical attack answer (current arc action, no twist choice); `player_choices.rs` (the stubs / ammo / heat code look there first for a person's units: check that an empty store changes nothing, as the 91 reference battles show); the new `BotSet` hooks (`before_move`, `wants_stand_up`, `end_phase`, `choose_tag`, `move_pick_forecast`) and `tag::designation_units`' new parameter; `ammo::auto_bin` (Daniel's order) and `ams_off` no longer needing `heat_managed`.
- **(s33-ui) BATTLEROM PLAY SCREEN MOCKUP AND DESIGN RECORD** (2026-11-21): `reference_art/battlerom_ui/battlerom_play_mockup.html`, `INTEGRATION__BATTLEROM_UI.md` (design only, no engine change). Look at: the MegaMek facts that are marked NOT VERIFIED (walk = `Color.CYAN`, which constant each movement mode uses, the Esc binding), the grouping rule for weapons (name, arc, ammo bin, mode, TN must all match), the stacking limits and hazard text (placeholders), the contrast figures, and that nothing in the mockup is taken as a rule.
- **(s31-hydra2) HYDRA SECOND PASS + WEAPON RANGE FIX** (2026-11-21): `hydra::indirect_exchange`, `Entry.net` / `c3_gain` / `forecast_net` / `net_loss`, `c3::without` / `link`, `move_select::IndirectProfile` / `weapon_ranges` (usable weapons only, every bot) / `max_range_megamek`, `spotting::reaches_indirectly`. Look at: the indirect profile's movement modifiers (enemy at a walk when unmoved), the Slave-bonus expectation in `net_loss`, the spotter value counted only when no friend sees the enemy, Princess's range against MegaMek's `isReady`.
- **(s31-hydra) HYDRA AND THE NEW RULES** (2026-11-21): `hydra::plan_spots` / `choose_spot` (team spotting plan), `MoveEvaluator::with_c3` + `c3::Partners` (C3 range in Hydra's movement estimates, per hex both ways), Hydra on `princess_artillery::distant_aim` (`fire_modes`). Look at: the greedy spot plan's value (friends' gain vs the spotter's own +1), the C3 partners taken where they stand (unmoved ones too), the memo keys that now carry the C3 figure.
- **(s31-n10) AUTOCANNON MUNITIONS** (2026-11-20): `ammo::bin_choices` / `munition_multiplier`, `electronics::control_for` (precision), `fire_modes::has_special_ac_round` / bin_kinds (caseless only), the caseless break and the AP check in attack_resolution (`armor_and_structure`). Look at: the caseless critical (here: a crit check of 8+ wrecks the whole gun, the book applies crits slot by slot), a RAC with a broken caseless feed could later be unjammed.
- **(s31-n9) CHARGE AFTER A BACKWARD STEP** (2026-11-20): `move_attacks::MoverIndex::new` (backward-only stops, priced as a one-hex charge).
- **(s31-n8) LEG HITS IN PARTIAL COVER** (2026-11-20): `hit_location::leg_share`, `move_eval` (PairInfo.cover, the dealt / received discount, not for Princess-family movers), `MOVEMENT_COVER_LEGS`. Look at: the two new capped reference battles.
- **(s31-n6) C3 NETWORKS** (2026-11-20): `c3.rs` (kind_of, check_networks, configured / active network, best, ECM degradation, bv_increase), the Adjuster's `c3` (attack_resolution), `battle_value` x (1 + increase), `describe::unit_c3`, the team window's C3 section (`drawC3`, `c3Members` / `c3Increase` on the page). Look at: the ECM rule's "a Master in ECM degrades its Slaves", company networks when a lance Master falls, a Master+Slave unit's choice.
- **(s31-n5) PER-TEAM SETTINGS, AMMO PER BIN, CONFIGURE WINDOWS** (2026-11-20): `team_settings.rs` (the settings swap while a unit decides; Legate per team), `setup.rs` "ammo" + `ammo::bin_choices` / `choose_bin_munition` (`Equipment::munition_chosen`), `describe::unit_bins`, `runs.rs` (`check_option`, TEAM_SETTINGS), `lab.js` (`openTeamConfig`, `openUnitConfig`, `behaviourSliders`, the option-row store). Look at: decisions made for several units at once (fire order, Hydra's move order) read the battle's settings; an enemy is modelled with the deciding team's settings.
- **(s31-n3) PRINCESS AMS MODES AND AMMO CONSERVATION** (2026-11-20): `bot_heat_equipment::set_ams_modes` / `damage_level` / `ams_off`, `princess_fire::ammo_conservation`. Look at: the faithful port of MegaMek quirks (the shared mode across AMS, the heavy-damage fall-through, the 0 original shots), `damage_level` against MegaMek's Mek.isDmg*.
- **(s31-n2) PRINCESS SPOTTING AND ARTILLERY** (2026-11-20): `spotting::princess_spot` + `BotSet::choose_spot` (bridge `choose_spot`), the command-console exception (`spotting::console_spots_free`, p.203), `princess_artillery.rs`. Look at: the dry pricing of her plan in `GladiatorBots::choose_spot` (quiet log, no dice?), the aim memory keyed by positions, the hex-based candidates around the chosen target only.
- **(s31-bv) BV READING KEPT APART** (2026-11-20): `mtf_parser::BvReading` / `parse_mtf_for_bv`, `Mech::bv_view`, `battle_value::bv_slots`. Look at: whether Princess should get the BV reading in battles whose units come from a units.json (they have no `bv_view`, so 224 units weigh by the older BV there).
- **(s30-14) INDIRECT FIRE, DISTANT ARTILLERY, SPLIT FIRE** (session 30): `spotting.rs`, `artillery.rs`, `split_fire.rs`, their hooks in `attack_resolution` (prepare / finish / run_ranged_phase), `electronics::control_for` (no Artemis indirectly), the stubs STUB_SPOT / STUB_DISTANT_ARTILLERY / STUB_SPLIT_FIRE (all "never"). Look at: the spotter pick (lowest modifier), the AMS list split and merge per target, the area strike's hit side for units in the impact hex, the twist lock during secondaries.
- **(s32-1) T16 MEGAMEK BOTS' BRAINS, STEPS 1-4** (session 32, branch `claude/task-t16-specs-ecse6a`, merged 2026-11-20 with session 30's fire-support work): `bot_heat_equipment.rs` (stealth / concealment / radical heat sink; new unit fields `heat_managed`, `systems_off`, `radical_on`; `BotSet::manage_heat_equipment`), `fire_modes::princess_declare_unjam` / `walk_only_for_unjam`, `bot_aimed_shots.rs`, the stealth x1/3 in `forces::move_index`, the audit table (Section 6). Look at: the two dice draws use the battle's dice (Daniel OK'd: reproducibility); "big gun" stands in for `getDamage(5) >= 10`; expected damage for the unjam test is firing + physical; every positioned enemy counts as visible for the stealth range test; bridge answers carry no unjam / aim fields yet. Validation (re-record the Princess / CASPAR reference battles, parity, the A/B, `feature_test.py` stealth) waits for the engine work in the other session (Daniel, 2026-11-20); the step-4 move-index change has not been run at all. Change Record: four 2026-11-20 session-32 entries.
- **(s30-13) HARDENED ARMOR CONTROLLED TEST** (session 30): `tools/feature_test.py` (the draw, the .mtf edits into data/_modified/feature_test/, the report). Look at: the armor-line edit ("Armor:" key only) and the doubled version past each location's legal maximum (intended: free upgrades).
- **(s30-12) ASYMPTOTE CHALLENGE** (session 30): `duel_value.py` `fit_all` / `challenge_cells` / `stage_challenge` (predict, addendum, play, score). Look at: `challenge_cells` gives the 4 battles over 96 all to Gladiator; the armor-x2 addendum touches only the challenger.
- **(s30-11) DUEL VALUE ROUND 2 + SNUB-NOSE CAPACITOR** (session 30): `btsim profile` (main.rs; variable-damage pricing), `capacitor::charge_bonus` / `set_charged` (Core p.188, TO:AUE p.148), `duel_value.py` `big_pool` / `battery` / `features2` / `fit2`. Look at: the sustained-damage greedy pick, the held-out-'Mech split (hashing), whether the match-up list is worth keeping.
- **(s30-10) DUEL VALUE SYSTEM** (session 30): `tools/duel_value.py` (profile: damage by range, heat scaling, ammo turns; the logistic fit; the test-pair draw). Look at: the selection effect in `predict` (pairs chosen on the value model's own guess) and the missile cluster factor.
- **(s30-9) FAIR DUELS + QUAD PRONE FIRE** (session 30): `tools/fair_duels.py` (cell design, edge / seat balance, Bradley-Terry, candidate choice, resume), `attack_resolution::prone_fire` (Core p.238). Look at: whether the FAIR test (every bot within 2 standard errors) is the right bar with 60 pairs tested (some pass or fail by chance).
- **(s30-8) HYDRA ATTENTION MEMO** (session 30): `hydra::AttentionMemo` (`pose_sig`, the adjacent-pair exception, `memo_check`). Look at: anything else the Oracle estimate reads from units other than the two (a new rule could break the memo; run with BTSIM_HYDRA_MEMO_CHECK=1 after estimate changes).
- **(s30-7) TURRET CHECK SPEED-UP** (session 30): `arcs::norm_ends_with` and its callers (`has_quad_turret`, `mech_turrets`, `mech_turret_locked`, `turret_locked`), test `arcs::norm_tests`. Look at: that it matches `norm(..).ends_with` for every name (non-ASCII falls back).
- **(s30-10) DEPLOYMENT PLACED + IN TURNS** (session 30): `orchestrator::place_in_turns` / `place_unit` / `walk_on_edge`, `deploy_teams`, `deploy_zones`, `deployment::facing_toward` rounding, `DEPLOYMENT_PLACED`. Look at: MegaMek's real turn counts for uneven teams (the code uses units / smallest team); the 3-unit-wide edge boxes `edge_boxes` give Princess's deployment (it reads which side it is on); whether placed starts change the bot ranking (re-run the battery).
- **(s30-9) BENCHMARK BATTERY, STAGES 1-2** (session 30): `tools/benchmark_bots.py`, `tools/benchmark_report.py`, `trial_records/benchmark_1v1_*.jsonl`. Look at: whether the edge read from the deployment log is right when a unit has a deeper start; the cell seeds being shared across pairings (p-values optimistic); the six-map choice.
- **(s30-1) PRINCESS / CASPAR DEPLOYMENT, MEGAMEK'S** (session 30): `engine/core/src/princess_deploy.rs` (fitness, cluster maps, hazard scan, room-to-move kernel, facing), its call in `orchestrator::deploy_zones`, `caspar::prefer_formation` now a full stable order, `attack_resolution::weapon_attack_tns`. Look at: the 3-MP walk search v MegaMek's ShortestPathFinder (ties between equal-MP paths, turn limits not modelled); jump kernel as "every landable hex within 3"; zone-to-edge mapping for the far-edge test; the team-at-a-time deployment order.
- **(s30-6) BRIDGE PHYSICAL / CHARGE / DFA + REFUSALS** (session 30): `HydraBridge` (`ourPhysical` twist, `buildMovementAttack`, `explainRefusal`), `bridge.rs` (`path_steps` charge and prone turns, the cannot-stand answer, the twist lock in `apply_megamek_view`), `damage_resolution::slot_loss_effects` leg actuators, `orchestrator::turn_while_down_choice`, the runner's bridge logs. Look at: charges and DFA in a played game (none yet); whether other effects of `slot_loss_effects` lag the combat path's.
- **(s30-5) LINE OF SIGHT, THE TRUE LINE** (session 30): `mm_line.rs` (moved from caspar.rs; `los_steps`, the split variant), `los::hex_line` (+ shape cache, no-text coordinate conversion), the adjacency test in `trace_los_path`'s `intervenes`, `LOSResult.distance` = hex distance, `hex_line_sampled` kept for `combat::build_jump_states` and `move_attacks`. Look at: the 30-degree test (MegaMek's whole-degree rounding); an off-board hex in a split pair (only the on-board side is walked); whether the jump-path check should use the true line too.
- **(s30-4) BRIDGE RULES ALIGNMENT** (session 30): `bridge::Session::start` (FIGHT_TO_THE_DEATH on), `apply_megamek_view` heat effects, the no-enemy Stand Still. Look at: other end-of-phase state our engine sets that MegaMek's view does not carry (the heat was one).
- **(s30-3) TIE-BREAK + DECISION REPLAY** (session 30): the RankedPath tie-break in `princess_modern::rank`, `tools/megamek_decision_replay.py`, MEGAMEK_BRIDGE Section 3e. Look at: whether `o.fc` is MegaMek's getHexesMoved for every move kind (jumps, backward steps); the replay's rebuilt "before the move" state.
- **(s30-2) CASPAR WATER LINE + BRIDGE "done"** (session 30): `caspar::mm_intervening` (+ the `libm` atan), `GameView.state` "done", `bridge.rs`. Look at: the "done" rule for phases other than Movement.
- **(s28-7) ITERATIVE PASS v DRAWINGS** (session 28): `reference_art/blocks/comparison_pass1.md` (the list and the rules), the ITERATION 1 / 2 rules in `tools/lowpoly_assemble.py`. Look at: whether the unit-file arm rule overrides the drawings too often; `leg_ratio`'s numbers were read off the drawings by eye.
- **(s28-8) COMMANDO HD** (session 28): `tools/lowpoly_hd.py commando()`, `reference_art/models_hd/Commando COM-2D.json`. Look at: the ready arm pose (the sheet hangs the arms); the laser on the forearm's outer face; the FIVE_VIEWS front/rear mirror fix.
- **(s28-9) HD REVIEW + COMMANDO ROUNDS** (session 28): `reference_art/blocks/HD_REVIEW.md` (the block plan and slot budgets), the Commando's review rounds (principles 26-32), `lowpoly_hd.turnaround`. Look at: the slot-budget table; whether the block split is the right granularity.
- **(s28-10) HD BLOCKS + ATLAS FIRST PASS** (session 28): the HD blocks in `tools/lowpoly_hd.py` (`axle_cap`, `limb`, `splay_legs`, `waist_joint`, `wrap_glass`, `helmet`, `pelvis_briefs`, `pelvis_box`, `torso_stack`, `slung_body`, `skull_head`), `tools/lowpoly_fingerprint.py`, `tools/lowpoly_stress.py`, the fire-cut check, `atlas()`. Look at: the block parameters (enough for the Centurion?); the stress test's face search.
- **(s31-2) BV VS MEGAMEK** (session 31): `engine/core/src/battle_value.rs` (every change is listed in the Change Record entry), `mtf_parser.rs` (variable-size items, prototype slots), `mechsim/equipment.json` slot edits, `tests/check_bv_megamek.py`. Look at the slot edits: they change play, not just BV.
- **(s31-1) LAB TWEAKS + UNIT STATISTICS + MEGAMEK OPTIONS LIST** (session 31): `CHOICES` in `tools/make_options_registry.py` (check each menu against the engine's accepted words), `Tally.track` / `SideStats.locations` (6 numbers) / `crit_names` / `crit_alive` (battle.rs, results.rs, orchestrator.rs `finish`, attack_resolution.rs `run_ranged_phase`), `runs.rs` unit_stats, lab.js `showCritMap` and the location table, ETA in the progress text, `.win.team::after` grips. `INTEGRATION__MEGAMEK_OPTIONS.md`: Daniel's sort of 252 MegaMek options and the proposed prune of our list.
- **(s28-11) ATLAS HD + CHECKLIST + ATLAS BLOCKS** (session 28): `atlas()` rounds 1-5, `tools/lowpoly_articulate.py`, `tools/lowpoly_checklist.py`, the measuring test's `measure_explained`, and the Atlas taken apart into 18 placeable blocks (`place_block`). Look at: whether each block's anchor is a sensible point to place it by; the checklist's by-eye verdicts.
- **(s28-6) SOCKET SKELETON + VIEWER** (session 28): `tools/lowpoly_assemble.py` (fit / plug / seat / settle, the two builds, the one-piece check), `tools/lowpoly_viewer_template.html`. Look at: the seat rays' aim points (hand-chosen fractions of the chest box); the AABB contact test is coarse (boxes, not surfaces).
- **(s28-5) BLOCK LIBRARY SECOND BATCH (46 blocks, top references, groups without stand-ins)** (session 28): the new generators in `tools/lowpoly_blocks.py` (GENERATORS2), `library.json` `top_reference` / `outline_min` / `not_built`, `reference_art/megamek_sprites/`, `tools/lowpoly_groups.py` heavy and bird. Look at: the verdicts against the sheets; the LOW budgets (the Javelin-kit figure is 950 at LOW).
- **(s28-4) BLOCK LIBRARY FIRST PASS + TAXONOMY PRUNE** (session 28): `tools/lowpoly_blocks.py` (12 generators, depth-buffer renderer with crease outlines, outline match, `check`, `page`), `reference_art/blocks/library.json` (crops, cameras, params, budgets, verdicts), `block_taxonomy.json` `prune_1`, `tests/test_lowpoly_ref.py` runs the block check (now on the art level of `run_checks.py`). Look at: whether the verdicts are honest against the sheets; the generators' shared-angle claims (shin / thigh `facet_section`); the merges.
- **(s28-3) HYDRA EDGE RISK + CHECK LEVELS** (session 28): `hydra::would_be_chargers` / `edge_risk`; `run_bridge_checked`'s log and `btsim --bridge-parity --log`; `check_rust_reference.py --parity`; the levels in `run_checks.py` (`kind_of`, `plan`).
- **(s28-2) WALK-ON ZONES + LAB ROUND** (session 28): ENGINE `deployment::entry_segments` / `zone_entry_band` (walk-on zones), `tests/zone_entry.rs`; `entryHexes` / `deployDepths` and the zone paint in lab.js; `Player.stop` (browser cancel) in engine.js; the board filter in `build_web_lab.py`.
- **(s28-1) CAUSE FILTER, CORES, WEB UI TESTS** (session 28): `runs::matches` `cause_is`, `runs::threads_for`, `main.rs::lower_priority` (the Windows FFI), `engine.js` `autoThreads`, `filterByCause` in lab.js, `tests/check_web_ui.py`, the web line in `run_checks.py`.
- **(s27-1) LOW-POLY REFERENCE MODELS** (session 27): `reference_art/` (private: the 34 originals, 36 AI sheets, 3 models + sheets, `units.json`, `block_taxonomy.json` with mount points, pruning policy and dating, `extra_art/`), `tools/lowpoly_ref.py`, `tests/test_lowpoly_ref.py`, `PRIVATE_PATHS` + `public_files` in `tools/publish_public.py` (the public-copy tree check now ignores private paths: run `publish_public.py` once WITHOUT `--push` after the merge to confirm). Three models (Commando, Javelin, Spider) built as raw shapes. Work is on the session branch `claude/youthful-euler-vv1pfc`, pushed, NOT yet merged to `main` (no PR opened: Daniel was still reviewing). Next: task T15 (`INTEGRATION__TASK_SPECS.md`). Judge the likeness, not the triangle count.
- **(s26-9) COMBAT LAB IN THE BROWSER** (session 26): `engine/wasm`, `engine/wasm/web/*.js`, `tools/build_web_lab.py`, `tests/check_web_lab.py`, `SetupPaths.memory` in `scenario.rs`, the wasm32 gates in `lab/src/runs.rs`. The worker-crash path (WebAssembly panics abort; `worker.js` records the seed and restarts the instance) is written but NOT yet exercised: no known unit crashes the engine to try it on. `add_unit` still missing.
- **(s26-1) REPLAY HEAT MAPS (PRINCESS)** (session 26): `history.rs::heat_now` + the viewer's Heat map box. Terrain-blind reach; Gladiator / Hydra maps still open (CL6 / CL7).
- **(s26-2) COMBAT LAB RESULTS STATS + RUN FILE** (session 26): engine `Battle.tally` / `SideStats` additions (results only), `runs.rs` unit_stats / causes / export / restore, `main.rs` save_run / load_run, Results page. OPEN FOR OPUS: CL18's live conditions (design in COMBAT_LAB_V2_TASKS).
- **(s26-3) REPLAY LOG REGROUPING** (session 26): `INTEGRATION__replay_viewer.html` `regroupRanged` (presentation only, falls back to the engine's order if the lines do not pair).
- **(s26-4) SALVO FIRING ORDER** (session 26): `attack_resolution.rs::salvo_key` + the sort in `finish_declaration`; hidden `_FIRE_ORDER_LISTED` for the Python-fixture tests; `armored_slots` added to bridge UNIT_FIELDS; Rust reference logs regenerated.
- **(s26-5) COMBAT LAB MAP TAB + ZONE DEPLOYMENT** (session 26): ENGINE `deployment.rs` zone_* fns, `orchestrator.rs::deploy_zones` (only with DEPLOY_ZONES; defaults untouched), `runs.rs::Plan`, Map page in lab.js. Read the engine part first.
- **(s26-6) COMBAT LAB UNIT FILTERS** (session 26): `tools/make_availability.py`, `engine/lab/web/availability.json`, catalog.rs details, `buildAdvanced` / `passes` in lab.js. Availability follows MegaMek's RATGenerator with stated simplifications.
- **(s26-7) COMBAT LAB OPTIONS TAB** (session 26): `tools/make_options_registry.py`, `engine/lab/web/options.json`, `runs.rs::apply_options`, Options page in lab.js. Lab server and pages only.
- **(s26-8) COMBAT LAB WINDOWS + UNITS TAB** (session 26): `engine/lab/web` index.html / lab.css / lab.js (floating panels, `wireWindow`, `classIcon`, docked three-column Units page). Pages only.
- **(ab) HYDRA S6 SECOND PASS** (session 25): `hydra::life_of` (`HYDRA_LIFE_STRUCTURE_WEIGHT`), armor / structure in `scenario::snapshot`, `fit2`.
- **(ac) HYDRA S3 MOVE ORDER** (session 25): `hydra::move_pick` / `picks_move_order` (`HYDRA_MOVE_ORDER = "stake"`, off), the new `BotSet::move_pick` socket used by the turn loop's pick (and so by the move queue), `ledger_as` (read-only ledger). Two reference battles (86).
- **(ad) HYDRA WAITING + ATTENTION SHARE** (session 25): `HYDRA_WAITING` (`coming_friends`, `HydraState::waited`) and `HYDRA_ATTENTION = "oracle"` (`elsewhere_of`, `attention_damage`), both off. Four reference battles (90).
- **(ag) WALKING FALL INTO AN OCCUPIED HEX + STREAMED TRIALS** (session 25): `domino.fell_into_occupied` (both engines, MegaMek's rule), `btsim --stream` (per-battle lines, crash catching, resume), progress files in `trial_records/progress/`.
- **(ar) PUBLIC COPY** (session 25): `tools/publish_public.py` (the filter-repo rewrite and its checks: no `rules/` path, no personal email, tree equal to main) and the removal of the rulebook zip (docs now point at the rules repo).
- **(au) PUSHES CHECKED** (session 26, Core p.83): mutual push only for a pair in `physical::resolve_pushes`, one charge / DFA / push per target (`already_charged_or_dfad`, `Battle::pushed_this_phase`, bridge state), pushes' already-displaced rule.
- **(at) DISPLACEMENT AFTER ALL PHYSICAL ATTACKS** (session 26, Core p.76): `charge::resolve_damage` / `resolve_displacement`, `dfa::resolve_damage` / `resolve_displacement`, the order in `physical::run_physical_units`, the already-displaced rule (MegaMek's).
- **(as) NO CHARGE / DFA ON A 'MECH THAT IS ITSELF CHARGING OR DFA-ING** (session 26): `movement_attacks::can_be_attacked` (Core p.78), `engine/core/tests/charge_targets.rs`. Fixed a Combat Lab crash (two 'Mechs charging each other).
- **(aq) BV FOLLOWS THE SKILLS** (session 25): `battle_value::SKILL_TABLE` made public, `unitBv` in `lab.js`, `tests/bv_skills.rs`.
- **(ap) LICENCE AND CREDITS** (session 25): `CREDITS.md` wording (MegaMek, trademarks, `rules/` excluded), `tools/third_party_licenses.py`.
- **(ao) COMBAT LAB ALPHA** (session 25): `tools/package_lab.py`, `catalog::unpack_solid`, `SetupPaths::find`.
- **(an) COMBAT LAB SECOND PASS** (session 25): `runs::matches` / `results` pieces, the board grid in `scenario_of`, `lab.js` (Unit Browser, stitched map, nested list).
- **(am) COMBAT LAB CL2-CL5** (session 25): `history.rs` (the replay record; `Log::printed`), `tests/cl2_history.rs` + `port_record.py --replay-data`, the Lab program `engine/lab` (catalog, runs, the std-only HTTP server: check the request parsing and that it stays on 127.0.0.1), the pages `engine/lab/web`, `tests/check_lab_server.py`.
- **(al) MEGAMEK BRIDGE B3-B5** (session 25): `GameView` / `HydraBridge` orders, `apply_megamek_view`, the view-mode measurement - check the view's field list against what MegaMek's Entity really reports (slot indices, ammo addresses, `delta_distance`), and the standoff finding.
- **(ak) COMBAT LAB CL1** (session 25): `Scenario::from_settings`, `engine/defaults/config.json`, `tests/cl1_setup.rs`.
- **(aj) MEGAMEK BRIDGE B2 + B3 (Rust half)** (session 25): `megamek_bridge/` (Java), `bridge.rs` compact state - check the field lists' completeness argument and the Java launcher against MegaMek's ScenarioGameRunner.
- **(ai) MEGAMEK BRIDGE B1** (session 25): `engine/core/src/bridge.rs`, `btsim decide`, `--bridge-parity`, `tests/check_bridge_parity.py` - check the signal list is complete (a bot call added later must be added to `bridge::call` and the `Recorder`), and the state's completeness argument (unit dumps + the fields `state_json` lists).
- **(ah) MEGAMEK BRIDGE SPEC** (session 25): `INTEGRATION__MEGAMEK_BRIDGE.md` - check its read of MegaMek's source and the design before Sonnet builds it (T14).
- **(af) HYDRA ALL-ON + TURN CAP 100** (session 25): the five switches' default flipped in `hydra.rs` (OFF values listed there), `scenario::STANDARD_MAX_TURNS`, reference variants reworked (86).
- **(ae) TRIAL RECORDS** (session 25): `tools/trial_records.py` (every hydra_trial / round_robin battle kept in `trial_records/`, always on), `btsim --sims` / `--max-turns`, `tools/replay_undecided.py`. TABLED (Daniel, 2026-11-12, "We'll table that level of statistics for later"): each unit's fate per battle (turn destroyed, by which attack and attacker) in the records.
- **(aa) HYDRA S6, FORECAST CALIBRATION** (session 25): `hydra::Shape` / `forecast_with` / `prices_with`, `scenario::run_recorded`,
  `btsim --ledger`, `tools/hydra_calibrate.py`; default FOCUS 0. Also the stacking fix in `movement_attacks` (both engines).
- **(z) HYDRA S4, CHARGES AND DFA** (session 25): `hydra::movement_attack` / `weigh_lines_only` (switch `HYDRA_MOVEMENT_ATTACKS`), 2 reference battles.
- **(y) S5a PLAY-OUT AND THE ROUND ROBIN** (session 25): `hydra::playout` / `weigh_lines` (switch `HYDRA_PLAYOUT`), `btsim --set`,
  `tools/round_robin.py`, 3 S5a reference battles; results `INTEGRATION__HYDRA.md` Sections 5-6.
- **(x) HYDRA S5a GROUNDWORK** (session 25): `engine/core/src/playout.rs` (move queue, pose, witness), the queue in
  `orchestrator.rs`'s movement loop, the witness around `hydra::choose_movement`, `engine/core/tests/playout.rs`.
- **(w) RUST REFERENCE BATTLES** (session 25): `tests/check_rust_reference.py`, the frozen inputs, the hook in `run_checks.py`.
- **(v) SESSION 25 TIDY-UP** (2026-11-11; Change Record "SESSION 25"): the lookahead-dice fix in both engines
  (`structure_weight.hit_spread`, `structure_weight.rs`), the six-crew-hits rule (`piloting_rolls.rs`), the warning clean-up.
- **(u) HYDRA, THE THIRD BOT** (session 24, Rust only) - plan `INTEGRATION__HYDRA.md`, code `engine/core/src/hydra.rs`. Second pass 2026-11-11 (exposure, lone unit may hide, reply 64; full table re-run in session 25: 285 - 245 head to head, HYDRA.md Section 5). First version built and
  measured (Change Record "HYDRA"); DONE: Hydra building concluded 2026-11-12 (items (v)-(ag)); results in `INTEGRATION__HYDRA.md` Sections 5-8. To review: the Forecast and Prices,
  the Mover's score, the Fire Plan's overkill rule.
- **(s) RUST PORT STAGE 0** (session 22; Change Record "RUST PORT STAGE 0 DONE"). Review: the decision seam changes nothing in
  normal play (`INTEGRATION__decisions.decide` calls `compute()`; the `choose_declaration` move in `attack_resolution._declare`
  is the same code); the recorder's hooks only read; the replay's completeness argument (an exact replay with the bots off proves
  the decision list holds everything the engine needs from them); the coverage list `engine/COVERAGE_GAPS.md`.
- **(m) BATTLE STATISTICS** (session 20). Review: the three engine hooks only read (`attack_resolution.
  run_ranged_phase`, `physical.run_physical_units`, the orchestrator's turn loop); per-attack damage is a total-HP
  difference around each attack (a hit that sets off an ammo explosion counts the explosion); kill credit = the
  first attack that leaves the target destroyed; the analysis in `INTEGRATION__stats_report.py` (Wilson interval,
  percentiles, the "held at its final state" curves); the page (`INTEGRATION__stats_viewer.html`).
- **(n) RUST SPEED WORK** (session 20; Change Records "RUST PORT STEP 1" to "STEP 6", "RUST EVALUATE LOOP: TRIED,
  MEASURED, NOT KEPT", "DECISION"). Review: each Rust copy is the Python's step for step - `fastcore.FastTable`
  (`weapon_selection.FireTable.choose`; `fire_modes.Planner.price_spec`), `PathBoard`
  (`pathfinder._build_terrain_psr`, `ranged_combat._movement_options`, incl. the entry-order quirk where the
  picker reads a state's FIRST PSR count), `LosBoard` (`los._evaluate`), `hex_distance` (round half to even); the
  Python caches (`damage_resolution.get_weapons` / `derived`, `structure_weight.multipliers`, `_ScorerContext`,
  `fire_state`'s `_damage_state`) invalidate on the right events (slot loss, turn start, battle start; smoke for
  the LOS snapshot); the new tests (`test_fastcore.py`, `test_fire_tables.py` with `FIRE_TABLE_VERIFY` and
  `WEAPONS_CACHE_VERIFY`) really exercise the Rust (they fail on a silent fall back, except as noted in the
  movement-search entry).
- **(o) TIERED MOVEMENT ORDER** (2026-11-07). Review: `INTEGRATION__tiers` (the four tiers from the footprints;
  `pick`; `flankers_of`), the hooks in `forces.movement_order`, `orchestrator` and `legate.foe_for`,
  `tests/test_tiers.py`; the two placeholders (union footprint, any-neighbour flank).
- **(p) THE PERIL LINE** (2026-11-07 / 08: `INTEGRATION__vision`, `_peril`, `_stack`, `_triage`; triage on by
  default). Its Change Record entries are marked REVIEW PENDING; it had no queue line until this clean-up.
- (q) THE MAP CLEAN-UP itself (2026-11-10): documents only, no code; check nothing was lost in the move.
- (r) THE PLANS written 2026-11-10: `INTEGRATION__RUST_PORT.md`, `INTEGRATION__STATE.md`, spec T1's formula
  (`INTEGRATION__TASK_SPECS.md`). Worth a second look before a long build starts on them.

- (t) THE LOGO and the saved BRM-5 viewer (2026-12-04): `lab.css` (`.logo`, a vector data URI), `index.html` (the placeholder), `reference_art/battlerom_ui/brm5_viewer/` (viewer, SVG,
  `vectorize.py`). Check the logo at 52 px (desktop) and 26 to 34 px (phone) on the real title bar, and that the viewer's `index.html` still opens.
---

## 8. PLAY TEST LIST ("Hey Daniel, go test your own game")
- (2026-12-23, CR-MORDEL-VEHICLES; needs the site published) Try: Combined Arms on, your real Mordel.Net account, Refresh now: are all your tanks there, and does each go into a team? Any note on a Battle Value that differs from Mordel's, or an item the engine does not know, is worth reporting. The Type menu on a phone.
- (2026-12-23, CR-MEKBAY-FORCES; needs the site published) Try: a MekBay force of yours with vehicles, infantry or battle armor in it; a MekBay share link pasted into the MekBay box (Menu, custom units); a search for a unit's old name.
- (2026-12-23, CR-COMBINED-ARMS; needs the site published) Try: Combined Arms on and off again; look through the Infantry and Battle Armor lists for names that still say the same thing twice, or a unit you miss (its old name still finds the one that stands for it); a squad of 1 and of 6 suits in the Configure window.
- (2026-12-23, CR-UNIT-TYPES-PAGE; needs the site published, then Options, Combined Arms on) Try: a tank, a helicopter, a transport with a platoon aboard, battle armor and a ProtoMech; the up / down arrows by a helicopter (tap = 1, hold = runs), Land there, Unload; the pictures' size and look; three units in one hex.
- (2026-12-23, CR-WATCH-CARDS; needs the site published) Try: Spectate two bot teams: one team's unit cards in each wing; tap a card; upright on a phone, press Inspect; with three teams use the arrows by the team's name.
- (2026-12-22, CR-LONG-RUNS-2; needs the site published) Try: start a long run (over 10 seconds), close the tab in the middle, open the site again: a line offers Continue.
- (2026-12-22, CR-SAVED-MAP-LIST; needs the site published) Try: Map list, double-click a saved map: it joins the list under its name; run a few battles and look at Results by map.
- (2026-12-22, CR-RESULTS-BREAKDOWN; needs the site published) Try: a run over a map list; read the two tables and the columns on a phone; Copy summary into a chat; open the spreadsheet file.
- (2026-12-21, CR-OWNER-REPORTS-4) Try: the Arrow IV shows its 6-hex minimum and 17-hex near range lines when selected; the camera looks at the TARGETED hex when a shell lands; the cyan target marker stays until the shell lands; Standard / Homing / Standard / Homing bins: the grid names the next Standard bin; a torso critical's report shows "1D6 (upper block), 1D6 (slot)"; Menu > Troubleshooting > Snapshot saves one file. Open: the owner picks sounds from INTEGRATION__SOUND_LIST.md; bot Arrow IV needs a hex spot? (asked 2026-12-20, no answer).
- (2026-12-21, CR-ENTRY-FACINGS) Try: walking on to a hex that two edge hexes reach (the level 2 hill 0312, from 0111 or 0113): tap it with no waypoint set; the turn arrows at the destination offer both facings.
- (2026-12-20, CR-OWNER-REPORTS-3) Try: a tap on another unit on the map in the fire step switches the weapons grid; Arrow IV blasts play once each, solid, with a low "whump"; a jump sounds like a launch; the Menu's "Camera follows" has two toggles; your own distant shots show a cyan reticle on their target hex; a bin that empties hands on to the next; a prone unit's Commit says "Stand still"; a click outside the report closes it and the Report button opens at the newest lines; a spotter that holds fire adds only +1.

- **Field effects (2026-12-10)**: ECM (blue wall, jamming dashes), Active Probe (yellow rings, glow, soft rim, wall) and the still network waves, in the flat map and the 3D tabletop. Try a unit with ECM and a probe (Revenant UBM-2R4); select it and the effects come up; cut a network link with enemy ECM and the wall flares there; Menu -> Field effects (off) and Effect brightness; look at them on a bright map and on one full of cover.

- **Network editor and Auto-configure (2026-12-09)**: Configure team -> C3 network. Try: tap or drag Masters, Slaves, C3i and Nova units into the slots; the small x; "Add another network"; Auto-configure (and Undo). Does it feel right on your phone, and does the setup behave in a battle (lines on the map, Battle Value)?
Built things that only a person at the game can check. Daniel (2026-12-07): "No news is good news": an item stays here until he has tried it once; he
reports it again if it is wrong. Claude adds an item when it ships something no check can really play, and takes it out when Daniel says it works.
When an item comes out because it works, it gets a KEEPER (`INTEGRATION__KEEPERS.md`; Daniel, 2026-12-08), if it has none yet: that is how a
confirmed feature is kept from quietly disappearing later.
- Mine replan (2026-12-20; needs the site published): lay a minefield (a Thunder shot or a dispenser), then walk a unit over it. When a mine hits, its burst should play as the unit steps on the hex, the move should stop there, and the player should be asked to plan again with the MP left (a bot chooses again). Explosions of attacks wait for the end of the phase; mines do not. The switch is Options > Mine hit replan.
- Front page (2026-12-17; needs the site published): on a phone upright, in landscape and on a PC, look at the team box (X at the top right, summary in the centre, the 3x3 start grid, Colour in line with Name and Bot) and the one-line status bar (board, units loaded, Report a problem; the estimate shows there after Estimate). Landscape: settings stack on the left, units on the right, teams as a rail.
- Sounds (2026-12-16; needs the site published): Menu > Sound. Tap units and hexes (click), weapon boxes and Menu switches (switch), watch a move (a thump each hex, a softer one each facing change) and a jump (rocket, then a thump). Loud enough? Noticed too much? Try 4x playback too.
- [ ] Sound wiring (2026-12-17): a tap on an enemy in the attack phase clicks; tapping the same hex twice gives the second, lower double tick; the wing tabs, Commit, Undo and the playback bar give a soft knock; a weapon box gives only its switch.
- Heat roll warning (2026-12-12; needs the site published): run hot, pick weapons until the Heat display's end figure reaches 14 or more, then tap or hold Commit: a box should list each roll with its number (shutdown, ammunition), with Fire and Back to planning. Does it read right, and is it in the way when you meant to run hot?
- Online rejoin (2026-12-12; needs the relay redeployed AND the site published): start an online game, play a turn, then close the browser on BOTH devices (swipe it away on the phone, close all on the PC). Wait (30 minutes is the real test), open BattleROM on one, later on the other: each should go back into the game by itself and reconnect with nothing typed. Also try: Leave in the Menu, then Host / Join (it should offer to go back); a second tab of the same game (it should leave the game alone).
- Twist or flip before TAG (2026-12-12): a TAG unit with an enemy just outside its front arc; at the TAG step tap a twist arrow or the curved arm-flip arrow, TAG, then check the fire phase keeps that twist or flip and offers no other. A unit with flipped arms shows FLIP and a small rear marker; does the arrow read as "flip arms"?
- Report a problem (2026-12-11): the button on the front page's info line, in the Viewer's bar and in the game's Menu (Game > Report a problem). Press it on a phone and a PC: does GitHub open with the details filled in, and does the game file download? Without a GitHub account: do Copy report and Download report work, including inside Messenger?
- TAG at an empty hex (published 2026-12-07 after two fixes): with an Arrow IV, artillery cannons, Thunder ammo or LRM 15/20 on the team; tap a hex, Commit, then fire a homing round at it.
- The homing question: several TAG targets, several rounds; the report stays held until the question is answered. In a live and an online game.
- A distant homing round arriving on a later turn.
- Mines: a mined hex offered for TAG when an LRM 15 or 20 is on the team.
- Back up in the Move tab; a tap on a back-only hex backs into it.
- "Last updated" beside ALPHA in the title bar (browser build only).
- The unit picker: eye, double-click / double-tap, long press, Unit and Model columns, on a phone.
- The pinned unit bars (2026-12-09): Selected bar on top of the map, Active bar at the bottom, on a phone sideways and upright and on a PC; the
  inspector drops from the top bar, the report rises from the bottom one; the camera widget no longer sits on the Menu bar. Also: the Inspect copy
  no longer sits over a full-screen inspector, and the Summary names the unit it shows (both expected fixed by the bars).
- Flush (2026-12-09): with coolant pods or radical heat sinks, tap the Flush flag in the firing phase: the inspector opens at the pod dropdown /
  the radical heat sink switch (its roll shown when on). A pod chosen is spent in that turn's Heat Phase; nothing is used unless you choose it.
  The End Phase asks only when unexpected heat (an Inferno, a fire, a new engine hit) takes you above your heat limit (Heat tab).
- The new tabs (2026-12-09, live): Hex, Status, Weapons, Armor, Crits in the wings and the inspector; Mine / Selected per wing; the Flush flag
  opens Weapons at the coolant pod / radical lines; the inspector and report grips (tap: half / full height); no title bars.
- Wings and report (2026-12-09): upright, a wing and the report never cover each other (opening one closes the other); wide, closing a wing does
  not move the action bar; the heat widget is narrower.

- SECRET DECLARATIONS, TRUE COMMIT-THEN-REVEAL (Batch 5 item 4, left open 2026-12-13): the option hides declarations on the page only. Sealing them online needs a two-pass declaration step in the engine (each side declares without the other's answers applied, then reveal), plus TAG and Physical phases listing their declarations. Daniel's call whether to build it. PARANOIA FINDINGS still open: F1 Content Security Policy, F2 relay guess limit and longer room code, F5 secrets only in local storage, F8 crate scan (`INTEGRATION__PARANOIA_FINDINGS_2026-12-13.md`). Lab crashed-battle replay (E7 b) still open.


- AMMO CHOICES ON ARTEMIS-CAPABLE AND MML BINS (found 2026-12-13, CR-AMMO1): `ammo::bin_choices` returns nothing for a bin with a kind (Artemis-capable, MML LRM/SRM), so those launchers offer no special munition (Narc, inferno, semi-guided...). Core pp.192-193 allow special missile munitions for LRM / SRM launchers. Daniel's call: should an Artemis-capable bin be able to switch munition (MegaMek treats Artemis-capable as its own munition type)?