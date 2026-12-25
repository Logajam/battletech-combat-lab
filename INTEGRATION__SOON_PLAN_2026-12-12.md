# BattleROM "soon" list: review, answers and build plan (2026-12-12)

Checked against the code on main at 95e42dd (PR #461, newer than the audit's 94b40268), plus the rules library (Core Rulebook
summaries) where a rule decides the answer. Nothing was built or changed. Sources for the list: `battlerom/gripe-list-tiers-2026-12-12.md`
(the 41 items) and `battlerom/gripe-list-audit-2026-12-12.md` (code notes); the owner's line-by-line reply of 12:18 PM.

---

## Part 1. Answers to your questions

**Ammo carries over between turns?** It already does in the engine. A bin you pick is kept per weapon until you pick another
(`player_choices.rs`: "Once the option is chosen it stays chosen", your rule of 2026-11-21). When that bin runs dry it drops out of the
list (`ammo::bins_for` skips empty bins) and the weapon goes back to the automatic order. One crack: picking a MODE (for example a
different round in the mode list) clears the bin pick on purpose (`play_session.rs` 1565). And the weapon's round is still read from the
picked bin after it empties (`fire_modes.rs` ~891 does not skip an empty bin), which can leave the plan naming a round the weapon no longer
has. The Arrow IV report (B9, "ammo choice vanished on the next turn") was never reproduced. Plan: fix the empty-bin crack, and add a test
that plays "pick bin, next turn, still picked; bin empties, back to automatic".

**To-hit breakdown: wasn't it done?** Yes, for every weapon and physical attack (P39e, `tn_parts.rs`; the fire screen's breakdown table).
What is left is small: 5 of the 7 kinds of piloting roll still lump their modifiers into one "modifiers for this roll" line (domino step,
bog-down, the hazard roll for entering a hex, and two orchestrator rolls), and the unit card's small TN box shows only the number.

**Blind fire at an unspotted hex.** You chose to make the player switch to the homing round themselves. Nothing to build: on the standard
round the weapon is refused for that hex, and the refusal now shows as a greyed weapon (help-text round 2). Dropped from the list.

**Aimed shots with a targeting computer.** Not built. Today an aimed shot is offered only at an immobile target, as a target button
(`play_session.rs` 1338 `aimable`). Core p.200: a TC lets eligible weapons aim at a MOBILE 'Mech at +3 (no head shots, the TC's -1 is
dropped); at an immobile target a TC aimed shot is -5 (immobile -4, TC -1) except at the head. Not eligible: cluster and flak attacks,
flamers, machine guns; pulse weapons only at an immobile target; never while rapid-firing (p.201). Your design (a mode in the Weapons tab,
the TC listed there, switching the TC flips every eligible weapon to aimed) fits. Two calls for you are in Part 4.

**Charge: wasn't it built?** Yes. The charge itself is built and has been for a long time (`charge.rs`, Core p.78: declared with the move,
resolved in the Physical Attack Phase, damage both ways, spikes, domino). What is NOT built is the person's choice in the Physical phase:
when the charge's number comes out at 13 or more the engine calls it off by itself (`charge.rs` line 80) and the unit gets no other attack,
and there is no "which physical weapon counts" choice.

**Retractable blade as an equipment mode.** Yes, it fits. The punch-with-blade is built and always extends today (CR-GB G-B2). Core p.195:
the choice comes AFTER the punch hits and the location is rolled: extending forces a critical check there (two if structure was damaged),
then a 1D6 roll of 1 destroys the blade. A standing mode in the equipment list ("extend on a hit" / "keep retracted") is a fair stand-in for
that mid-attack question, the same way the auto-charge switch works.

**Attack arrows "in this case".** After a unit commits its fire, the map draws a declared-fire arrow from it to each target with the
to-hit numbers (built 2026-12-03, FIRE ORDER). The engine only records declarations at UNITS (`battle.fire_declared` holds unit ids,
`attack_resolution.rs` 2199), so a shot aimed at a HEX (artillery, a homing round at a hex, mine clearance, smoke) gets no arrow and no
number on the map. The item is: draw those arrows to the hex too. The other half ("spot toggles stay when another unit is picked") is
stale: spotting has gone through the engine since the one-spot-per-spotter fix (S3-1), so a spot belongs to the spotter, not the screen.

**Mortars use the best TN.** Agreed, and it is a small engine change. At a unit target the engine already takes the best of its options
(`mortar_spot`). At a HEX it only considers a spotter when it has no line of sight (`hex_attack.rs` 231-241). It should take the best of
direct, alone-indirect and each spotter there too.

**Semi-guided needs that patch.** Agreed. Direct semi-guided fire at a TAGged target is built; INDIRECT semi-guided fire still fires as
plain missiles (`electronics.rs` ~319). The partial-cover leg rule rides with it.

**AMS control stays a stub.** Taken as: the on/off switch you have is enough for now, and the heat line stays automatic. Moved off "soon"
to the parked list.

**Equipment tab.** It is one tab already: the Weapons tab carries the equipment list at the bottom (P38c). Nothing to split. What is left
there is three stubs a person cannot set: spikes, the vibroblade and the shield (`stubs.rs`). The shield is the hard one: raising it is a
mid-attack question by the book.

**Tied ammo explosions?** When heat forces an ammo explosion, Core p.107 picks the bin with the most damaging shots, then the one with the
most shots left, and only if still tied the controlling player chooses. The engine does the first two (`heat.rs`); only the last tie is
a random pick (`stub_heat_explosion_bin`). It needs two bins of the same weapon kind with the same shots left at the moment of an explosion:
rare. A one-line pick for a person's unit, only then.

**Command console?** Core p.203: a second MechWarrior (the commander) with their own damage track. In the End Phase the two can swap
seats; the one in the back seat takes no ammo-explosion damage (heat and head hits hit both); both roll to avoid damage in a fall; if the
main cockpit slot is destroyed the commander takes over; the commander can spot for indirect fire with no spotter penalty. Today it is a
stub (`stub_console_swap`), and units and the setup screen hold only one set of Gunnery / Piloting skills. Building it means a second
warrior per unit (skills, damage, the swap in the End Phase, the spotting bonus) and a way to set it up. The same groundwork serves
tripods' crews later.

**Starting states?** Activated gear and Nova networks already start the way you set them before the first move. What is left: a per-unit
start for the other settings (a charged bombast laser or capacitor is only a global Options switch today, `STUB_BOMBAST_START`), and an
entry for it in the setup's "configure unit" window, so it can be set before the battle rather than on turn 1.

**Leftovers?** (activated gear, P38c) Three things: (1) your call on whether C3 network setup should also be reachable from inside the
game (today it is in the Lab's team Configure window; Nova already is in the Weapons tab); (2) a check that every switch leaves the bots'
battles unchanged (a test, not a feature); (3) dumping ammo before the game, a separate wish with no switch yet.

**Equipment names.** iNarc goes on the list of known flaws: the improved Narc shortens to "IN". I ran the weapon grid's short-name rule
over all 287 weapons in the equipment data: 23 short forms stand for two or more weapons. The worst: ER Medium Laser and ER Micro Laser
are both "ERML", Medium and Micro Pulse are both "MPL", Binary and Bombast lasers are both "BL", Light TAG and Long Tom are both "LT",
Streak LRM 10 / 15 are both "SLRM1", and Extended and Enhanced LRMs collide. The cause is the 5-character cap: it cuts the rack size off
LRMs and drops most of a name. Light PPC as "LP" is the same cap. The unit filter's duplicates are a separate cause: its drop-down merges
names that differ only in spaces and capitals, not aliases, so pairs like "AMS" and "Anti Missile System" or "RAC 2" and "Rotary AC 2"
both show. Fix: run the names through the equipment alias table first.

**Code-based movement modifier on the placard.** Kept, as you said (P24: colour the TMM box by the mode the unit moved in this turn, same
colours as the move arrows, colour-blind palette included).

**Shared locations on superheavies.** You are right that it works: the parser reads a superheavy's two-items-in-one-slot lines
("A | B") and pairs them (`mtf_parser.rs` 325). The backlog item is something narrower: two copies of a big weapon that spans locations,
both putting slots in the same location (two Thumpers in one centre torso), get glued together wrongly. Only an illegal design does that
(the Uni ATAE-70). Dropped.

**Unchecked equipment: a testing gap or a rules gap?** A rules gap. Armour types, cockpits, Narc / iNarc pods and MML / ATM modes are
built and run; what is missing is the line-by-line read of the Core pages against the code that the other equipment got (CR-GB covered
some physical weapons and composite structure). Nobody knows yet whether they are right. It is a reading job, not a feature.

**Moved units on the map.** Confirmed: in the Movement phase a unit that has moved steps back to 40% and carries a check mark, and its
TMM shows on the placard (`play_map.js` 346, 400). So the old item (TMM on the unit strip) is dropped and replaced by your "faint path
lines for units that already moved, brighter when you select one". No such trail exists in the code today.

**The ECM wall turning into a solid blue wall.** The tabletop view draws the ECM wall as four stacked bands that fade with height
(`play_fx.js` 132-138). A solid wall suggests the fade (transparency) failed on that machine's graphics. The overlay you mean is Menu >
View > "Debug info" (window size, insets, phase, camera). Adding an FPS counter, the graphics renderer name, the WebGL version and how many
effect pieces are drawn would make a report like this one diagnosable. Kept as a small item.

**Hex card?** The Hex tab is built (level, terrain, buildings and mines, range, the units there). What the design record still wants:
what it costs THIS unit to enter (MP) and what it risks there (a piloting roll, water, ice, a minefield). It fits the movement batch.

**Text size.** Not fully done: 21 style rules on the play page are under 11 px. Most are the weapon boxes themselves (10 px names, 9 px
ammo tag, 8 px location). So it ties straight into your Light PPC point: give the weapon grid more letters and a little more size,
rather than a page-wide 11 px floor. The blanket floor and the 32 px tap rule are folded into that item.

**"These problems seem stale."** Checked each:
- Esc: still undoes your last step when nothing is open (`play_controls.js` 253-261); nothing deselects. Only matters with a keyboard.
  Dropped unless you want it.
- Open questions (indirect as a mode button, default tabs, Mine / Selected): the page has shipped its guesses since 2026-12-09 and you
  have played with them. Dropped; the guesses stand.
- Defender's choices done MegaMek's way: the engine already decides all four (LOS on a border, DFA displacement, domino step, AMS order).
  What was left is reading MegaMek's source to confirm they match. No player sees a difference. Moved to research.
- Deployment calls: settled. Walk-on is the default, the depth is 0 (the book's edge hexes) and the other two stay options. Dropped.

**Time travel already moves the units, so what is the problem?** Stepping back through REC works without a reload. The reload happens when
you start a new timeline from a past step (Modify here / Play from here) or move between timelines: the page writes the new timeline to
storage and reloads itself (`tt_layer.js` 375, `play.js` 88-105). It works; you lose the camera, zoom and open panels, and the engine
replays the game from the start, a second or two on a long game. Dropped as a nuisance, not a fault.

**Could a replay record realistically get that big?** No. Measured 2026-11-24: a duel's event record is about 45 KB, an 8 v 8 battle
about 240 KB, and a replay page grows by 20-40 KB per battle. Browser storage gives a site about 5 MB. Only a game with many timelines
could stack up (each timeline file carries its parent), and the page already falls back to dropping the replay if storage is full.
Dropped.

**Crash condition in the saved game.** Agreed, and today it is the other way round: when the engine refuses or crashes on a step, the play
page REMOVES that step from the saved game (`play.js` 194-197), so a saved file never contains the moment that broke. Plan: keep the
failing step and the error in the save as a separate "crash" record (not replayed), so "Report a problem" plus the saved file reproduces
it. The Lab's crashed-battle replay (E7 b) is the same idea for simulated battles; kept as its own smaller item.

**Automatic reconnect test: how would you do that?** It already exists: `tests/check_web_online.py` opens two headless browsers on one
game, cuts the link and checks both reconnect by themselves; since PR #455 it also closes BOTH pages and checks they rejoin the same room
and the battle goes on, and `check_relay_reconnect.mjs` checks the relay keeps a room for half an hour and a day. The only path with no
test is the manual Menu > Reconnect button. Dropped as a separate item; that one case can be added to the existing check when it is next
touched.

**Simultaneous declarations.** By the book, fire is declared unit by unit in initiative order and later declarers know what earlier ones
did, which is what the game does. A house-rule option for secret declarations (everyone declares, then all are revealed) needs
commit-then-reveal online, or the second player's machine could peek (`seat_link.rs` notes it is missing). Kept as an option, with scope
calls in Part 4.

**Install icon like mekbay.** Kept: no web app manifest or home-screen icon exists yet (`index.html`, `play.html`). A manifest, icons and
full-screen start mode.

**Mordel.Net terms.** The item was only "Mordel.Net's terms of use were never read; ask the site owner before building more" (backlog
2b). You use his API as intended with your own key. Dropped.

**Paranoia check and "Trust but verify" (both kept).**
- Paranoia check (`INTEGRATION__BATTLEROM_UI.md` Section 12): a hardening review, findings and fixes. Scope: outside text shown on a page
  (unit names from Mordel / MekBay / files, the opponent's names: escaping everywhere); files and messages we parse (saved games, run files,
  the opponent's setup: huge sizes, odd keys, a bad .mtf must error, never hang); the MekBay inflate size limit (a "zip bomb"); where the
  Mordel key and MekBay id live and that they never land in an address, log, save, bug report or the online log; only the hosts we mean
  (a Content Security Policy tag); the room code's strength against guessing and what a stranger who guesses one can do; window.open,
  the service worker, no eval; Rust crate vulnerability scan; and your own housekeeping (replace the Mordel key pasted in chat on
  2026-12-01, delete the old Cloudflare token). I would add one point: the online dice seed is a number both machines know, so a modified
  page could foresee rolls.
- "Trust but verify" (Section 11): a button in the Accounts box opening a pop-up that says plainly what the player trusts (this site,
  their browser, Mordel.Net, MekBay), what is stored where, where it is sent, how to check that themselves in the browser's developer tools,
  where the public source is, how to take a key back, and the honest limit (the page cannot prove the site serves the public code). Its
  text depends on what the paranoia check finds, so it comes after.

---

## Part 2. Revised list

Status: KEEP (stays on "soon"), NEW (from your reply), DROP, DONE, MERGED (folded into another line), PARKED (off "soon"), BOTS (new bot
group, maybe next week), RESEARCH.

### Firing and attacks
- NEW   Ammo bin choice holds until empty or changed: close the empty-bin crack, add the turn-to-turn test (from your rule; B9 evidence)
- KEEP  To-hit breakdown leftovers: name the items in the 5 lumped piloting rolls; TN box breakdown on the unit card (B4)
- DROP  Blind fire opens on standard rounds: the player switches; the weapon greys out (B8a)
- BOTS  Bots never fire homing at a hex (B8b)
- KEEP  Targeting computer aimed shots: per-weapon aimed mode in the Weapons tab; TC row switches all eligible weapons (P37a)
- KEEP  Charge in the Physical phase: call off at 13+ and attack another way; weapon choice (P37c)
- MERGED Retractable blade extend choice -> equipment modes, below (P37d)
- KEEP  Arrows and numbers for attacks at a hex (P21b; spot-toggle half stale)
- KEEP  Mortar at a hex takes its best TN of direct, alone and each spotter (P21c)
- KEEP  Semi-guided indirect fire and the partial-cover leg rule (N10d)
- PARKED AMS heat line for a person: stays automatic; on/off switch is built

### Movement and physical (as is, per your reply)
- KEEP  Drawn routes: stand-up moves take waypoints; a jump picks among its equally short paths (Core p.50 errata: shortest path only) (DRAWN-b)
- KEEP  Charges take a drawn route (DRAWN-c)
- KEEP  Pick up a club: a person's choice, the engine obeys, the button in the Hex tab (P35b)
- KEEP  Facing choices show their MP cost (DR 18)
- KEEP  Hex tab: what this unit pays to enter and what it risks (DR 4, moved here)
- KEEP  Eject from a prone 'Mech at the stand-up question (LATER-g)
- KEEP  Clearing minefields by artillery or a 15-damage missile (N10b)

### Unit cards and equipment
- DONE  Equipment tab is one tab with the Weapons tab (P35c, the tab part)
- KEEP  Equipment modes: retractable blade (extend on a hit / keep retracted), spikes, vibroblade; shield last (P35c, P37d)
- KEEP  Tied ammo bins: one pick for a person's unit, only in the rare last tie (P35d)
- KEEP  Command console: second warrior, seat swap, spotting; needs per-unit second skills (P35e) [your scope call]
- KEEP  Starting states per unit, and in the setup's configure-unit window (P35f)
- KEEP  Activated gear leftovers: C3 setup in game? [your call]; bot check test; ammo dumping wish (P38c)
- KEEP  Names: iNarc; weapon grid labels (no 5-letter cap: Light PPC, LRM sizes, the 23 clashes); filter aliases; LRM-Artemis form (P27)
- MERGED Text floor 11 px / taps 32 px -> weapon grid labels (DR 13)
- KEEP  Placard TMM box coloured by movement mode (P24)
- DROP  Superheavy split items (illegal design only; shared slots already work)
- RESEARCH Unchecked equipment: read the Core pages for armour types, cockpits, pods, MML/ATM modes against the code (S3-9)
- DROP  TMM on the unit strip (placard already shows it and dims) (C7h) ->
- NEW   Faint moved-path lines for units that moved, brighter when selected
- NEW   Debug info overlay: FPS, renderer, WebGL version, effect counts (for the ECM blue-wall report)

### Screen and controls
- MOVED Hex card -> movement group
- DROP  Esc deselect (DR 14)
- DROP  Open questions: indirect mode, default tabs, Mine/Selected; the guesses stand (P38f)
- RESEARCH Defender's mid-phase choices checked against MegaMek's source (P36)
- DROP  Deployment open calls (settled; options stay)

### Replays, online and saves
- DROP  Candidate timeline reload (works; a nuisance) (REC-d)
- DROP  Replay record outgrowing storage (not near the limit) (REC-e)
- NEW   Keep the crashing step and its error in the saved game for issue reports
- KEEP  Lab crashed-battle replay plays up to the crash (E7 b) [lower]
- DROP  Automatic reconnect test (exists; Menu > Reconnect case can join it later) (RECON-3)
- KEEP  House-rule option: secret simultaneous declarations, commit-then-reveal online (P6-2) [your scope call]
- KEEP  Install icon / full-screen home-screen launch like mekbay (P40)

### Checks
- KEEP  Paranoia check: review, findings, then fixes (FP)
- KEEP  Trust but verify pop-up, after the paranoia check (FP)
- DROP  Mordel.Net terms of use (P17b)

### Bots (new group, maybe next week)
- B8b bots fire homing at a hex; later: bots use TC aimed shots, call off charges, pick blade/club choices the way a person can.

Count of the 41: 24 kept, 10 dropped, 2 merged, 2 to research, 1 done, 1 parked, 1 to bots. Plus 4 new from your reply
(ammo bin hold, crash step in the save, moved-path lines, Debug info), so 28 lines stay on "soon".

---

## Part 3. Build plan (for your approval)

Sizes: S = a session or less, M = one to two sessions, L = several. "Rules call" = needs your answer first. Every batch on a branch,
PRs merge once checks pass (your rule), publishing and relay deploys still asked. Cost rule applies: pause if the plan's usage climbs.

**Batch 1. Quick fixes and look (S each, no rules calls; can start right away)**
1. Ammo bin holds until empty or changed: empty-bin crack + turn-to-turn test.
2. To-hit breakdown leftovers (5 piloting rolls name their items; TN box breakdown).
3. Mortar at a hex takes its best TN.
4. Weapon grid labels and names: drop the 5-letter cap, fix the 23 clashes and iNarc, slightly larger box text; unit filter merges aliases;
   LRM-Artemis form in the ammo menu.
5. Placard TMM box coloured by movement mode.
6. Debug info: FPS, renderer, WebGL version, effect counts.
7. Install icon: manifest, icons, full-screen start.
Order inside the batch does not matter; 1-3 are engine, 4-7 page only. Could be one or two PRs.

**Batch 2. Firing choices (M-L; rules calls first)**
1. Targeting computer aimed shots as a Weapons-tab mode (engine rule p.200-201 + page). Rules calls A, B.
2. Equipment modes: retractable blade, spikes, vibroblade (shield last, may need a pop-up). Rules call C for the shield.
3. Charge choices in the Physical phase: call off at 13+ and attack another way (greyed when 13+, per your grey-out rule). Rules call D.
4. Arrows and numbers for hex attacks (engine sends hex declarations; map draws them).
5. Semi-guided indirect fire and the partial-cover leg rule (rules reading from the library first).
Depends on: nothing in Batch 1, except 2 and 1 share the equipment list code, so they go in that order.

**Batch 3. Movement and physical (M-L)**
1. Drawn routes: stand-up moves with waypoints; jump path choice among equally short paths; charges with a drawn route.
2. Facing choices show MP cost; Hex tab shows this unit's entry cost and risks (shared code: both ask the engine what a step costs).
3. Pick up a club (engine obeys a person; button in the Hex tab).
4. Eject from a prone 'Mech at the stand-up question.
5. Clearing minefields by artillery or a 15-damage missile (engine).
6. Moved-path lines (uses the same drawn-route record as 1).
Depends on: 1 before 6. Independent of Batch 2, so 2 and 3 can run side by side on separate branches.

**Batch 4. Unit setup (M-L)**
1. Starting states per unit, in the configure-unit window.
2. Activated gear leftovers: bot-unchanged test; C3 in game if you want it (call E).
3. Tied ammo bins: the rare pick for a person.
4. Command console (L): second warrior, swap, spotting, setup. Call F. Lays groundwork for tripod crews.
Depends on: 1 before 4 (the console's second warrior is set in the same window).

**Batch 5. Saves, online, checks (M)**
1. Crash step and error kept in the saved game; then the Lab crashed-battle replay.
2. Paranoia check: a written findings list first for you to read, then fixes.
3. Trust but verify pop-up, written from 2's findings.
4. Secret simultaneous declarations option with commit-then-reveal (M-L). Call G.
Depends on: 2 before 3. 4 touches the online protocol, so after the paranoia check, which reviews that same protocol.

**Research (whenever, cheap):** read the Core pages for armour types, cockpits, pods, MML/ATM modes against the code; compare the four
defender choices with MegaMek's source. Each ends as a findings list, fixes added to the list if any.

**Bots (next week, if you say so):** B8b, then teaching the bots the new person choices from Batch 2.

My suggested order: Batch 1 now (no questions needed), Batch 2 and 3 next in parallel once you answer A-D, then 4 and 5.

---

## Part 4. Rules and scope calls I need from you

A. TC aimed shots: does one aimed location go with the target (every aimed weapon at that 'Mech aims at the same location, as the page's
   aimed-shot button works today), or can each weapon aim at its own location?
B. TC switch: when you turn the TC row on, should weapons that cannot aim right now (pulse at a moving target, rapid-fire, cluster) just stay
   unaimed and greyed, or should the TC row itself be greyed if no weapon is eligible?
C. Shield (P9, p.195): raising or lowering it is decided during attacks. A standing mode like the blade, or is a pop-up acceptable here?
D. Charge, "which physical weapon counts": what choice did you mean? The engine already adds spikes to a charge by itself. Is it only the
   spikes, or something else?
E. C3 network setup from inside the game, as Nova is: wanted?
F. Command console: build it now with a second set of skills per unit in setup, or park it until tripod crews (they need the same thing)?
G. Secret declarations house rule: per phase for everyone at once, or per initiative step? And should it be offered in local games too, or
   only online?

---

## Part 5. The owner's answers to calls A-G (2026-12-12, in chat) and the go-ahead

The owner: "Any other questions or can you work through those lists?" (after the seven answers below).

- **A. Aimed location:** "Aimed location applies to all weapons at a target."
- **B. TC switch:** "Turning the Targeting computer on, just toggles all weapons that can aim to their aim mode. 1 button instead of
  clicking them all at once. Note that Aim mode automatically toggles off at the end of the turn for all weapons. Weapons that can't aim
  function normally." (So: no greying of the TC row; ineligible weapons are left alone; aim mode clears at turn end.)
- **C. Shield:** "Question pop up for shields. In the weapon tab add a mode for 'Automatic' where the shield will raise unless the player
  declares an action that prevents that automatically. Default is 'choose' mode."
- **D. Charge and weapons:** "Spikes and Lances are applied to Charges automatically. Shield's effect on a charge applies if the shield was
  raised during the movement phase when the charge was declared. (And it stays raised through the ranged attack phase too.)"
- **E. C3 in game:** "Not a legal option. C3 networks should have the option for their equipment to be turned off in the weapons tab. When
  they turn on again they return to their network." (So: no network setup in game; an on/off for the C3 equipment row.)
- **F. Command console:** "May as well add multiple crew members. Command console gets a spot in the weapon's tab with a dropdown letting
  you pick which pilot. Show each pilot's skill and hits in that list. Tripods operate under their own rules." (Build now; tripods later.)
- **G. Secret declarations:** "Simultaneous attack phases? Per phase. Tag, Shooting, Physical." (Per phase, for the TAG, weapon and
  physical attack phases. 

- **G, second half (the owner, 2026-12-12, in chat):** "Both. Simultaneous declaration is a house rule in options." (Offered in local and online
  games, as an option on the Options tab, default off.)

Status: go-ahead given for the batches in Part 3 (Batch 1 first). No calls open.

**Standing order (the owner, 2026-12-12, in chat): "after each batch merge and publish."** So each batch ends with: `--full` once, a PR merged with a
MERGE COMMIT, then `tools/publish_public.py --push` and `tools/publish_web_lab.py --push` from a clean `origin/main`. The relay is still
redeployed only when asked.
