## CR-WET-JUMPS (2027-01-02) REVIEW PENDING (higher-level model)
Three faults that 650 fast games on the published build turned up. The owner: "1. yes. 2. That should cause a domino effect. 3. check and fix if needed."
- **Jump jets under water (Core p.50).** BTTT jumped with leg jets that were under water (228 jumps). Cause: it read the jump MP a 'Mech has on dry land. It now asks `water::jump_mp`, for
  itself and for how far its target may come. The same reading sat in two of Hydra's estimates of this turn's moves (`would_be_chargers`, `could_do`), in its order of moving, and in the
  jump MP the play page shows a person; all ask the same now. Left alone: figures of what a unit can do in general (deployment, roles, Princess's and CASPAR's weights, as MegaMek has them).
- **A move that ends early in a hex somebody stands in (Core pp.49, 113-114; TW p.57).** A 'Mech bogged down in magma in a friend's hex and both stayed there. Cause: only a fall in a
  terrain roll and a stop by a mine asked who else was there. `walk_path` now asks wherever it ends a move early: bogged down, brought down by a mine or by what the magma burnt, a fall in
  a building. The one already there makes its roll and is pushed on, away from the hexside the mover came in by (`Battle::came`; before, the way the mover faced, or a 1D6). One that is
  itself bogged down cannot step aside and falls in the next hex (TO:AR p.61).
- **Blows and water (Core pp.66, 77, 238).** No +1 for a kick that starts under water, nor against a 'Mech that has fallen; and where the water does cover, a hit on a leg is ignored unless
  it came off the Kick Location Table (a club, a physical weapon, a punch at a quad). Causes: the height a target is judged by was a standing 'Mech's for everybody
  (`physical.rs` `stands_as`), and nobody asked where the kick started or where the blow landed. One answer for the attack, its named items and the bots' plans: `physical.rs` `Cover`.
  With its own height a fallen 'Mech in a Level 1 building is wholly inside it: +2, not +1 (p.136).
- Not changed, in the backlog: a stuck 'Mech that is pushed, charged or jumped on; when exactly a fall in a friend's hex pushes it out; the standoffs the same games showed.
- Reference battles: three of 76 play differently (`lance_woods`, each first at such a kick or a bot's estimate of one) and are recorded again.
- 1,099 fast games on the fixed code, read by script: no jump over the MP a unit has where it stands, no two 'Mechs in one hex, every kick and leg hit as above.
- Certification: CR-CMB2-PHYSICAL-WATER, CR-APX-QUAD-PARTIAL-COVER and CR-APX-TRI-PARTIAL-COVER corrected, now correct, and renewed; the gap `water-kick` is closed. Others were due before.

## CR-PUNCH-COVER (2027-01-02) REVIEW PENDING (higher-level model)
The owner, on the +1 that Depth 1 water gave against a punch: "go ahead and fix punches that way. I might go look it up on the forums someday or ask a question, but rules as written that
makes sense."
- **The rule.** Partial cover never applies to an attack whose hit location table has no leg in it (Core p.66, with a punch at a 'Mech on two legs as its example; p.77 says it
  again for water). It is the table that counts, so a kick from one level up, which is on the Punch Location Table (p.77), pays no +1 either. A quad's table has its front legs: it
  keeps the cover (p.238).
- **Cause:** one base number for every blow at a target, its cover included, and nobody asked which table the blow is on.
- **Fix:** `physical.rs` `over_cover` gives those blows the +1 back, and its comment has the pages. Everything that works a blow out asks it: the attack, the numbers and their
  named items on the page ("partial cover" is no longer among a punch's), and the bots' plans and estimates (`gladiator.rs`, `move_eval.rs`, `princess_modern.rs`).
- The same +1 from standing in a Level 1 building goes the same way: it is the same sentence of p.66.
- **Found beside it, not changed** (backlog, section 3): a kick from Depth 1 water at a 'Mech in it still pays the +1, a fallen one wholly under it included, and a club's hit on a covered
  leg still lands.
- Reference battles: four of 75 play differently (`lance_woods`, each first at such a number) and are recorded again. With them went the last death from above, so `hydra_both__ev_dfa_b` is
  played with the older range rule as well (`HYDRA_BASE=best`), and `hydra_red__cov_melee_hatchet_jump_dfa` is new: PHYS_DFA is in two battles, a NOTE.
- Certification: CR-CMB2-PHYSICAL-WATER (now partly done), CR-APX-QUAD-PARTIAL-COVER and CR-APX-TRI-PARTIAL-COVER corrected and renewed; the gap is now `water-kick`. Others were due before.

## CR-CORE-FOUR (2027-01-01) REVIEW PENDING (higher-level model)
Four rules the certification found different from the Core Rulebook. The owner: "Fix." to three of them, and on jumps: "Its not shortest line. Yeah, that needs to be changed
too. You can jump around small mountains sometimes."
- **Jumps (pp.50-51, 242).** Cause: only the straight line was looked at. Now a jump is legal if ANY of the equally short paths is clear, and refused only when all are blocked
  (`combat.rs` `build_jump_states`, `jump_path`). The book's own example on p.50, which was refused, is a test. Two to four times faster than before (16x17, jump 8: 75 us to 24 us).
  The bots use the same list. A MOVE event names the hexes passed over when a jump goes round something (`loc`), and the page's hop bends round it, on the flat map and in 3D.
- **Which path, where it matters** (the player's pick in the book; the engine's here): the one that breaks the fewest civilian buildings (p.132), then the straightest; a death
  from above hangs in a free hex beside its target if one of the paths ends on one (p.79), before the straightest.
- **Blasts (p.181).** Cause: each area weapon kept its own list of "everyone this near", and none asked how high anyone stood. Now one question for all of them (`artillery.rs`
  `blast_reaches`): the level of the burst and the one above; nobody wholly under water; two hexes out and more, a hill in between shields and partial cover counts. Artillery, bombs,
  booby traps, airburst mortars, saturation fire, and what the bots expect of each. A VTOL low over a burst is hit now; it never was.
- **Leg weapons (p.61).** Cause: a line of sight worked out the target's partial cover and never the firer's. Now it has both (`LOSTrace::own_cover`): leg weapons are greyed out through
  the firer's own cover, at a unit or at a hex; indirect fire is free of it. The bots' movement estimates count it.
- **Smoke (p.190).** Cause: a round laid its smoke as it landed, while others still had to fire. It now waits for the end of the phase (`smoke.rs` `settle`). Same cause, same fix: HVAC smoke.
- **Home edges: a ruling, not a gap.** The owner: "That is something players decide before the game." The game stays as it is.
- Reference battles re-recorded on purpose: 48 of 75 the same, 27 differ, each first at a unit's count of places to go (more jumps allowed), but `cov_hvac` (its smoke rises at the phase's end).
- Certification: seven rules corrected and renewed, three turned into rulings; CR-PLAY-DEPLOYMENT-DEFAULT and the others `--mine` lists were due before this and are left due.

## CR-HYDRA-PRESENT (2027-01-01) REVIEW PENDING (higher-level model)
The owner, on a run of 36 Hunchbacks (BTTT) against 15 Clan 'Mechs (Hydra): "Why is hydra letting BTTT beat the snot out of it?"; "that's supposed to be the kalidasa map".
- Cause: Hydra judged each trade against a typical turn read off every gun at its best range. Against 36 AC/20s that said the Clans take 665 for every 192 they deal, so a
  trade of one for three beat waiting and they walked into the Hunchbacks; Hydra's Hunchbacks read the reverse and waited for three-for-one trades while out-shot.
- Fix: the ratio of the two sides' typical turns is read at the ranges they stand at now (`hydra_range::present_turn`; switch `HYDRA_BASE`, ON by default, "best" = as
  before, checked to play identically). Nothing else changes.
- Kalidasa, his forces, the Clans against BTTT: 12 - 7 where Hydra was 3 - 17. The 16 standard sets head to head: level (310 - 320). Six uneven sets against BTTT, Princess
  and CASPAR: 510 - 197 where Hydra was 447 - 241. INTEGRATION__HYDRA.md "The exchange as it stands" has every number and what was tried and dropped.
- Not fixed: Hydra driving the Hunchbacks still stands off (cause noted there).
- His run file was played on 16x17 Badlands 2 because its setup named that board; no fault found in the map choice.
- Reference logs updated (`check_rust_reference.py --update`): the Hydra battles play differently; `hydra_first_*` plays the first version with `HYDRA_BASE=best` and is
  unchanged. `hydra_both__ev_dfa_b` no longer has its death from above, so PHYS_DFA is in one reference battle (it was in two): still covered, a NOTE.
  Commander benchmark, same engine: Hydra 1648 (1642 without the change).
## CR-VIEWER-WATCH (2026-12-31) REVIEW PENDING (higher-level model)
The owner: "when viewing a battle, you can start viewing it before the battle is done replaying." and "are there any other places where this type of error is occurring? Lets fix them too."
- **A click on a Results battle (or Load by seed) now WATCHES it**: the Viewer's frame is the play page playing that seed from turn 1 (`lab_results.js` `watchBattle`,
  `setup.viewer`), not the finished record opened at its end. Go back in time gives the bars. A played game still opens its own record;
  a page with no cross-origin isolation falls back to the old way.
- **Jump to end** on the playback bar of every watched battle (not an online watcher's): greyed out until the engine has finished, then lit (the owner: "add jump
  to end. Have the button. its greyed out until its ready. then it lights up."). `pbAwaitEnd` asks for the end apart from the playback (`play_playback.js`).
- Same cause, repeated data: the live feed's steps are differential too (a playback holds a skipped attack step's changes in `PB.held`); Princess's heat maps are null
  when unchanged; the game's end no longer carries the record a second time inside an unused viewer page (`replay_html`).
- Same cause, storage refusing big things: a played game's results and last-played copy, and the battle "go back in time" came from, go through `stash` / `unstash`.
- Checked: `check_web_ui` (its replay step now waits for the watch), `check_web_lab`, `check_web_online`, `check_web_play`, `check_web_rec`, `check_web_watch`,
  `check_web_replayfx`, `check_play`, `check_lab_server`, `play_session`, keepers; the reported battle watched in a browser (Steiner, turn 68, as its run file). Not `--full`.

## CR-REPLAY-DIFF (2026-12-31) REVIEW PENDING (higher-level model)
The owner: "When I click on the battle, the view is not opening so I can watch it." then "So it needs to be using differential changes. Make it so."
- Cause: every replay step held every unit's whole state. A 68-turn, 51-unit battle made 72 million characters (65 million repeats), which localStorage refused, so the
  Viewer stayed blank with the error hidden under it.
- **A step now holds only the units that changed** (`history.rs`); the pages carry the rest forward (`fullStates`, `replay_handover.js`; the built-in viewer page does
  its own). That battle's record: 4.1 million characters, identical to the old one once filled in.
- A record still too big for localStorage is handed to the Viewer through IndexedDB (`handReplay` / `takeReplay`); the Viewer says it is working, and shows a failure.
- Checked: `check_web_replayfx`, `check_web_rec`, `check_web_watch`, `check_web_play`, `check_lab_server`, the `play_session` tests, and the reported battle opened in a
  browser. Not the full run. `cl2_history.rs` checks nothing (the answer key holds no replay records).

## CR-MAP-KALIDASA (2026-12-31) REVIEW PENDING (higher-level model)
The owner, with a screenshot of a Mech Almanac video: "Do you think you can make that map and add it to battleROM?"; "I have determined the bridges are level 0."
- New board `data/44x34_Kalidasa.board`, read hex by hex off the screenshot: hills to level 3, light and heavy woods, a depth 1 river, single rough hexes.
- The river's pale stretches are land bridges (the owner: "land bridge in this case"): plain clear ground at level 0.
- Read off a picture: the outer columns were under unit icons (left clear), light against heavy woods and the rough hexes are judged from the drawing.

## CR-ONLINE-PUSH (2026-12-29) REVIEW PENDING (higher-level model)
The owner: "what can be done about that security hole while still allowing file sharing?" and, on fixing: "Im not going to say no to fixing things."
- Cause: the online code took what the other page sent as if this project's own page had written it, and let it name files. The fix of CR-ONLINE-SAFE-SHARE checked
  the names; now nobody names anything.
- **Players send files and never ask for them.** Each page sends the text of its own team's units, and the host of the maps, ahead of the message that names them
  (`lab_online.js` `say`, message `file`). The messages `need` / `units` are gone.
- **Maps are shared too**, so a networked game shares whatever one side is missing. A map the joiner lacks, or has under the same name with other contents, is lent for the
  game (`lab.js` `lendMaps`; `setup.maps` in the engine's setup, `runs.rs`): not in the map list, given back on leaving. Units work the same way.
- **Everything received is read by `online_safe.js` first**: known messages with known fields, each of its own kind and inside its limits. A unit is then read by the engine and a
  map by the engine's own parser (`check_sent_map`). Texts that came with a setup are kept in memory (`SetupPaths::held`), no longer as scratch files.
- The engine takes a unit's or a map's name only as a plain name inside the data folder (`plain_name`), refuses the Lab's own settings as options (`LAB_OWN`), and the
  desktop program answers only its own page (`own_page`).
- The saved game, the seats, the map and the start are the host's to send; a start counts only after this player's Ready, with the seed the two players' numbers give.
- Online play's version is 2: a page or a download from before cannot join one from after, and says so.
- Tests: `check_online_safe.mjs`, `check_lab_online.py` (two desktop programs, one with a map and units the other lacks), `names_inside.rs`, more in `check_lab_server.py` and
  `check_web_online.py`. No battle changes: no reference log differs; no certified rule touched.

## CR-ONLINE-SAFE-SHARE (2026-12-28) REVIEW PENDING (higher-level model)
A hole in CR-ONLINE-UNIT-LISTS, found the same day (the owner, on sharing: "preventing malicious actors from doing anything malicious").
- Cause: the page read whatever unit name the other player asked for, and the desktop program's `catalog::ensure` let a full path stand in place of its data
  folder, so in the Windows program the other player of an online game could have been sent any text file of the computer. The website reads only its own packs.
- The page now sends only a unit of its own list that is on one of its teams; `ensure` takes only names inside the data folder. Checked in
  `check_web_online.py` and `check_lab_server.py`.
- It was in Combat Lab's copy of the site and its download (build ebfbde1) for a short while; battlerom.com never had it.

## CR-ONLINE-UNIT-LISTS (2026-12-28) REVIEW PENDING (higher-level model)
The owner: "Connection is being refused because the unit counts differ. That needs to stop."
- Causes: the lobby compared how many units and maps each page had loaded, and Combined Arms adds units to that count. After a refusal the page kept the other
  player's greeting and its own seat, and replayed them on the next try, so the warning stayed with Combined Arms off again.
- The counts are no longer compared, and a refused connection is forgotten whole. A unit this page does not have is asked for and arrives as its file text in the
  team entry (`need` / `units`, `lab_online.js`): never added to the unit list. Between the desktop program and a browser every unit of the other player's is taken
  from them, so both play the same file.
- The host's options, map and team are borrowed: the player's own are kept aside (`battlerom.online.own`) and put back on leaving, or on the next visit.
- Unit versions: two copies of the same kind (both browsers, or both desktop) must still be the same release; the refusal now says each one's release date.
- A map the joiner does not have is still not sent: Ready says which one. Keeper K24; `check_web_online.py` plays the case.
- Two page checks that read the view after a fixed delay, and failed on the slow runner, now wait for what they check or use the figure's own clock
  (`check_web_fx.py` the dashes, which repeat every 1.6 s; `check_web_tabletop.py` the walking step and the free camera).

## CR-GUN-FACING (2026-12-26) REVIEW PENDING (higher-level model)
Field guns (the owner: "Lets fix that gap."). They turn like a turret: any facing when firing, forward again in the End Phase (Core p.61, TW p.99, TO:AUE
p.123), so the old "one turn's shots share an arc" rule was right. Two faults fixed: only the first two targets were compared, so three guns could cover
more than one arc (cause: the phase's split-fire state kept the first target only; it now keeps the facings that hold all of them), and the facing used did
not show (`InfantryData::gun_facing`, the base's front until the End Phase). Certified rules touched are glances; CR-PLAY-END-PHASE and
CR-CMB1-TORSO-TWIST were already due and are left due.

## CR-OWN-BODIES (2026-12-26) REVIEW PENDING (higher-level model)
A design of the player's own stood as a token on the 3D board (the owner: "Shouldn't the model hash activated on the 2 custom mechs?"). Cause: the made-up bodies
are files made ahead, one for each chassis in the library, so a new chassis had none. Now the play page hands the unit files a battle carries to `unit_figs.js`
(`OWN_UNITS`), which builds the body in the browser with the warbook's builder (`mech_build.js`). The Lab's replay tab and unit preview still show a token.

## CR-CVD-BARS (2026-12-26) REVIEW PENDING (higher-level model)
Colour-blind mode left the armour and structure bars in green and light red, which look alike (the owner: "yes, fix the bars and add the Extra tall step").
In that mode: armour left blue, structure left pale grey, lost dark orange (`play_map.js` `BAR`, `play_panels.js` `armorBars`); the commit button and the
movement trails follow the mode's colours. "Height of a level" has a fourth step, Extra tall (560, twice the default), which grows models with it.

## CR-SCRUB-NAMES (2026-12-25) REVIEW PENDING (higher-level model)
The owner: "Set up an agent in charge of scrubbing."
- Every published file now says "the owner" where it gave the owner's first name: website, code comments, engine log lines, tools, tests and docs. Dated quotes are unchanged, only re-attributed. No history was rewritten.
- The flag of `tests/check_keepers.py` that carries the owner's word is now `--owner`; `publish_public.py`'s constant is `OWNER_PUBLIC`. The log filter in `play_report.js` matches the new wording of a ruling's date.
- Left on purpose: the copyright lines (`CREDITS.md`, the About box), fingerprinted keeper test code, unit and picture names that are other people's data, and the GitHub account name in paths.
- Certified rules: CR-CMB2-HIT-LOCATION-BUILDINGS renewed (a log line's wording only); the rules already due stay due.

## CR-MODEL-CREDIT (2026-12-25)
The owner: "yes, add the credit line". `CREDITS.md` now says what the 3D models are, their licence (CC BY-NC-SA 4.0, the modelling only) and who owns the designs.

## CR-SAME-LIST (2026-12-25) REVIEW PENDING (higher-level model)
The owner: "It won't let me connect internet phone to downloaded PC because the unit lists differ." / "Unlock the phone's list."
- Cause: the website left out units with unmodeled equipment and boards other than playable 16x17 ones; the download carried everything, and online play asks for equal lists.
- The website now has every unit but the Asymptote (replaces 2026-11-15) and every board size; boards with bridges, fuel tanks or elevators stay out of the website AND now the download (`tools/board_filter.py`; "I'd keep the broken maps out of both").

## CR-DOWNLOAD-NAME (2026-12-25) REVIEW PENDING (higher-level model)
The owner: "The download is still named combat lab in the folders."
- Cause: the packaging script predates the BattleROM name. The zip's folder, `BattleROM.exe`, README.txt, the start-up window's line and the page messages now say BattleROM (the source's `combatlab` crate keeps its name).

## CR-BATTLEROM-HOME (2026-12-25) REVIEW PENDING (higher-level model)
The owner: "Shouldn't battlerom.com come from the battlerom repo now? ... Let them find the most public repo." / "Can't be walled off, just inconvenient to find."
- battlerom.com is now served from `BattleROM/BattleROM` (public; recreated once, after the update bot's pull requests from the first upload kept the old version reachable). DNS: `www` points at the organization; the domain is verified there.
- New `tools/publish_battlerom.py` releases to it (program only, links rewritten, stops on any trace of the owner). `publish_web_lab.py` no longer writes the domain.

## CR-DOWNLOAD (2026-12-25) REVIEW PENDING (higher-level model)
The owner: "Recompile the downloadable version, add a link to it in the front page menu near the 'Get a button' button."
- Menu: "Download for Windows" under "Add to home screen" (`battlerom.com/BattleROM-windows.zip`). `publish_web_lab.py` builds it with `package_lab.py` at every publish.
- Cause of what was missing: the program had not been packaged since 2026-11-25, and the script did not copy the folders the program reads from disk (unit pictures, 3D models, sounds). It does now; the logo is built in; the Asymptote is left out; README.txt names the source.
- Tried: a Linux build in the packaged folder loads and finds units, boards and sounds. The Windows program itself has not been run (no Windows machine here).

## CR-FREE-CAM-PIVOT (2026-12-25) REVIEW PENDING (higher-level model)
The owner: "Free cam needs to pivot around the currently selected object. Its controls are harder to use then the normal camera controls somehow."
- Cause: the free camera turned about its own target, which its drags (in the picture's plane) left in mid-air; its tilt also ran past straight up and flipped the picture.
- Turn, tilt, orbit and zoom go about the selected unit (`tabletop.js` `turnAbout`); with none, the ground in mid view (turn, tilt, orbit). A drag moves over the ground as usual until the view is near level. Tilt stops at 0 and 178 degrees.

## CR-SITE-UNIT (2026-12-25) REVIEW PENDING (higher-level model)
The owner: "Need to remove the asymptote from the public list."
- The website's unit list and data pack no longer carry `data/Asymptote II iJ Mpulse.mtf` (`tools/build_web_lab.py` `NOT_ON_SITE`). The file stays in the source (tests and reference battles use it), so it is still in the public repository.

## CR-ABOUT-TIDY (2026-12-25) REVIEW PENDING (higher-level model)
The owner: "tidying up about files and cleaning up spare text you left for yourself that's visible".
- About: names Thunder; the licence and credits files are links (the "BattleROM folder" only meant the desktop zip); says BTTT has no licence and what the bots' dates are (both from his manual draft's list).
- Battle log: the Nemesis pod and homing round lines lose "the owner <date>, forum ruling". Unit warnings lose a pointer to a removed Python file.

## CR-LAST-BARRAGE (2026-12-25) REVIEW PENDING (higher-level model)
The owner: a live game (played or watched) that exceeds the turn limit gets "a board wipe event in the last end phase": artillery on every hex in a flower pattern, "10,000 damage", "Enough extra blasts are thrown in to break up the obvious pattern", random order, "no more then 7 seconds", buildings begin to fall when their blast's damage lands; "never counted for stats".
- **Page only** (`play_playback.js` `pbBarrage`, called by `play_report.js` `finish` before the Battle over card). The engine has closed the battle and its record first, so nothing can be counted. No damage is rolled: whatever a blast touches is gone (10,000 kills anything).
- 7-hex flowers tile the board, half as many again at random, shuffled; strikes start over 4.5 s, about 6 s in all. Units vanish and trees go as the damage lands, buildings fall with `tabletop.js` `collapse`, and are rubble afterwards. Skip ends it; Go back in time puts the board back. Online watchers see it (`capped` on the fed end). Replays and Lab batches: none.
- At most 320 fireballs are drawn on a huge stitched map (every strike still counts on screen); blast and collapse sounds are spaced 0.14 s apart.
- `tabletop.js`: `raze` (a hex's standing props go), dust kept by hex so hundreds of falling buildings stay fast.
- Keeper K21.

## CR-PICK-TARGET (2026-12-25) REVIEW PENDING (higher-level model)
The owner: "Lets remove the alpha header in the title bar." "Can't click individual games in the results list for mass replay. It opens up a replay of that game."
- Cause of the second: the tick box was 13 px in a 28 px cell, so a near miss was the row's own "watch this battle". The tick's whole cell (now 40 x 36 at least) and the battle's number beside it tick it; the rest of the row still opens the replay.
- The title bar shows only "LAST UPDATED ..." (the About text still says the program is alpha).

## CR-MASS-MODELS (2026-12-25) REVIEW PENDING (higher-level model)
The owner, on the mass replay: "Its also using sprites instead of models."
- A unit with a 3D model stands as its figure on a thin base (`lab_mass.js` `modelShape`: the model's pieces at rest, joined, one instanced mesh a unit, so hundreds stay quick). The figures glide and turn; their legs do not walk. Vehicles and 'Mechs without a model, and the desktop Lab, keep the pictures.
- Tried in headless Chromium, browser build, 4 battles, no page errors. Not tried: speed with 100 battles of 25 units on a real graphics chip.

## CR-MANUAL-VOICE (2026-12-25) REVIEW PENDING (higher-level model)
The owner sent an edited draft of the manual: "I have edited the first few manual entries."
- Overview, Units, Map and Options are his text (small typos and capitals fixed); Results takes his heading and keeps the current list, which is newer than the draft's.
- The sound line says it is off until turned on.

## CR-MENU-CLEANUP (2026-12-25) REVIEW PENDING (higher-level model)
The owner: "Menu clean up", '"Add Button to homescreen" Lets tell them what it does', the weapons-in-the-fire-phase option goes in the options window only, "Attack lines does not need 'the latest turn'", "Sound Default off. Volume 50%".
- "Add to home screen" says under it, and in its pop-up, what it does.
- The play Menu no longer has the "Weapons in the fire phase" section; the setting is in the options window (long press Menu), as before.
- The Menu item reads "Attack lines".
- Sound is off until turned on; volume starts at 50% (unchanged). A device where the Sound switch was already used keeps its choice.

## CR-CURTAIN-FIRE (2026-12-25) REVIEW PENDING (higher-level model)
The owner: "random artillery board wipe doesn't work. Lets have it go from team 1's starting side to team 2's starting side using curtain fire ... Buildings should stay dead in the battle over phase ... the explosions don't seem to be tied to the map ... turn off the cut to a zoomed out view". And on the mass replay: "I think its replaying them 1 at a time in the browser."
- **Curtain fire** (`boardart.js` `barrage`, `sides`): the strikes cross the map from the first team's starting side to the second's (west to east where unknown). Live games and the mass replay.
- **Ruins stay.** Cause: the board view re-applied the battle's own effects on the next redraw. `mapview.js` `setWiped` lays the ruins over them.
- **Blast size.** Cause: a smallest on-screen size made barrage blasts larger than their hexes when zoomed out. Barrage blasts are now sized by the map alone; other weapons keep the minimum.
- **Camera:** no longer zooms out to fit.
- **Mass replay loading** (browser): up to six replay workers, was one; the extra ones end after loading.
- **Mass replay movement is by unit.** Cause: beats were by turn order (every game's first mover together), so copies of one unit moved one after another when games ordered them differently. Now one beat a unit, all copies at once.
- Also: the standalone replay page loads `boardart.js` before the 3D view (CR-ROAD-EXITS broke its 3D button; caught by the checks).

## CR-ROAD-EXITS (2026-12-25) REVIEW PENDING (higher-level model)
The owner: "The hexes are drawing every exit to pavement for a road. Lets only draw roads if the road connects to another matching exit on a road."
- **Cause:** board files list the sides a road leaves by (`road:1:36`), but the engine passed the pages only the first number, so they joined every road or pavement neighbour.
- **Fix:** `history.rs` `board` sends the exits as `"x"`; `boardart.js` `roadSides` is the one rule for the flat map and the 3D board. A road whose file lists no exits (about a quarter) joins any neighbouring road, never bare pavement. Keeper K22.
- Pictures only: the rules and the battles are unchanged.

## CR-MASS-BARRAGE (2026-12-25) REVIEW PENDING (higher-level model)
The owner, on the demo video: "Barrage should be in each individual game. the 75% comes from tuning the number of turns in the simulation run. Figure use the first run in a set's Seed to determine the randomnes of the barage's timing and additional Blasts."
- **Mass replay:** every game that reached the turn limit is wiped off the board after its last turn (they all reach it at the same beat, so one barrage serves them); the city comes down and ends as rubble; the time slider runs it both ways. A game decided earlier has no barrage.
- **One plan for both** (`boardart.js` `barrage`): seeded, the extra blasts AND each strike's timing. The mass replay seeds it from the set's first battle, a live game from its own seed. The same set gives the same barrage.
- **Fixed:** the live barrage left its rubble at roof height (a board's `l` is a building's roof); `boardart.js` `groundOf`.
- **Fewer extra blasts** (the owner: "1 strike per 7 hexes, plus a few random ones"; "Sure."): one in eight of the grid's strikes, was half as many again. A 16x17 board: 54 strikes, was 72.
- How many games reach the barrage is set by Max turns (the owner's way of getting about 75% finished).
- Tried in headless Chromium, browser build: 12 battles on a city board, Max turns 6, no page errors. Not tried: a phone, a company-sized fight.

## CR-3D-PUBLIC (2026-12-25) REVIEW PENDING (higher-level model)
The owner: "I want all the models on the public site, The unit viewer and editor on the public site, The camera updates on the public site. The last task for the camera side is also the orbit option."
- **Models:** `engine/lab/web/unit_models/`, one file a chassis, fetched when a unit is first shown: the 569 drawn models and, for the 162 chassis without one, the body made from the name. 15 MB in all, about 20 KB a 'Mech. Every 'Mech on the 3D board is now a figure. Written by `tools/lowpoly_web.py`; the drawings, the tables' sources and the Python tools stay private.
- **The warbook** is the site's page `warbook.html` (`warbook.js`, `mech_build.js`, `mech_table.js`, `mech_blocks.js`, `warbook_units.json`, `warbook_drawn.json`), in the Lab's light style, under the site's content policy.
- **View unit and Configure unit** show a still picture of the 'Mech (`unit_preview.js`; "a static unit preview image") with "Edit Warbook" beside it, which opens the editor in a window of its own. An edited or added unit opens too: its file goes along.
- **A saved look is worn in the game**: `unit_figs.js` reads the looks kept in this browser (localStorage `warbook_models`), a full name before the chassis, both before the stock model; open windows change at once. Only this browser sees them: an online opponent sees the stock model.
- **Free camera** (map controls, camera sign; the mass replay; the warbook): no limits, nothing but the hand moves it, never remembered. From below the ground, what stands on it and the bases are glass, the units solid, and a tap is no order. Off, or the fit button: back.
- **Orbit** (the turning arrow beside it): 12 degrees a second round what the camera looks at, until a hand turns or moves it. This was P43's "Free orbit option for the camera".
- Found on the way: a unit file in the old layout (the Asymptote II) had no name in the Lab's list, since `describe.rs` read only the `chassis:` line; it now reads the bare second and third lines as the engine does.
- Checks: `check_web_warbook.py` (new), the camera and the models in `check_web_tabletop.py`, the warbook in `check_web_csp.py`.
- Not tried: a real phone, a real graphics chip, a company-sized battle in figures.

## CR-WARBOOK-DRAWN (2026-12-25) REVIEW PENDING (higher-level model)
**The warbook opens the drawn models with the values they were made from** (the owner: "the warbook should be able to show the values used to make the models, and then be able to modify them").
- A 'Mech with a drawn model (569: 132 accepted, 437 first drafts) opens as that model, its table of sizes (`reference_art/sizes/`, `drafts/sizes/`) under six tabs: body, head, legs, arms (a four-legged one's front legs), parts, guns. Every shape, size, joint, part, antenna and gun mouth can be changed; parts can be added and taken off.
  "Look" switches to the body its name rolls. A saved recipe or a code keeps only what was changed. A drawn model's own overlaps are not warned of, only what a change made worse.
- `mech_table.js` (now in `engine/lab/web`) is `lowpoly_sheet.build` + `lowpoly_generic.build` in the browser. `python -I tools/lowpoly_warbook.py check_tables`: 569 built, 0 differ from Python's. Three first drafts (Antlion, Copper, Valiant) come out a little different from their kept files, which are older than a change to a block.
- **Body height presses the body down from above**, onto the hips (the owner, with a hood-bodied Titan at the lowest height: "What's with that spine? Also I was expecting it to squish down from the top to make it more pancake shaped"). It had lifted the underside, which left the waist post bare. Head, arms and guns come down with it; at full height nothing changes.
- **Closer looks** (the owner: "also need to be able to zoom in more when editing"): the page has its own camera, five times nearer than its first view and from above, level, or below, where the ground and the base turn to glass (the owner: "Just let me look at it from below, make the ground and hex transparent"); the wheel zooms on what is under the pointer; a right or shift drag, or two fingers, move the view; double click or "Reset view" brings it back.
  "Free camera" takes every limit off and stays where it is put (the owner: "an override button so you can get the shots you want, even if there is a chance the graphics break").
- Not on the page: which joints are drawn, a missing upper arm, arms turned outward, the angle of a tripod's legs.
- **"Test the other models"**: how near do the ROLLED body's controls come to the 132 accepted ones? `lowpoly_warbook.py fit` (`fits.jsonl`, 18 seconds of search each): an average outline overlap of 82% (the name's own roll: 54%); 30 at 85% or more, 10 under 75% (worst: Scorpion 64%, Valkyrie 69%, Goliath 69%, Mad Cat Mk II 70%). By part: body 76%, legs 75%, arms 57%.

## CR-WARBOOK-CRAB (2026-12-25) REVIEW PENDING (higher-level model)
**The warbook can make a King Crab** (the owner: "What is the combination of settings that would recreate the king crab?"; "Add the crab controls"). Before: no setting could; a search for the best match reached an outline overlap of 63 / 54 / 62% (front / side / top) with the accepted model. Now 84 / 89 / 91%.
- **New:** the body type "Flat shell (crab)" (the shared blocks `carapace`, `windscreen`; `pincer` and `cup` for the hands) and 12 sliders: body height, body back / forward, nose up / down, hips back / forward, hips raised, knees back / forward, knee height, feet back / forward, shoulders back / forward,
  forearm length, forearm raised, hand size; most of the old ones reach further. All at rest in `REST`, and the shell is on the menu only: a name still rolls what it did.
- **The recipe** is on the page under "Ready made" (`reference_art/warbook/recipes.json`: name, unit, recipe). It warns that an arm meets a thigh in a full twist while walking; the accepted model does that too (87% of the smaller part).
- **Mended:** the browser's face finder lost the middle of the one block that lists points twice (`carapace`); the check compares surfaces now, not only sizes. A weapon with no flat place at all goes small on the outermost point (Python stopped there, the browser left the gun out).
- **Checked:** 4,828 bodies built both ways, 0 differ; the clash finders differ in 28 of 1,206: recipes only, the King Crab among them, where an overlap is right at the limit or the two name another neighbour. The official units: 0 clashes, 0 problems.

## CR-WARBOOK (2026-12-25) REVIEW PENDING (higher-level model)
**The warbook, step 1** (the owner: "A mech viewer and customization capability. Control proportions via sliders/numeric values. Have drop down menus for different parts ... they can save it as a recipe attatched to a specific name"; "The name for this feature is the warbook"). PRIVATE art tool; the game and the website are unchanged.
- **The builder now also runs in the browser:** `reference_art/warbook/mech_build.js` = `tools/lowpoly_hashed.py` + `tools/lowpoly_clash.py` in JavaScript, about 4 ms a body. The Python is the original; `python -I tools/lowpoly_warbook.py check` builds every unit file and 600 random recipes both ways:
  4,827 'Mechs, 0 differ, 1 recipe with a part on an exact tie laid a grid step aside; the clash finders agree in all 1,200 compared. To get there the search for a free place (`Relief`) had to stop depending on the last digit of a sum (a hair of slack, depths rounded).
- **The page** (`reference_art/warbook/index.html`): any unit file by name or an own .mtf; 14 menus, 11 sliders with numbers, reroll, undo, the original beside it, walk / twist / jump, a warning that names the parts that run into each other; saved by name (a full name beats a chassis name), or copied as a short code.
- **New in the builder:** signature parts (hatchet, axe, saw, shield, dish, wings, shoulder spikes, kneecaps) and stance, foot size, shoulder height, arm length, arms out (`REST`). A rolled body has none of them, so a name still rolls what it did; whether the roll may pick a signature part is the owner's call.
- **Limits:** with every slider anywhere, about 1 recipe in 10 has a clash (the page says so and lets it be) and 1 in 600 had a loose gun on a very thick arm.

## CR-HASHED-CLASH (2026-12-25) REVIEW PENDING (higher-level model)
The owner: "Build the hashed models into the private test. Then look for cases where blocks clash so we can avoid those." Art side project, private; nothing on the website changed.
- **Clash finder** `tools/lowpoly_clash.py`: every hashed 'Mech standing and in two strides with the torso turned; parts through each other, crowded, hidden, or hung over an edge; and which choice of blocks is behind each. All 4,227 unit files in about a minute.
- **Before:** 460 of 1,409 (every third file). **Now:** 0 of 4,227. Causes, each mended where it arose: weapons were laid by formula wherever they fell (now each looks for a free, flat place on the surface: `Relief`); shoulder guns shared the place of fins, antenna and head;
  hanging arms met wide thighs; four-legged ones stood too short to step; jets stood in the backpack. Shoulder pads cap the arm instead of lying on it.
- **Blocks:** the hash now picks from today's library, about as often as the drawn 'Mechs use each; what the owner sent back is out. So nearly every made-up body looks different from the 2026-12-24 ones.
- **Test page:** a made-up body for all 732 chassis but one (the Gladiator-B, which wears the Gladiator's model): 162 without a model, 569 beside their real one ("Swap"). All 1,300 pass the walking test but the five real ones already known.

- **1000 random names** (the owner: "Create 1000 strings of random letters and numbers and feed them into the hash function as if they were names"): `tools/lowpoly_clash.py random 1000 [seed]`, each name with some real unit's tonnage and weapons. 1000 names, 1000 different sets of blocks,
  every choice drawn as often as it should be. First run: 3 clashes no official unit shows (weapons behind a four-legged one's head, an arm touching a shoulder gun) and an antenna on far too many turrets and pods; mended, those two plans got more bodies and their own list of extras.
  Now 0 clashes and 0 faults in three sets of 1000, and in the 4,227 unit files. The name is read as its letters and digits only, so spelling with or without a hyphen gives the same body. On the test page: "1000 random names".
  For the build in the page: `name_hash` (the file's name) keeps only a to z and 0 to 9, so names in another script would share one file; key a made-up body by the whole name.

## CR-WALK-TEST (2026-12-25) REVIEW PENDING (higher-level model)
The owner: "Build private test": every 3D 'Mech there is (569), walking, before he decides whether they go on the website. The website itself still has the five.
- **Four legs walk** (`unit_figs.js`): the front leg of one side steps with the hind leg of the other, the feet are put in their places as with three legs, a twist turns the body only, prone lies down on the belly. A two-legged one whose hips are far behind or ahead of its feet
  walks the same way: swung stiffly, one foot stood in the air.
- **Models on demand:** `UNIT_MODELS.files` names models that are fetched when a unit first needs one (`unit_models/<hash>.json`); the token stands until it is there. The public `unit_models.js` lists none, so nothing changes on the site.
- **Names:** the exporter takes the chassis from the unit file. A chassis known to have no model no longer wears one of a shorter name.
- **Private:** `tools/lowpoly_web.py page DIR` builds the test page (`reference_art/walk_test/`); `mass_test.js` there walks, twists, jumps and lays down all 569 and measures the feet.
## CR-PHONE-SHEET-HINT (2026-12-25) REVIEW PENDING (higher-level model)
The owner: the unit view from the unit selector "is having its critical hit table crushed and unable to open on phones"; the hold-to-start hint "doesn't clear ... Need an X next to that message to make the bar go away or a timer."
- **Sheet, cause:** the read-only sheet's two-column rule (`lab.css`, `.dialog.sheet:not(.editing) .sheet-scroll`) outranked the phone's one-column rule, so the five-column critical table got a sliver. Not the movable-window code. On a phone the sheet is now one column and the tables two across.
- **Hint:** the message bar shows an × (a tap anywhere on it clears it, as before); the three hold-the-button hints also go after 5 seconds. Other errors stay until tapped.

## CR-MAP-PICKER (2026-12-25) REVIEW PENDING (higher-level model)
The owner: maps under "Building no basement" "can be removed. So can project maps. they're duplicates. So can maps that are the same, they just have different names. Keep the shorter name." Names lose their size; the name column narrows for a "+" button; a note beside Random map says which place is selected, places numbered left to right, row by row.
- **Hidden, not deleted** (`catalog.rs` `hide_repeats`): a board marked "hidden" is left out of the list, the size filter and Random map, and still loads by id (saved runs and setups, reference battles). Hidden: the 57 basement-set boards, 9 project boards, 5 copies with other names. The website's list goes from 183 to 136 boards.
- **Checked:** the 9 project boards are identical (size, levels, terrain) to map-pack boards. The blank 50x50 has no copy and stays. None of the 57 basement boards had an identical copy elsewhere: they were removed on the owner's word, not as duplicates.
- The default board is now the map pack's "16x17 Grassland 1" (the same hexes).
- Map page: names without sizes, "+" on each row (double-click still works), "Position N of M is selected", and a number on each place of the grid.

## CR-FIND-INITIATIVE (2026-12-25) REVIEW PENDING (higher-level model)
The owner: "My idea is to load a saved run file, that only has games with the initiative we want." Then: "Go with 1." And: "Part of the demo video is to tell the actual settings used to make the demo. So now we're making the tools needed to get the settings we actually want."
- **Recorded:** each battle's line holds `initiative`, the team that won it (moved last) on each turn (`orchestrator.rs` `play_turn`, `results.rs`). Recording only: the battles play as before.
- **Find battles:** "Initiative" (a team wins it, or "the same as one battle's") on turns 1 to N (`runs.rs` `matches`). The list shows the first eight turns' winners as coloured squares.
- **Save listed battles:** a run file of the listed battles only (`save_run` takes `filter`), with `picked`: how many there were to choose from, and by what. Opening it says so. Crashed battles are left out of such a file.
- Runs saved before this have no initiative and match no such condition.
- Tried in the browser build, 200 battles: Red on turns 1 to 3 found 34, the saved file reopened with 34, all replayed together; five checked against their event records. `cargo test -p combatlab initiative`.

## CR-MASS-REPLAY (2026-12-25) REVIEW PENDING (higher-level model)
The owner: "Basic specs of mass replay is to simultaneously play back the events from multiple completed games at once. Its an option in the results tab. You can select the games to include from the list of games played out."
- **Results tab:** a tick box on every battle in the list, "Tick all listed" (what Find has picked), "Replay together". At most 100 battles.
- **The replay** (`lab_mass.js`, new; website only): each picked battle's history is read and cut down to moves, fire and deaths; all play on one 3D board as see-through pieces, in step by turn and phase (a game with fewer movers waits). Play / pause, a time slider, speed, how solid the pieces are, "Clear finished games", a count of the games still running and who won the finished ones; the camera by hand.
- **Not in it:** buildings coming down (one board cannot show every game's), smoke, fire, mines, sound; games fought on another map than the first ticked one are left out, and the page says how many. The trailer plan's opening, speed ramp, finale and orbit (`reference_art/trailer/`) are not built.
- `tabletop.js` `pictureOf`: the unit's picture, for pieces drawn outside its own unit code.
- Tried by hand in headless Chromium: 12 battles on the desktop Lab, 50 in the browser build (about 12 s to load there), no page errors; the finished count matched the battle list (45 / 5). Not tried: a phone, a company-sized fight, a map with buildings.

## CR-ART-HANDOFF (2026-12-25) REVIEW PENDING (higher-level model)
Art side project (private). The owner: "Hard pause. go ahead and make sure our entire process is documented well enough that a fresh session could pick it up and run with it."
- `reference_art/START_HERE.md`: goal, where it stands, what waits on him, the redo pass step by step, lessons, small list, which paper says what. `CLAUDE.md`, the backlog and the art folder's own pages point to it.
- What lived only in one session's scratch folder is in the repo now: `tools/lowpoly_redo.py` (list, brief, cost, accept, voting page), `drafts/look/` (the page, its units, its test), `drafts/REDO_PROMPT.md`, `drafts/verdicts.json` (latest verdict of all 437), `drafts/reports/`, `reference_art/public_sync.py`.
- What the project did on 2026-12-24 and 25: all 437 'Mechs with a picture drafted; 31 redone; the skeleton fit (`tools/lowpoly_pose.py`) built and tried. Verdicts: `drafts/REVIEW.md`.

## CR-PRIVATE-NAMES (2026-12-24) REVIEW PENDING (higher-level model)
- **Cause:** `publish_public.public_files` read `git ls-tree` without `-z`, so a name with non-English characters came quoted and escaped and did not match `PRIVATE_PATHS`. Two drawings in `reference_art/` were listed as public by a hand copy for the public checks; the copy stopped on them and nothing private was pushed. `publish_public.py` itself would have refused to publish.
- **Fix:** the list is read with `-z`.

## CR-WALKON-FACING (2026-12-24) REVIEW PENDING (higher-level model)
The owner: "When walking on, units face the generic direction until they reach their final hex."
- **Cause:** the route sent to the pages (MOVE_PATH) marked the entry step without its facing, and an entry is not a turn, so the figure kept its off-board facing until the end state arrived.
- **Fix:** the entry step is `E0`-`E5` (`step_walk.rs` `route_text`), and the playback turns the unit to it at the first hex.

## CR-GRID-RAC (2026-12-24) REVIEW PENDING (higher-level model)
The owner, from a phone screenshot: "The weapons grid is a bit wide. Also i would just call it a "RAC 5" regardless of available space for words. Rotary AC5 would also be accepted".
- **Grid** (`play_panels.js` `placeOverlay`): the columns were at least 78 px apart, so on an upright phone the arm boxes reached under the side tabs; now at least 68, and the boxes keep inside the tabs.
- **Names:** Rotary autocannons are "RAC 2" / "RAC 5" at every width (`make_web_names.py`, `weapon_names.js` regenerated). Keeper K20.

## CR-TRAILER-HOWTO (2026-12-24) REVIEW PENDING (higher-level model)
The owner: "Write a detailed howto and store it in the private repo." Document only, no code: `reference_art/trailer/RELEASE_TRAILER_HOWTO.md` (private folder). It covers splitting one battle into 50, measured
game lengths, the drawing, the clock, the ending and the order of work. Later the same day his newer plan went on top as Section 0: a parallel replay in the Results menu (P43), with the trailer as a recording of it. The baking script in it was run; the page snippets were not (no browser in that session).

## CR-FIGURES (2026-12-24) REVIEW PENDING (higher-level model)
3D 'MECHS ON THE PLAY BOARD, stage 1. The owner: "lets get all the plumbing installed, but only wire in like 4 actual models to be used on the website"; a fifth, three-legged, joined the same day. Published at his word (2026-12-24: "Put all five on the site").
- **What shows:** a 'Mech whose chassis has a model stands as a figure, as tall as its weight makes it (cube root, the first art project's law, at the owner's word: 20 tons 1.17 levels, 100 tons 2, 200 tons 3; the rules' own heights are untouched; a body may reach past its base), on a thin base in its team colour; every other unit keeps its token. Five chassis, all variants, one of them three-legged (a draft model); which ones is said only in the private `tools/lowpoly_web.py`.
- **What it does:** the torso turns with a twist; a move is walked, one step a hex, at the playback's pace; a jump is flown; a prone 'Mech lies down. Three legs step left, right, middle (the owner: "left right middle is the classic cadence") with the other two planted, and a turn is
  the torso's alone (the owner: "tripods don't really turn with their feet, they just turn their torso and move forward").
- **The level guide** (the owner: "give the base its Hex wirefram with ticks for levels"; "wire frame also becomes part of the 'You have selected this' visual feedback"): the edges of the space the RULES give the unit (two levels, a superheavy three, one less when prone), a ring a level, a tick a half; faint, bright on the selected unit; never across a body ("transparent where it would be in front of the model": each body masks its own pixels in the stencil; the check counts pixels).
- **Bases:** a figure's outline, selection ring and twist arrow are part of the scene, so its legs stand in front of them (cause: the page drew them on a sheet over the picture). In a shared hex no two bases touch any more (they overlapped a little for tokens too: `LARGE` / `SMALL`,
  `play_types.js`), and a three-legged 'Mech draws its feet in onto its smaller base. INFANTRY AND BATTLE ARMOR have a round base with no front (the owner: "infantry bases should be circles, and have no facing marker on the base, unless they're doing something that locks them to a facing"; "field guns
  would do it"): only a platoon that still mans a field gun or an artillery piece shows one (`faces`, `unit_card.rs`; TW p.214, TO:AUE p.123). Digging in locks no facing; hitting the deck does for infantry that moves or shoots, not both (TO:AR, "Hitting the Deck"); neither rule is built.
- **Code:** `engine/lab/web/unit_figs.js` (figures), `unit_models.js` (triangles, under a hash of the chassis name; written by the private `tools/lowpoly_web.py`), hooks in `tabletop.js`, `mapview.js`, `play_playback.js`; `PT.pt` moves a unit's marks with its figure. Menu, Tabletop looks: "3D 'Mechs" on / off.
  Without either file the board is as it was. Checks: `tests/check_web_tabletop.py`. No engine rule touched.
- **Hashed 'Mechs (private tool):** `lowpoly_hashed.py check` over every unit file; the causes it found and the plan for stage 2 are in the backlog, Section 2.

## CR-MINE-START (2026-12-24) REVIEW PENDING (higher-level model)
The owner: "Fix the vehicle crash" (found the same day: `Start hex '1307' is not on the loaded board`).
- **Cause:** Hydra treats minefields as closed hexes. A flyer or WiGE can end its move above one, and when Hydra then asked where it could go from there next turn, with this turn's closed hexes still on the unit, the search began on a closed hex and stopped the battle. The error's wording was wrong: the hex is on the board.
- **Fix:** a move search never treats the hex it starts in as closed (`pathfinder.rs`). Test in `bot_bugs.rs`.
- Reproduced on the first battle of seed 1578 with the eight vehicles of the bug note (about one battle in eight crashed).

## CR-LOWPOLY-OLDER-FIX (2026-12-24) REVIEW PENDING (higher-level model)
Art side project (private). The owner's answers on the nine doubtful pairs: rebuilt one 6, accepted one 1 (Marauder II), neither 2. Rebuilt ones official; five changed after his remarks: Assassin (cockpit in a nose that pokes out), Crusader (pot arms, weapons on one bracket),
Phoenix Hawk (the accepted head on the new body), Stinger (triangular gun), Wolf Trap (cannon with a bullet nose). New shared shapes `hump_nose`, `bullet`, `pot`, `gun_wedge` in `tools/lowpoly_generic.py`. All 132 models check clean. `reference_art/experiments/older_last_fix/`.

## CR-LOWPOLY-OLDER-LAST (2026-12-24) REVIEW PENDING (higher-level model)
Art side project (private). The owner: "Finish the last older 15" (eighteen when counted). All rebuilt from their one to three drawings, parts list first; all check clean. Sorted by the main session, not blind: Archer, Clint, Griffin, Hermes II, Javelin rebuilt ones official;
JagerMech, Ostsol, Katana, Goliath accepted ones kept; nine doubtful ones wait on his tap page as blind pairs. Six more pictures from his folder. Everything in `reference_art/experiments/older_last/README.md`.

## CR-LOWPOLY-OLDER-TEN-2 (2026-12-24) REVIEW PENDING (higher-level model)
Art side project (private). The owner: "Start the next ten". Banshee, Blackjack, Centurion, Commando, Firestarter, Grasshopper, Jenner, Panther, Trebuchet, Zeus rebuilt from three to five drawings each, parts list first, stance measured too. All ten check clean.
He picked the rebuilt one in all ten: official. His remarks done: Firestarter's tanks smaller; the round helmet closed at the back (17 models wear it, no extra triangles); Flea's crouch undone. All 132 models check clean, 42 checklists without a difference. New shared shape `bottles` (Firestarter's tanks); fifteen more pictures from his folder. Everything in `reference_art/experiments/older_ten_2/README.md`.

## CR-LOWPOLY-OLDER-TEN (2026-12-24) REVIEW PENDING (higher-level model)
Art side project (private). The owner: "Start the first ten". Ten of the roughly 35 old models he passed without a remark, rebuilt from their drawings: parts checklist first, accepted tables closed. Black Knight, Cataphract, Falcon, Flea, Hatamoto-Chi,
Hermes, Highlander, Hornet, Kintaro, Mongoose. All ten check clean (under 800 triangles, every gun there). No accepted model changed: they wait on his tap page as blind pairs, with the King Crab and Raven before and after his remarks.
- LATER the same day, his picks: 6 new (Falcon, Hatamoto-Chi, Highlander, Hornet, Kintaro, Mongoose: now official), 3 accepted (Black Knight, Cataphract, Hermes: kept), Flea neither. King Crab and Raven after his remarks beat the versions before.
  Highlander, "It should have a cowl": new shared head `hood`. CAUSE: the hood was read as a box with a dark front, not as a hollow. Flea, "picture 2 and 3 are generally better": rebuilt after those two, crouching. CAUSE: sized from the first picture alone.
- New shared shapes: body `van`, extra `tank`. Seven more pictures from his folder. Everything in `reference_art/experiments/older_ten/README.md`.

## 2026-12-24: the owner's first follow-ups on the suit gear (REVIEW PENDING (higher-level model))

- Bomb racks drop only from exactly one level above the ground (TW p.228); the "dip" shortcut is gone. A flying squad already picks its
  height on the play page.
- A squad with missiles on the body (Inner Sphere) has a Jettison button (TW p.214, TM p.254): the missiles are lost and it may jump and climb
  again. Bots never jettison. Clan suits with Detachable Missile Packs: no unit file has the pack.
- Pop-up mines: how many troopers send theirs up is a setting on the weapon (TW p.229), capped at the mines and troopers left.
- Mine dispensers: conventional, command-detonated, active and vibrabomb (set for 20-100 t) mines, chosen in the unit's setup (TO:AR
  pp.175-178, TO:AUE p.137). This lifts that part of the Tactical Operations hold. Battle armor has a dispenser per trooper, each with its own
  kind, and the Devices step steps through them. A person's command mines get a Detonate box in that step; bots set theirs off as an enemy
  walks in, unless one of their own would be caught. New fields lose one level of density per explosion. Not built: EMP mines.
- A Mechanical Jump Booster does not soften a jump down of 2+ levels: 1 point a trooper per 2 levels (TO:AUE p.98; TW pp.151-152).
- The unit card shows who a unit rides and what it carries.
- Riding, checked against TW pp.226-227: quad ProtoMechs cannot clamp on, a torso critical breaks the clamp (IO p.66), and riders
  (battle armor and ProtoMechs) risk being knocked off when the carrier walks into a building.
- Vehicle work gear: a bulldozer blade halves what a charge gives back and is wrecked on 2D6 of 2 when its location is damaged; a
  chainsaw, mining drill, rock cutter or pile driver on the front may be charged with instead of ramming (a switch; bots ram) (TW pp.131-141).
  Read as: the tool strike damages only the target and moves nobody. Amphibious chassis already worked.
- Refused units, artillery: the four cruise missiles (distant hex shots only, rolled on +7, rings to 4 hexes; TO:AR pp.149-153,
  TO:AUE pp.96-97; heat, weight and slots from MegaMek) and the battle armor tube gun (squad-fired: 3 and 1 a suit; 8 volleys) now load
  and fire. The Long Tom was firing as an ordinary weapon: it is artillery now, with its 25/15/5 blast.
- Refused units, infantry: minesweeping engineers (clear on 9+ in place of firing, 3 or less sets the field off; a person's switch), gas
  effusers (pheromone +1, toxin 0.25 a trooper, rolled against Gunnery at the end of the turn), enhanced prosthetics (own-hex damage,
  grappler -2 and claws -1 to anti-'Mech) and suicide implants (a person's switch) (TO:AUE p.153; IO pp.79-84). Not applied: the +2 on
  melee limbs; sealed suits' immunity to gas; the automatic blast for troopers lost.
- Refused units, electric discharge ProtoMechs: a frenzy that lands discharges (a taser hit at -2 on the effect roll; +1 or +2 on a
  platoon), 6 turns to recharge with energy weapons dead (a switch rests the capacitors), 5 extra damage on a torso critical (IO pp.64-65).
- Refused units, glider ProtoMechs (IO pp.99-100): they fly the whole battle at the level that clears the map (a person picks another),
  are +1 to hit, lose 1 MP to a near miss and come down below 4 MP (8+ to land). Not built: landing by choice, the 12-level ceiling, the 4 MP
  a turn to stay aloft. All 2,871 unit files now load.
- A saved shot value no longer goes stale with a ProtoMech that is blind at long range.
- Certifications: renewed the 9 rules this work newly made due (same in play: MoS, building hits, scatter, Arrow IV, artillery cannons,
  munitions, Thunder mines and minefield placement). The 128 others it lists were due before it and are left due.
- Four old cargo tests pass again: they skip what has changed on purpose since the frozen answers (ice, fire, snow, Narc pod kinds).

## CR-LAST-GEAR (2026-12-24) REVIEW PENDING (higher-level model)

The owner: "finish the last 12". No loaded unit now waits on a piece of gear (was 12).
- BOMB RACKS (TW pp.228, 246; MegaMek names them micro bombs): one drop, on the hex under the flying squad, on the Gunnery Skill alone; 2 damage a
  living trooper to everything on the ground there and in the six hexes around; a miss scatters one hex. SIMPLIFIED: the engine's flyers hold one
  level, so a squad higher than one level up "dips" for the drop if it has the VTOL MP left, without being shown to move.
- BATTLE ARMOR APDS (IO pp.91-92; `ams.rs` `screen`): one missile attack a turn on any friend within 3 hexes, no ammunition; -4 / -3 / -2 on its
  own hex by troopers, -3 / -2 / -1 for another at 1 / 2 / 3 hexes; with another anti-missile system the modifiers add.
- MECHANICAL JUMP BOOSTER on a UMU suit (TO:AUE p.98): 1 Jumping MP on land (the Sea Fox).
- PROTOMECH MAGNETIC CLAMPS (IO p.66; `carriers.rs`): rides any 'Mech, two on the centre torso or one of over 9 tons; the 'Mech is slowed by the
  weight as cargo and cannot jump (TW p.261; an OmniMech takes 3 tons off each); a hit where one rides is shared and it comes off; a fall knocks
  it off. Our reading where the books say "as mechanized battle armor": it blocks the centre torso weapons on its side, takes 2D6 in a fall,
  and dies with its 'Mech on 1D6 3 or more. Battle armor and ProtoMechs do not share a 'Mech. Bots use the infantry riding choices.
Tests in `tw_review.rs`. Renewed CR-WEQ2-AMS (a 'Mech's AMS plays as before).

## CR-SUIT-MINES (2026-12-24) REVIEW PENDING (higher-level model)

The owner: "Build suit mines". POP-UP MINES (`BAMineLauncher`; TW p.229): a weapon of the squad, fired only at a 'Mech or vehicle on the ground in
its own hex, in place of its other weapons; 8 with the target's movement and the terrain (not the Gunnery Skill); a cluster roll for how many
mines go off, 4 damage each to the centre torso or front, and a critical hit roll for each. Built simply: every living trooper fires together
(the book lets the player choose how many). MINE DISPENSERS (TO:AUE p.137): one a trooper, two shots each, laid in the start or end hex of a
turn the squad jumped or flew, one trooper a turn, by the 'Mech dispenser's code (`mine_dispenser.rs`). Tests in `tw_review.rs`. In 40 battles
the bots laid mines often and never fired a pop-up mine (backlog). Units with gear waiting: 25 to 12. Certified rules touched were already due
and are left due.

## CR-SUIT-ELECTRONICS (2026-12-24) REVIEW PENDING (higher-level model)

The owner: "Build suit electronics". A squad's electronics are now items the 'Mech rules find (`infantry.rs` `suit_electronics`): ECM and Angel
ECM, whose field is the squad's own hex (TW p.228; `electronics::field_radius`); improved sensors, an active probe of 2 hexes (TW p.228;
`smoke.rs`); the light active probe; a BC3 (as a C3 Slave) or BC3i, lost below three troopers (TO:AUE p.110; `c3::kind_of`). A heat sensor is
marked harmless (TM p.256: no effect in Total Warfare play). Tests in `tw_review.rs`; 20 battles with such squads on both sides ran without
a crash and used the C3 range. Units with gear waiting: 95 to 31. The owner then: "Modular equipment adaptor has no game affect": marked harmless (TM p.260; 31 to 25). Certified rules renewed, their play for 'Mechs unchanged:
CR-WEQ2-STANDARD-ACTIVE-PROBES, -BLOODHOUND-PROBE, -C3I, -ECM-GENERAL, -WATCHDOG-CEWS.

## CR-SUIT-MOVEMENT-GEAR (2026-12-24) REVIEW PENDING (higher-level model)

The owner: "Lets start going down the list" (the equipment keeping conventional units off the website; movement and camo first). CAUSE: the
suit reader marked gear "no effect yet" that it already applied (MP, flight, swimming, camo), so those units were left out. Checked against
TM pp.253, 257 and TO:AUE p.99 (from the library's summaries), and two rules found missing are built: a Myomer Booster adds 2 damage a trooper to leg and swarm attacks, and suits
whose only jump is a Mechanical Jump Booster make no anti-'Mech attack in a turn they jumped (`infantry.rs`, `anti_mech.rs`; tests in
`tw_review.rs`). 149 units with gear waiting are now 95. Not built: the underwater Sea Fox suit's booster jump on land (still marked); a
Mechanical Jump Booster working under water and giving no help on the way down (both TO:AUE p.99).

## CR-BUILDING-LOOKS (2026-12-24) REVIEW PENDING (higher-level model)
The owner: "How would you suggest changing the building art to show off the different tiers of buildings? Also, how do we animate a building collapse?" then "Build the building features requested."
- **Cause of every class looking alike:** in the 3D view a building's walls stood just inside the hex's own column, which reaches the roof, so only the windows showed, over the level's colour. The walls now stand just outside it.
- **Six looks** (`tabletop.js` `BLD_LOOK`): civilian tan with a pointed red roof; light pale with large windows; medium grey; heavy darker, small windows, a dark roof lip; hardened slit windows and corner buttresses; Castle Brian no windows, buttresses, sloped base. A board with no Core class goes by MegaMek's `building:1..4`. The flat map (`boardart.js`) shows the class by colour and border.
- **Collapse:** a `BUILDING_DOWN` record plays in the playback (`play_playback.js` `pbCollapse`): waiting explosions first, the camera to the hex, then a shake, the drop into the hex and dust (flat map: dust only), about 1.3 s plus 0.15 s a level, with a synthesized rumble (`sounds.json` `collapse`, a placeholder).
- Checks: `check_web_tabletop.py` (3D collapse), `check_web_buildings.py` (played once, flat map). Approved by the owner 2026-12-24 ("Looks good enough."): keeper K19.

## CR-QUIET-VEHICLES (2026-12-24) REVIEW PENDING (higher-level model)
The owner: "movement sound needs to be turned off for vehicles.  Vehicles do not stomp."
- Cause: the move playback (`play_playback.js` `pbMove`) called the step, facing-tick and jump sound hooks for every unit, whatever its type.
- Now a vehicle (`PT.driven`: any vehicle, and a QuadVee in vehicle form) moves without them. Explosions (a mine it drives over) still sound. 'Mechs, infantry, battle armor and ProtoMechs are unchanged.
- Keeper K18 (`check_web_watch.py`).
## CR-CRASH-SAVE (2026-12-24) REVIEW PENDING (higher-level model)
The owner, of known issue 4 (public #139): "4 needs to be fixed, and the system needs to be robust enough to allow a crashed game to be saved so it can be sent in as a bug report. Automatic recomendation for a bug report if a crashed game is detected." Then: "even a finished game should be saveable. if only to be able to open it again so you can meddle."
- **Cause:** the play page tested `error` before `state: "failed"`, and a crash carries both, so it was shown as an ordinary error and nothing was recorded; Save also refused any game that was over. A crashed batch battle's Replay made its record inside the engine that was crashing, so it was lost with it.
- **A crashed game** (`play.js` `gameCrashed`): the error and the answers up to it are saved, the "Report a problem" card opens by itself with the game file and the GitHub link; a crash during a look (`play_query`) counts too (`wasm/web/engine.js`). The saved file plays the crash again.
- **A crashed battle's Replay** (`lab_results.js` `replayCrash`): that battle (its seed and number) is played on the play page, watched, up to the crash. Saved files now carry the battle number (`sim`).
- **A finished game** saves to a file (Battle over screen and Menu); opened again it is over again, with every question there to go back to.
- Keepers K16, K17. Tested with an engine failure stood in by the check: no real crashing battle is in hand.

## CR-KNOWN-ISSUES-CLOSED (2026-12-24)
The owner, of the known issues filed that day: "1 and 2 were fixed." Removed from Backlog Section 1: online play drift, and homing returning to the unit that had just fired (public #136, #137, closed). No new test pins either.

## CR-LOWPOLY-STEREO (2026-12-24) REVIEW PENDING (higher-level model)
Art side project (private). The owner on the King Crab: two of its drawings show the same model, so use the two points of view for stereoscopic measurements; torso too tall. New tool `tools/lowpoly_stereo.py`: the same points marked in two drawings, left and
right mirrored, solved together for the points and both cameras (17 points, 4.4 pixels off on average; `reference_art/stereo/`).
- CAUSE of the tall torso: height and depth cannot be told apart in one drawing, and the first table read the deck's slope as height. The two drawings alone do not fix how far it tips forward: with the treeline as horizon the deck is steep, without it
  the front edge comes out level and the deck flat. The table is the MIDDLE of the two answers (a choice, not a measurement); the feet are set a little further back than measured.
- LATER the same day, the owner: "You can see its hip poking out on the right side near the back of the torso." CAUSE: the hip was assumed under the middle, never looked for. Hip ball now at the back, knee a little in front of it. The distances are estimates: legs are posed differently in the two drawings, so the stereo tool cannot measure them (tried: the knee 38 pixels off).
- Body form `carapace` redrawn from it, new forearm form `pincer`; Raven's knees bent, arms raised. All 132 models check clean.

## CR-LOWPOLY-RETEST (2026-12-24) REVIEW PENDING (higher-level model)
Art side project (private). The owner: "Run some known designs through the process and see how they turn out vs accepted designs." Six accepted 'Mechs rebuilt from the drawings with the parts checklist, the accepted tables closed until the end, and paired
blind on his tap page (`experiments/owner_look/blind_ab.py`): 3 to 3. New won: Orion, Raven, Wolfhound (never remarked on before). Accepted won: Axman, Mauler (both called good earlier), King Crab ("still wrong ... rear facing legs").
- The winners are official, with the parts he liked from the losers (Raven's arms, Wolfhound's knee pads). King Crab rebuilt with a third picture from his folder: new body form `carapace`, legs bent back. Axman's head lowered, Orion's rack pulled in.
- CAUSE of the Mauler's bad racks: tubes cut for the triangle limit after the last look. Rules in `PROCESS.md`; all in `experiments/checklist_retest/README.md`. All 132 models check clean, 25 have a checklist.

## CR-LOWPOLY-CHECKLIST (2026-12-24) REVIEW PENDING (higher-level model)
Art side project (private). The owner: "as part of the initial measurement it needs a check list of "Does it have shoulder pads? Does it have arms? Does it have..." And then ask what shape is being used for that feature. I think that would help lock in recipies."
- **`tools/lowpoly_recipe.py`:** 24 questions (does it have it, where, what shape), answered from the drawings into the unit's table before measuring. `lowpoly_sheet.py` reads the same answers off the built model and reports every difference as an error;
  "not seen" becomes a question for the owner; a shoulder pad over more than half the upper arm is a warning.
- **Locked recipes:** the 19 models he rated good on 2026-12-24 carry their parts as their checklist; `tests/test_lowpoly_ref.py` fails if one changes.
- Tried backwards on the 15 he sent back: 12 found (10 by parts, 2 by the pad warning), with hindsight answers. Not found: three with the right part in the wrong place. No model changed. `count` lists what the 132 models use, for `lowpoly_hashed.py`.

## CR-LOWPOLY-LOOK5 (2026-12-24) REVIEW PENDING (higher-level model)
Art side project (private). The owner rated all 29 of CR-LOWPOLY-SECOND-TEN (10 good, 2 works, 14 close, 3 wrong; the ten new 8 of 10 good or close) and sent pictures of the Kodiak, Bushwacker and Fafnir. "Start the fixes".
- **Rebuilt from his pictures:** Kodiak, Bushwacker, Fafnir ("the body is not an egg": now a low wide slab; he rated that version good).
- **Mended from his notes, 15 more:** Grand Titan, Nightstar, Shogun, Argus, Mad Cat Mk II, Ti Ts'ang, Cauldron-Born, Devastator, Stealth, Annihilator, Shadow Cat, Exterminator, Fenris, Caesar, Hellspawn; and the Kodiak's forearms.
- CAUSE of the three wrong ones: two parts read as one (shoulder pad and upper arm on the Grand Titan and Shogun, hips and torso on the Nightstar), or one left out. Measuring cannot catch that; new rule in `PROCESS.md`: name every part first.
- **Nightstar again**, from a picture he sent after that: the hull lies level and the knees bend back. CAUSE: its one drawing looks up from in front, which stacks the nose on the hips.
- **New shared shapes** (`lowpoly_generic.py`): bodies `cab` (tractor or helicopter) and `prow` (pointed chest), `axe_double`, missile face `pod` (cut corners, tapering back). Table key `arms_out` (`lowpoly_sheet.py`) turns the forearms outward.
- `first_try.py` builds its page in parallel and enlarges small pictures. 17 models rated on his tap page (collection `look5`): 10 good, 6 close, 1 works, none wrong ("pretty much a passing score"). Lessons in `PROCESS.md`. All 132 models check clean.

## CR-LOWPOLY-SECOND-TEN (2026-12-24) REVIEW PENDING (higher-level model)
Art side project (private). The owner: "argus is the only one that Wtf'd. Mostly because the back expanded, but the torso didn't move forward to balance it. Add 10 new ones, an include the other ones that need review."
- **Argus:** body, head and arms moved forward over the hips. CAUSE: its length was corrected by stretching one end only. New rule in `PROCESS.md`.
- **Ten new from scratch** (Devastator, Grand Titan, Stealth, Ti Ts'ang, Kodiak, Hollander, Cauldron-Born, Turkina, Nightstar, Behemoth), 14 drawings from his folder. Left and right pairs measured before the first build for five of them (Grand Titan,
  Hollander, Turkina, Nightstar, Behemoth); the other five by eye. Shared blocks only, except the Kodiak's claws. One comparison with the drawings, then loose parts and triangles.
- **Six older ones mended from his second-look words:** Annihilator, Caesar, Exterminator, Shogun, Fenris, Koshi.
- All 29 unrated models are on his tap page (collection `look4`, `first_try.py` now takes "new" and "rebuilt" lines). Tools: a unit with a one-word name (Kodiak) builds. All 132 models check clean.

## CR-LOWPOLY-FIRST-TRY (2026-12-24) REVIEW PENDING (higher-level model)
Art side project (private). The owner: "Test on unseen mechs". Ten 'Mechs without a model (Argus, Fafnir, Hellspawn, Mad Cat Mk II, Templar, Jackal, Bushwacker, Shadow Cat, Nova Cat, Uziel): 16 drawings
copied from his art folder (`tro_art/`), the five questions of `PROCESS.md` answered first (kept in each table as `five_answers`), built from shared blocks only (no `fin`), one look beside the drawings, then only
floating parts, triangles and plainly misplaced parts mended. All ten check clean under 800 triangles. He rates them on his tap page (`experiments/owner_look/first_try.py`); to beat: 18 of 29 usable. Two (Jackal, Nova
Cat) have knees I could not read for certain. No judges.
Result: 2 good, 4 close, 2 wrong but works, 2 wrong (`reference_art/OWNER_REVIEW.md`). The owner: "taking more proportions measurements to really lock in shapes". CAUSE found: widths were judged by eye from turned drawings
and came out too narrow. New `tools/lowpoly_pairs.py` measures width from matching right and left points (`pairs` in a table; `PROCESS.md`); all but the Templar and the Jackal (rated good) rebuilt from it, clean, not rated again (the owner: "just to have their models available").
### 2026-12-24 (CR-RELEASE-README) - The README names BattleROM and battlerom.com; video dropped from the release plan

The owner, 2026-12-24: "we're skipping video related items." The README's front matter now names BattleROM and links https://battlerom.com/.

### 2026-12-24 (CR-HOMING-CONFIRMED) - Ammo bin naming, TAG at an empty hex and homing rounds confirmed

The owner, 2026-12-24: "Those all work too". Off the PLAY TEST LIST: the grid naming the next Standard bin, TAG at an empty hex, the homing question
(live and online), a distant homing round arriving on a later turn. Keepers K1, K4 and K5 marked confirmed; new K15 (the bin in use).

### 2026-12-24 (CR-BACKLOG-AUDIT) - The backlog checked against what is built; the Arrow IV map display confirmed (REVIEW PENDING (higher-level model))

The owner, 2026-12-24: "They also work.  Probably need to check the backlog vs current features."

- **Confirmed working, off the PLAY TEST LIST:** the Arrow IV's range lines, the camera on the targeted hex, the target marker, its explosions and sound.
  New keeper K14 (`check_web_hexfire.py`, `check_web_watch.py`, `owner_reports_1220.rs`); the blast's look and sound stay under K13.
- **Removed as built:** the whole Section 0 "soon" list (batches 1-5, CR-SOON1 to 6); the shield question in the Movement Phase; starting states (P35);
  the mortar spot at a hex (P21 c); move cost and risks in the Hex tab; the install icon (P40); the relay's guess limit, the content security policy and
  the crate scan (paranoia F2, F1, F8); observer seats; "Trust but verify" and the paranoia check; CI on GitHub (D5); vehicles and the other unit types
  as "planned" (C6); the chain whip grapple (C4); the bots' Arrow IV spot question.
- **Removed as dropped by the owner on 2026-12-12 (its purge was still owed):** homing blind fire, the superheavy split items, the REC layer reload and size,
  the reconnect test by the manual path, the deployment open calls, Mordel.Net's terms, P38f, Esc deselect.
- **Moved:** the AMS heat line and sealed declarations to Parked; the Artemis / MML ammunition choice and a Nova CEWS re-check to Rules checks.
- Not re-checked: the bugs that only a play session can show, the bot, research and art sections, and the REVIEW QUEUE.

### 2026-12-24 (CR-ARROW-AMMO-CLOSED) - The Arrow IV ammunition bug comes off the list
The owner, 2026-12-24: "Arrow IV has been working properly the last I checked." The bug of 2026-12-06 (the ammunition choice gone on the launcher's next turn) was never reproduced. No code changed.

### 2026-12-24 (CR-FOUR-BUGS) - Four bugs from the list (REVIEW PENDING (higher-level model))
The owner, 2026-12-24: "there are at least 2 bugs in the backlog that need to be corrected."
1. **A bot's out-of-date to-hit number.** CAUSE: a vehicle with a hit stabilizer adds its movement modifier a second time (TW p.195), read from the move being tried, and the kept prices and fire estimates were not filed by it. Now they are (`vehicle_fire::stabilizer_stamp`: `Planner`, `move_eval`, `move_select`). The stopping battle now finishes, and 2,000 more with `BTSIM_CHECK_CACHES` gave no stale price (one in 267 before). 'Mech battles unchanged.
2. **A charge after backing up, at running cost.** CAUSE: the stops reached with steps back were checked against walking MP up to the stop, and the step into the target's hex was then paid from running MP. A move with a step back is a walk throughout (Core pp.46, 78): walking MP pay for the last step too. Measured on the same dice, 400 battles (200 of hovercraft, 200 of 'Mechs, all four of Hydra, Gladiator, Princess, BTTT): 4 played differently, 1 with another winner. Reference battles: none.
3. **An unconscious MechWarrior fired** (Core p.117) in battles of plain 'Mechs; the same gap let an unconscious crew fire at a hex. Fixed in both, for every battle.
4. **Hydra charged the wrong 'Mech** in 'Mech team battles: the charge or death from above was declared on the target it was handed, not the one it picked. Fixed for every battle.
Fixes 3 and 4 change results: the reference logs are re-made (28 battles differed; with fixes 2, 3 and 4 taken out all matched, and fix 4 alone changed 3). Tests: `engine/core/tests/bot_bugs.rs` (1 to 3).
Certification: the 7 rules under RECHECK were all due before this and stay due.
Found on the way, now in the backlog: a crash in Hydra's movement in a vehicle battle, and charges for which no route is found.

### 2026-12-24 (CR-LOWPOLY-3050-REWORK) - The 29 of TRO 3050 reworked from the owner's comments; legs in line on all 112 (REVIEW PENDING (higher-level model))
The owner picked between two versions of each model and commented on 24; his words are in `reference_art/OWNER_REVIEW.md`. Art only, private; no game code.
- **CAUSE of "knees bolted together sideways"**: `tools/lowpoly_generic.py` stood every thigh, shin and arm upright under its joint and never leaned it sideways towards the next one, so there was a step at the knee
  wherever hip and knee are not equally wide apart: 98 of 112 models. Fixed in one place (`splayed`), so the 83 older models changed too; five of those needed a part moved a little afterwards.
- **CAUSE of most of the rest**: bodies measured from the front only, flat from the side. 24 tables reworked with a real front and back (the Grand Dragon's bonnet, the Black Hawk's cockpit ahead of its legs, the
  Vulture's slope, the Fenris's and Uller's decks, the Imp as one egg without a neck, the Dasher's raised arms, the Masakari's arms on its trunk).
- New shared blocks: bodies `slope`, `orb`; forearm `rifle`; `fist` has fingers (left out when a model is over budget). The Exterminator now comes from an AI-drawn five-view sheet, corrected against its drawing.
- All 112 build clean, under 800 triangles. Judge round 8: 27 of 29 named right by both; Crockett and Katana, the same chassis, were swapped by one judge.
- The Mercury rebuilt the same day from a side and a front drawing the owner found (`reference_art/tro_art/owner_finds/`): a long low hull in a deep crouch, not a small humanoid; and the Black Hawk from a modern front view ("looks out of proportion and has the wrong legs"): knees bent back, wide stance, body block with separate shoulder discs; and the Dragonfly (Viper) from a modern three-quarter view ("more of a bird type mech"): a long nose ahead of the hips, knees bent back; and the Mad Cat ("Sending the Timberwolf back for a redo"): new shared forearm `hex_pod`, longer nose, smaller racks, full shins; and the Vulture from two views: one steep sloping hull, racks leaning with it and level with the cockpit, arms on the racks' outer sides. None judged since.
- Experiments, `reference_art/experiments/`: `reviewer_test` (the smaller model as reviewer), `judge_model_test` (the smallest model guesses, so it cannot judge), `gemini_sheets`, `owner_look` (the owner's tap page).

### 2026-12-24 (CR-LOWPOLY-3050) - First drafts of the 29 TRO 3050 'Mechs without a model (REVIEW PENDING (higher-level model))
The owner: "start the measurements and first draft models for 3050." Art only, private; no game code.
- `reference_art/sizes/`: 29 new tables (three measurers), 112 in all; 17 corrected by eye against the drawings, and against a second drawing for seven of them. All 112 pass the builder's checks, under 800 triangles, no plain `box`. NOT judged yet.
- `tools/lowpoly_ref.py` `read_mtf`: CAUSE of an Imp without its missiles: every weapon line that ends in an ammunition count was skipped, and the check for missing guns reads the same list, so it stayed silent. Fixed; it
  also showed guns missing on the Exterminator, Firefly, Wolf Trap and the BattleMaster (one of the 83), now built. "(R)", facing the rear, is no longer read as part of a gun's name.
- `tools/lowpoly_generic.py`, new shared blocks: heads `cobra`, `capsule`, `nose_glass`; body `turtle`; extras `dish`, `hatchet`. `tools/lowpoly_sheet.py`: an OmniMech's drawing is found by its bare name.
- `reference_art/tro_art/`: the Wolf Trap's drawing renamed to its unit's name.

### 2026-12-23 (CR-SLIP-ROLLS) - Every turn at Flank speed that risks a sideslip asks for its roll (REVIEW PENDING (higher-level model))
The owner, 2026-12-23, asked about a second turn in a move that skips its roll after a slip: "Yes, fix the skid roll". The rule (TW p.67): a VTOL, WiGE or hovercraft at flanking speed that changes facing at any point in the turn and then enters a hex rolls first, and may slip up to one hex less than it has entered this turn.
**CAUSE.** Two places counted. The walk (`orchestrator::walk_path`) asks for the roll and counts every hex of the turn; but it is skipped when the search said that the route asks for no roll, and the search counted only the hexes since the move was last taken up. So the two disagreed wherever a move did not begin with the search: the roll was missed, with nothing to show for it.
**WHERE ELSE IT SHOWED.** (1) After a slip or a mine: a turn within the next two hexes (the bug as found). (2) A move onto the map: the hex it came on by was not counted. (3) A route drawn by hand, and BTTT's moves, which are made of steps like one: `step_walk.rs` never counted a sideslip at all, so such a move rolled only when something else on it did. (4) An AirMech turning with no room ahead, whose turn is a roll of its own (TO:AR p.23).
(5) A skid on pavement after a mine, which is off at the owner's word: too few hexes in its modifier. Beside them: a vehicle that drew its way on after a slip could face any way for free (only a 'Mech that stands up may); it goes on the way it faces now.
**FIX.** One count. The limit every search, count and walk is handed knows the hexes behind the move (`GroundLimit::behind`, from `Battle::ground_limit` and `on_board`); the step walker counts sideslip and AirMech rolls as the search does; of several ways onto the map a unit takes the one its rolls were counted for. The confirmation card of a drawn route lists the sideslip rolls with their number, and no longer a 'Mech's terrain rolls for a vehicle.
**MEASURED**, mirror battles on the same dice (40 battles a bot, five match-ups with VTOLs and hovercraft), sideslip rolls for each side and battle, before and after: BTTT 9.1 / 29.6, Gladiator 12.9 / 14.9, Duke 5.1 / 5.7, Hydra 23.3 / 22.2, Princess and CASPAR 0.2 / 0.2.
The bots' price of a slip (`slips.rs`) already looked at the hexes behind, so it needed no change; it now goes by the same count. It is still worth having: 288 battles each on fresh dice, Hydra with it against without 180 - 98 (2 craft lost off the map against 117), Gladiator 166 - 118 (1 against 111).
**CHECKED.** `tests/slips.rs` `every_risky_turn_is_counted`: for a VTOL, a hovercraft and a WiGE, from a standing start, after a slip, onto the map and drawn by hand, the count of every Flank move against the turns on its own route. The same check inside the walk with `BTSIM_CHECK_CACHES` set, over 1,900 battles with all six bots (it found one more case in the first 300: a charge run up to with steps back, which are no Flank move and ask for no roll; both counts now say so). 75 of 75 reference battles unchanged ('Mechs only).
No Core rule renewed: the 28 whose code this touches were all due before it and stay due.

### 2026-12-23 (CR-WORKED-OUT-ONCE) - Four more things worked out once: enemies' reach, a bot's own, a drawn route, a jump (REVIEW PENDING (higher-level model))
The owner, 2026-12-23, on the four places CR-WALK-ON-SPEED had left in the backlog: "Yes, fix all four". Each was timed before and after under the rule in `CLAUDE.md` ("Work it out once"); what did not pay for its memory was left out.
**1. Big battles.** `move_options::possible_ends` kept 16 units' reaches, oldest out first, so with 17 or more enemies waiting each answer was dropped just before it was wanted again. It now keeps one for every unit of the battle and starts each turn empty. 24 against 24 under Princess: 13.8 -> 10.4 s of processor time (native, one core); Gladiator and Hydra, whose time goes into other things, 0 to 6 %. 26 MB more at that size, nothing at 4 against 4.
**2. A bot's own move.** Pricing the hazards of each of its options, Princess, CASPAR and Duke's fallback read the unit's MP, blocked hexes and level limit off the unit again for every option, which took longer than reading the route off the table (16 % of a 4 against 4 battle). Read once now (`ranged_combat::TableCache`): about 10 % off such a battle. Where its jumps may come down was asked four times over one move: kept (`Battle::jump_states`).
Tried and left out: an unmoved enemy's charge stops, kept (about 1 % for 25 MB; backlog 2d).
**3. A route drawn by a person** (`drawn_route.rs`). Every tap searched the whole route again from the start, and picking the end did it all twice more; coming onto the board that is for each edge hex and facing. Now the route so far is kept (`Drawing`, on the battle: one route, the unit's starts and the waypoints are its key, emptied with the board); one search with the most MP answers for every start that arrives at the same hex facing the same way
(`Searches`; not for infantry or WiGEs, whose ends depend on the MP they set out with); a leg's search stops once every facing at its waypoint has its cheapest way (`Search::goal`); and the page's options are worked out only where no cheaper start has them already. The owner's Cruise 12 VTOL coming on over the 32 x 34 map (native): first tap 320 to 350 -> 190 to 225 ms, later taps 250 -> 1 to 12 ms, the final facing 460 -> 1 ms.
**4. Jumps.** `combat::build_jump_states` looked at every hex of the map for each jump, and coming on for each edge hex; it looks at the hexes in reach (`Board::near`). 12 against 12 jumpers walking on over four maps: 15.5 -> 14.0 s.
**A BUG FOUND ON THE WAY, fixed.** The kept reach did not mind that a unit's own men had gone into a civilian building since (HYBRID_BUILDINGS): a bot still counted that building as open to a waiting tank. `BTSIM_CHECK_CACHES` stopped the old engine there. The key now holds those buildings, an erratic or stunned crew, and for units that are no 'Mechs which unit it is.
**THE SAME BATTLES:** whole logs, old engine against new: 220 battles of random forces (every unit type, all six bots, up to 24 a side, buildings on and off), 218 the same line for line; the other two are one setup played on two versions of main, with the bug above, and the old engine fails its own check in it. 52 rounds of drawing routes (every answer to the page compared, both sides, VTOLs, WiGEs, infantry, 'Mechs, walking on, backing up, standing up): all the same. `BTSIM_CHECK_CACHES` on 18 battles and 3 rounds of drawing.
Tests: `engine/core/tests/once.rs`, and one in `hybrid_buildings.rs` for the bug.
Rules certification: no rule plays differently. The six rules on jumps and charge stops that this change alone made due are renewed (moved and faster code, the same answers); the other 25 were due before it and are left due.

### 2026-12-23 (CR-HYDRA-KEEP-RANGE) - Hydra stays out of reach when it is faster and shoots further (REVIEW PENDING (higher-level model))
The owner, 2026-12-23, on his run of 6 VTOLs against 12 assault guns: "Can you explain why Hydra seems to be moving the VTOLs in close? They have both range and speed vs the tanks. The should just be sitting out of range sniping at them until the tanks die, and only move in if the tanks find a hiding spot that can't be circles around."
CAUSE, found by playing his battle again from the run file: (1) Hydra weighs a trade against what both sides do in a typical turn, and took that from all guns at their best range (11 dealt, 38 taken), so a poor trade read as better than usual and each loss made the next one matter less. (2) Only the three nearest units still to move were given an answer; the other tanks counted from where they stood, and drove up.
FIX, `hydra_range.rs` (new) and `hydra.rs`: a side that can keep away from an enemy, by both units' damage by range and speed, is measured by the turn it can keep; and while it does and more than three enemies are still to move, spots are also chosen by what those could come and do, and the three worst of them answer at each. Nothing asks what kind of unit it is. Switch `HYDRA_KEEP_RANGE` (on). `move_select.rs` has `DirectProfile`, the damage-by-range curve asked at any distance.
RESULTS: his run's first ten battles 10 - 0 (7 - 3 before); five sets of fast long-ranged units against slow ones 115 of 150 (101 before); tanks hiding in a city still beaten every time, no stalling; 'Mechs as before (the benchmark's 1,500 battles: Elo 1638, before 1635). His battle takes about 13 s on one core instead of 7, mostly because all six VTOLs live; small battles take as long as before. The tables and what was tried and dropped: `INTEGRATION__HYDRA.md`, "Keeping the range".
CHECKED: `engine/core/tests/hydra_range.rs` (who holds the range, a side with one slow unit in it, even sides, what could come, 12 short battles). 12 of Hydra's 18 reference battles changed, as meant, and are saved again (six of them only in the wording of a note); the first version of Hydra is now played with the switch off. No other bot changed.
Rules certification: no rule changed; `rules_cert.py --mine` has nothing to recheck.
### 2026-12-23 (CR-LOWPOLY-OWNER-REVIEW) - The low-poly 'Mechs after the owner's first look (REVIEW PENDING (higher-level model))
The owner looked at all 83 and had a remark on 43 (`reference_art/OWNER_REVIEW.md`, his words by unit): "I tried to keep mentioning repeat issues so we can solve the problem in either our blocks or what
you're looking for in matching." Art only, private; no game code.
CAUSES. (1) The table had no word for many shapes, so a plain block filled in (shoulder pads, launchers, spines). (2) Each unit was measured from ONE drawing, so its angle and its variant were copied as if they
were the 'Mech. (3) The judges answer "which one is it?", never "is it right?": 41 of the 43 were locked. (4) A one-sided part on the right was never mirrored; and a part's box was looked up by the start of its
name, so "lrm" also took in "lrm_pod" and came out as large as both.
- `tools/lowpoly_generic.py`: launchers in six shapes with real tubes (`rack_<face>_<rows>`), six shoulder pads, round shoulder joints, a shin plate over the knee, tapering and round pods; heads: skull, one eye,
  sphere, cowl, pyramid, ridge; parts can be turned; arms that sit straight on the body.
- `tools/lowpoly_sheet.py`: every plain `box` is named on every run (now none in 83; `square` = looked at and really a block); lists one-sided parts to check; refuses a name that begins another.
- `tools/lowpoly_beside.py`: `views` (angled, front, side, back beside the drawing), `art` (every drawing we have of a chassis).
- `reference_art/sizes/`: all 43 reworked, and the same faults taken out of the others. All 83 pass the builder's checks, under 800 triangles each. NOT judged again: the owner's second look comes first.
- `reference_art/PROCESS.md`: "What the owner looks for", and how much detail is worth building, from how close the board's camera can come (a 'Mech is about 250 px tall at the closest zoom, 40 on the whole
  board, so nothing under 1% of its height; worked out from the camera's numbers, not measured on the running page).

### 2026-12-23 (CR-HYDRA-SLIPS) - Hydra counts what a sideslip may cost (REVIEW PENDING (higher-level model))
The owner, 2026-12-23: "And you can teach hydra however you'd like." The second half of CR-BOTS-SLIPS (below). CAUSE, the same: Hydra's risk of a spot reads `move_select::Side`, whose price for the rolls of a unit that is no 'Mech was nothing.
BUILT: Hydra is on the list in `slips.rs` `counts`. The odds of a slip that ends the unit, times all it has left, go into the spot's risk next to the chance of being charged off the map, and into the route search. Why this and not another way, and the weights tried (half, as the odds say, double: level, so the odds stay): `INTEGRATION__HYDRA.md`, "Sideslips".
MEASURED, on CR-BOTS-SLIPS's six match-ups, mirror forces, both seats, both axes; the lines against another bot are the same dice with and without the change:

| Set | Battles | Won - lost | Score | Its craft lost off the map | Its craft stuck in woods |
|---|---|---|---|---|---|
| new Hydra v old Hydra, two sets of dice | 576 | 349 - 210 | 62% (+-4) | 1 (old 244) | 9 (old 56) |
| new Hydra v Gladiator | 288 | 186 - 93 | 66% (+-5) | 3 | 3 |
| old Hydra v Gladiator | 288 | 168 - 117 | 59% (+-6) | 131 | 32 |
| new Hydra v Princess | 288 | 223 - 61 | 78% (+-5) | 1 | 2 |
| old Hydra v Princess | 288 | 211 - 75 | 74% (+-5) | 92 | 33 |

Ahead of its old self in each of the six match-ups. Time per battle the same or less (1.4 to 4.2 s against Gladiator, 1.7 to 4.9 before). CHECKED: `tests/slips.rs`; 75 of 75 reference battles unchanged ('Mechs only).
GLADIATOR AGAINST PRINCESS, asked after CR-BOTS-SLIPS was merged: 1,152 battles each way on the same dice, 678 won with the change and 647 without (59% and 57% of the points, +-3 each), 2 craft lost off the map against 280, 14 stuck in the woods against 164. Forces of VTOLs only: level (256 wins of 384 with it, 262 without).
Rules certification: nothing here changes a rule, and none is due through it.

### 2026-12-23 (CR-LOWPOLY-3039) - 48 more low-poly 'Mechs, 78 of 83 locked by the blind judges (REVIEW PENDING (higher-level model))
The owner: "Copy the 48 drawings" (the 'Mechs of TRO 3039 not yet drawn here; 26 from that book, 22 whose newer drawing is in TRO 3085). Art only, private; no game code.
- `reference_art/tro_art/Technical Readout 3039/` and `3085/`: the drawings. `reference_art/sizes/`: 48 new tables (46 by a measurer, Goliath and Scorpion by hand), 83 in all. The 3085 ones are later variants (Warhammer WHM-11T and so on), built as drawn.
- `tools/lowpoly_sheet.py`: four-legged 'Mechs, paired parts on the head, a named error for a part on a joint that does not exist (CAUSE of floating ears: "both" was applied to the head's single joint), `racks_stay`.
- `tools/lowpoly_generic.py`: new shared blocks: heads `bubble`, `bucket`, `screen`, `windscreen`; bodies `shell`, `dart`; arms `claw`, `hand`; extras `cap`, `skirt`, `ring`; legs for four. `lowpoly_ref.py` `read_mtf` no longer reads ECM and the like as guns.
- Judge rounds 5 to 7 (`experiments/judge_rounds/`, `PROCESS.md`): 78 locked. Open after three rounds, for the owner to judge: Cataphract, Cyclops, Raven, Thug, Wolfhound. The owner is the final judge of all 83.

### 2026-12-23 (CR-WALK-ON-SPEED) - A fast flyer walks onto a big map without searching it two hundred times (REVIEW PENDING (higher-level model))
The owner, 2026-12-23, on a run of 12 assault guns against 6 custom VTOLs (Cruise 12) over four stitched maps: "Like it took less time to watch the game then the game took to be simulated." His saved run plays the same battles again, so it was replayed and profiled before anything was changed.
**CAUSE.** Turn 1. A unit coming onto the board may do it by every hex of its edge and every facing: 32 x 6 = 192 movement searches here. With 17 MP over a 32 x 34 map each of them covered the whole map, and each kept its states in hash maps of hash maps (7 ms). The 192 were made twice for each unit (once to choose the move, once more to look up what the chosen move asks for: the cache of 50 tables was
always flushed by then), again with their routes for the walk itself, and by every one of the six identical VTOLs in turn: 2,700 searches, 19 of the battle's 28 seconds. Not the bot (every bot had it), nor the buildings (the same without them), nor flying as such (Cruise 6 took a quarter of the time).
**FIX, results unchanged.** (1) `pathfinder.rs` `Search`: the search works on plain arrays, keeps what a step costs from one start to the next, and its answer is one flat block (`MovementTable`: a state's ends with `get`, `end`, `iter`). The two searches (with and without PSRs) are one. (2) `move_options.rs` `walk_on`: where a unit coming on can end is worked out once for all units that are alike
(`WalkOnKey`), with the rolls and the first way on to each end, so the look-up afterwards and the route need no search or one. Kept for the turn only (`Battle::walk_on_memo`, 4 answers, emptied when the board changes). (3) The later turns: `fasthash.rs` `finish` turns the hash (packed keys shared a few hundred of a table's places, since a multiplication carries nothing into the low bits), `move_eval.rs` looks a hex's row up by
number, `reduce` groups by numbers, and a vehicle's road-bonus route is searched once per decision, not once per option.
**MEASURED** (this run's battles 1 to 4, one core, same machine): the browser's engine 66.9 / 72.9 / 59.6 / 37.2 s before, 8.5 / 11.4 / 9.7 / 3.6 s after; native, battle 4: 24.6 s before, 3.1 s after. Peak memory of battle 4: 695 MB before, 380 after; with Princess flying the VTOLs 1,100 before, 382 after. The same battle with the VTOLs under every other bot, on one map, on open grass, without
buildings, with slow VTOLs or with tanks instead: 2.5 to 12 times as fast. Other symptoms of the same cause, faster with it: a person's own walk-on in a live game, Gladiator's guess at enemies still off the board, 'Mechs and hovercraft on big maps.
**THE SAME BATTLES:** whole logs compared, old engine against new: the 4 battles, 11 variations of battle 4, and 48 battles of random forces of every unit type under all six bots; 212,000 random searches for every kind of mover, blocked hexes and buildings included, compared end for end and route for route; the reference battles; `BTSIM_CHECK_CACHES` on four of them. Test: `engine/core/tests/walk_on.rs`.
Rules certification: nothing here changes a rule. The 22 rules whose code it touches were already due from the unit types and are left due; six entries name the search by its new name.
`CLAUDE.md` has the standing rule that came of it ("Work it out once"); four more places with the same pattern are in the backlog (2d), not fixed.
The sideslip change (CR-BOTS-SLIPS) came in while this was being checked and is carried over: a slip's price travels with the array search (`Node::slip`, `End::slip`), and `walk_on` keeps the way on with the least to lose. 59 battles, most of them VTOLs, WiGEs and hovercraft under Gladiator, have the same logs as on the old search with that change.

### 2026-12-23 (CR-FLYERS-SEEN) - A VTOL shows its level, and the camera can look up at it (REVIEW PENDING (higher-level model))
The owner, 2026-12-23: "A vtol's stand needs a what level the vtol is at marker (right under the vtol)"; "Mouse control for moving the camera vertically? (I'm trying left and right mouse button at the same time.)  The bot decided to fly it's vtols higher then i can see easily.  (Or below the placard in 2D mode.)" Page code only; two commits, each can be backed out alone.
**1. The level marker.** A plate, "Level 12" (a submarine: "Depth 2"), on the stand right under the base in 3D and under the placard in the flat map (`play_map.js` `levelMark`). The number is the map's own level, the one the hexes and the up / down arrows use. The tiny "+9" beside the unit (height over the hex below it, a different number from the arrows') is gone from the map; the panels say the level too. In 3D it has a
smallest size, so it can be read with the camera far back.
**2. The camera.** CAUSE: the page took every unit to stand on its hex. The camera could only look at the table, so a tap, a pick and the playback turned it to the hex UNDER a VTOL. Bots fly at one level for the whole battle, clear of the highest point of the map (`flight.rs` `cruising_level`): level 32 on the skyscraper maps, about nine hexes up. Close in, that is above the picture, and nothing could lift the camera. Now the camera has a
height (`tabletop.js` `cam.ty`): a tap on a flyer, the framings and the playback look at the flyer, and LEFT AND RIGHT BUTTON TOGETHER move the camera straight up and down (it still turned and tilted, the right button's job, when both were down). With nothing in the air every framing is as it was.
**Same cause, also fixed:** a VTOL's height over the ground was kept while a move was played back, so it rose and fell with every hill and roof it passed; it flies level now (`play_types.js` `flownAt`). The preview of a planned move stood at the old hex's height; it stands at the planned level. A flyer's placard lay on the ground with a long line up; it stands beside the flyer.
NOT DONE: attack lines still start and end at the hex under a flyer (backlog 2a).
CHECKED: new `check_web_flyers.py` (skyscraper map, phone and desktop).

### 2026-12-23 (CR-BOTS-SLIPS) - Gladiator counts what a sideslip may cost (REVIEW PENDING (higher-level model))
The owner, 2026-12-23: "Skid would be handled like standing on the edge of the map in pushing distnace.  Odds of instantly losing all of its hit points worth of damage to move that way in that hex."; at full price "A skid that destroys the unit.  since running into things also does that, as does going off the map."
CAUSE: `move_select::Side::new` gave every unit that is no 'Mech a price of nothing for its rolls ("only 'Mechs fall"), so the sideslip rolls the route search had counted all along (`pathfinder.rs`, run-only rolls) were free. The bots saw the roll and not its price: a VTOL would turn at Flank speed one hex from the edge.
BUILT: `slips.rs`. The price of a turn = the odds of slipping as far as what stops the slip x what that costs: all the unit has left where it is destroyed (off the map; a VTOL into anything at its height; a WiGE into woods or a wall; liquid magma), else the damage and the odds that it kills (a hovercraft at a hill, a wall or a drop), half its life where it is stuck for good (a hovercraft in the woods), nothing over open ground.
It is asked INSIDE the route search and kept with each route, so of two ways to a hex the search takes the one that does not risk the edge, and the walk follows that very route. The rest of a move after a slip is planned with the hexes behind it, the slipped ones too, in the target movement modifier (the owner: a slip "can actually have positive value too since it adds to the hexes moved"); that a slip may end well is not
counted beforehand, because it also takes the unit somewhere it did not choose. A unit that only closes in stakes at most 5% of its life. Setting `BOTS_COUNT_SLIPS` (on; may be a team's own; not on the Options tab). Skids on pavement are off at the owner's word, 'Mechs do not skid here (Core has no such rule), so neither has a price.
MEASURED, new Gladiator against old, mirror forces, both seats, both axes, six match-ups (VTOLs on grassland and hills, 'Mechs with VTOLs, VTOLs over a city with buildings, hovercraft on lakes and in woods):

| Set | Battles | New - old | Score | Lost off the map, new / old | Stuck in woods, new / old |
|---|---|---|---|---|---|
| First version | 720 | 435 - 274 | 61% (+-4) | 8 / 234 | 8 / 112 |
| Final version, fresh dice | 288 | 172 - 110 | 61% (+-6) | 1 / 103 | 4 / 44 |

It is ahead in every one of the six, and turns at Flank speed as often as before: it is not more timid, it picks other places to turn. (The first version lost units as they came onto the map: the walk took the first way on, not the one the pick was priced by.)
CHECKED: `tests/slips.rs` plays thousands of slips through the engine's own rules and holds the price against what the dice make of them (exact for a VTOL above everything, within 4% in all for the rest). 75 of 75 reference battles unchanged ('Mechs only). With the setting off, vehicle battles are the same to the byte as before.
No Core rule renewed: the 13 whose code this touches were all due before it (`rules_cert.py --mine`) and stay due.
OTHER BOTS, unchanged: `INTEGRATION__BOTS.md`, "Sideslips". FOUND, not fixed: a sideslip roll that is not asked for (backlog, Bugs).

### 2026-12-23 (CR-LOWPOLY-PROCESS) - The low-poly art process, with blind judges, and eight kinds of head (REVIEW PENDING (higher-level model))
The owner, 2026-12-23: "Judges are a check on you.  if they agree in a blind test its probably good.  If they disagree it gets sent back to you", "I'm mostly trying to get the process down so you can work on your own". Art only, private.
- NEW `reference_art/PROCESS.md` (measure, build, compare, judge, lock or fix), `tools/lowpoly_judge.py` (the judges' pages, the answers, `reference_art/judged.json`), `tools/lowpoly_beside.py` (drawing beside model).
- `tools/lowpoly_generic.py`: heads ball, saucer, low_dome, mask, knight, muzzle, beak, cockpit, fuselage; bodies hunch, barrel; arms big_bore, cup. Fourteen size tables corrected.
- RESULT: the 24 units hardest to tell apart: 24 and 20 of 24 right at the first choice. 31 of 35 locked. Open, to be judged with the next batch: the Charger and Clint (sent back), the Cyclops and Enforcer (locked, then reworked because they were taken for each of those).
CHECKED: the art checks.

### 2026-12-23 (CR-SLOW-DRAG-2) - A drag on a busy page, once more (REVIEW PENDING (higher-level model))
`check_web_tabletop.py`'s busy drag still opened the inspector in 2 of 3 public runs, on `main`'s own page too. CAUSE: CR-SLOW-DRAG waits one frame for the finger's moves, and after a long block the browser does not always hand them all over before that frame. FIX (`play_map.js` `hold`): when the long press's timer comes more than 0.1 s late, the page was busy, and the press waits 0.15 s more; on a page that keeps up nothing changes.

### 2026-12-23 (CR-MORDEL-VEHICLES) - Mordel.Net's vehicles and ProtoMechs load; Moves as and Kind work over a linked account (REVIEW PENDING (higher-level model))
The owner, 2026-12-23: "Linking my Mordel account is only giving me access to my mechs according to the refresh message. I need my tanks too." and "tried to filter by "Move as VTOL" no vtols showed up."
- CAUSE of the first: the page asked Mordel.Net for 'Mechs alone (`type=bm,im`), written when the engine played nothing else, and nothing said that units were left out. It asks for all four of Mordel's types now (`bm`, `im`, `cv`, `pm`; it has no infantry or battle armor). A list saved by the older page is asked for again at once instead of a day later.
- CAUSE of the second: with Source on All (the choice an account starts on) the library's rows are short copies without `kind` and `hull`, and the filters looked at the row, so EVERY Moves as and Kind came up empty. They look at the library's own entry now (`lab_types.js` `fits`). The same gap in a unit's own .blk text: `facts` never said "combat" or "support".
- COMBINED ARMS OFF: such units stay out, as everywhere; the accounts window and the picker count them ("Not shown, because Combined Arms is off: 12 vehicles from Mordel.Net") beside a button that switches it on. A single vehicle added by its address asks, as a MekBay force does.
- THE PICKER: each type says how many units of the Source it has; a type, a way of moving or a kind that could match nothing is greyed out. An account alone opens on All types. Mordel's list does not say how a vehicle moves, so the first use of those two filters reads the vehicles' files (one request each, kept). Rows ticked under one type are added also when another is on show.
  Weight class Light now takes vehicles under 20 tons in the library list too, as the account list did.
- NOT PLAYED: a unit the engine refuses (a rail vehicle, an unknown item) is named with the reason when it is added.
- ENGINE: `parse_blk` takes MegaMek's older type words (Surface, Naval, Hydrofoil; ProtoMech), which MegaMek itself still reads. No rule changed: `rules_cert --mine` has nothing due.
CHECKED: `check_web_custom.py` 6d: every Moves as and Kind counted against the library; a tank, a VTOL and a ProtoMech from a stand-in Mordel account go into a team and fight. NOT CHECKED: a real .blk file as Mordel.Net writes it (its files need the player's own key); the stand-in's files are MegaMek's.

### 2026-12-23 (CR-TYPE-MENU) - The unit types are a drop-down menu (REVIEW PENDING (higher-level model))
The owner, 2026-12-23: "the entire unit type/tab thing, would probably fit better as a drop down menu." Type stands in the picker's row of filters, after Name and Source; Moves as and Kind follow it while it says Vehicles (`lab_types.js` `drawBar`). The closed menu shows the chosen type and how many units it holds. TO TAKE IT OUT AGAIN: revert this one commit;
the filters' counts and greying are the commit before it (CR-MORDEL-VEHICLES). Used by `check_web_arms.py` and `check_web_custom.py`, which save pictures of it (`BLD_SHOTS`).
### 2026-12-23 (CR-LOWPOLY-SIZES) - Low-poly 'Mechs from measured sizes: all 35 drawings (REVIEW PENDING (higher-level model))
The owner, 2026-12-23: HD models are to "understand blocks, and make more generic low poly models from the blocks"; "feed it the entire library of orignal art we already have". Art only, private.
- NEW `tools/lowpoly_generic.py` (one shared set of blocks stretched to measured boxes; seven units measured on HD models), `lowpoly_fit.py`, `lowpoly_sheet.py` (a size table in, a checked model out), `lowpoly_posefit.py` (fits only the pose to the drawing), `lowpoly_hashed.py` (DRAFT: any unit file, looks from the hash of the chassis name; about half of its sample still fails the checks).
- NEW `reference_art/sizes/` (35 tables), `models_from_sizes/`, `models_generic/`, `experiments/` (what the builders cost and how close they came; the library run), `blocks/WHY_THIS_ONE_WORKS.md`, the HD Adder.
- RESULT: 35 of 35 pass the check under 800 triangles; a blind judge matched 24 of 35 to their drawings at the first try, 28 in three. The misses are plain humanoids that share one head and one body block: more heads next.
CHECKED: the art checks.

### 2026-12-23 (CR-REC-FIXES) - REC on a running bot battle, flags for new events only, and a miss that shows no other shot's damage (REVIEW PENDING (higher-level model))
Three flaws the owner said to fix (2026-12-23: "Otherwise go ahead and fix it those"), each at its cause.
**1. A missed missile rack showed another rack's damage.** A resolved attack's lines are put under the roll they belong to, and a miss may have lines of its own (a homing or artillery round striking the hex). Those were told by the word "miss" anywhere in them, and every missile hit has it: "damage (MISSILE)". A miss's lines now say so in their first line or heading (`reportHtmlRaw`), and a hit takes only a hit's. Since the report went to
one line per event the mix-up needed two racks of one kind in one volley: 2 of 4,071 misses in 63 recorded battles, now none, and no hit without its damage. A swarm's miss now stands under its roll too.
**2. REC did not open on a watched bot battle until it was over.** The engine hands over its record only while it waits at a question, and a battle nobody plays in never asks one. The page keeps the steps it was sent and has shown (`PB.hist`), and REC reads those (`ownRecord`): it ends at the action on the screen, not where the engine is. The same holds for an online watcher (REC never opened there) and for a player whose units are all gone. The battle
waits while REC is open (`PB.hold`) and goes on when it is closed. Meddle works from it; not keeping the new timeline goes back to the watched battle (`play.html?resume=watch`: nothing keeps one, so it is played again from its seed and shown at once up to where it was left).
**3. Flags.** The owner: "Only show new events.  A location destroyed event would override the critical events in that location."; "can also use an xN multiplier, like if there were say 3 head hits in a turn on the same mech." New flags: "Left Arm destroyed" (which replaces that location's Critical, Structure and Head hit) and "Head hit" (which stands for the pilot hit it always brings). Repeats are one flag with a count, per unit; Structure counts
locations. In a charge or a death from above the attacker's own flags carry its name. The Critical flag ran across the whole line because its class, `crit`, is also the Crits tab's row of slots (`display:flex`): the flags' classes have a prefix of their own now. There is no place in the report or REC that sums up a turn, so the count is a line's.
Pinned in `check_web_rec.py` (the rules on written-out lines, every flag's width, and a watched battle at phone and desktop size).

### 2026-12-23 (CR-REC-LOOK) - REC does not look like the report (REVIEW PENDING (higher-level model))
The owner, 2026-12-23: "Didnt' think to look at it because the rec log is so much like the normal report." While REC is open its strip and its panel have a red edge, the tabs stand on a red band with the REC mark in front, and the panel is called REC, not Report, on the Active bar. The colour is each theme's own red.

### 2026-12-23 (CR-REC-PLAY) - A Play button in REC (REVIEW PENDING (higher-level model))
The owner, 2026-12-23: "Also a play button that replays the battle with the timeline ticking along with it." It goes from event to event, from the one on show or from the start, with the bars, the highlighted line and the camera moving along, at the playback speed set in the watcher's bar. A touch of a bar, a line or a button stops it (`tt_layer.js` `play`). Pinned in
`check_web_rec.py`.

### 2026-12-23 (CR-REC-BARS) - A third bar in REC: turn, phase, event (REVIEW PENDING (higher-level model))
The owner, 2026-12-23: "Might need a Third bar for the REC timeline.  Turn/Phase/individual event." An event is a line of the Log, so the bars reach every line, a unit's heat or fall included, and the unit is ringed on the board. TO TAKE IT OUT AGAIN: `PHASE_BAR = false` in `tt_layer.js`; the event bar then runs over the whole turn and nothing else changes. Pinned in
`check_web_rec.py`.

### 2026-12-23 (CR-SLOW-DRAG) - A drag on a busy page is not a long press (REVIEW PENDING (higher-level model))
Found by the public checks: twice in a day `check_web_tabletop.py` could not press the tilt button because the inspector lay over it, on branches that had not touched it. CAUSE: a long press on the map was a plain 0.5 s timer. When one 3D frame takes longer than that, the timer and the finger's moves are both waiting when it ends, and the timer could go first: the drag opened the inspector. A slow phone does the same to a player.
FIX (`play_map.js` `hold`): the long press opens on the next frame, and only if no move has arrived by then; the browser hands over the moves it holds before it calls a frame. All four long presses on the map go through it.
CHECKED: `check_web_tabletop.py` drags while the page is kept busy for 0.9 s; nothing opens. A real long press still opens the card.

### 2026-12-23 (CR-TRO-HD-MODELS-2) - Whitworth, Spider, Stalker and UrbanMech in high detail, from the TRO drawings (REVIEW PENDING (higher-level model))
The owner, 2026-12-23: "systematically work our way through the list following the same procedure ... Go ahead and work your way through those 4." Art only, private.
- NEW `tools/lowpoly_hd_tro2.py`, four models in `reference_art/models_hd/` (13,400 to 19,200 triangles), sheets, checklist reports; `reference_art/blocks/TRO_BUILDS.md`, second part: features, passes, verdicts, what is invented.
- JUDGES: the Spider, Stalker and UrbanMech named right every time (8 of 8); the Whitworth 3 of 5, twice called a Dervish. A judge shown the Whitworth's own TRO drawing said Firestarter. All four were matched to their five-view sheets out of five models.
- SPRITES: outline overlap from above UrbanMech 84%, Stalker 79%, Whitworth 75%, Spider 73%.
- `lowpoly_articulate.py`: only pairs of which ONE moves with the joint are tested. CAUSE of the false clips it gave: two parts that move together were compared too, and rounding made them "touch". A third of the time as well.
CHECKED: `tests/test_lowpoly_ref.py`; no floating parts; every joint clear through its range.

### 2026-12-23 (CR-REC-MEDDLE) - One Meddle button in REC, straight to the action (REVIEW PENDING (higher-level model))
The owner, 2026-12-23: "a the meddle button is also present", "It didn't immediately take me to the conditions I wanted to change", and "For individual unit actions, simply highlighting the line (As it already was) is enough." The button stands on REC's strip and acts on the highlighted line; it is greyed on a line that is no unit's own move, shot or physical attack. It opens on
that unit, at the target it had, or on its move when it was a move (`tt_layer.js` `aim`), with the bars showing and no panel over the question. It replaces "Modify here" and the second Live button in the Log. Pinned in `check_web_rec.py`.

### 2026-12-23 (CR-EVENT-FLAGS) - Flags on the lines of the report and REC's Log (REVIEW PENDING (higher-level model))
The owner, 2026-12-23: "If something important happened like internal structure damage, critcial hits, ammo explosions, pilot hits happens during that event Flags appear marking it." Read from the event's own lines (`play_report.js` `EV_FLAGS`): Structure, Critical (with the count), Ammo explosion (Explosion for a Gauss rifle or the like), Pilot hit. A destroyed unit has a line of its
own at the end of the turn. Pinned in `check_web_rec.py`.

### 2026-12-23 (CR-EVENT-LINES) - The report and REC's Log: one plain line per event, with Details (REVIEW PENDING (higher-level model))
The owner, 2026-12-23: "Unit A moves to hex / Unit B moves to Hex. / A Shoots at B / B shoots at A. / A Punches B / A is at 7 Heat / B is at 0 heat / C Restarts. On each line there is the option for Details.  This will open up the full report with all the dice rolls for that event." ONE READER for both (`play_report.js` `eventsOf`): it only says which of the engine's lines belong to
which event; a line's Details are those lines, shown as the report always showed them. Over 128 recorded battles (46,586 lines) every line lands in exactly one event; a line it does not know becomes an event of its own. When the report opens and what it holds back is unchanged. REC's Log is the whole battle in those lines; the line of the action on the board is highlighted and a
tap on a line goes to it. The bots' scoring of their moves, which REC's Log used to print under an action, is not shown any more, nor what a bot plans for the Physical phase, which the report printed. Pinned in `check_web_rec.py`.

### 2026-12-23 (CR-REC-TEAMS) - REC's Teams tab offers every commander (REVIEW PENDING (higher-level model))
The owner, 2026-12-23: "I've yet to figure out how to change the bot for a team", then "Teams makes sense." The tab kept its own list by hand: Human, Gladiator, Princess. It now reads the Team window's Commander list (the engine's `info`), so there is one list and one order. `botLabel` moved to `app_height.js`, which both pages load. A team handed over in turn 3 to each of the
six bots in turn played to the end. `check_web_play.py` compares the two lists.

### 2026-12-23 (CR-MODIFY) - Modify: the targets are there at once, and a change of mind leaves the battle whole (REVIEW PENDING (higher-level model))
The owner, 2026-12-23: "Next target did not target any of the enemy units.  Think I had to target the ground and then an enemy for it to work", and "I think I got locked into a truncated timeline despite not commiting to a modify plan." Both happened in the new test on the page as it was.
TARGETS. CAUSE: the engine in the browser takes one query at a time; REC asked it for the battle's record outside the page's queue, so the fire screen's own look at its targets, sent while that ran, was refused, and nothing asked again until a hex was aimed at. It could happen in any game with REC open. FIX (`play.js` `api`): every query waits its turn.
THE CUT TIMELINE. CAUSE: Modify opens a page that replays the battle only up to the change, and that page's bars showed what it had, so all that came after was gone from sight; after a battle that was over there was no save to go back to either, and from the Replay tab the way back opened whatever game was saved last. FIX (`tt_layer.js` `origin`): until the first answer
is held, the tab keeps the battle Modify came from. The bars go on showing all of it, another action can be modified from it, and Live or closing REC goes back to that battle: the game, the finished battle at its end, or the Replay tab. Another saved game in the browser is left alone. The new timeline opens with the bars only: the panel lay over the Next target button on a phone. ALSO, found by the test: a new timeline that ended without asking anything (a team handed to a bot) had an empty map (`finish`); in a replay or a watched battle the bars took a damaged unit for a whole one (`fullFrom`); looking back while a fire plan was open stopped the wing's Hex page with an error (`TT.enter`). NEW TEST: `check_web_rec.py`, real battles in the browser build at phone and desktop size.

### 2026-12-23 (CR-BUILDINGS-HYBRID) - Buildings for every unit: the Core/Total Warfare hybrid, a house rule, off (REVIEW PENDING (higher-level model))
The owner, 2026-12-22: "Core/TW hybrid in the house rule section.  Turning on one turns off the other." His last three rulings, 2026-12-23: a civilian building and infantry fire, "Let it be flattened, just to be consistent with rules."; a platoon's shots at a building, "Let them hit.  We'll just follow core rules cluster damage."; a blast on infantry inside, "Give it all to them.  But not doubled."
NEW: option `HYBRID_BUILDINGS` (House rules; turning it or Core buildings on turns the other off), `engine/core/src/hybrid_buildings.rs`. It keeps every rule of the Core option for 'Mechs and adds:
- tracked, wheeled and hover vehicles force their way in as far as their weight class goes; a failure is motive damage and a Destroy Check; a skid at a building ends inside it; a WiGE crosses roofs up to a level above it;
- infantry and ProtoMechs walk in (1 MP; mechanized infantry and ProtoMechs 2), take a floor with the MP left, jump in at one; infantry inside is shot at like anyone, at +2, the walls keep TW's share out; nobody but infantry fires into its own hex, any floor of a building included; kicks reach the ground floor only;
- a person picks the floor with the up and down arrows beside the hex the move ends in (the vehicle branch's own, CR-UNIT-TYPES-PAGE); F0 is the ground floor, the last step the roof; the map says FLOOR 2 where INSIDE stood;
- (both options) a person's 'Mech can punch, kick or club the building beside it: always a hit, against the Threshold (`physical.rs` `building_options`; plan Section 8, 14 and 15);
- a collapse hurts infantry by the levels above its floor and the fall; a roof counts the weight classes of everybody on it; infantry ending its move in a burning building needs an 8.
FOUND AND FIXED for the Core option too: the bots worked out what landing on a roof too weak for them would cost and then did not count it (`move_select.rs` `spot_hazard`).
CHECKED:
| What | Result |
|---|---|
| Reference battles, the option off | 60 of 62 byte for byte the same; the other two are `ev_core_buildings_a` and `_c`, by the bots' fix above, and saved anew |
| `tests/hybrid_buildings.rs`, `tests/core_buildings.rs` | 26 of 26 (new), 31 of 31 |
| 60 more mixed city battles on the joined `main`, logs read | found and fixed: a platoon inside fired its field gun at the men on its own roof (TO:AUE p.123 bars the own hex, roof and floors included) |
| A person's floors and blows through the play calls (`tests/check_play_types.py` floors, blows) | what was chosen is what the log says, a floor out of reach is refused, the order list plays the same again |
| Joined with the vehicle website branch: engine and website checks, here and on the public repository's branch | all passed; the website half first found the Commit button not naming the floor (fixed) |
| 32 of the city battles below played again after the floors and blows went in | byte for byte the same: the bots play as before |
| 82 city battles by a script that picks moves, floors and blows at random | 114 floors, 12 blows, none refused or lost |
| Mixed battles in cities, the option on, four sets of bots, 52 city maps to draw from | 791 played, no crash |
| Their logs, by a script of their own | no vehicle in a building too strong for it, in a wall or in a standing civilian one, no WiGE or VTOL inside, no shot by anything but infantry into its own hex |
| `tools/vehicle_log_audit.py` on 320 of them, taught the walls' shares and the floors | what is left is the checker's reading: fortified hexes, water under pavement, a move cut short by a collapse, blasts that spill onto a ProtoMech |
RULES CERTIFICATION: `tools/rules_cert.py --mine` lists 117 rules to recheck, because the shared functions changed. Not stamped: with the option off every battle of 'Mechs plays the same, and they can be renewed on that when this is merged.
RULE CERTIFICATIONS: renewed CR-CMB2-HIT-LOCATION-BUILDINGS, CR-URB-BUILDING-CLASSES and CR-URB-BUILDING-SUBTYPES (a building now keeps its map type for the hybrid, and infantry's damage is counted by the hybrid; the Core option plays them as before). The other rules `--mine` rechecks were due before this change and are left due.
Not in yet: `INTEGRATION__BUILDINGS_PLAN.md` Section 10.

### 2026-12-23 (CR-PRIVATE-MODEL-SCRIPTS) - The art side project is private, scripts and all (REVIEW PENDING (higher-level model))
The owner, 2026-12-23: "Keep scripts private." `reference_art/` was kept out of the public copy, but `tools/lowpoly_*` was not, and a script holds every measurement of the model it builds. CAUSE: only the folder was on the list, not what makes its contents. `publish_public.py` `PRIVATE_PATHS` now names the scripts and their test (which also checks the list), and CLAUDE.md points at that list for copies made by hand.
THEN THE REST OF THE ART: "technically the models themselves or any art should not be public yet. The entire art department is a side project that hopefully might be merged with the real problem someday." The earlier token and shell generator (`INTEGRATION__token*`, `INTEGRATION__shell*`, `data/token_*`, its tools, tests and two specs) is on the list too. Nothing in the engine or the website uses it. Public still, because the site shows them: the logo and icons, and MegaMek's sprites.
ALSO: `reference_art/sheets/HD models vs MegaMek sprites from above.png`: the five HD models beside their sprites (outline overlap: Hunchback 83%, Atlas 81%, Centurion 76%, Commando 69%, Catapult 66%).
THE PUBLIC HISTORY WAS REWRITTEN (the owner, the same day: "nuke the public repo's memory of the art thats not supposed to be there yet. Public memory is for functional parts of BattleROM."). git filter-repo over all 130 public branches with `PRIVATE_PATHS`, tried on a local copy first (every other file of every branch identical), then pushed; no version on any branch holds an art file now, and the 15 open pull requests came through whole. Every public commit since the first art file has a NEW id, so a clone made before 2026-12-23 14:45 UTC must be thrown away (CLAUDE.md, "Public copy").
Nothing further to do (the owner, the same day: "Good enough.").

### 2026-12-23 (CR-TRO-HD-MODELS) - Centurion and Hunchback in high detail, from the TRO drawings alone (REVIEW PENDING (higher-level model))
The owner, 2026-12-22: "Using only the TRO image, create a high polygon model of each mech ... until someone else would say 'That looks like a'"; judged by "blind judges". Art only, private.
- NEW `tools/lowpoly_hd_tro.py`, `reference_art/models_hd/` (Centurion 12,334 triangles, Hunchback 17,102), sheets, and `reference_art/blocks/TRO_BUILDS.md` (features, passes, verdicts, differences, what is invented).
- JUDGES: six of six named the right 'Mech. They could tell the project is BattleTech, so it was not fully blind. Two more matched each AI five-view sheet to the right model of three: "same design, a different version".
- `lowpoly_hd.py`: a joint names the joint it hangs from (`up`), so arms, hips, knees and ankles chain. `lowpoly_articulate.py`: sweeps every joint with a range, in parallel, and always tries the last angle.
- A BLIND SPOT CLOSED: the sweep excused parts that overlap at rest, so the Hunchback's cockpit stood in its ammunition drum unseen. CAUSE: "built into its neighbour" was assumed for any overlap. It now lists such pairs unless one is a socket piece.
CHECKED: `tests/test_lowpoly_ref.py`; no floating parts, lines of fire clear, every joint clear through its range. Atlas, Commando and Catapult swept the same before and after the chain change; the last-angle rule then found one old Atlas clip (backlog, Bugs).

### 2026-12-23 (CR-WATCH-CARDS-2) - A replay's unit cards have the pilot and the MP (REVIEW PENDING (higher-level model))
Found in a last look at CR-WATCH-CARDS: in a replay the cards read "Pilot ? / ?, Move 0/0", as the Status tab there always had. CAUSE: the battle's record never held them. Now its unit list has gunnery and piloting, and every step each unit's MP as it stood then (`mp`, `history.rs`); the page reads them for a replay and
for a past step of REC, where the MP shown was the present one (`tt_layer.js` `stateOf`). A replay recorded before today shows "?" for both. Battles unchanged. Check: `tests/check_web_watch.py`.

### 2026-12-23 (CR-MEKBAY-FORCES) - Old unit names in the search, and MekBay forces with every kind of unit (REVIEW PENDING (higher-level model))
The owner, 2026-12-23: "Still need a way to accept searches for the old names, and to interface with Mekbay force lists."
OLD NAMES: a search is held against each of a unit's names on its own (`nameHit`, `lab.js`), with or without the squad's size as the old names had it ("(Sqd5)"), and the row says "was ...". Before, the words were looked for in all the old names run together. The Library list and the "All" list use the same test.
MEKBAY names a stock unit only by an id. Our vehicle, infantry, battle armor and ProtoMech files carry the same ids, the left-out ones too, so the table (`mekbay_units.json`, `tools/make_mekbay_units.py`, `data/unit_twins.tsv`) now says for 4,746 of them which unit of ours it is and how many suits it had. Skills come along. A force with such units asks to switch Combined Arms on;
"no" brings the 'Mechs alone. The player's own `.blk` designs come too, in forces and in the account's unit list. Whatever cannot come is named with the reason (aerospace, buildings, equipment not built yet), and a platoon that plays as another is named too.
NEW: a pasted MekBay share link adds its force; one that holds its units needs no account, one to a saved force needs the player's MekBay id. Read from MekBay's source; tried against a stand-in, not the real server.
FIXED: 434 'Mechs of MekBay forces (every Dire Wolf, Nova, Mad Dog...) came back as "not in BattleROM's unit list". Cause: MekBay writes the Clan name inside the unit's name ("Daishi (Dire Wolf) A") and the Lab keeps it apart. The rest of the 'Mechs still not found have equipment the engine lacks (257), or are in MegaMek's data but newer than our pack (82, about half of them the "3025 CCE" set).
CHECKED: `check_web_custom.py` (every one of the old names finds its unit; a mixed force refused, then accepted; links; the table against the unit pack), `check_web_arms.py`. No engine code changed.

### 2026-12-23 (CR-COMBINED-ARMS) - "Combined Arms" on the Options tab, fewer infantry and battle armor units, squads of 1 to 6 suits (REVIEW PENDING (higher-level model))
The owner, 2026-12-23: "I'd add an option to the options tab, "Combined Arms" default off. I'm not opposed to people playing with it, but it is relativly untested so being able to quarantine it seems a good idea."; "go through the infantry and weed out units that are effectively duplicates of each other. Use the most generic descriptive name available. Battle Armor too. Duplicates based on the number of suits in the unit can be removed. IS designs default to 4, Clan to 5, Can be configured down to 1 and up to 6 via unit configuration."
THE OPTION is the engine's `VEHICLES` setting, now listed. It works at once, no reload: on, the other units are fetched and join the list; off, they leave it, and the page asks first when a team holds some. A saved run or an online game that uses them switches it on. The hidden `?vehicles=1` address is gone.
THE LISTS (`tools/unit_twins.py`, used by `tools/make_unit_pack.py`; it asks the engine what each file is, not its name):
| | Files before | Now | What counts as the same |
|---|---|---|---|
| Infantry | 2,038 | 968 | same movement, armor, training, gear, field guns, kind and reach of attack; men within 15% (gun crews 30%), damage within 25% or 1 point |
| Battle armor | 1,188 | 381 | same design whatever the squad's size, or the same in everything the engine reads |
Two infantry files whose name promises a field gun the file does not have are dropped. `data/unit_twins.tsv` lists every file left out and what stands for it; the page's search still finds a unit by the names it replaced. A platoon that stands for several has no realm, year or rank in its name ("Motorized Platoon (MG)"); where two would share a name, armor, anti-'Mech training, men and at last damage are added.
SUITS: a FORCES entry's `suits` (1 to 6), set in the Configure unit window; Battle Value, transport and the team's row follow. One-suit special designs (one person's own suit) start at 1.
CHECKED: 807 dropped battle armor files against the kept one set to their size: the engine makes the same unit of 806; the other is a Longinus C [PPC] file that differs in its own data. New tests: `suit_count.rs`, `check_web_arms.py`. 75 of 75 reference battles unchanged; `check_play.py`, `check_play_types.py`, the Lab server, keepers, slots, step state, every engine test of the suite and all 23 website checks passed; `check_web_arms.py`'s steps passed on the browser-only build too. Core certification: 27 rules to recheck on this branch (the website part's play page and the setup's new setting); none stamped, they were not read again.

### 2026-12-23 (CR-UNIT-TYPES-PAGE) - The website for vehicles, infantry, battle armor and ProtoMechs (REVIEW PENDING (higher-level model))
The owner, 2026-12-23: "Build the website part". Everything is hidden while `VEHICLES` is off (the default). To try it without turning it on for anyone: open the page once with `?vehicles=1` (that browser remembers; `?vehicles=0` ends it).
UNITS PAGE: type buttons over the unit list ('Mechs, Vehicles, Infantry, Battle Armor, ProtoMechs), "Moves as" and "Kind" for vehicles, each type's own second skill, a Configure window with who starts aboard whom (the engine says who fits), a record sheet, own `.blk` files. `lab_types.js`; the units come in their own file (`data/units.zip`), fetched only when on.
PLAY PAGE: pictures, armor boxes by location, crew and movement in each type's words, several units in one hex, weapon columns by turret and side (`play_types.js`).
A PERSON'S CHOICES (`types_choice.rs`): height or depth by the up / down arrows with the MP each costs, landing, a LAM's or QuadVee's form, driving erratically to shake off a swarm, letting passengers off and on; and a question card for leg and swarm attacks, brushing off, and clearing a jam. What the engine still picks for a person: backlog C6g.
FOUND BY PLAYING IT IN A BROWSER, with their causes: the type buttons were blank (the Options tab renames every element of the class they borrowed: they have their own now); "Starts aboard" never showed (the page asked the engine about one team, and a battle needs two); a person's unit with no way onto the map was asked to move for ever (now it waits); the record sheet hung off the screen (no size of its own);
the "Aimed shot" button offered a 'Mech's parts on every unit (a vehicle has its own, a ProtoMech none: TW p.185); heat sinks and the power plant switch showed on units that have neither; in a replay a platoon that got off still counted as aboard (a step names that state only while it holds: it is cleared before each step now, `check_step_state.py`).
CHECKED: 75 of 75 reference battles; `check_play.py`, the new `check_play_types.py` (a helicopter, a submarine, a carrier, forms, close attacks), the Lab server, keepers, every engine test of the suite; a mixed battle played on the page at PC and phone size, flat and 3D, and on the browser-only build. With it off, that build does not fetch the new units. All 22 website checks passed.
### 2026-12-23 (CR-WATCH-CARDS) - Watching a battle, the wings show both teams' unit cards (REVIEW PENDING (higher-level model))
The owner, 2026-12-23: "Spectating mode. Need a way to show expanded team unit sumaries in the wings or the inspector. (They're very blank naturally, may as well fill them up with expanded placards.)"; 2026-12-20: "a way to for the observer to keep track of 2 teams at once (And they can rotate through if there are additional teams.)"
WHY THEY WERE BLANK: the wings show "mine" or "selected", and a person who only watches has neither.
- A sixth tab, Team, first in the wings and the inspector, only while watching (a battle of bots, an online game watched, a replay: `noSeat`). Each wing holds one team's cards; the inspector both teams' side by side, and with nothing selected Inspect opens on it (the way to it upright, where the wings start shut).
- The cards are the expanded placard of the selected unit: `drawSelCard`'s lines are now `cardLines`, used by both. A tap or a long press on one is a tap or a long press on that unit's chip. With more than two teams, arrows by the team's name go round the ones the other wing does not show.
- A list too tall for its place closes its cards up in steps (`fitTeamCards`); the selected unit's card stays whole. Eight a side fit at 1920x950 whole, at 1366x650 as name and bars.
- Watching keeps its own choice of tabs (`p38w_watchL` / `R`). Before, a tab picked while watching changed the one shown in the Movement phase of a person's own games.
- REC's panel lies in the map area, not in the wings: the cards stay beside it and follow its sliders.
MEASURED (Chromium on GitHub, eight against eight with vehicles and infantry): 60 frames a second before and after, a redraw of the panels 1 ms before and after. A normal game: 25 states of the panels, wings, card and inspector, the same markup as before in all. New checks in `tests/check_web_watch.py`.

### 2026-12-23 (CR-REPORT-REOPENS) - The report opens again after a battle (REVIEW PENDING (higher-level model))
The owner, 2026-12-23: "Battle over. Report opens anyways. Show the report button closes it.  Then doesnt reopen it." CAUSE: the page's controls act when the finger lifts, and the browser sends the click after that. The rule of 2026-12-20 (a click outside an open
report closes it) saw a report the same press had just opened, and closed it. SAME CAUSE, also put right: the Menu's Report item; Go back in time after a battle came up without its panel; a press on the REC strip shut the panel, or shrank it from full height. FIX (`play_report.js`): a press closes the
report only if it began while the report was open and outside it; the buttons that open and close it, and the REC strip, are left to their own job. Pinned with real presses in `check_web_play.py`.

### 2026-12-23 (CR-COMMANDER-ELO) - The bots in the order of their Elo, and the tournament that says so (REVIEW PENDING (higher-level model))
The owner, 2026-12-23: "Then the bots in order of elo.  You'll probably have to run a small tournament with a variety of forces on a variety of maps to get that elo.  Save that tournament format as a benchmark for us."
THE LIST: Human, Hydra, Gladiator, Princess, Caspar, BTTT, Duke (`runs::BOTS`; a new team still starts as before). THE BENCHMARK: `python tools/commander_elo.py`, format v1: 15 match-ups on 15 maps (duels, two or three a side, lances of 3025 to Clan 'Mechs, eight a side; four of them uneven forces of equal Battle Value), every pair of bots, seats and home edges
swapped on the same seeds, 4,500 battles, about 30 minutes. Ratings by maximum likelihood, Princess fixed at 1500. RESULT: Hydra 1635, Gladiator 1521, Princess 1500, Caspar 1478, BTTT 1353, Duke 1336. Gladiator / Princess (80% sure) and BTTT / Duke (82%) are too close to separate. Table and what stood out: `INTEGRATION__BOTS.md`. No bot was changed; battles unchanged.

### 2026-12-23 (CR-COMMANDER-LIST) - The Team window says Commander, and Human is first
The owner, 2026-12-23: "instead of bot change it to commander.  Put human at the top, Then the bots in order of elo." Done: the word in the team box and in the Configure team window (its notes too), and Human at the top of both lists (`engine/lab/src/main.rs` `info`). On a phone held sideways the
labels' column is 30 px wider, so the longer word fits. The setup's own word stays `bot`, so saved games and run files open as before. `tests/check_web_ui.py` checks the word, the order and that nothing is cut off on three screen sizes. The bots' order follows from a tournament (next entry). Battles unchanged.

### 2026-12-23 (CR-BUILDINGS-NOTES-2) - No shots into one's own hex, buildings included
The owner, 2026-12-23: "Non infantry units can not shoot into their own hexes, and I'm not going to make an exception." So in the hybrid a 'Mech or tank has pods, and a 'Mech its stomp, against infantry anywhere in its own building. He confirmed the readings of rows 17, 33, 41, 46 and 48. Asked, no answer yet: infantry's damage to a civilian building, a platoon's hits on a building, blasts on infantry in a Hardened one. Documents only.

### 2026-12-23 (CR-BUILDINGS-NOTES) - The owner's notes on the building rules, worked into the plan
He wrote notes into the rules document, row by row. DECIDED: artillery hurts a building once; infantry inside is aimed at like any unit, at +2 and with TW's reduction; 'Mechs and tanks need point-blank weapons (or a stomp) against infantry on their own floor; weight classes add up on a roof; a WiGE passing over is a light unit; tanks do not charge a building but may drive in to bring it down;
a collapse hurts infantry by Core's amount and the fall, no multiples; plasma as against a unit without heat. In `INTEGRATION__BUILDINGS_PLAN.md` Sections 5 to 7. ONE CLASH asked: ordinary weapons at another floor of one's own building (Section 11). FOUND: a fire's effect on infantry is in TO:AR p.43, not in TW. The plan now says that the vehicles are on `main`. Documents only.

### 2026-12-23 (CR-BUILDINGS-ANSWERS-2) - Infantry can hurt a building; artillery is open
The owner, 2026-12-23: "Means that if the infantry can't do enough damage to hurt a building they're shit out of luck." So the hybrid holds infantry's damage against Core's Threshold like anyone's; the plan had read "Infantry can be SOL" as no damage at all. Tanks keep the weight class limit ("Same thing I'd do."). Artillery is his to look into: `INTEGRATION__BUILDINGS_PLAN.md` Section 11 has what
Core, Total Warfare and Tactical Operations say. NEW and open: infantry against civilian buildings, and whether a platoon rolls for its hits on a building. Documents only.

### 2026-12-23 (CR-BUILDINGS-CHECK) - The hybrid's rules read again beside both books
The owner, 2026-12-23: "Need the original total war rules summarized, next to the core rule that replaced that rule.  Mark anything you're uncertain on." Done as a document for him; what it found wrong or open is now in `INTEGRATION__BUILDINGS_PLAN.md`. Documents only.
CORRECTED: blasts do hurt infantry in a Hardened building; the tank's way in was given two ways (Sections 5 and 6); Core keeps motorized and mechanized infantry outside, TW does not; shots between floors count the target's floor too; jump platoons may jump onto a floor, not only battle armor; infantry does not bring a civilian building down by walking in;
Core destroys every platoon in a collapse; TW's collapse does one share more than its levels; a tank on a falling roof takes the fall only; one page number. NEW: Section 11, doubts and questions the hybrid does not settle.

### 2026-12-23 (CR-BUILDINGS-CONFORM) - Buildings fitted to the vehicle code
The owner, 2026-12-22: "Now that the vehicle session is much farther along, have the building work conform to it.  Also VTOLs should be in there by now, so you can look up those arrows."
ON `main`: documents only. The plan's floors now use what the vehicle code has (`los::Rides`, `hex_share.rs`, `Flight::plan`), Section 8 says what the Core option does with units that are no 'Mech, and the handoff's trap 10 names the joined branch. THE ARROWS: not built yet; a VTOL flies at one elevation the engine picks, and the vehicle work has no page code.
ON BRANCH `claude/buildings-on-vehicles` (waits for the vehicles): `main` joined to the vehicle branch, 18 clashing files settled with the vehicle code's shape leading. Only 'Mechs go into buildings; tanks, infantry and ProtoMechs go round, VTOLs and WiGEs over, jumpers onto roofs that hold.
CHECKED on that branch:
| What | Result |
|---|---|
| Battles of 'Mechs in cities, the option on, against `main` | 80 battles, every log line the same |
| Reference battles | all the same |
| Mixed battles without buildings, against the vehicle branch | 220 battles: 215 the same, 5 differ, each from a vehicle's charge now rolling for its sideslips on the way |
| Mixed battles in cities, both options on | 760 battles, six bots, 11 maps: no crash, nobody but a 'Mech (and who rides on it) inside a building |
| `tools/vehicle_log_audit.py` on 360 of them | 7 kinds of complaint, 19 lines, about ProtoMechs, Anti-Missile Systems and the checker's own reading; as many kinds with buildings off (11) |
| Engine tests | `core_buildings` 29 of 29 (4 new: tank and ProtoMech, jumpers, a pushed tank, a VTOL). Failing: `cl1_setup` and `stage6_attach` (the vehicle branch's new `omni` key), `stage1` and `mech_roundtrip` (as on `main`) |
Again after taking in diving submarines and flying and swimming infantry (`bccbc767`): 300 more mixed city battles without a crash, 40 'Mech battles the same as `main`.
The hover, wheeled, VTOL, WiGE and foot units in those battles are made up from the repo's own unit files; MegaMek's library was not used.

### 2026-12-22 (CR-UNIT-TYPES) - Vehicles of every motive type fight, behind the `VEHICLES` switch (off) (REVIEW PENDING (higher-level model))
The owner, 2026-12-22: "Given the switch to turn off everything. Build out functional Tracked tanks. Run a game with them, and insure that all the logs match the expectations"; then the other types, "test each the same way as the Tracked tanks were tested".
With the switch off (the default) a unit file of any other type is refused, and nothing on the page shows it. A battle of 'Mechs only is unchanged: 72 of 72 reference battles match.
HOW EACH TYPE WAS JUDGED: (1) every unit file read and compared with MegaMek's own answers (movement, armor, structure, gear, Battle Value: `tools/compare_units_megamek.py`); (2) random battles over all six bots; (3) `tools/vehicle_log_audit.py`
reads each log line by line against tables typed separately from the rulebook pages (it shares no code with the engine), and says what breaks a rule.
| Type | Files compared | Battle Value equal | Battles read | Complaints at the end |
|---|---|---|---|---|
| Tracked | 547 | 545 | 1,000 | none |
| Wheeled | 294 | 293 | 240 | none |
| Hover | 317 | 316 | 163 | none |
| Jump jets on vehicles | with their type | all | 60 (381 jumps) | none |
| VTOL (30 tons or less) | 139 | 138 (Donar, Close Support: 571 against 582) | 160 | none |
| WiGE | 32 | 32 | 60 | none |
| Ships: naval, hydrofoil, submarine | 24 | 24 | 60, on a made-up sea map | none |
VTOL, expected and seen (pages TW unless said):
| Expected | Page | Seen in the logs |
|---|---|---|
| Hit table with the rotor; rotor damage a tenth, rounded up; 1 Cruising MP lost a rotor hit, at the end of the phase | 196-197 | 1,975 locations, 577 rotor hits, 252 losses |
| Four columns of critical hits; no motive hits | 197-198 | 294 results |
| Flies above its hex and the treetops; 1 MP a level | 54 | 3,134 turns in the air |
| +1 to hit it in the air; nothing for woods or smoke in its hex | 117, 196 | 2,382 shots |
| Sideslips after a turn at Flank; +3 with a jet booster (Flank is then twice Cruise) | 67-68, TO:AUE 162 | 97 sideslips |
| Engine Damage or no MP in the air: a Driving roll at +4 over clear, paved, rough or a building, else destroyed | 197 | 28 landings |
WiGE (TW pp.55-56, 199): takes off for 5 MP and flies 1 level above whatever it is over; fewer than five hexes in a turn and it lands (226 landings, 142 take-offs seen), a crash where it cannot; no MP left in the air, or a dead engine and a failed roll, crashes it (45 crashes).
Ships (TW pp.56, 138, 198): water of Depth 1 or more only, Flank allowed; a hit on the hull is a breach on the lowest roll (1,121 checks); torpedoes run through water and roll again when they would hit a turret (81 seen).
Submarines under water (`dive.rs`; tests `engine/core/tests/submarines.rs`), 60 battles on the sea and lake maps, no complaints:
| Expected | Page | Seen in the logs |
|---|---|---|
| 1 MP a level down or up, 1 MP a hex whatever its depth; it moves and turns only off the bottom | 56 | 54 changes of depth, 385 moves under water in one set of 36 |
| More levels in a turn than its Cruising MP: a roll on the motive table | 56 | tested |
| Ships, boats and what stands under water see each other through the surface; nobody else does (the owner's exception b) | 102, 108 | 350 shots |
| Torpedoes keep their ranges, energy weapons have the table's, nothing else fires | 109, 138 | the same shots |
| Under water every location is checked for a breach, 2 to 4; a ship on the surface breaches on 2, or on 2 to 4 when it is hit from under water | 198 | 1,243 checks |
Found on the way: a VTOL's or WiGE's take-off (and a dive) was not paid for by the BTTT bot or by a route a person draws; both now start their walk with it on the bill (`UnitWalk::off`).
CHOSEN, for the owner to look at: a bot's boat goes one level down when it carries something that works there, has 12 hexes of room and an enemy is in the water, else it stays up (`dive::stub_depth`).
Sharing a hex (TW pp.57-59, 103, 147, 151): two units a side and four in all at each elevation, at most one 'Mech; entering an enemy's hex ends the move; no weapon attack inside one's own hex except by infantry; a 'Mech may kick what stands at its feet, on a random side;
who has to make way is of the same class first. Seen in 96 battles made for it and in all those below (580 shared hexes in one set of 154). `hex_share.rs`. A bot does not end beside an enemy unless it wants to (`BOTS_ENTER_ENEMY_HEXES`, off).
Conventional infantry and battle armor (`mechsim/infantry.json`, `infantry.rs`, `infantry_fire.rs`, `anti_mech.rs`, `pods.rs`):
| | Unit files that can fight | Equal to MegaMek's reading | Battles read | Complaints at the end |
|---|---|---|---|---|
| Platoons | 2,035 of 2,038 | all but explained differences | 24, and with the others below | none |
| Battle armor | 1,182 of 1,188 | all but explained differences | 24, and with the others below | none |
| Both, with vehicles and 'Mechs | | | 154, then 320 with leg and swarm attacks | none |
| Expected | Page | Seen in the logs |
|---|---|---|
| No facing, no attacker movement modifier; ground costs of their own; jump or walk, never into water | 52, 213-214 | 27,200 moves |
| A platoon's volley: cluster roll for the men, damage in twos; range by the weapon, down to its own hex | 215 | 8,000 declarations |
| Battle armor: one attack a weapon, a cluster roll for the suits, each hitting another trooper | 218-219 | 10,100 suits struck |
| Losses of a platoon by the kind of weapon: tenth, fifth, burst-fire dice; doubled in the open; mechanized, armor kits | 216-217, TO:AUE 129 | 516 worked out |
| +1 to hit battle armor, not for other infantry; a kick is 3 harder; no charge, push or prone | 144, 148, 219 | 8,300 shots, 400 blows |
| Heavy weapons: move or fire; one-shot missiles; infernos three men a missile, or a suit for every third | 142, 213, 218 | yes |
| Leg attack: 4 damage and a critical roll; swarm: holds, then damage every turn without a roll, on its own location table | 220-223 | 169 leg attacks (116 hit), 395 swarms (196 held), 795 turns of damage |
| Hits on a swarmed unit strike the infantry on 5 or 6 | 222-223 | 515 |
| Getting rid of them: arms, a jump, a fall, erratic driving; those thrown off do nothing more that turn | 221-222 | 41 sweeps (14 worked), 26 jumps (5), 46 drives (11) |
| A-Pods and B-Pods as the owner ruled | 130, plan 6k | 207 pod lines in 36 battles made for them |
Infantry that flies or swims, and beast riders (`craft.rs`; tests `engine/core/tests/flying_swimming_infantry.rs`): battle armor with VTOL MP or UMUs, microlites and micro-copters, SCUBA and submarine platoons, eleven kinds of beast. 122 more files read, their
Battle Values equal to MegaMek's; 96 battles (48 on land, 48 on the sea and lake maps), no complaints at the end:
| Expected | Page | Seen in the logs |
|---|---|---|
| Flyers: 1 MP a hex over anything, +1 to hit (battle armor +1 more), nothing covers them | 54, 117, 219 | 2,487 moves in the air |
| Swimmers: 1 MP a hex and a level in the water, on foot on land, ashore and in only at the surface | 56, TO:AUE 153 | 840 moves in the water, 74 times in or out, 27 changes of depth |
| Under water: torpedoes and energy weapons by their table; a platoon's weapons reach half as far | 109, TO:AUE 153 | 108 declarations |
| Beasts: their own MP, size (1 or 2 easier to hit), hide (losses / 2 or / 4) and bite in the platoon's own hex | TO:AUE 106-108 | in the losses worked out and the volleys at range 0 |
Disposable weapons and implants (tests `engine/core/tests/platoon_extras.rs`): 39 more files, every Battle Value equal to MegaMek's; 60 battles, no complaints at the end:
| Expected | Page | Seen in the logs |
|---|---|---|
| Disposable weapons: one shot a trooper a battle, three times the damage, in place of the platoon's other attack | TO:AUE 116 | 39 volleys |
| Pain shunts: half the losses to flamers and plasma; no withdrawing over losses | IO 77 | 18 |
| Dermal armor: +1 to what divides its losses; no weapon too heavy to carry. Triple-strength myomer: +0.14 a trooper in its own hex. Laser sights or multi-modal eyes: 1 easier to hit with | IO 78-81 | in the losses and rolls |
FOUND BY THE CHECKER: a platoon with disposable weapons first fired them together with its rifles, because the rule "one kind of attack a turn" was only asked of platoons with field guns; it is now one question for both (`infantry::one_of_two`). Gladiator also charged infantry for falls, which only 'Mechs take.
STILL REFUSED: three platoons (gas effusers, prosthetic limbs, the light minesweeper) and six battle armor files with tube artillery.
CHOSEN, for the owner to look at: a flyer never lands; a swimmer goes into the water beside it when an enemy is in there, and comes ashore when none is.
Carriers (`carriers.rs`), 206 battles (138 with troop carriers, 68 with OmniMechs), no complaints at the end:
| Expected | Page | Seen in the logs |
|---|---|---|
| Troop space by the ton: 3 to 28 for a platoon, 1 a suit; mechanized platoons only above 100 tons | 38, 40, 223 | 395 boardings |
| One unit off a turn, at the end of the carrier's move; it does nothing more and counts as not having moved; jumpers may leave a flying VTOL | 224-225 | 315 dismounts |
| Battle armor on Omnis, or anywhere with magnetic clamps for 1 MP: places by trooper number, no weapon fired from behind one | 226-227 | 160 volleys |
| A hit where someone rides: 1D6 for each trooper, 5 or 6 strikes that one first; a fall knocks them off, 2D6 | 222, 227-228 | 115 hits, 15 falls |
| The carrier dies: 1 to 4 survives, 1 to 3 out of a VTOL or WiGE that crashed, 1 to 2 off its outside; lost with it in the air | 223-224, 228 | 53 |
| A Cargo/Infantry critical hit gives the whole blow to a unit inside | 194 | 9 blows inside, slides included |
BATTLE ARMOR WEAPONS WITH RULES OF THEIR OWN (`infantry.rs` `Special`, `Tool`; `advanced_weapons.rs`): 262 squads more. Battle Values: 14 of 1,159 differ from MegaMek's, by 14 points at most. 126 battles, no complaints at the end; cargo tests (`suit_weapons.rs`).
| Expected | Page | Seen in the logs |
|---|---|---|
| Advanced SRM +1, MRM -1 on the cluster roll; MRM +1 to hit | TW 303-304, Core 186 | 80 hits |
| LB-X: four hits of 1 a suit, by the cluster roll; 4 in a swarm | TO:AUE 98 | 98 hits |
| Taser: a suit a turn, once each; 12 (11 for others) shuts a unit down for 3 turns, it may wake on 7 (8); else +1 for 3 turns; feedback after every hit | TO:AUE 157-158 | 43 effects, 41 feedbacks |
| Light TAG as any TAG; a compact Narc a suit, no jumping and no leg or swarm attack while a pod is left; nothing to infantry | TW 139, 229, Core 200 | 82, 48 |
| Weapon packs: no jumping, 3 MP less for medium and 2 for heavier suits, until dropped in the End Phase | TO:AUE 98-99 | 5 dropped |
| Man-portable plasma rifle: 2 a suit; infantry 2 + 1D6 a suit | TW 303, MegaMek | yes |
QUADVEES (13 files; `convert.rs`; cargo tests `quadvees.rs`, 9; checker `tools/quadvee_log_audit.py`): every Battle Value equal to MegaMek's. 156 battles (96 among themselves and 'Mechs, 60 mixed with tanks, flyers, infantry and ProtoMechs), no complaints at the end.
| Expected | Page | Seen in the logs |
|---|---|---|
| A change of form at the start of the move: 2 MP, 1 more for each critical hit to its legs' gear, out of the MP of the form it began in; once a turn; +3 to its own attacks that turn | IO 133 | over 100 changes |
| On its tracks or wheels: Cruise and Flank, wheels 1 MP more, no jumping, a quarter less for a lost track, nothing off for an actuator; the ground of a tank, but it wades | IO 133, TW 143 | about 2,000 moves in each form |
| No roll against falling, one level tall, no partial cover, submerged at Depth 1; it may only charge; infantry swarms it at -2 | IO 133-134 | in the same battles |
| The torso turns all the way round, 2 hexsides with a damaged gyro, 1 without one | IO 133 | over 900 turns |
| Pilot and gunner: hits of their own, each does the other's work at +2, three primary targets while both are awake, a seat of their own in the head | IO 133-134 | over 400 checks |
Read from MegaMek where the book is silent: no change while prone or submerged, no MASC or supercharger on tracks, +3 to Driving rolls with a track lost. NOT BUILT: riders thrown off by a change of form.
CHOSEN, for the owner to look at: a bot rolls while that is faster or its gyro is hit, and stands up near an enemy when it loses nothing by it (`convert::stub_form`).
FOUND BY READING THESE LOGS: a 'Mech whose whole crew is unconscious still declared its weapon attacks (Core p.117 forbids it). Cause: `attack_resolution::prepare_declaration` asked only about a shutdown. Right now in every battle with one of the new unit
types; a battle of plain 'Mechs is as it was, because putting it right changes 20 of the 72 reference battles: the owner's call (backlog, Bugs).
LARGE VEHICLES (over the weight limit of their motive type: 48 files; `vehicle_tables.rs`, `unit_kind.rs` `six_sided`, `large_support`; cargo tests `large_vehicles.rs`, 9): 130 battles, no complaints at the end. 72 of 72 'Mech reference battles unchanged.
| Expected | Page | Seen in the logs |
|---|---|---|
| Six armor sides, a hit table of their own; without a turret 10 to 12 strike the side attacked; +2 motive from any flank | TW 206, 193 | 4,400 locations, 940 motive rolls |
| Two levels tall; 1 easier to hit, 2 easier for a blow (support vehicles only) | TW 99, 110, TO:AR 77 | 530 shots |
| A large support vehicle fills its hex: one friendly and two enemy infantry units at most beside it | TW 57 | yes |
| Infantry gets on and off it in the hexes beside it, at its level | TW 207, 224 | 24 battles |
| A superheavy combat vehicle stacks as any tank and carries two battle armor units on its outside | TO:AUE 190 | yes |
Battle Values equal MegaMek's but for 6 (3 files give no barrier rating; the Destrier's turret and front guns, by TM; two by 2 and 16 points). Found on the way and fixed for every vehicle: Hydra's aimed shots priced a vehicle's sides on the 'Mech table, so it never aimed well.
TRAILERS (22 files that carry the mark; `tow.rs`; cargo tests `trailers.rs`, 8): 72 battles, no complaints at the end. A trailer stays a unit of its own that moves, waits and fires within its tractor's turn.
| Expected | Page | Seen in the logs |
|---|---|---|
| Pulled up to the tractor's own weight; to a quarter of it 3 MP or half less, whichever is less; more: half | TW 205 | 2,400 moves of trailers |
| The first small one shares its tractor's hex, two to a hex behind, a large one alone; they follow the hexes the tractor took | TW 57, 205 | yes |
| No shot over a hitch; from the front only the first in a hex can be hit, from behind only the last | TW 205, TM 98 | yes |
| A wreck lets go of what is behind it: immobile targets | TW 205 | 49 left behind |
Infantry weapons on small support vehicles (18 files: hoverbikes, buggies): one gun fires as one trooper does, with that trooper's ranges and its damage rounded (MegaMek's InfantryWeaponHandler; TW p.215). 36 battles, no complaints.
A 'Mech's taser now uses the right column on vehicles and ProtoMechs, stops one suit of battle armor, and kills one man of a platoon (TO:AUE pp.157-158).
FIELD GUNS AND FIELD ARTILLERY (TO:AUE pp.122-123; `infantry.rs` `Piece`, `infantry_fire.rs`): 688 platoons tow autocannons, Gauss rifles, rifles, an artillery piece or an Arrow IV; Battle Values equal MegaMek's. 90 battles, 913 shots of field guns, no complaints at the end; 5 tests on fixed numbers
(`field_guns.rs`).
| Expected | Page | Seen in the logs |
|---|---|---|
| A gun needs a man for every ton (2 at least); the last guns of the list fall silent first, for good | TO:AUE 123 | 200 guns lost |
| Fires only where its platoon stood all turn, never into its own hex; by the weapon's own ranges and damage; no jam, no misfeed | TO:AUE 123 | 913 shots |
| Field guns or the men's own weapons, not both in a turn; the bots take the half worth more | TO:AUE 123 | 66 times |
| An artillery piece: 1 MP, and a facing to turn for it | TO:AUE 123 | 32 turns of a piece |
| No leg or swarm attack while a gun is served; no extra +1 for a second target | TO:AUE 123 | tests only |
Every bot's platoon stays put while a gun can fire at somebody from where it stands (`stands_to_fire`), or turns its artillery piece.
LAND-AIR 'MECHS (21 files, 19 Standard and 2 Bimodal; `airmech.rs`; cargo tests `lams.rs`, 14; checker `tools/lam_log_audit.py`): 'Mech and AirMech modes, no Fighter mode (it needs aerospace). Every Battle Value equal to MegaMek's
(a LAM's bomb bays count as explosive there). 216 battles over six bots (168 LAMs with 'Mechs and each other, 48 mixed with every other type), no crashes and no complaints at the end.
| Expected | Page | Seen in the logs (the last three sets, 132 battles) |
|---|---|---|
| A change is announced at the start of a move and done at its end: half the MP, +3 on its own fire; none with a damaged gyro or arm, in water, or for a Bimodal LAM | IO 106-107 | 266 changes, 4,261 volleys |
| AirMech: a third of its Walking MP on its legs; three Cruising MP for each Jumping MP on its jets; no jumps | IO 108 | 325 moves on its legs, 743 flights |
| Take-off 5 MP; fewer than five hexes and it lands, or hovers for 5 MP more; it lands before it is a 'Mech again | IO 108 | 24 take-offs, 218 landings, 44 hovers |
| Aerospace piloting in the air, 'Mech piloting on the ground; 1 harder for each pilot hit; gyro and avionics count, legs do not | IO 106, 110 | tests, and every roll read |
| Turn Modes always: a turn after too few straight hexes is a roll, and the Failed Maneuver Table when it fails | TO:AR 23-24, IO 108 | 82 rolls, 51 failures |
| It fires at +3 Cruising and +4 at Flank; +1 to hit it in any turn it spent AirMech MP; no torso turn, no partial cover, one level tall | IO 112 | 429 shots at one |
| Heat a third of its MP; 3 more points of cooling | IO 113 | every flight |
| Any failed roll in the air is a crash, and a slide | IO 113-114 | 11 crashes |
Kept simple, on the backlog: it flies one elevation above the ground only; no ram, no blows in a turn it flew, no bombs, no MP gained by diving. The bots fly while the enemy is more than 12 hexes off and stand on their legs within 7
(`airmech::stub_form`); a person has no control for it yet. A setup may start one in the air (`airmech_mode`) and give the second skill set (`crew2`).
FAULTS found while testing, fixed. (1) CAUSE: a unit's route was looked up AFTER it had taken off, when the search no longer counts the climb, so the route was not found and nothing on the way was rolled for (WiGEs, VTOLs and submarines too, when the
first leg held a roll). It is found first now (`route_from_the_ground`). (2) CAUSE: an Omni 'Mech carried one more mark into its saved state (`omni`, for the riders), also in battles of 'Mechs alone; it is kept only where infantry plays. Two standing
tests (`cl1_setup`, `stage6_attach`) had caught it and had not been run on this branch. (3) Four older cargo tests no longer built after this branch's changes (`to_munitions`, `stage1`, `stage2_pathfinder`, `step_walk`): brought up to date, no expectation changed.
All cargo tests now run: 414 pass; `mech_roundtrip`, two of `stage1` and a doc comment of `memtag.rs` fail, as they do on `main` (old Python answers; none is on the check list). The new types' tests are on the check list (`tests/run_checks.py`).
PROTOMECHS (`proto.rs`): 81 of 86 unit files load (3 gliders and 2 with electric discharge armor are refused by name); movement, armor, structure and Battle Value equal MegaMek's on all 81. 187 battles read by `tools/proto_log_audit.py`, which keeps a record sheet of its own for
every ProtoMech and follows each line on it: no complaints at the end. The rare events are `engine/core/tests/protomechs.rs` (11 tests on fixed dice).
| Expected | Page | Seen in the logs |
|---|---|---|
| Hit table with near misses on 3 and 11; a second table without them for blasts, falls and collisions; an absent main gun is the torso | 185 | 9,488 locations, 1,038 near misses |
| Everything transfers to the torso; the torso's loss is the end of it, the head's or the legs' is not | 185-186 | 4,683 transfers |
| Critical hits cross off boxes: head +1 / +2, arm +1 / gone, legs -1 / half / none, torso jump -1 / half and a die for a torso weapon | 186, IO 100 | 1,405 rolls, 3,227 boxes |
| One point on the pilot for each attack that crosses a shaded box | 185 | 1,411 points |
| A Point of five moves, fires and withdraws as one unit (setting `PROTOS_PER_ACTIVATION`) | 184, 258 | 4,908 Points in turn |
| Arm weapons or the main gun, not both in a turn | 184 | no volley with both |
| Frenzy: its only blow, base 4, in its own hex, 1 to 3 points (more with the quad melee system) | 187, IO 100 | 238 |
| Myomer Booster: Running is twice Walking; a roll when it is used, a 2 hurts the pilot | 187 | 246 rolls |
| Without legs it may still turn one hexside while an arm is left | 186 | 68 turns |
| Not charged, swarmed or leg-attacked; no aimed shots at it; no Piloting Skill Rolls | 59, 185, 187, 220 | none seen |
| Infernos: a location for every three missiles of the phase | 142 | tests only |
FAULTS the ProtoMech logs showed, fixed. (1) CAUSE: Points were formed before the units had their sides, so one Point could mix both teams and others broke in two. (2) A legless ProtoMech took its turn before its Point: units that cannot move go first, and it still may turn.
(3) A frenzy killed mechanized infantry four times too fast: it counts as infantry fire (TW p.187). (4) Battle armor with magnetic clamps could ride on a ProtoMech. (5) A bin's own number of shots was lost, on vehicles too (`ammo::attach_ammo` reads it from the name).
Bots: whoever fits starts aboard (setting `LOAD_CARRIERS`), and gets off when it could fire after one move of its own. Artillery passes passengers by; so do the bots' targets.
FAULTS the logs showed, fixed: a swarm's own damage could strike the swarm; a unit whose hex an enemy had entered was not allowed to stay in it; battle armor's Heavy Flamer rolled a 'Mech's dice (TO:AUE p.124: 4D6).
FOUND ON THE WAY, on `main` too: two units in water with the line between them along the map's edge crashed the game (`water::water_line` asked for hexes beside the map); fixed.
RULE-BY-RULE REVIEW AGAINST TOTAL WARFARE (2026-12-23): `INTEGRATION__TW_REVIEW.md` lists every rule for these unit types, its page, its status and its code. Ten faults found and put right (its first table), most with one cause: a rule written for 'Mechs
against 'Mechs was reused, and what Total Warfare adds for the new types was not asked there. Tests: `engine/core/tests/tw_review.rs` (9). 'Mech reference battles unchanged, 72 of 72. 264 battles read, no complaints at the end.
| Expected | Page | Seen |
|---|---|---|
| A 'Mech never charges a vehicle; a vehicle charges both | TW 148 | tests; 67 lines of charges in the logs |
| Among infantry in its hex a prone 'Mech thrashes: a third of its tons, no miss, then a Piloting roll or 5 falling damage at 50 tons | TW 151 | 5 in battles, 3 of them failing the roll |
| One punch at a vehicle in its hex, 2 harder; TAG not at infantry; iNarc pods come off a resting vehicle; nothing falls on infantry; a swarm with UMUs lives under water; a WiGE lands on shallows | TW 151, 142, 139, 152, 222, 55 | tests only: none came up in the battles |
SAVES AND THE SWITCH (the groundwork's G6 and G7; `engine/core/tests/vehicles_switch.rs`, 3 tests): with `VEHICLES` off each of 12 units of the new types is refused by name; a list of types lets in those alone; after six turns with every type on the board, over three bots,
each unit is written and read back without a loss. FAULT found with `btsim --bridge-parity` over the new types' battles: a bot that decides from snapshots saw an old value of who rides on a unit and of a QuadVee's or LAM's form. CAUSE: `ridden` and `shift` were
missing from `bridge.rs` `UNIT_FIELDS`; added. 105 battles give the same decisions both ways; one that differs is an older gap of the bridge (a mine on the way; backlog, Bugs).
JOINED WITH THE BUILDINGS OPTION (2026-12-23): `claude/buildings-on-vehicles` and `main` are merged in. A QuadVee on its tracks and an AirMech in the air stay out of buildings too (`buildings::goes_in`). 75 of 75 reference battles match; 72 battles of mixed units with `CORE_BUILDINGS` on:
no crashes, 4 moves ending inside a building, all by 'Mechs. The two doubts that branch noted are gone: the lost take-off route is fixed (above), and a 'Mech no longer charges a tank at all.
SPEED (gladiator, processor time, before and after all of this work, alternating runs): 12 a side 1.58 and 1.62 s, 24 a side 5.20 and 5.20 s; peak memory 87 and 88 MB, 120 and 126 MB.
CERTIFIED RULES (`rules_cert.py --mine` before the merge): 414 Core rules rest on code this work touched. None was stamped: the reference battles play the same, but the rules were not each read again, so they are left due for the next audit.
Rules calls: skidding on pavement is LEFT OUT ("leave out skidding on roads. Side slips for hovercraft, wige's and vtols is ok."): setting `SKIDDING`, off, hidden from the page. What is not built and the open questions: backlog C6a and C6b.
Files: `unit_kind.rs` (the questions), `blk_parser.rs`, `vehicle_tables.rs`, `vehicle_crits.rs`, `vehicle_fire.rs`, `vehicle_move.rs`, `flight.rs`.
### 2026-12-22 (CR-BUILDINGS-ANSWERS) - The hybrid follows the owner's four answers
His answers, quoted in `INTEGRATION__BUILDINGS_PLAN.md` Section 7: the class by strength (as built); "Use Core rules damage.  Infantry can be SOL."; the weight class limit on entry (built for 'Mechs, now the design for tanks too); "Add floors, use the VTOL up down arrows". The ledger is out of the design; new: how much less infantry inside takes (5a), who may force a way in (5b), floors and one control
shared with VTOLs and submarines (5c). `INTEGRATION__UNIT_TYPES_PLAN.md` Section 8 and the handoff's traps 10 and 11 say the same to the vehicle work. CORRECTED in the handoff: a vehicle's building limit is -1, not 0, which would have let it into civilian buildings. Documents only; no switch or default changed.

### 2026-12-22 (CR-CHARGE-RUN) - A charge is run hex by hex, and a mover knows who was pushed where (REVIEW PENDING (higher-level model))
Found by scanning 330 city battles for two 'Mechs in one place and for moves whose route the game could not find. All three were there before buildings.
- A CHARGE MADE NO ROLLS ON THE WAY: rubble, water, mines and fires in its path did nothing, and it could end inside a building it never forced ("path to ... not found - moved there without terrain PSRs"). CAUSE: a charge counts the target's hex (Core pp.78, 243), so its hexes and MP are one step more than the run to where the 'Mech stops, and the search looked for a route as long as the whole charge. `ranged_combat.rs` `walked_part` takes the last step off first. A charger that falls on the way no longer reaches its target.
- TWO 'MECHS IN ONE HEX: a 'Mech that fell on a friend, pushed it out and stood up could finish its move in the very hex the friend had been pushed into. CAUSE: where the others stand was read once, when the move began. `orchestrator.rs` `set_move_context` reads it again before every choice on the way.
- A CHARGE CHOSEN AFTER A MINE OR A FALL was walked but never declared, so the 'Mech stood next to its target and did nothing. `declare_with_move` now serves every end of a move.
CHECKED: every reference battle is the same (none holds one of these cases). The same 330 battles: none left of either. Tests: `charge_targets.rs` `a_charge_is_run_hex_by_hex`, `mine_replan.rs` `a_mover_is_told_where_a_pushed_friend_went` (fails without the fix).
CERTIFICATION: the rules listed for this branch were renewed (charges and stacking now do what their entries say).
FOR REVIEW: the pictures of the building check (2D, 3D, phone and desktop) are kept a week with each public run ("shots"); nobody has looked at them yet, only the check's own measurements.

### 2026-12-22 (CR-CORE-BUILDINGS) - Buildings by the Core rules, as an option that is off (REVIEW PENDING (higher-level model))
The owner, 2026-12-22: "Go ahead and code the core rules only buildings.  Option is default off." The design, the Core / TW matchup, the hybrid for the other unit types and the open questions: `INTEGRATION__BUILDINGS_PLAN.md` (new).
- THE OPTION `CORE_BUILDINGS` (Options tab, folder Buildings, off): 'Mechs force their way into buildings or enter them with care, buildings are damaged, checked and fall, by Core pp.130-137, 239 and 241. NEW FILE `engine/core/src/buildings.rs` holds the rules; what is read from the map is set up once, before the battle.
- `BUILDING_CLASSES`: a map gives a Total Warfare type and Construction Factor; "strength" (default) picks the Core class whose roof holds as much, "name" the class of the same name.
- INSIDE A BUILDING IS A PLACE OF ITS OWN ("0810i"), because Core counts the roof and the inside as two hexes for stacking. `Board::interiors` is false on every other battle, and then nothing here runs.
- THE PAGE: an Entry button beside Commit (Force, Smash = fail on purpose, Careful), INSIDE on the unit, the building's class, Threshold and Destroy Check number in the Hex tab, a glass building round a 'Mech inside in 3D, and buildings leaving the map as they fall (and coming back when an earlier step is looked at).
- The six bots go in and out, price a roof that may not hold, and shoot at 'Mechs inside. None aims at a building to bring it down.
- The greyed-out line "Passive buildings" in Options is gone: it named the only choice there was, and now there are two.
- EVENTS: `BUILDING_FORCED`, `BUILDING_CHECK`, `BUILDING_DOWN`; `EVENT_VERSION` 3. Every saved event file was given the new number and is otherwise byte for byte the same; three new reference battles, `ev_core_buildings_a` / `_b` / `_c`.
- ONE FIX THAT ALSO HOLDS WITH THE OPTION OFF: a 'Mech stopped by a mine in a hex another 'Mech stands in, one it was only passing through, stayed there with it. CAUSE: the walk was cut short after the check that keeps two 'Mechs apart. It now pushes the other out, as a fall there does (`domino::stopped_in_occupied`).
CHECKED: every reference log is unchanged with the option off. About 350 battles of all six bots on 11 building maps with it on, no crash; 60 with every kept value checked against a fresh one, no difference. Battle logs read against what was expected (forced entry numbers, +2 inside, weak roofs, falls with the roof, civilian buildings).
COST with the option off, in instructions against `main`: 1 to 2 % (four short battles: Gladiator 2v2 and 4v4, CASPAR 4v4, Hydra 2v2), from the marks a hex now carries through line of sight and the step costs.
Tests: `engine/core/tests/core_buildings.rs` (25), `tests/check_web_buildings.py`. CERTIFICATION: the Urban Combat rules built here got new entries; the other rules listed for this branch were renewed, since with the option off they do the same; those already due were left due.

### 2026-12-22 (CR-UNIT-TYPES-HANDOFF) - The handoff for building vehicles
The owner, 2026-12-22: "Time to start on vehicles", "write a detailed report that a Claude Code session can use to start building the additional units into the program." New file `INTEGRATION__UNIT_TYPES_HANDOFF.md`: how each step is judged (his words: pass the checks,
"review the log", "make sure the results match the expectations"), where the engine crashes or quietly answers wrong for a vehicle, a way to store a vehicle's equipment that most of the engine already understands, the `.blk` format, the rules that were open, how each bot
measures toughness and a step that measures tanks against it, traps, and what comes after. Also corrected in the spec and the plan: 552 files in scope, not 562; a 'Mech may not charge a vehicle (TW p.148); the four gaps answered; `TAB_COLS`. Later the same day the owner lifted the wait for the release ("we're not protecting the release any more.  Much."): finished steps merge as they pass. Documents only.

### 2026-12-22 (CR-STANDARD-TRICKS) - Four standard speed tricks tried: two kept, one kept for long desktop sets, one dropped (REVIEW PENDING (higher-level model))
The owner, 2026-12-22, of four tricks other programs use: "1 2 3 and 4."
(1) KEPT, website: its own memory manager. The one a WebAssembly build gets by default is small, not fast, and the engine asks for memory constantly. `small_blocks.rs` keeps a list of free pieces for each size up to 1,024 bytes (`engine/wasm/src/lib.rs` turns it on; one thread per worker, so no locks). Website engine about 10 % faster. The desktop's is already good and stays.
(2) DROPPED: `wasm-opt`, a finishing pass over the website file. No faster (0.873 and 0.886 of the old time against 0.879 without it), about 4 % smaller to download (2.63 to 2.52 MB): not worth another tool in every build.
(3) KEPT, desktop only: `tools/build_fast.py` lets the compiler watch practice battles and build again for what it saw. About 7 % faster on average (Gladiator, Princess, Duke, BTTT 9 to 14 %; Hydra 3 % slower), same battles. Not on the website: no recorder of practice battles works in its build with today's Rust, and the desktop's recording did not help there.
(4) KEPT, everywhere: numbers for words. CAUSE of the cost: tables that remember scored positions were looked up by text (hex, facing, mode, side), and a weapon's kind was read out of its name for every shot priced.
- `state_key.rs`: a state or a priced shot is two numbers (`Opt::key4` / `key5`, `move_eval::fire_key`). Used by Gladiator, Legate, Hydra, Princess, CASPAR and Duke.
- `weapon_rules::canon` and `Equipment::facts`: what a name says, read once per item. `arcs::any_turret`: whether a unit has any turret, once per unit.
- `minimum_move` got a copy of every reachable state, as text, to look one up; it now asks the table. Location names ("Left Arm") were measured too: about 1 %, left alone.
Instructions for a short battle, before and after (4): Princess 4v4 573 -> 481 M (-16%), CASPAR 585 -> 493 M (-16%), Duke 357 -> 312 M (-12%), Gladiator 4v4 1,863 -> 1,629 M (-13%), Hydra 2v2 859 -> 760 M (-12%), Hydra 440 -> 399 M (-9%), BTTT 210 -> 200 M (-5%). (1) and (4) together: website engine about 19 % faster, on the same battles.
CHECKED with BTSIM_CHECK_CACHES (what names and turrets say compared with a fresh reading): 80 scenarios and the full battles over all six bots, identical to before; the website engine's results identical. New unit tests: `small_blocks`, `state_key` (no two words or states share a number). `core_cert.rs` `any_ecm_field_blinds_a_probe` swaps a probe by renaming it, which no battle does: it now uses `Equipment::rename`, which forgets what the old name said; what it checks is unchanged. The reference battles are for the merge's check run.
CERTIFICATION renewed for the 61 rules under RECHECK: they do the same in play (only how names, states and turrets are looked up changed). Of these, 7 (deployment and movement modes) show as due again once the day's Hydra work was merged in; they were due on `main` before this, so they are left for the next audit.
CHECK MADE STEADY: `check_web_tabletop.py` failed once on GitHub (a long press on the 3D map opened no card). CAUSE: the test held the button for a fixed 0.9 s, and one slow 3D frame on a busy machine can outlast that, so the page saw press and release together (reproduced with a forced stall). It now holds until the card opens, 10 s at most, and still fails when the page's long press is broken (tried).
SEEN, not caused by this: `stage1.rs` (2 tests) and `mech_roundtrip.rs` fail on `main` too. They compare with the retired Python engine's answers and are not in the list of checks.

### 2026-12-22 (CR-HYDRA-PRICES) - Hydra's prices hold still, and a wait is weighed like a trade (REVIEW PENDING (higher-level model))
The owner, 2026-12-22: "Continue until you're happy hydra knows what it's doing." Found by asking why one lance lost to CASPAR 48 - 72. The way there, every trial and what was dropped: `INTEGRATION__HYDRA.md` "Prices that hold still".
CAUSE: the Forecast's last half-turn step ran to its end after one side had nothing left, so what a point of damage was worth turned on rounding: 2% of one side's life moved a price from 2.0 to 0.2. Every choice Hydra makes in a team battle multiplies by those prices.
- FIX 1: the last step ends when one side has nothing left (`hydra::Shape::exact`, switch `HYDRA_FORECAST_EXACT`; `tools/hydra_calibrate.py` the same). Hydra with it v without: 151 - 89 on eight lances, 71 - 48 on four, duels level (180 - 176), 2 v 2 level (74 - 84).
- FIX 2: the best spots to wait at go through the play-out like the trades they are compared with (`HYDRA_HOLDS`, 4 spots). On top of fix 1: 183 - 134.
- The lance that lost 48 - 72 to CASPAR now wins 70 - 50. FINAL RUN: five other bots, eight lances, the same seeds before and after - CASPAR 159 - 81 to 188 - 50, Gladiator 154 - 84 to 174 - 62, Princess 162 - 76 to 192 - 48, BTTT 201 - 36 to 215 - 25, Duke 207 - 30 to 221 - 17.
- Test `a_scratch_does_not_turn_the_prices_over` (fails without fix 1). Hydra's reference logs were re-recorded on purpose; the two death-from-above battles are played with both switches off, as Hydra no longer finds one worth it there. The other bots and people's units are untouched.

### 2026-12-22 (CR-HYDRA-GEAR) - Hydra decides its gear: stealth, shields, capacitors, aim, mines (REVIEW PENDING (higher-level model))
The owner, 2026-12-22: "So you're happy with Hydra being updated to use all new rule capacity since the last time it was updated?"; "Continue until you're happy hydra knows what it's doing."; "On capacitors. A strategy is to fire the capacitor, then spend the next turn hiding to cool down and recharge." The reasoning, every trial and what was dropped: `INTEGRATION__HYDRA.md` "Gear".
CAUSE of the gap: the gear came in with a fixed stand-in answer for every bot (`stubs.rs`), and Hydra never took over the ones that are choices.
- NEW FILE `engine/core/src/hydra_gear.rs`: `review_stealth` (End Phase), `raises` (fire phase), `charges`, `aims` (an immobile target only), `mined_hexes` (read by `forces::closed_xy`). Asked through `gladiator_bots.rs`, passed on by `human_bots.rs` in games with people. Switches `HYDRA_STEALTH`, `HYDRA_SHIELD`, `HYDRA_CAPACITOR`, `HYDRA_AIM` (false = as before).
- RESULTS, new Hydra against the last one: stealth 192 - 128, shields 274 - 217, capacitors 505 - 493, aim 175 - 163.
- HIDING TO RECHARGE, the owner's idea, built and tried for a lone unit: 268 - 306, so it is not in; why, and what it would need: the same section, backlog H11.
- The other bots and people's units are untouched. Tests: `engine/core/tests/hydra_gear.rs`; reference battles `hydra_both__cov_shield_raised`, `hydra_both__cov_capacitor_charged`, `hydra_both__ref_Asymptote_vs_HeatGear_seed5`; Hydra's logs that change were re-recorded on purpose. `tools/hydra_scenarios.py --gear` builds the trial 'Mechs.
- STALE FIGURES (found by the check before the merge; on main since the speed work): `move_select::fd_fingerprint` now covers one-shot weapons fired, charges, shields, pods, systems switched off, an indirect shot declared, and where units with ECM, anti-missile systems or C3 stand (`far_reaching`). The trials that rest on such gear were played again.
- Certification: the rules whose code only gained a question to Hydra were renewed (what it allows is the same); those already due before this were left due.

### 2026-12-22 (CR-HYDRA-GLADIATOR-REPEATS) - Hydra and Gladiator stop looking the same things up (REVIEW PENDING (higher-level model))
The owner, 2026-12-22: "Keep chipping away, try Hydra and Gladiator next". Both were profiled. CAUSE, as in CR-BOT-REPEATS: facts that hold for a whole choice were read again for every weapon, arc, distance or spot, and large results were copied where they could be shared.
(1) Legate's damage tables: the four to-hit classes are worked out together (`move_select::range_profiles`), not from scratch four times.
(2) The movement estimate (`move_eval.rs`): weapon places read once per side (`out_of_arc`), arc choices, physical plans and held weapons shared instead of copied, each hex's row kept in place (boxed), the AMS unit's legs asked for only where there is an AMS.
(3) Charges and deaths from above: what damage is worth against each unit is kept for the one choice (`MoverIndex::table_worth`). The modeled reply no longer copies its list of candidates twice.
(4) `Adjuster::arm_aes`: each arm's slots read once per shooter, not once per weapon. `weapon_class` and `woods_density` no longer build text. `is_nova` settles names with no W at once.
(5) Hydra: `edge_risk` works in coordinates, not hex names; the play-out compares a spot with the taken hexes only when it would be the best so far. (6) `legate::can_matter` looks up weapon ranges only where moving alone does not settle it.
Decisions are unchanged in every bot. Instructions for a short battle, before and after: Hydra 541 -> 440 M (-19%), Gladiator 4v4 2,225 -> 1,863 M (-16%), Hydra 2v2 949 -> 859 M (-9%), BTTT 228 -> 210 M (-8%), Duke 382 -> 357 M (-7%), Princess 4v4 610 -> 573 M (-6%), CASPAR 622 -> 585 M (-6%).
CHECKED with BTSIM_CHECK_CACHES (the kept answers of (2) arcs, (3) and (4) AES compared with fresh ones): 80 scenarios and 38 full battles over all six bots, identical to before. The reference battles are for the merge's check run.
CERTIFICATION renewed for the 29 rules under RECHECK: they do the same in play (their code changed only in `Adjuster::parts` / `arm_aes`, `weapon_class`, `evaluate_as` / `woods_density`, `limb_fired`, `hex_attack::prepare`).

### 2026-12-22 (CR-BOT-REPEATS) - The other bots stop looking the same things up (REVIEW PENDING (higher-level model))
The owner, 2026-12-22: "continue with princess.  May as well double check the other bots too.  Pointless to relook up things repeatedly." All six bots were profiled. CAUSE, as in CR-PRINCESS-REPEATS: a fact that stays the same was read again for every spot, twist or start hex.
(1) BTTT read its weapons, their locations, its turrets and targeting computer, and how far each enemy can move, again for every place and torso twist: `bttt::Known`, made once per choice (`attack_resolution::Gunner`, `weapon_attack_tns_by`).
(2) Every unit that moved first worked out each waiting enemy's reach again: `move_options::possible_ends` keeps it (`Battle::reach_memo`, 16 answers, emptied with the board; `ReachKey` = all it reads of the unit; not used under forced withdrawal). For Princess, CASPAR, Hydra, Gladiator and Legate.
(3) Deployment searched its way across the board from every start hex: `deployment::Reach` stops at a hex already known to get there. All bots, once a battle.
(4) `has_targeting_computer` built an upper-case name for every slot; Duke's spot scoring worked out a hex's arcs once per facing.
Decisions are unchanged in every bot. Instructions for a short battle, before and after (before Duke's arcs in (4)): BTTT 557 -> 228 M (-59%), Duke 456 -> 390 M (-15%), Princess 4v4 703 -> 610 M (-13%), CASPAR 715 -> 621 M (-13%), Hydra 2v2 580 -> 540 M (-7%), Gladiator 4v4 2,325 -> 2,191 M (-6%). The deployment share is paid once a battle, so a long battle gains less than a short one. Lines of sight were already kept (`pair_info`); nothing to gain there.
CHECKED with BTSIM_CHECK_CACHES (every kept answer compared with a fresh one): 80 scenarios and 38 full battles over all six bots, identical to before, and again on the merged code (the seven Core rules included) against `main` alone. The three Princess and bot entries together, against that `main`: Princess 4v4 2,491 -> 610 M, CASPAR 1,763 -> 622 M, BTTT 557 -> 228 M, Duke 598 -> 382 M, Hydra 2v2 582 -> 541 M, Gladiator 4v4 2,364 -> 2,225 M.
CERTIFICATION renewed for this speed work (this entry, CR-PRINCESS-REPEATS, CR-SHOT-QUOTES): the seven rules under RECHECK do the same in play (CR-PLAY-GUNNERY-BASE-TN, CR-CMB1-TARGET-DEFINITION, CR-CMB1-ATTACK-DECLARATION, CR-CMB2-AIMED-SHOT-TARGETING-COMPUTER, CR-URB-ATTACKING-BUILDINGS, CR-WEQ1-TYPE-S, CR-STRK-MINEFIELD-CLEARING); their statuses are as they were, `weapon_attack_tns_by` added to the code of two.

### 2026-12-22 (CR-PRINCESS-REPEATS) - Princess's fire estimate stops looking the same things up (REVIEW PENDING (higher-level model))
The owner, 2026-12-22: "Go through the list with princess.  I think we're cutting unnecessary relookups more that anything here." CAUSE of the cost, the same in each: a fact that cannot change during one decision was read again for every weapon or every spot.
(1) `princess_fire::struck`: where a shot at one side can land and what is left there, read once per (target, side) and kept by the decision's `FireControl`; `weapon_crits_and_kill` only does the sums.
(2) `weapon_selection::other_fire_control` uses the planner's kept weapon list and prices (`ordinary_shot`, shared with `fire_candidates`), and `Planner::price_for` now also gives the target number, which was priced a second time to get it.
(3) A firing plan marks its weapons in one number instead of a copied set.
(4) `princess::Footing`: the unit's own piloting odds, once per choice. (5) Its melee damage, once per choice.
Measured by instructions (valgrind, one battle, same seed): Princess 4v4 28.5 % less (983 to 703 million); Gladiator within 0.3 %. By processor time a Princess 4v4 was about 25 % faster.
Results: 80 scenarios (2 battles, 8 turns) and 20 full battles (Princess, CASPAR, Gladiator, Hydra) gave the same records before and after, with BTSIM_CHECK_CACHES on. The reference battles are for the merge's check run.
Left on the list: an enemy that has not moved has its reachable hexes worked out again for each Princess unit that moves before it (`move_select::opponent_options`, about 13 % of what remains); deployment's reach search, once a battle (`deployment::reaches`, 8 % of this 2-turn profile, less in a full battle).

### 2026-12-22 (CR-PRINCESS-MIDDLE) - Princess finds the middle of the enemy once an order, not once a spot (REVIEW PENDING (higher-level model))
The owner, 2026-12-22: "Profile Princess". CAUSE of the cost (about 60 % of a Princess 4v4 by instructions): what cannot change while one unit chooses its move was worked out again for every spot. Chiefly the hex to face, the middle of the nearest enemies, found by a search of up to 1,000 steps (about 400 on average here); also each enemy's hex and walking MP.
`princess_modern::Group`, which lives for one choice, now keeps `stand` (each enemy's hex and the walking MP it has left to use) and `middles` (the hex to face for each order of enemies met; the order is part of the key because the search adds decimals). With BTSIM_CHECK_CACHES on, `stand` is checked against a fresh one at every use. CASPAR uses the same code.
Measured by instructions (valgrind, one battle, same seed): Princess 4v4 60.5 % less (2,489 to 983 million); Gladiator unchanged. By processor time a Princess 4v4 was about 35 % faster.
Results: 80 scenarios (2 battles, 8 turns) and 20 full battles (Princess, CASPAR, Gladiator, Hydra) gave the same records before and after, with the check on. The reference battles are for the merge's check run.
MegaMek (the owner: "check to see if the same loops are in play in the java based code"; read at commit 4a420bd, 2026-12-21; not run or timed): yes. `PathRanker.rankPaths` ranks every valid path; for each, `BasicPathRanker.rankPath` calls `UnitsMedianCoordinateCalculator.getEnemiesMedianCoordinate`, which sorts the enemies and runs `Coords.median` (the same search, same limit of 1,000), with nothing kept between paths; `findClosestEnemy` also re-reads each enemy's walking MP for each path.

### 2026-12-22 (CR-CORE-SEVEN) - Seven rules put right after the Core certification, and when a certification is renewed (REVIEW PENDING (higher-level model))
The owner, 2026-12-22: "Fix all seven. For standing up, their initial movement plan locks the movement mode O believe." Core agrees (pp.44, 51): a prone 'Mech declares walk or run before its first attempt and keeps it. Each: cause, fix, other symptoms of the same cause.
(1) STANDING UP. Cause: the engine took a run for granted after a stand. Now the mode comes from the plan or the Stand button (stay prone, walk, run), holds for every attempt, a fall partway and the rest of the move, and a walk may go backward. `Battle::stand_walk`, `BotSet::stands_walking` (default false: every bot still declares a run), `move_options::stand_mode`. Also fixed: a walk that went on after a fall or a mine turned into a run (false rolls in water and mud); a unit clearing a jam could not move after standing; a person's unit that fell partway was offered 2 MP too many.
(2) PUSH (p.83). Cause: `push_option` asked the bots' idea of a push worth making whether it was allowed. Every legal push is offered, with where it sends the target (`push_effect`). Gladiator still pushes only for a gain; Princess's own formula may now weigh an ordinary push.
(3) NARC (pp.188, 193). Cause: a pod's owner was compared by unit. `electronics::friendly_homing_pod` compares by team; ARAD and the worth of a new pod use it too.
(4) LIMBS THAT FIRED AT A HEX (pp.76-83). Cause: only shots at units were on the list the Physical Attack Phase reads. `SideReport::fired` holds every shot. Also fixed: a distant artillery shot counted as holding fire (no +1 as a spotter, a club could be picked up); last turn's shots greyed limbs in the physical look.
(5) SILVER BULLET GAUSS (p.184). Cause: its row has no cluster column. `weapon_profiles::is_silver_bullet`: the 15 column, one point a hit, no aimed shot. Battle Value unchanged.
(6) ECM FIELDS (pp.187, 197, 200). Cause: Streak locks and probes looked at the target's own suite. `in_field_hostile_to` reads every hostile field over the shooter or the target (Angel only for Streaks and the Bloodhound).
(7) PROPPING LIMB (pp.67, 238). `prop_limbs`, `prop_limb`, `UnitChoices::prop`; the Prop button over Strike and the Weapons tab. Left alone, the limb with the lighter weapons, as before.
PAGE, found by the new check: a move cleared or taken back kept its mode, so the next, nearer hex was planned as a run (every ground move, not only stands): `clearPlan`, `undo`, `setWay`.
WHEN A CERTIFICATION IS RENEWED (the owner, 2026-12-22: "Need to have rules on when certifications are renewed, another task didn't know what to do when it found the certification there on something it touched."): `rules_cert/README.md`, a working rule in CLAUDE.md, and `python tools/rules_cert.py --mine`: only the rules a branch touched, with what to do. A struct that only gained fields no longer brings up every rule near it (this branch: 380 rules to look at became 52).
Certification: the 21 rules of the seven gaps corrected; every rule the list named read against the diff, the speed work's CR-WEQ1-TYPE-S included (the choice of ammunition is unchanged), and stamped; again after CR-SHOT-QUOTES came in (range modifier and brackets: the same sums, only kept).
Tests: `core_cert.rs` (the seven `gap_` runs turned round, two new), `stand_mode.rs`, `check_web_stand.py` (phone and desktop). REFERENCE BATTLES: no result changed, those of Hydra's lance work included; one log (`hy_4v4_lance_woods`) differs in one word ("walking MP" for "running MP" after a walk that fell partway) and was re-recorded (`--update`).
Found, not fixed (backlog P41): after a mine the new plan may start in any facing; the page has an action for a careful stand and no button for it.

### 2026-12-22 (CR-HYDRA-LOBBED) - Hydra counts a hex as spotted when an enemy could move to see it, and uses artillery (REVIEW PENDING (higher-level model))
The owner, 2026-12-22, on a unit that waits for the enemy: "What happens if an enemy decides to use indirect fire or artillery on those waiting units?"; "Main concern is that you're not developing a doctrine thats built on exploiting the bots. Personally, I would consider any hex that could be seen by an enemy as potentially spotted." The reasoning, trials and what was dropped: `INTEGRATION__HYDRA.md` "Fire from out of sight, artillery, and lances".
CAUSE of the gap: Hydra took enemies where they stood when it asked who could spot a hex, and read its shots from an evaluator that weighs shots at units; artillery is fired at hexes, so it counted for nothing, and no bot fired it.
- SPOTTING (`hydra.rs` `could_spot_from`, `possible_spot_extra`): a hidden hex an enemy yet to move could end its move seeing counts as spotted. An enemy yet to move keeps its missiles over the hill in the play-out. Missile lances and heavies, three sets of seeds: 778 - 707.
- ARTILLERY (`artillery_danger`, `shell_hex`): a launcher's danger on every hex it or a spotter sees or could see, shared over the side and never on top of its other weapons; Hydra's own launchers fire at hexes 7 to 17 away. `gladiator_bots.rs` `choose_aim` / `next_secondary_aim` / `hex_declaration`, passed on by `human_bots.rs` in games with people. Artillery lances, with it against without: 140 - 99.
- WAITING, checked against patient opponents: never worse than not waiting (table there).
- Switch `HYDRA_LOBBED` (false = as before). New reference battle `hydra_both__cov_arrow_tag`; Hydra's logs that change were re-recorded on purpose. `tools/hydra_scenarios.py --missiles` builds the trial lances.
### 2026-12-22 (CR-SPREAD-NUMBERS) - A hit spread carries the armor and structure it is summed over (REVIEW PENDING (higher-level model))
The owner, 2026-12-22: "Keep going, try the damage location sums next". CAUSE of the cost (about 9 % of a Gladiator 4v4): a hit spread (what a shot at one side may strike) held copies of the locations' names, and every sum over it looked each name up again, about a million times in two turns.
(1) `structure_weight::Row` holds the chance, the armor and the structure, read when the spread is made; every caller uses its spread at once, on the unit as it stands. The hit tables hand out their fixed names (`once_pure`, `physical::table_rolls`) with no copies.
(2) `multipliers` prices each size of damage group once: a missile launcher's groups are alike.
Measured by instructions (valgrind, one battle, same seed): Gladiator 2v2 3.7 % less, Gladiator 4v4 9.0 %, Princess 4v4 0.3 %. By processor time a Gladiator 4v4 was about 10 % faster.
Results: 80 scenarios (2 battles, 8 turns) and 16 full battles (Gladiator, Princess, Hydra) gave the same records before and after. The reference battles are for the merge's check run.

### 2026-12-22 (CR-SHOT-QUOTES) - A special weapon's reach and hit are worked out once a decision, not once a distance (REVIEW PENDING (higher-level model))
The owner, 2026-12-22: "Keep going, try the special weapons pricing next". CAUSE of the cost (about 20 % of a Gladiator 4v4): a weapon with ammunition or firing choices was priced from scratch for every distance and target number, though only the chance to hit changes with those.
`fire_modes::Quote`, kept by the planners that live for one movement decision (`new_shared`): for each weapon and kind of shot, its reach, its rates of fire, and for each number of shots and range bracket the fixed part of the target number and the worth of one hit. `Planner::quoted` then only works out the chance to hit. Artillery, homing rounds, artillery cannons and Narc are priced in full as before, and so is everything outside a movement decision (declaring fire, what a person sees).
Measured by instructions (valgrind, one battle, same seed): Gladiator 2v2 4.3 % less, Gladiator 4v4 14.4 %, Princess 4v4 1.4 %. By processor time a Gladiator 4v4 was about 12 % faster; the smaller gains are within this machine's noise.
Results: 80 scenarios (2 battles, 8 turns) and 16 full battles (Gladiator, Princess, Hydra) gave the same records before and after, with BTSIM_CHECK_CACHES on (it prices every kept answer afresh and stops on a difference). The reference battles are for the merge's check run.

### 2026-12-22 (CR-WIDEST-ARC) - A bot scores only the torso twists and arm flips that could win (REVIEW PENDING (higher-level model))
The owner, 2026-12-22: "Keep chipping away, try the spot scoring next". CAUSE of the cost: at every spot each twist / flip was scored in full, though many leave the same weapons out as another, or leave out all another does and more.
(1) `move_eval::FireSide::best`: the arc keys of a class become lists of weapons that cannot bear; equal lists are scored once, and a list that holds all of another's is not scored. The other can fire everything it can, at the same prices, and the knapsack over more weapons is never worth less, rounding included. Skipping holds only for Gladiator's own weapon choice with no heat floor; another bot's fire control, a heat floor or `STUB_MUNITION_POLICY` "random" scores every different list, as before.
(2) `Planner::decide` hands back the price it chose a plan by; `plan_for` priced the same plan a second time.
Measured by instructions (valgrind, one battle, same seed): Gladiator 2v2 9.0 % less, Gladiator 4v4 10.6 %, Princess 4v4 1.1 %. By processor time (rough) about 4 % for a 2v2 and a duel, 1 % for Princess.
Results: 80 scenarios (2 battles, 8 turns) and 16 full battles (Gladiator, Princess, Hydra) gave the same records before and after. BTSIM_CHECK_CACHES was on: it scores the skipped keys too and stops if one is worth more, and prices each decided plan afresh. The reference battles are for the merge's check run.
Core certification (`tools/rules_cert.py`): 1 rule to recheck, CR-WEQ1-TYPE-S (`Planner::decide`: how it picks the ammunition is unchanged), 15 to look at (they call the planner). Not stamped.

### 2026-12-22 (CR-WEAPON-CHOICE-SPEED) - Choosing weapons within the heat limit asks for less memory and prices each shot once (REVIEW PENDING (higher-level model))
The owner, 2026-12-22: "Go ahead and continue chipping away.  See if the next 2 ideas work." The weapon choice runs for every spot a bot scores (about 20 % of a Gladiator 2v2). CAUSE of its cost: a table of growing lists built anew each time, and one shot priced again for every movement heat, side and firing arc.
(1) `weapon_selection::best_subset`: the same steps as `best_subset_python` with one array slot a heat level and the chosen weapons as bits. The old function stays, for more than 64 weapons, 128 heat or more, or a heat below zero, and as the test's yardstick (`subset_tests`: 60,000 cases, ties, free and worthless weapons; value to the bit, heat and weapons).
(2) `Planner::ordinary_price` keeps an ordinary weapon's price by weapon, distance and target number, as `plan_for` already did for special ones, only in the planners that live for one movement decision. `price_for` reads a special weapon's kept price without copying its plan. BTSIM_CHECK_CACHES checks every kept price against a fresh one.
Measured by instructions (valgrind, one battle, same seed): Gladiator 2v2 6.9 % less, Gladiator 4v4 8.1 %, Princess 4v4 none (she has her own fire control). By processor time a 2v2 was 7 % faster, a duel about 1 %.
Results: 80 scenarios (2 battles, 8 turns) and 16 full battles (Gladiator, Princess, Hydra) gave the same records before and after, with BTSIM_CHECK_CACHES on. The reference battles are for the merge's check run.

### 2026-12-22 (CR-CORE-CERTIFICATION) - Every Core rule checked against the code, and a script that says which need it again (REVIEW PENDING (higher-level model))
The owner, 2026-12-22: "Go through the core rule book summary rule by rule and create a document certifying that rule is correct, and where in the code its represented. Then the next time we get this bug up our butts we can skip all the parts of the code that were not changed."
(1) `INTEGRATION__CORE_CERTIFICATION.md`, made from `rules_cert/`: one entry for each of the 1,025 rules of the library's Core summary, in book order: status, the code it rests on by name, how it was proved. Certified at main `ca4c5906`.
(2) `tools/rules_cert.py`: a fingerprint of every function, constant, page function, equipment row and setting, comments and spacing left out; it lists the rules whose code, helpers, callers, tests or summary text changed. Two seconds; not in `run_checks.py`. What it cannot catch: `rules_cert/README.md`. Tried on 12 changes (`tools/rules_cert_selftest.py`) and on the day's own merges.
(3) `engine/core/tests/core_cert.rs`: 19 evidence runs, 16 of them showing a gap; not in the normal checks.
NO GAME CODE CHANGED. What does not match the book is in the page's first section and waits for the owner's word (backlog P41). Backlog N10 shortened: clearing mines and indirect semi-guided fire turned out to be built.

### 2026-12-22 (CR-SHARED-LABELS) - A hex's name is shared, not copied, in the movement search (REVIEW PENDING (higher-level model))
The owner, 2026-12-22: "What's the next 2%er?" CAUSE: every reachable spot (`Opt`), every scored spot (`Candidate`) and every key that looks one up held its own copy of its hex's name, and lists of them are copied many times a turn: a new piece of memory each time.
(1) `move_options::Label` (a shared `Rc<str>`) replaces the String there and in the keys (`move_select`, `move_eval`, `legate`, `hydra`, `duke`, both Princesses). It hashes, compares and sorts as the text does.
(2) `closing_fallback` no longer copies the option list and every board label, and traces a hex's line only when that hex is nearer than the best found so far.
(3) `is_aes` (asked for every shot considered) and the turret name check settle nearly every slot by its last letter.
Measured by instructions (valgrind, one battle, same seed): Gladiator 2v2 9.9 % less, Gladiator 4v4 4.9 %, Princess 4v4 1.6 %. By processor time the medians were 2 to 6 % faster, on a machine that varies by 20 to 55 % between runs of one program, so the time figure is rough.
Results: 80 scenarios (2 battles, 8 turns) and full battles of a duel, a 2v2 and a 4v4 gave the same records before and after. The reference battles are for the merge's check run.

### 2026-12-22 (CR-HYDRA-COME) - Hydra makes the enemy come to it; kept figures see critical hits; a bot's own TAG choice on the site (REVIEW PENDING (higher-level model))
The owner, 2026-12-19: "hydra is completely yours. It represents you. You want it to be very very good at winning battletech"; "its being able to say why your solution is the best available to you." The reasoning, the alternatives and every result: `INTEGRATION__HYDRA.md` "Making the enemy come".
- HYDRA (`hydra.rs` `look_ahead`, switch `HYDRA_LOOKAHEAD`, on; 0 = off): a unit alone on its side scores its best spots again with what the next turn offers from there, and may decline a middling exchange 8 times a battle to let the enemy walk into its fire. Against Hydra as it was, 14 duels on new seeds: 620 - 448 (z +6.3). In teams it won nothing, so there it is off and lances play as before. A lone unit thinks about twice as long.
- TRIED AND NOT KEPT, each with numbers there: MASC / supercharger chosen with the move, hotter fire, priced heat, saving ammunition, prices that finish cripples, damage to kill, split fire, priced physical attacks, sharing risk with friends.
- BUG, stale figures (`move_select::fd_fingerprint`, on main since the speed work): a unit's kept future-damage figure was refreshed for heat, flags, armor and structure, but not for a gun lost to a critical hit, a jam or the last round fired, so it could be stale until the next phase. Those are in the fingerprint now. `BTSIM_VERIFY_FD=1` found it and runs clean.
- BUG, TAG on the site (`human_bots.rs` `choose_tag`): in a game with a person, a bot's own TAG choice (BTTT has one) was dropped for the shared rule. It is passed on now, as in a battle of bots alone.
- REFERENCE BATTLES: the Hydra logs that change were re-recorded on purpose (`--update`); no other bot's log changed. New tools: `tools/hydra_gauntlet.py`, `tools/hydra_compare.py`, `tools/hydra_scenarios.py --later / --duels`.

### 2026-12-22 (CR-LONG-RUNS-2) - A 100,000-battle run fits in memory, is saved as it plays, and goes on after a closed tab (REVIEW PENDING (higher-level model))
The owner, 2026-12-22: "Do it now." (long runs, CR-LONG-RUNS-1). CAUSE of the limit: every battle's line (about 8 KB of text) was held as parsed JSON, several times that, and counted again from the first for every answer.
(1) `engine/lab/src/run_store.rs`: `Store` keeps each line packed and WHOLE (names once for the run, about a byte a value; `get` gives the same JSON back), `Tally` counts a filter's battles once each, as they come. A filter that is new on a big run is counted 0.8 s at a time ("counted" of "stored"; the page asks again). Checked against the engine before the change on an 80-battle run, 9 filters, 27 answers: 118,110 values, none different; saved lines the same text.
(2) Saved files: past 2,000 battles the lines are `pieces` (packed, `PLAIN_LINES`) instead of plain `lines`; every older file still opens. The spreadsheet reads `rows`, 2,000 at a time; Copy summary asks for the file's `head` only.
(3) Browser build: `engine/wasm/web/kept_runs.js` writes a run to IndexedDB after 10 s and then every 30 s (piece and record in one transaction). A run that was cut off shows a line on every tab with Continue / Open; the Results tab lists the kept runs (at most 5, never dropping one that was cut off). Continue is refused on another build (its battles could play out differently) and while another tab plays it (a Web Lock).
(4) Bug found on the way: the unit statistics listed only the weapons of the FIRST battle, so a punch or kick first thrown in a later one never showed. Every battle's are counted now.
Measured in the browser with 100,000 lines (copies of 80 real ones): opened in 5.3 s, counted in 3.5 s, a refresh with nothing new 2 ms, saved file 116 MB. A real 100,000-battle run has not been played through.
Tests: `run_store.rs` (exact round trip, damaged pieces), `check_web_ui.py` (packed file, a run cut off by a reload ends with the same battles as an uncut one, another build refused).

### 2026-12-22 (CR-LONG-RUNS-1) - Rounding without text, and the Results page no longer copies every battle to look at them (REVIEW PENDING (higher-level model))
The owner, 2026-12-22: "Its more about having potential capability so that someone who starts a 100,000 run actually finishes it this week." An instruction profile (valgrind, Gladiator v Gladiator 2v2, 4 turns) showed no single hot spot: memory allocation 16.5 %, copying 9.3 %, text work about 12.7 %.
(1) `move_select::round_n` rounded a number by printing it and reading it back (about 5 % of that profile). It now rounds by arithmetic wherever that is certain to give the same double, and falls back to the text near a half; test `round_tests` compares the two bit for bit on 1.6 million values, halves and their neighbours included. Timed on one thread, best of 3: a 2v2 2.5 % faster, a duel no measurable change; results identical.
(2) `Run::results` cloned every battle line each time the page asked (about every 2 s during a run). It now looks at them in place: 10,000 battles 890 -> 375 ms an answer, 20,000 1,657 -> 748 ms.
NOT fixed: the size of a run in memory (backlog, LONG RUNS). The reference battles are for the merge's check run.

### 2026-12-22 (CR-UNIT-TYPES-SPEC-1) - The build spec for tracked vehicles
The owner, 2026-12-22: "whats the next set of questions needed to create this build spec?", then his answers (plan Section 15a). New file `INTEGRATION__UNIT_TYPES_SPEC_1.md`: groundwork, tracked vehicles and hex
sharing in 26 steps, and a browser size and speed limit every type must meet, with rules records, code places and tests; the shrinking bases of the 2026-11-21 play mockup redone as hexes that fit exactly; his weapon-grid places checked against the 500 files. Plan Section 16 sets
Core's building rules beside TW's for him; he then put off buildings that can be entered, for every unit type. Documents only.

### 2026-12-22 (CR-UNIT-TYPES-PLAN) - The plan for vehicles, infantry, ProtoMechs, QuadVees and LAMs
The owner, 2026-12-22: "start planning how to implement: LAMs, Quadvees, Vehicles, infantry, and protomechs. Including all motive types", with "a list of questions that need my
input", and "a list of Actions/choices created by the new units which will need to find homes". New file `INTEGRATION__UNIT_TYPES_PLAN.md`: MegaMek's unit files and pictures found and
counted (4,765 units; no ready-made zip in its repo), which book wins where they differ, the five 'Mech-only assumptions in the engine, each unit type's differences with pages and code
hooks, the owner's up / down arrows worked out, 73 new actions with homes, a build order of twelve stages, risks, tests. Fourteen questions wait on the owner. Corrected the same day at the owner's word: the arrows do not run out of room at an edge (the map pans freely and selecting centres), so no flip to the left; found on the way,
a tapped destination is the one selection that does not centre (Section 8a). Question 8 answered the same day (level number, hold to climb at a speed a person can react to, routes climb by
themselves). The other 13 answered later that day, worked in under Section 2: tracked first and one type at a time, all six bots drive vehicles (a shared toughness figure for each kind of unit),
trailers and beast infantry in, half-size ProtoMech bases with a team setting, converting from the inspector, pods as active weapons that resolve before infantry, submarines on VTOL movement; the build
order is now fifteen stages and a buildings track. Four per-unit exceptions in Total Warfare win over Core's shared rules ("Use all four"). Then A-Pods apart from B-Pods: "Armed" by default in
the Weapons tab, going off by themselves on a leg or swarm attack (Section 6k; 74 actions). Button homes, the same day: shaking off
a swarm on context button 1; let go, jettison and unhitch on context button 2, which otherwise is Back up when moving and Weapons when firing (BACKLOG P42, 'Mechs too); Load above Unload by the carrier (loading is the carrier's act, corrected). Documents only: no code,
no data added, nothing for the 2026-12-25 release. Pointers in BACKLOG (C6, N7, QuadVees), TASK_SPECS T17 and UI_DECISION_HOMES Section 13.

### 2026-12-22 (CR-SAVED-MAP-LIST) - A saved map can be one of the maps in a map list (REVIEW PENDING (higher-level model))
The owner, 2026-12-22: "A saved stitched map. Which when I selected to be part of a map rotation, just went back to the stitched maps and filled them in." CAUSE: a map list could only hold single boards, on the page and in the engine, and a double-click on a saved map loaded it into the grid whatever was being built. Now a list entry is a board's id or `{"name", "grid"}` (`runs.rs` `scenario_of`; `engine.js` `idsOf` sends its boards to the workers); the page adds the saved map as one entry (`lab_map.js`), previews it, and refuses one whose boards do not fit, in words (`gridProblem`, shared with the grid's own check). The results call a map by its saved name (`board_label`), also for a plain stitched map that matches a saved one; the summary and spreadsheet add its boards (`mapName`). Older saved runs and setups read as before. Tests: `breakdown_tests`, `check_web_ui.py` (joined, refused, really played in turn). No engine rule or battle result changed.

### 2026-12-22 (CR-WELCOME-BACK) - "Welcome back" shows on every way an unfinished game comes back by itself (REVIEW PENDING (higher-level model))
The owner, 2026-12-22: "when I reopened the game the "Welcome back" pop up did not" (landed back in the battle). CAUSE: only the front page's automatic resume (`?back=1`) asked for the message; the play page has its own automatic resume (reloaded, or reopened by the phone), which never did, and the front page's way left `?resume=1` in the address, so the next return read as a pressed Resume. Fix (`play_report.js` boot): `cameBack` covers both, and `?resume=1` is taken out of the address once used. Pressing Resume, time travel and candidate timelines still show nothing. Test: `check_web_play.py` part 6, the four ways.
Also (`lab_breakdown.js` `mapName`): the owner's first copied summary said only "Map: stitched map", the engine's one label for every stitched map; the summary, the spreadsheet and the map table now name its boards from the run's setup.

### 2026-12-22 (CR-ONE-FULL-RUN) - The full checks run once before a merge, on the public repo
The owner, 2026-12-22: "so long as they're the same, if they pass in one, they pass in the other"; "may as well use the public repo because free compute over there." Cause of the double work: CLAUDE.md asked for a local `--full` as well as the public pull request's run of the same files. Now the public run is the only one, and the two trees are compared before merging. Changed: CLAUDE.md, PROJECT_MAP. Documents only.

### 2026-12-22 (CR-RESULTS-BREAKDOWN) - Results tab: by map and start, how close the battles were, spreadsheet export, Copy summary; unit folders by the whole team name (REVIEW PENDING (higher-level model))
The owner, 2026-12-22, choosing from a list of suggestions: "Bug, 2, 3 and 5 are good." Merged the same day at the owner's word: "This branch can be merged too."
BUG, cause: `runs.rs` `unit_stats` found a unit's team by cutting its label at the first space, but a team's name may hold spaces, so "Clan Wolf 1" and "Clan Jade Falcon 1" both landed in a folder called "Clan". Fix: `unit_teams` builds label -> team from the setup, by the engine's own naming rule (core/src/setup.rs). No other place in the pages or the engine cuts a label at a space (searched).
Built: `runs.rs` `breakdown` (in every `results` answer, over the battles the finder keeps): wins by map, by the teams' starting zones, the winner's armor + structure left in ten steps, battle length. New page file `lab_breakdown.js`: the two tables (one line instead when every battle had the same map or start), the small column charts with the count on every column (a phone has no hover), "Export for a spreadsheet" (.csv, one row a battle, always the whole run; seeds are written "seed N" because a spreadsheet rounds a bare 19-digit number; a text cell that starts like a formula gets an apostrophe) and "Copy summary" (teams, bots, units with skills, result with its range, maps, changed options, batch seed, build; shown in a box when the browser refuses to copy). Uses `winRateText` and `driversText` of the win-rate range change. The demo page's canned answers have no breakdown, so it is hidden there.
DECLINED by the owner the same day: a bot-against-bot grid for a matchup ("Discovering the answer for themselves is part of the game side of the program") and comparing two runs on the same seeds ("the same string of random numbers, just offset, doesn't feel right").
Tests: two in `runs.rs` (`breakdown_tests`); `check_web_ui.py` checks each against the run's own record. No engine rule or battle result changed.
### 2026-12-22 (CR-WIN-RATE-RANGE) - The Results tab says how sure a win rate is and who played (REVIEW PENDING (higher-level model))
The owner, 2026-12-22: make the Results tab "honest about how sure a win rate is and what it depends on". It goes in before the 2026-12-25 release, past the feature freeze, on the owner's word (2026-12-22: "Merge before release").
Built, all on the page (`lab_results.js`; no engine code, rule or battle result changed):
- RANGE: `wilson95`, the 95% Wilson interval, beside each win rate ("11 (55%, range 34% to 74%)") and in the win bar's tooltips. DRAWS: the win rate stays wins / ALL battles, so a draw counts as a battle not won, in the range too; the tab says so.
- TOO CLOSE TO CALL: for two teams, a line when the lead could be chance, on DECIDED battles only. It uses the exact two-sided coin-toss (sign) test at 5% (`leadByChance`), not the interval: Wilson's approximation calls 4 to 0 a sure lead, though even sides end 4-0 one way or the other 1 time in 8. 14-6 is too close, 15-5 is not. Three teams or more: no line.
- FILTERED results keep a range but are labelled a selected subset, not the matchup, and never get the too-close line.
- PLAYED BY: each team's bot from the run's own setup, so a reopened file shows its own. FOUND: a game played by a person was filed with the person's team as "gladiator" (a run's setup names bots only), so a bare bot label would have been false. `play_report.js` `getResults` now writes `drivers` on each team (`teamDrivers`: the bot or the person, then everyone the order list's `branch` events handed it to, a one-decision meddle included); it stays with the file when saved again. A last-played game kept from before this shows "not recorded". Several are listed ("Human + Gladiator (mixed)"); bots named on single units in a run file are listed too, though the Lab itself sets one bot a team and its engine reads no other.
- DEMO: `demoSummary` feeds the same drawing code, so it shows all of this; it also lacked armor and structure left (shown as "n/a"), now worked out like the engine's.
Checks: `check_web_ui.py` (the arithmetic against known values; opened run files with 0 wins, all wins, 1 battle, draws, 3 teams, mixed bots, other bots than the Units page's; filtered; the demo against the engine on the same battles) and `check_web_play.py` (a played game says Human; hand-overs).
### 2026-12-22 (CR-CHECKS-RESUME) - run_checks.py resumes a run that a container restart cut short (REVIEW PENDING (higher-level model))
The owner, 2026-12-22: "any way to have checks at least save their progress so a partial run at least saves time when it restarts?"
Cause: the container restarted twice in an hour, and `run_checks.py` kept its results only in memory, so each half-finished `--full` run (7 of 15 checks passed) was lost and started over.
Now every check that passes is written at once to `trial_records/progress/run_checks_<key>.json` (git-ignored, on disk, so it outlives a restart). `<key>` hashes the exact tree: HEAD, every uncommitted change, the contents of new files and the command's flags. Re-running the same command on the same tree prints `SKIP ... (passed earlier on this exact tree)` for those and runs the rest; the website group skips its passed scripts one by one. Any edit changes the key, so a check is never skipped on a tree it did not pass on. `--fresh` ignores the file. A failed check is never recorded. The build still runs when anything is left to run.
Tried: key change on a new file, on other flags and with `--fresh`; the same key resumes. A real restart-and-resume is not yet seen.

### 2026-12-22 (CR-HYDRA-SPEED-2) - Hydra: attention figures kept for the phase; no sorting when there is no fire to pour (REVIEW PENDING (higher-level model))
The owner, 2026-12-22: "keep seeing if there are ways to make hydra more efficient."
Profile after CR-HYDRA-SPEED (32 a side, 45 stack samples, innermost Hydra function): `attention_damage` and `choose_movement_inner` about 26 % each, `exchange` 18 %, `pour` 13 %, the spot search closure 10 %.
(1) `AttentionMemo` (the per-pair "what would this enemy deal to that friend" figure) lived for ONE move decision, so the next decision of the same phase worked the same pairs out again from nothing. It now lives for the phase (`HydraState::attn`, emptied when a movement or fire phase starts) and its key adds `move_select::fd_fingerprint` of the two units (heat, flags, armor and structure per location), so a fall, mine or lava hit makes a new figure. `BTSIM_HYDRA_MEMO_CHECK=1` (the existing recompute-and-compare check) with `BTSIM_VERIFY_FD=1`: no difference on Hydra 32 a side, seeds 1 (3 turns), 2, 3 and 5 (8 turns each).
(2) `hydra::pour` sorted its targets even when the fire to pour was 0, which it is on every step of the calibrated shape (FOCUS 0), then stopped at its first unit; it now returns first. Same arithmetic.
Measured (Hydra, 32 a side, 2 turns, one thread, interleaved runs against the build before this change, the machine was noisy): 8.7-11.9 s before, 7.4-8.1 s after (about 15 % on the best runs); result file identical; reference battles unchanged.

### 2026-12-22 (CR-HYDRA-SPEED) - Hydra: forecasts kept for the phase, and the movement search stops copying its buckets (REVIEW PENDING (higher-level model))
The owner, 2026-12-22: "Do both." (the planner forecast cache, and a faster movement search).
Cause 1: `hydra::ledger_as` asks `move_select::future_damage` for EVERY standing unit at every move decision, so a turn made about N squared of these full weapon-planner runs (8,896 calls and 1.2 s of 9.1 s for 32 a side over 2 turns) although a unit's forecast only changes when a fall, mine, lava or heat changes it. Fix: `Battle::fd_memo` keeps each answer for the phase (emptied by `event_phase`) behind a fingerprint of both units (heat, flags, every location's armor and structure; `move_select::fd_fingerprint`). `BTSIM_VERIFY_FD=1` recomputes every kept answer and stops on a difference: run over Hydra 32 a side (seeds 1, 3, 4, up to 6 turns) and Gladiator 24 a side, no difference. Legate's `pair_rates` calls the same function and gains too.
Cause 2: `pathfinder.rs` copied each MP bucket (`bucket.clone()`) before walking it, in both searches; a stack sample of the search put most of its time in that copy and the maps it rebuilt. No step costs less than 1 MP (`BASE_ENTRY_COST`), so nothing is pushed into the bucket being walked and it is taken instead: the same table.
Measured (Hydra, 32 a side, 2 turns, valley, one thread): 9.1 s -> 8.1 s (forecast cache) -> 7.7 s (both), result file identical; reference battles unchanged.

### 2026-12-22 (CR-MEMTAG-FREE-WHEN-OFF) - The memory counter costs nothing when it is off (REVIEW PENDING (higher-level model))
Cause: CR-MEMORY-COUNTER said `memtag::scope` was a one-instruction store when the feature is off; it still looked its name up under a lock (`id_of`), on hot paths such as `pair_info` (one stack sample of Hydra landed in it). Measured after the fix: no change in time (24v24 3 turns 10.7-11.0 s, Hydra 32 a side 9.2 s against 9.1), results identical, so the cost was small; it is gone anyway. `btsim_core` now has its own `memtag` feature (`btsim --features memtag` turns it on); off, `scope` and `set` do nothing.
Hydra profile (32 a side, 25 stack samples): about a quarter building movement tables (`build_terrain_psr`), a third in Hydra's own per-pair pricing (`exchange`, `attention_damage`, `pair_info`), a quarter in the weapon planner called from its forecasts (`future_damage`). `build_terrain_psr` is the movement SEARCH itself (the variant for boards whose steps can force piloting rolls or hazards; the valley board has lava), not terrain data to cache: the table cache cannot help (CR-REUSE-TABLES: a table is reused only after 400-800 others), so the gain is a faster search (step costs looked up per expansion) or fewer tables asked for. Another idea, same results: cache the planner forecast per unit and foe for the turn.

### 2026-12-22 (CR-MEMORY-COUNTER) - A memory counter, and how big a game fits in memory (REVIEW PENDING (higher-level model))
The owner, 2026-12-22: "Lets add the memory counter. And get an idea of how big a game can be run at 500mb and 1gb."
Built: `engine/core/src/memtag.rs`, a counting allocator behind `cargo build --release -p btsim --features memtag` (off in the shipped binary; `memtag::scope` / `set` are one thread-local store when the feature is off). `BTSIM_MEMTAG=1 btsim SCENARIO ...` prints, to stderr at the end, the live bytes by tag at the highest total: who ALLOCATED what is still held. Tags so far: the turn's phases, `los_memo`, `table_memo`, `legate`, `move_evaluator`; untagged is everything before turn 1 (units, board, equipment tables).
First reading (24 a side, 3 turns, heap blocks only, 66.8 MB; the process is ~110 MB because of allocator overhead, stacks and the program): untagged / loaded game 21.6 MB, line-of-sight answers 21.0 MB (the capped cache, 2 x 50,000), movement-phase working data 12.7 MB, movement tables 10.9 MB (50 tables), Legate 0.1 MB. Cutting the line-of-sight cap to 10,000 saved 12 MB but cost about 10 % in time, so it was left at 50,000.
How big a game fits (`tools/stress_harness.py`, 32x17 valley, Gladiator, seed 1, peak of the whole process): 16 a side 109 MB, 24 111, 32 137, 48 165, 64 207, 96 262 (2 turns), 192 a side 238 MB after 1 turn. About 50 MB plus ~2 MB a unit a side, so memory is no longer what limits a game: 500 MB would take roughly 200+ a side and 1 GB several hundred, by that line (not measured past 192). TIME is the limit: 32 a side 8 s a turn, 64 about 30 s, 96 about 77 s, 192 about 5 minutes a turn.

### 2026-12-22 (CR-LEGATE-FREE-AFTER-PICK) - Legate frees a unit's tables once it has picked (REVIEW PENDING (higher-level model))
The owner, 2026-12-22: a unit scores its options against ONE fixed set of foe spots, keeps the answer, and "memory usage should only increase at an N rate."
Cause: `legate.rs` kept every unit's per-option table (`Unit::rows`) and its per-foe evaluators (`Unit::evals`) alive until the whole estimate ended, so all units x all foes x options were held at once (units squared), though a unit's table is not read again after it has picked. Fix: `half_round` clears both right after a unit's proposals are made (the foes' spots change before the next pick, so almost nothing was reused).
Measured with `tools/stress_harness.py` (32x17 valley, 2 turns): 16 a side 126 -> 92 MB, 24 a side 207 -> 111 MB, times unchanged (2.6 -> 2.5 s, 5.4 -> 5.4 s). 24v24 for 3 turns: 261 -> 120 MB, result file identical apart from the seconds. Reference battles unchanged expected (no dice or answers touched).

### 2026-12-22 (CR-TAG-SIMULTANEOUS-HARNESS) - Simultaneous attacks reach the TAG phase; a stress harness; where the turn time goes (REVIEW PENDING (higher-level model))
The owner, 2026-12-21: the simultaneous rule covers the TAG phase too ("Also yes"). `tag.rs` `designation_units` now asks each team's whole list in a row when `SIMULTANEOUS_ATTACKS` is on (`attack_resolution::team_blocks`); off, nothing changes.
`tools/stress_harness.py N [N ...] [--turns T] [--board B] [--bot BOT]` (backlog 2d (e)): builds a mirrored N-a-side battle, plays T turns, prints seconds and peak memory a size. Sizes ascend because the peak is a high-water mark of the whole run.
Measured (32x17 valley, Gladiator, seed 1): 8 a side 1.0 s for 2 turns, 16 2.6 s, 24 5.4 s (207 MB). Where the time goes (30 stack samples of a 24 a side run): about half in Legate's per-pair memo, `Unit::rows` -> `MoveEvaluator::evaluate` (unit x foe x foe spot x option; the same place as the memory peak), the rest spread over the fire planner (`fire_modes`), `structure_weight`, and the movement table. No single hot function: `canonical_name` is already cached on the item. The next real gain is fewer evaluations (e.g. a cheaper Legate for forces past some size), which changes results, so it is the owner's call; not built.

### 2026-12-21 (CR-SIMULTANEOUS-ATTACKS) - House rule: simultaneous fire and physical attack phases (REVIEW PENDING (higher-level model))
The owner, 2026-12-21: "Simultaneous fire and physical attack phases. A player goes through their entire list declaring attacks. When the last one is committed for both sides, the animation begins playing. Order in the log is as if they declared normally taking turns. These go into house rules default off." Answers: the TAG phase counts too; a bot declares as the phase opens, so the animation starts when the last person commits; both sides' units are resolved and logged in the alternating order (A a B b), so a side's A B C D reads A a B b C c D d.
Built: `SIMULTANEOUS_ATTACKS` (config.json, default off; Options > House rules). The ranged phase (`attack_resolution.rs` `run_ranged_phase`) and the physical phase (`physical.rs` `run_physical_units`) ask each team's whole list in a row (`team_blocks`), then put the declared attacks (`pairs`, `declared`, `charges`, `dfas`) and the page's declaration steps (`sort_decl_feed`) back in the alternating order. The play page already held declarations back from the other side until the phase's last one (`SECRET_DECLARATIONS`); `play_session::declarations_secret` makes the new rule imply that. `SECRET_DECLARATIONS` stays a research knob. Test `simultaneous_attacks.rs`. Declaring draws no dice, so a battle with the rule off is unchanged.
Not done / to watch: the TAG designation step still asks in its own order; two humans on one team ask in the team's block as before.

### 2026-12-21 (CR-LEGATE-MEMO-PRUNE) - Legate's per-unit memo keeps only the foe spots in play (REVIEW PENDING (higher-level model))
The owner, 2026-12-21: "look for ways to cut BattleROM's memory and CPU use. The stress tests session already capped the LOS cache today, so build on that."
Cause: `legate.rs` `Unit::rows` memoises unit x foe x foe spot x option, and every Legate iteration moves the foes, so rows for spots a foe had already left stayed in memory for the rest of the estimate although only the foe's current spot is asked again. Fix: at the end of each half round, drop the rows of every foe spot that is not that foe's present spot (a foe that returns to an old spot just has the row rebuilt; evaluating a state draws no dice, so no answer changes).
Measured: 24v24 mixed on the 32x17 valley, 3 turns, seed 1: peak 261 -> 221 MB, 8.3 s -> 8.2 s, result file identical apart from the seconds. Larger forces and later turns should gain more (the memo grows with units squared); not yet measured at 64v64. Backlog 2d (a) keeps the rest of the list.

### 2026-12-21 (CR-MAPS-OPTIONS-BATCH) - Maps and Options clean-up (REVIEW PENDING (higher-level model))
The owner's batch, 2026-12-21 (relayed). Built:
- MAPS: the single-board choice is gone; "Boards stitched together" is the default and starts as a 1 x 1 grid (a 1 x 1 grid is sent to the engine as the board itself, so a battle on it is the same battle). A saved page from before comes back as a 1 x 1 grid. "Save this grid as a map" keeps which board sits in each place (places may be empty) under a name, on this device (`battlerom_saved_maps`); saved maps head the board list, a double-click puts one back in the grid, an x deletes it. Starting zone: the Core Rulebook choice reads "Walk on".
- OPTIONS: no Bot features button (the bots' settings live in each team's Configure team window, so the pane was only a note; the note now sits at the top of Game setup). Random seed already starts blank on the Lab page (new seed each run). Home edge is off the list: its only reader is the zone-less deployment (`orchestrator::deploy_teams`), which the Lab never uses, because the Maps tab's zones decide each team's side (it stays in config.json for btsim). Off the list as "just the rules", their defaults being the rule: mine hit replan (on: a mine stops the move), homing blind fire (on: Core p.190), secret declarations (off: declarations go one unit at a time, as the book). They stay in config.json as research knobs for `btsim --set`. Fight to the death is ON by default (config.json). Help text for Domino dodge, Floating criticals, Forced withdrawal, Verbose, Fight to the death. Level 1 foliage is under a Tactical Operations header; Passive buildings and Narc homing for the force are under House rules (the Core building rules, pp.128-136, are not optional; the full rules are not built, so Passive buildings stays greyed as the only working value).
Answers given with the batch: Domino dodge needs no option by the book (Core p.114 gives the dodge to any 'Mech that passes its Piloting roll, standing, with a legal open hex), the switch exists only because MegaMek's bots never dodge; left in, with help text, for the owner's call. Forced withdrawal does limit movement when on (Core p.230; `withdrawal.rs`): a crippled unit may not stand still, must spend at least half its MP and end at least one hex closer to its home edge if it can, and surrenders after two turns it cannot. Core does not make the building rules optional.

### 2026-12-21 (CR-LOS-CAP-LEGATE) - The line-of-sight cache keeps two generations of 50,000, and Legate's memo keeps four numbers a state (REVIEW PENDING (higher-level model))
The owner, 2026-12-21: "Lets cap the LOS Cache, and then do some testing of the larger games. If its all kosher we'll merge."
Built: (1) `Battle::los_memo` + new `los_old` (`move_eval.rs` `pair_info`, `insert_line`): when the newer map reaches `LOS_MEMO_MAX` = 50,000 (was 250,000, emptied whole) it becomes the older map and the previous older one is dropped; a line found in the older map moves back. At most 100,000 lines (about 19 MB) are held; the recorded reuse (CR-REUSE-TABLES) keeps 73.0 % of a possible 73.6 % at 16v16 and all 81.4 % at 32v32. (2) FOUND by watching the heap inside a turn: from about turn 5 a 32v32 battle's heap rose to 290-583 MB DURING a turn while only about 80 MB was live between turns (so a process peak 6 times what the battle holds). A heap profile at that peak put 58 % in Legate's `Unit::rows` memo, one whole `Candidate` (with a hex string) kept for every unit, foe, foe position and option, of which `combine` and `adjust` read four numbers. It now keeps those four (`Cell`) and its key packs the hex label into one number (`pack_label`).
Measured (32v32, 60x60 rough, 14 turns): peak heap in a turn 583 -> 410 MB, process peak 611 -> 422 MB, wall time the same (156.8 s against 158.9 s). All 68 reference battles identical.
Left: the rest of that spike is the same memo (it grows with units squared times options and is freed at the end of the turn): 64v64 on 99x99 still peaked at 1.46 GB before the Legate change.

### 2026-12-21 (CR-REUSE-TABLES) - How often the caches are reused, a flatter movement table, and a table cache of 50 (REVIEW PENDING (higher-level model))
The owner, 2026-12-21: "Measure reuse" and "and go ahead and flatten the movement table." (and on capping: "a max cache size ... Would still need to test to see how often things are reused first.")
MEASURED: every access of the three speed caches was recorded in a 16v16 battle (6 turns, 99x99 rough board) and a 32v32 one (3 turns), then replayed offline against cache sizes under true LRU, two generations (a new and an old map; a hit in the old one moves to the new) and today's empty-when-full. The recorder was temporary and is not in the repo.
- Movement tables: 38,415 accesses, 50.5 % could hit at best. A table is reused only after 400 to 800 OTHER tables, so a cache of 400 hit 2.0 % (0.8 % at 32v32), 100 hit the same, and 800 hit 50.5 % (LRU and two generations alike). Today's cache of 400 holds a fifth of a big battle's heap for almost nothing.
- Line-of-sight answers: 73.6 % at best (81.4 % at 32v32); today's cap of 250,000 is never reached in these runs (159,000 distinct); a two-generation cap of 50,000 would give 73.0 % (16v16).
- Line shapes: 85 % at best; 26,000 distinct shapes, all kept by a cap of 20,000 with no loss under LRU.
BUILT: (1) `MpMap` in `pathfinder.rs`: the three nested maps of a movement table (`entries`, `psrs`, `hazards`) keep their inner maps (2 to 6 entries) as one short array in insertion order, with the same lookups and iteration order, instead of an `IndexMap` each; (2) `best_keys` is filled only when the table keeps its parents (only `path()` reads it, and `path()` needs parents; the battle's cached tables never have them); (3) `TABLE_MEMO_MAX` 400 -> 50.
RESULT (16v16, 6 turns, live heap at turn 6): 271 MB (start of this work) -> 225 (flat line shapes) -> 138 (flat tables) -> 80 (cap of 50). Turn time unchanged, and the flat-shape slowdown of CR-FLAT-LINES did not appear with the flat tables (turn sum about 19.5 s against 19.9 s at a cap of 400; the run-to-run spread is about 3 s). A cap of 1,000 (50 % hits) gave no measurable speed-up and cost 14 MB more, so it was not kept. All 68 reference battles identical; pathfinder tests (`stage2_pathfinder`, `lateral_moves`) pass.
Not done: the line-of-sight answer cap (the measurement supports a two-generation cap near 50,000, memory about 10 MB against up to 47 MB), a longer battle than 6 turns, the full `--full` run (left for the merge).

### 2026-12-21 (CR-FLAT-LINES) - Line-of-sight line shapes are kept flat: about a fifth less memory, same results (REVIEW PENDING (higher-level model))
The owner, 2026-12-21: "Flat storage, go ahead." (after CR-STRESS-1 found the shape cache was the largest and uncapped part of a long battle's heap).
Cause: `los::hex_line` kept every traced line shape as a nested list (one small Vec a step), so a cached shape cost about ten times its data, and each call copied the whole nested list.
Built: `los.rs` `Shape` (one i16 array of every step's hexes plus where each step starts) and `HexLine` (the line moved into place, steps read as slices); `hex_line_flat` is the new call and `trace_los_path` (the hot caller) uses it; `hex_line` keeps its old nested answer for the four other callers.
Measured (16v16, 99x99 rough board, 6 turns, one seed, alternating runs, 6 each): live heap at turn 6 271 -> 225 MB (the cache fills toward a cap set by the board, so the saving grows with a longer battle). Time: one cached line lookup 19x faster in isolation (a loop of 400,000 calls); in the whole battle deployment was about 4 % faster (55.9 s against 58.1 s) but turns 4-6 about 18 % slower (turn sum 23.6 s against 20.0 s), and the cause is NOT found (the stack samples show no line-of-sight lookup as a hot spot in either build; the allocator's trim setting did not clearly explain it). Total 79.4 s against 78.1 s, inside the run-to-run spread of about 5 s. Results: all 68 reference battles identical.
Open: whether the turn slowdown is real at 32v32 and over 10 turns; the other two caches (backlog 2d).

### 2026-12-21 (CR-BIG-LABELS) - Hex numbers can grow past two digits, so a 16x16 stitched board plays; the map draws numbers only in view (REVIEW PENDING (higher-level model))
The owner, 2026-12-21: "By fix, I mean allow more then 2 diget hex numbers. I want my 16x16 board." and "Also might want to have a field of view limit to hex numbers being displayed if that doesn't exist already."
Cause (CR-STRESS-1): a hex label was always four digits, CCRR. `stitch_boards` built a board past 99 hexes either way with only a warning, its labels ran the digits together ("64100"), and deployment died parsing them. The old labels also COLLIDED: the answer key's 128x102 stitch holds 13,050 hexes, not 13,056.
Built: `hex_geometry::label_of(col, row)` and `split_label` are the one place that knows the shape: "CCRR" while column and row are both under 100 (every existing label, saved game and board is unchanged), otherwise both padded to the wider width ("048510", "256272"; then eight digits). It is a pure function of the coordinates, and the length says where the column ends. Used by `hex_label`, `parse_hex_label`, the stitcher, edge and band hexes (orchestrator, deployment), the zone boxes, the Princess helpers and the pages' `parse` / `hexName` (play_map.js, mapview.js, tabletop.js). The stitcher's warning is removed. `.board` FILES stay four-digit (the MegaMek format). The flat map's hex numbers are drawn only for hexes in view and only while a number is readable (under 1.6 map units a screen pixel, at most 2,500 at once), redrawn after each pan and zoom: a 256x272 board draws 0 numbers zoomed out (it would have drawn 69,632) and about 470 zoomed in.
Checks: all 68 reference battles identical; `core/tests/big_labels.rs` (new: round trip at every width, the 16x16 stitch holds 69,632 distinct hexes); `check_web_ui`, `check_web_tabletop`, `check_web_lab` pass; `tests/stage1.rs` `stitched_boards_match_python` compares boards past 99 by size only (the key's old labels), the other two stage1 tests fail the same way without this change (map files missing here). The three crashing boards from CR-STRESS-1 now play: 96x102 in 4 s, 48x510 in 6 s, 256x272 in 123 s (deployment 122 s: board area, backlog 2d). NOT done: a browser check for the number limit (tried by hand, see above), and the full `--full` run, left for the merge.

### 2026-12-21 (CR-STRESS-1) - Stress test: how big a map, how many units (measurement only, no code changed)
The owner, 2026-12-21: "Axis 1 is number of maps. Lets find out how big of a map area the game can run. Axis 2 is number of units. Same number on each side, at what point does the engine give up. Use mirrored forces." and "keep track of time per turn."
Method: native Rust engine (not the browser build), Gladiator both sides, `Scenario::from_settings` then `start_battle` / `play_on` with the `Marks` hook stamping each turn's start; one battle a size, seed 1, 4-core container. Forces: the 12-'Mech MIXED list of `tools/hydra_scenarios.py`, repeated, the same on both sides. Boards generated flat or "rough" (12 % woods, 10 % hills). Home-edge deployment.
**Axis 1, map size (2v2, 15 turns):** every size up to 99x99 (9,801 hexes) runs: 4.1 s total flat, 4.6 s rough, 55 / 165 MB. Time goes into deployment (3.3 s at 99x99 against 0.05 s at 32x32), turns stay at 0.05-0.1 s. A plain board 100 wide or tall is refused at parsing (hex labels are CCRR, two digits each). A STITCHED board past 99 either way is built (with the existing warning) and then PANICS in `deployment.rs:53` (`parse_hex_label`: "Expected a 4-digit 'CCRR' hex label, got '01100'"). Stitched 5x5 (80x85) and 6x5 (96x85) of 16x17 sheets play; 6x6 (96x102), 3x30 (48x510) and 16x16 (256x272) crash. Cause: the label format has one width; the stitcher has no matching guard.
**Axis 2, units a side (99x99 rough board, 10 turns up to 64, 3 turns above):**
| a side | deployment | avg turn | peak memory |
|---|---|---|---|
| 1 | 1.4 s | 0.01 s | 52 MB |
| 4 | 4.8 s | 0.21 s | 201 MB |
| 8 | 28 s | 1.3 s | 383 MB |
| 16 | 51 s | 3.1 s | 521 MB |
| 32 | 111 s | 9.6 s | 844 MB |
| 48 | 164 s | 23.6 s | 1.2 GB |
| 64 | 247 s | 38.7 s | 1.8 GB |
| 96 | 377 s | 55 s | 481 MB (3 turns) |
| 128 | 488 s | 122 s | 584 MB (3 turns) |
| 192 | 787 s | 444 s | 713 MB (3 turns) |
The engine never gave up: no crash, no error, up to 384 units. It only slows, and turn time rises with force size faster than the square of the unit count (about 2.2 power from 8 to 64 a side, steeper above), so a 100-turn battle at 192v192 would take about 12 hours. Memory is not the limit: it grows with turns played (32v32: 322 MB at 3 turns, 844 MB at 10), so the battle record is the cause, not the unit count.
Backlog: stitched-board crash (Section 1), speed and memory ideas (Section 2d).

### 2026-12-21 (CR-SOUND-TURN-VOLUME) - The facing tick is the footstep clip, shorter and quieter; sound starts at the level he found loud enough (REVIEW PENDING (higher-level model))
The owner, 2026-12-21: "at 100% volume and 66% volume on my computer the sound was loud enough for me. Adjust as needed. And yes, the turn needs it's sound updated."
Causes: (1) the list kept the facing tick as the browser-made thump the clip replaced for walking, so turning sounded like another machine; (2) the Menu level starts at 25 % and `sndLevel` squares it, so a new page played at 6 % of full.
Built: `turn` in `sounds.json` is `step.mp3` at gain 0.4, rate 1.1, first 180 ms with a 40 ms fade (`dur_ms`, new in `sndPlay`); the synthesized `turn` is removed. The Menu level now starts at 100 and is stored under the new key `sndv2`, so a page that only had the old default starts at 100 (a level chosen since stays; one chosen before is reset once). A limiter (threshold -3 dB, ratio 20) sits after the master so the explosions and a footstep together cannot clip at full level; it acts only near the top. Then, the owner: "Might start it off at 50%. Gives room for people to go louder or quieter." So the Menu level starts at 50 and the curve is remapped: 50 plays at gain 1 (what he found loud enough), 25 at 0.25, 10 at 0.04, 75 at 1.5, 100 at 2 (through the limiter). Not heard in a browser by me.

### 2026-12-21 (CR-SOUND-LIST) - The sounds are a list of files, and swapping a clip runs only its own check (REVIEW PENDING (higher-level model))
The owner, 2026-12-21: "Swapping out one sound file for another shouldn't really require full checks. Its kind of the same thing as loading a different mech." / "we need to be able to iterate faster on sound. Probably take your list of likely sounds and have most of them just play a really short 'Blank' sound file until we can fill them in with better ideas."
Cause (what fought it): every sound was a function in `play_sound.js` (or, for the footstep, a base64 string inside it), its gap and gain were constants in the code, a clip file needed a code edit plus three build lists, and `run_checks.py` counted every file under `engine/lab/web/` as a website change, so a clip swap ran the whole website suite.
Built: `engine/lab/web/sounds/` holds `sounds.json` (the list: 50 events of INTEGRATION__SOUND_LIST.md + the 11 browser-made ones kept) and the clips (`step.mp3`, the approved footstep; `blank.wav`, a 30 ms silence). An entry gives `file`, `gain`, `rate`, `gap_ms`, `on` (engine record kinds that play it) and, for the step, its `weight` / `far` / `alternate` scaling (`sndStepVoice` reads them). `play_sound.js` loads the list and the clips when the page starts and plays what it names; a clip that does not load is silent. The synthesized footstep was removed (replaced by the clip); the menu clicks, the facing tick, the jump sounds and the three locked explosions (keeper K13, untouched) stay browser-made. The page plays `on` records through `sndEvents` (in `pbDrain`); wired to engine records: fall, stand up, water, TAG, hit, critical, location / component / unit destroyed, ammo explosion, pilot hit, melee, kick, charge / DFA, push, heat level, shutdown, restart, hazard, initiative, spot. Not wired (`"wired": false`, no single place in the code knows the moment): the weapon families, miss, structure hit, warnings, ECM, chaff, fire, mine, building, booby trap, your turn, phase / turn, dice, win / lose, online. The desktop Lab serves `sounds/` (main.rs); `build_web_lab.py` and `publish_web_lab.py` carry the folder.
Checks: `tests/check_sounds.py` (list parses; each clip exists, decodes, is under 300 KB (the blank one under 4 KB), is used; the 50 events once each; synthesized names exist; `on` kinds are real engine records; CREDITS.md names each real clip). `run_checks.py` has a level "sounds": a change that touches only that folder (and the check) runs this and the keepers guard; the public CI follows `--print-level` (the web and Rust jobs run nothing heavy at that level). The change adding the list itself is code, so it ran `--full`. A clip swap still has to be published to reach the site. Not heard in a browser by me.

### 2026-12-21 (CR-FOOTSTEP-CLIP) - The footstep is a recording, lighter for light units, faster for long moves (REVIEW PENDING (higher-level model))
The owner, 2026-12-21: "Heavy footsteps sounds good. Played faster when used by units moving more hexes, and made lighter for lighter units. Base volume needs to come out. My computers sound is at 100% to hear that effect." (and, via the sending session, that he meant louder: "should of been up ... very quiet").
Built: the approved clip (0.51 s MP3, sha256 of the MP3 checked on receipt: 11c77c00...) is `SND_STEP_B64` in `play_sound.js`, decoded once when the audio starts; the synthesized step stays as the fallback. Voice (`sndStepVoice`): rate 1.3 -> 1.0 and gain 0.5 -> 1.0 from 20 to 100 tons, +2 % rate per extra hex of the move (cap +30 %), every second step +5 % rate and x0.85 gain. Credit in CREDITS.md.
Volume cause: the old step was a synthesized thump of 70 Hz and below, which small speakers barely play, under a master that is the Menu percent SQUARED (25 % by default = 0.06 of full level); the clip carries its energy at 100 Hz - 2.5 kHz at about -12 LUFS and plays at full gain through the same master. The Menu's default level is unchanged. Test in `check_web_watch.py`. Not published; not heard in a browser by me.

### 2026-12-21 (CR-SKIP-PHASE) - Skip ends with the phase that was playing (REVIEW PENDING (higher-level model))
The owner, 2026-12-21: "The skip button in the camera controls may be too powerful. Pushed it once... the bots finished the game.... Probably limit it to just skipping one phase at a time?"
Cause: a watched bots-only game runs far ahead of its playback (nobody ever has to answer), so the page's step queue holds many phases or the whole game, and `PB.skip` stayed on until the queue was empty. `pbDrain` now notes the turn/phase of the step playing; Skip remembers it (`PB.skipKey`) and switches itself off at the first step of another phase. A game with a person in it is unchanged in effect (its queue ends at the person's next question). Test in `check_web_watch.py`. Not published.

### 2026-12-21 (CR-CLAN-NAMES) - The unit picker shows and searches a Clan 'Mech's second name (REVIEW PENDING (higher-level model))
The owner, 2026-12-21: "Clan mechs tend to have 2 different names. Both need to be shown/searchable when picking units."
Cause: the list entry (`describe::describe_unit`) read only `chassis:` and `model:`, so the file's `clanname:` line never reached the page. The entry now carries `clanname`; the Lab picker (`lab_units.js`) and the custom-unit picker (`custom_units.js`) search it with the chassis and model, and the Lab list shows it after the chassis, "Mad Cat (Timber Wolf)". The unit's id and name are unchanged, so saves, lobby and online stay consistent. Test `the_list_entry_carries_the_clan_name`. Not published.

### 2026-12-21 (CR-ARROW-BOT-HEX-SPOT) - A unit spot is not a hex spot (REVIEW PENDING (higher-level model))
The owner, 2026-12-21: "Bot would have to spot the hex, not just the unit. (Can't have one spot covering both LRM indirect fire and artillery IF.)"
Cause: CR-ARROW-BOTS let a bot teammate's UNIT spot count as a spot of the hex, but a spotter has one spot, of one thing (a unit for LRM indirect fire, or a hex for artillery). `hex_spotted_for_artillery` now counts only a real hex spot (or TAG), for bots and people alike; the bot choosers already make hex spots as their own declaration (`Aim::Hex`). Test `no_unit_spot_makes_its_hex_a_spotted_hex`. Not published.

### 2026-12-21 (CR-ARROW-BOTS) - Bots' indirect Arrow IV needs a spotted hex too; a watched bot game shows its target markers (REVIEW PENDING (higher-level model))

The owner, 2026-12-21: "same rule, keeping in mind that homing arrow iv follows a slightly different rule." and "If you're a third party observer yes. If you're facing the bot, no. Thats secret information."

- **The rule for bots:** the check that an indirect Arrow IV (or artillery cannon) needs its hex spotted (CR-OWNER-REPORTS-3) now covers every attacker, not only people. The bots spot UNITS, never hexes, so a unit a bot's spotter sees counts as a spot of the hex it stands in (`hex_spotted_for_artillery`); a unit only a PERSON's unit spots does not. A target designated by TAG keeps the homing rule (a homing round needs no spotter at a hex nobody sees, p.190, option HOMING_BLIND_FIRE, built 2026-12-06 for people and bots alike).
- **Markers:** a battle with nobody playing in it (bots only, watched) now sends every side's pending target hexes in each fed step (`strikes`); a game with a person in it never does, so the player facing a bot is not told. A third person on another side is not told either (only the asked team's own, as before).
- Reference battles: see the run in the Change Record's batch line below.

### 2026-12-21 (CR-OWNER-REPORTS-4) - No weapon sounds, artillery range lines, camera on the target hex, the bin in use, markers that stay, critical slot dice, a snapshot (REVIEW PENDING (higher-level model))

The owner's batch of 2026-12-21 (his words in each line), one cause each:

- **Weapon sounds removed** ("we should probably remove weapon sounds. Keeping AE explosions still"): the four shot sounds and the `PB.attackSound` hook's body are gone from `play_sound.js` (the hook stays, empty, in `play_playback.js`). The list of every event that could have a sound, with candidates to pick from, is `INTEGRATION__SOUND_LIST.md`; nothing is built from it until he picks.
- **Artillery range lines** ("6 hex minimum range and its 17 hex near range marked on the map when selected"). Cause: the range lines (`drawRings`) read the weapon's range table and its firing arc; an Arrow IV has neither on a unit's row (no range table) and a shot at a hex carries no arc, so nothing was drawn. Its bands are now the close shot's (minimum 6, near 7-17, then the distant shot), sent on both kinds of row, and the page outlines just the two edges, the whole board counting as in arc where no arc is given.
- **The camera on the targeted hex** ("rather than the explosion itself"): a BLAST event now carries the hex the shell was AIMED at (`a`, `events.rs`, set by the shooters whose shell scatters: a distant shot landing, a missed Arrow IV at a hex, a missed shot at a unit's hex); the playback looks at it, and at the explosion's own hex when it did not scatter. The blast look and sound are locked (keeper K13).
- **The target marker vanished at the start of the firing phase.** Cause: the engine lands the distant shots at the START of the phase, so the list a question brings no longer named them, while the explosion plays at the phase's END. A marker the new list leaves out is now kept ("lands now") until its blast plays (`pbStrikeLanded`), and leaves with the phase if none does.
- **Ammunition: the grid named the wrong bin** (Standard / Homing / Standard / Homing, Standard chosen, the first Standard bin empty). Cause: the bin shown as in use was the first live bin of ANY round (`auto_bin` over all bins; for a shot at a hex, the first bin when none was picked) while the shot is drawn from the bins of the round chosen. `ammo::bin_to_draw` is now the one choice, made as `take` makes it, and both rows name its bin. (The pick handed on to the next bin of the same round is the 2026-12-20 change, CR-OWNER-REPORTS-3.)
- **Critical hits: the slot is rolled as the tabletop does** ("1D6 Upper Lower + 1D6 which slot with rerolls"): a torso or arm rolls the block (1-3 upper, 4-6 lower) then the slot, both dice again on a slot that cannot take the hit, one die when only one block can; a head or leg one die. Every die is written in the report ("Center Torso slot roll: 1D6 5 (lower block), 1D6 3 (slot 9)"). Cause of the old report: one die over the number of slots that could take the hit ("1D7"), a line only the verbose log showed. THIS CHANGES THE DICE: `check_rust_reference.py --update` ran.
- **Snapshot** (Menu > Troubleshooting): one file of now: device and build, the page's state, units, camera (flat view box or the 3D numbers), the graphics chip and renderer settings and counts, whether the context is lost, a picture of the 3D canvas with its average colour (a green screen shows as green), the map's marks, recent errors and the game file.
- **Markers audit** (answer, nothing built): shown on the map: fire, smoke, minefields, remote C3 sensors, Nemesis pods lying in hexes, ECM and Active Probe fields, pods stuck to units, spotted units, a player's own distant shots (since 2026-12-20). Not shown (the page is sent no record of them: `history::effects` lists none): limbs lying on the ground (`limbs_on_ground`, usable as clubs) and chaff clouds (`chaff.clouds`). Not checked: wrecks, rubble, broken ice, TAG-designated empty hexes.
- **Tests:** `owner_reports_1220.rs` (the bin in use, the critical dice, the blast's aim); `entry_route.rs` earlier today; keeper K13 in `check_web_watch.py`.

### 2026-12-21 (CR-ENTRY-FACINGS) - Entering the board: the destination offers the facings of every entry that reaches it (REVIEW PENDING (higher-level model))

The owner, 2026-12-21: "Entering the battlefield. Trying to end up in 0312 which is a level 2 hill. Can enter from 0111 or 0113. The difference is final facing. For entering the battlefield the route is only considering 0111 as an entry point and is not giving the turn arrow in the destination hex. Since there are no waypoints on the map selected by me yet, the engine should be presenting both options as valid."

- **Cause (one):** tapping a hex for a unit walking on sends it to the engine as the first waypoint (the page's `pickDest` / `setWay`), and the `way` query searched on from ONE start only: `drawn_route::entry_chain` kept the cheapest (edge hex, facing) that makes the route. The options at the destination were that start's alone, so a facing only the other entry arrives in was missing, and when the cheapest entry left no MP there was no turn at all (so no arrow). The lit options (`move_options::entry_options`) already counted every entry, which is why the hex was lit but its facings were not.
- **Fix:** `drawn_route::entry_chains` returns every start that makes the route, cheapest first (`entry_chain` is its first); the `way` query (`play_session.rs`) merges the options of all of them, one per (hex, facing, mode), the cheapest start's on a tie, each with its own legs. `finish_entry` (the confirmation and the walk) already tried every start, so the route walked is the one of the facing picked.
- **Test:** `entry_route.rs` `a_destination_offers_the_facings_of_every_entry_that_reaches_it` (every lit walk hex: the `way` facings include all the lit facings; before: hex 0215 offered only N of the lit N and NW).

### 2026-12-20 (CR-OWNER-REPORTS-3) - Weapons grid follows a map tap, explosions play once and are solid, a deep whump and a launch rumble, two camera settings, own distant-shot markers, bins that hand on, spotter fixes - REVIEW PENDING (higher-level model)

The owner's third play report of the day (his Thunder game, build 8192525f), fixed under the usual rules, one cause each:

- **The weapons grid stayed on the unit whose turn it was when he selected another.** Cause: the fire step has two taps that select a unit, and only the chip's (`chipTap`) knew the fire order's "pick any unit still to declare" (`foSelect`); the tap on the unit on the map (`unitTap`) fell through to "last tapped", which changes the Last line but not the fire screen. Both now call `foSelect`. The other panels (Unit, Weapons and To-hit pages) already follow the unit last tapped; nothing else was found that kept the old unit.
- **12 explosions where at most 6 were possible.** Cause: a declaration's records reach the page twice: in its declaration item (`decl_item`, played by `pbHexBlasts`) and again in the replay step that follows (which holds every record since the last step, played by the end-of-phase branch). Every blast written during a declaration (a shot at a hex, a mortar ripple) therefore played twice. The engine now numbers each record it sends ("x", `history::event_with_index`) and the page plays a number only once (`pbNewBlast`). The stray pops heard when no one fired (reported last night) most likely had the same cause: the other side's ripples replayed in a later step; no other source of a pop without a shot was found.
- **No blast radius seen for artillery.** The size was right all along (the damage area, drawn 2.7 hex radii for a shell with splash); the camera was elsewhere and the far hex a few pixels wide (CR-BLAST-VISIBLE, already merged). The owner has since seen the bigger blasts.
- **Blasts too transparent** ("about a 2, we need a 7"): the fireball now holds full strength for the first 45% of its time and fades after, with the outer ball at 0.8 and the middle at 0.95 of that.
- **The explosion sound a "whump", not a "rap"**: the big blast has no crack or noise above 220 Hz; two deep sines (95 and 56 Hz, falling) under a 40-50 ms soft attack, and a rumble of noise low-passed from 220 Hz down to 50 Hz. **Jump sound a launch, not a bottle rocket:** a held roar under 180 Hz, a sub tone, and a rough crackle in the low mids that stutters 31 times a second; no hiss or whistle.
- **Camera follows is two settings** (one for a game watched, one for his own): the Menu's View section has one row with two toggles ("Watching", "My games"); the playback bar's button changes the one that applies. Cause of "the controls pop up too quickly": the only place the setting lived was the playback bar, which shows only while an action plays and hides when it ends, so there was nothing to reach in time; the Menu row is always there.
- **Markers for his own distant shots** (he asked for them after the secrecy fix): the questions put to a team now carry that team's own pending shots (`strikes`, `artillery::strikes_json`), and the map draws a cyan reticle on each target hex with a tooltip (who, weapon, turn it lands). Only the asked team gets them: not `board_state`, which every page and watcher receives, not the log, not the events.
- **Ammunition bins hand on.** Before: a picked bin that ran empty simply stopped deciding (the weapon went back to the mode or the automatic order, which could pick another KIND of round by value). Now the pick moves when the bin empties (`ammo::take`, `next_bin_after`): to the next bin of the same round (munition and kind), else the first bin of the next kind, for every weapon that had picked it. Bots already draw by their own rule (the fewest shots left among the bins of the round chosen, then any) and were not changed.
- **A prone unit's Commit reads "Stand still"** (it said "Stay prone"); Stand up is the context button 1, as it already was, and a prone unit stays down unless it is pressed.
- **A click outside the combat report closes it**, and only that (a capture-phase click handler: the click does not also select a hex or unit). **The Report button opens the log at its newest lines** (it opened at the start of the latest phase).
- **"Indirect fire through a spotter" +2 where +1 was right.** Cause: a spot is declared as one that also fires (+1 to the spotter's own attacks and to the fire through it, Core p.70) and cleared when the spotter's slot ended without a shot, but a spotter that HELD FIRE took an earlier branch that never cleared it. It now does (`spotter_holds_fire`). Page 70 also gives the spotter's movement modifier (0 standing still), the +1 indirect and the terrain on the spotter's line, which the code already had.
- **Arrow IV at a hex that is not spotted.** Core p.182: an Arrow IV is fired at a hex. The code let a unit spotted the ordinary way make its hex a spotted hex. Now the hex has to be spotted itself (the Hex page's "Spot this hex") or the unit hit by TAG (the owner's 2026-12-06 call stands for TAG). In the unit-target path the same holds for a person's artillery; the bots spot units, never hexes, so their unit spots still count (a question for the owner). **Page numbers in the log:** the page now drops rule citations and rulings' dates from every log line as it arrives (`noRefs`), and the Arrow IV lines no longer carry them in the engine either; the engine's other lines keep theirs for the code.
- **Kick and a damaged leg actuator** (the owner's question): Core p.66 (Critical Hit Effects): a foot actuator +1 to kicks, an upper or lower leg actuator +2 to kicks and half damage to kicks, each; the code applies exactly that to both legs' kicks (`physical.rs kick_options`), so no change; the owner's save could not be opened (the base64 was damaged: gzip CRC error), so what he saw is not reproduced.

Tests: `engine/core/tests/owner_reports_1220.rs` (bin hand-on, spotter holding fire, hex spot versus unit spot), `check_web_watch.py` (play-once, solid blast, two follow settings), `check_web_fireorder.py` (map tap selects). Reference battles: see the merge note below.

### 2026-12-20 (CR-BLAST-VISIBLE) - The explosion of a strike on a far hex is seen: the camera goes to it and it has a smallest size - REVIEW PENDING (higher-level model)

The owner (relayed 2026-12-20, build 8192525f, Firefox, 1920x936, 3D tabletop, 32x17 board): the blast of Arrow IV fire at distant targets "looks very, very tiny". **Size checked:** the drawn radius is in hexes and matches the damage area: a shell with splash (Arrow IV, 20 in the hex and 10 to the six next to it) is a blast of radius n = 1, drawn 1 + 1.73 n = 2.73 hex radii, which is the far edge of the ring of struck hexes (`blastPieces`, both the 2D and the 3D view use the same pieces, scaled by the hex's own screen size at that hex). **Cause:** the size was right but the hex was not: a distant target lies 18+ hexes away, a hex there is a few pixels wide in the 3D view, the camera was left where the last action had put it, and the blast faded fast. **Fix** (`play_playback.js`): the camera turns to the first explosion of the phase's end (when Camera follows is on) and settles before the blasts play; a hex radius is never drawn below `PB_BLAST_MIN_HEX` (16 px); the big blast fades more slowly (opacity power 0.8, was 1.5). Check: `check_web_watch.py` draws a radius-1 blast and measures it. Not done: a blast cannot be shown larger than its true area; the owner can zoom in on the strike.

### 2026-12-20 (CR-DISTANT-SECRET) - A distant artillery shot's target stays secret until it lands - REVIEW PENDING (higher-level model)

The owner (relayed 2026-12-20, on build 8192525f): "Fired Arrow IV's at distant targets. I am fairly sure the rules say to keep the target hexes secret until the attack arrives. Can you confirm that the other team's log does not contain that information?" **Rule:** Core p.182 (Arrow IV, Distant): the player announces the distant attack and "secretly" records the target hex; it lands in the Ranged Attack Phase of the next turn. Total Warfare and Tactical Operations were not needed: the Core text settles it. **Found: the log DID leak it.** **Cause:** the announcement was written into the one shared battle log (`artillery::announce_at`: "fires DISTANT at hex 0508 (N hexes ...)") and every viewer's combat report prints the whole log at the end of the fire phase, the turn BEFORE the shot lands; the same hex was also in the "[Ranged] ... (hex X is in its torso's arc ...)" line of a hex declaration, and a distant shot at a UNIT named it in the "[Ranged] A -> B: range 21, base TN ..." header and in the declared-attack data (`decl_math`) that draws the other side's attack line. **Fixed:** the announcement says "fires DISTANT (target hex secret until it lands ...)"; the torso-arc line says "the secret hex"; a declaration made only of Arrow IV weapons at 18+ hexes logs "A -> a secret target (a distant shot, p.182)" with no name, range or number; a distant shot at a unit adds no declared attack. The hex stays in `pending_artillery` (the engine's own state) and the landing line names it, as before. **Checked and clean:** events (no event is emitted for an announcement), the map (`effects` carries fires, mines, smoke, pods and sensors, no pending shots), the declared-hex lists (`hex_declared` never held a distant shot), a bot's inputs (`princess_artillery` reads only its own team's pending shots), saved games and the online relay (they carry the player's own answers and the same step logs, now without the hex). **Not changed:** the person's own page no longer lists their pending shots' hexes in the log (they chose them; a marker for their own pending shots would be a new feature). A spectator sees the same masked log as the players. Check: `engine/core/tests/distant_secret.rs` (the announcement line and the events do not name the hex; the shot keeps it). The masked unit-target header is not exercised by a battle test: no reference battle fires a distant shot.

### 2026-12-20 (CR-MINE-REPLAN) - A mine that goes off stops the move so its player can plan again; mines and fires were never met on a flat board - REVIEW PENDING (higher-level model)

The owner (relayed 2026-12-20, "Yes, build it"; his design: "Animation plays when the mines go off, and the player is then given the option to replan their move from their current location after hitting the mine"). **Rules:** Core p.156 (Minefield Support) has the minefield attack at once when a unit enters its hex along the ground (a jumper only if it ends there) and says nothing about the move stopping; Total Warfare has no minefield rule on it. So the stop is the owner's call, kept as a switch, `MINE_HIT_REPLAN` (default on; Options tab). **Root cause found on the way (a bug, not a symptom):** `walk_path` returned at once on a board with no PSR terrain or when the picked path asked for no PSR, and a mine or a fire is met only by `hazards::enter_hex` inside that walk, so on a flat board **no minefield ever attacked and no fire ever burned a walker**. It now walks hex by hex whenever the board has a minefield or a fire (`met`). No reference battle has either on a walked path: all 68 are unchanged. **Replan:** `walk_path` stops at the hex where a mine HIT (`Battle.mine_hit`, set in `hex_munitions::trigger`) and `orchestrator::mine_replan` asks again with the MP left, exactly as after a stand-up (`choose_movement(.., Some(left))`): a person is asked, a bot chooses; another mine on the new leg stops it again; a fall in the new leg goes to the usual stand-up and re-plan; a destroyed, fallen or bogged unit stops as before. The legs are one move to the pages: one MOVE and one MOVE_PATH. **Page:** `pbMove` plays the mine burst as the piece steps on the hex (the rest of the explosions still wait for the phase's end). Check: `engine/core/tests/mine_replan.rs` (a flat board mined in every hex: mines hit, the move stops and picks again; switch off: none), plus the 68 reference battles.

### 2026-12-20 (CR-SOUND-MECHANICAL) - Sounds: switch and relay clicks for the player's actions, heavy footfalls and weapon reports for the machines - REVIEW PENDING (higher-level model)

The owner (relayed 2026-12-20): "Case of actions the player does that create sound need to have a more mechanical industrial/military controls sound. Sounds the mechs make need to portray the scale of what are very large weapons of war." **Found first:** there was no alternative sound set or board (`SND_FILES` is empty; every sound was a synthesized placeholder), so the existing synthesis was reshaped; no sound files added. **Player actions** (`play_sound.js` `sndClick`): a click is a 14 ms band-passed noise tick over a tiny tone (the contact), with a low knock for a relay: `select` a crisp 3.4 kHz contact, `reselect` a double contact, `press` a relay clunk (2.2 kHz click, 150 Hz knock), `toggle_on` a lever click then a seating clunk, `toggle_off` the reverse (seat first, lighter click after). **Machines:** `sndThump` (step, turn, land) is now a 70 to 24 Hz sine with a 42 Hz sub tone under it, a low-passed noise crunch and a metallic clank, 0.3 s long (a turn 0.4x loud and 0.6x long; a landing a third lower and 2.2x longer); the jump-jet roar is a third lower and louder; mine bursts are lower and longer. **Weapon reports** (new: `PB.attackSound` was an empty hook): `shot_energy` (falling charged whine plus a deep thump), `shot_cannon` (75 Hz boom, crack, metal ring), `shot_missile` (hiss and rolling whoomp), `shot_mg` (six knocks), picked by the weapon's name as each attack line starts. Explosions keep the size scaling of CR-BLAST-SOUND-SIZE. Not done: no sound for a hit landing (the page shows hits at the phase's end by blast and bars only). Check: `check_web_watch.py` builds every sound on an offline audio context.

### 2026-12-20 (CR-BLAST-SOUND-SIZE) - Explosion length and sound scale with the blast; mortar / MRM ripple is a fast run of pops - REVIEW PENDING (higher-level model)

The owner (relayed 2026-12-20): "Booby trap should also take a bit longer to play its animation. Bigger boom takes more time to spread out ... Artillery strikes ... are going 'Pop'"; "The smaller explosions from Mortars and MRM's should be a fast ripple of pops to match the animation." **Cause:** `blast_big` ignored the blast's size (one fixed 0.7 s boom for a shell and a booby trap alike) and the animation length was fixed per style. **Size measure:** the BLAST event's radius `n` in hexes (artillery 0, or 1 with splash; a booby trap 3). **Mapping** (`play_playback.js` `pbBlastLen`, `play_sound.js` `blast_big`): the animation lasts 900 ms x (1 + 0.25 n) (900 / 1125 / 1575 ms); the sound's length scales by the same factor, its pitch drops by 1 / (1 + 0.12 n), and the noise crack grows louder with n; a second deep sine (52 Hz) was added for the low end, and the base boom is longer and louder than before, which is what made artillery a "pop". **Ripple:** eight short pops, `PB_RIPPLE_N` / `PB_RIPPLE_GAP`, the same count and spacing in the animation's bursts and the sound. Check: `check_web_watch.py`.

**Stray pops (asked: "I heard pops when I didn't fire"): NOT FOUND, no change made.** Checked: a blast sound plays only from `pbBlast`, which is fed only BLAST events and the area-effect / artillery / homing hits of ATTACK events, so it cannot play without an explosion in the battle (flight-time artillery was ruled out: the owner used on-map, close-range fire). The other sounds a pop could be: the movement thump (`step`, one per hex moved, any unit, the owner's own too) and `turn`, and the selection and button ticks (`select`, `press`). The likeliest is the footsteps of the opponent's move. Needs the owner to say in which phase it happened.

### 2026-12-20 (CR-BLAST-TIMING-PLACARDS) - Explosions play at the end of the attack phase; placards take a home spot and step aside - REVIEW PENDING (higher-level model)

**Explosions** (the owner, 2026-12-20: "By having them play when the attack is declared, information is being revealed early. All explosion animations need to play at the end of the attack phase, for both sides, simultaneously. Play them in declaration order, but you don't have to wait for the first animation to end before starting the next. The only exception to this is Mines going off."). **Cause:** the playback built a unit-target blast from its ATTACK event's `ok` and a hex-shot blast from its BLAST event while it showed the DECLARATION, so a hit or a miss was on screen before the phase resolved. **Fix** (`play_playback.js`): `pbAttack` and `pbHexBlasts` only queue the blast in `PB.pend`; booby-trap blasts (they arrive with the phase's resolution steps) join the queue; the phase's end step plays the whole queue with `pbBlast(list, PB_BLAST_STAGGER)`: each starts 250 ms (at 1x) after the one before and does not wait for it. A mine plays in its move step (`pbMineBlasts`, also for a moving unit's own step, which showed none before). `check_web_watch.py` plays the sequence on the live page. **Asked and answered, nothing built:** (1) booby traps DO emit a BLAST (`booby::detonate`, big, radius 3) and now play with the end-of-phase queue; (2) after a mine hit the move simply goes on (`orchestrator.rs` ~971 stops the route only for a destroyed, fallen or bogged unit): the player is NOT offered a replan from the hex the mine was in; (3) artillery scattering off the board does nothing: `artillery.rs` ~119 (distant rounds), `attack_resolution.rs` ~1163 / 1178 and `hex_attack.rs` ~908 log "off the board, no effect", and no BLAST is emitted. The Core Rulebook's Attack Scatter text (p.181) says an attack that strikes a hex off the battlefield has no effect on it, whatever its radius, so this matches the book.

**Placards** (the owner, 2026-12-20: they should prefer an intersection of three hexes, hop out of the way of a selected hex, never cover their own unit's hex or each other). **Cause of the old look:** `placeCard` only tried rings around the base. Now `PL_HOMES` lists the corners where three hexes meet (nearest first, lower left first, the unit's own hex's corners left out: a placard centred on one would cover the unit's own hex) and `placeCard` tries them before the rings; the hex now selected (`UI.last` hex, `UI.pickHex`) is a blocked circle, so a placard covering it takes its next spot and comes back when the selection clears (a redraw: no slide). Own hex, other units and other placards stay hard limits (cost 10000). At a far zoom, where a placard is wider than a few hexes, no near corner is clear and the placard falls back to a farther corner or the old rings. `check_web_view.py` checks a home spot and the hop.

### 2026-12-20 (CR-MEKBAY-MAIN-SITE) - MekBay custom units are on mekbay.com: the pointers to next.mekbay.com removed - REVIEW PENDING (higher-level model)

The owner (relayed 2026-12-20): MekBay's custom units feature is now live on mekbay.com. The Accounts window and the Manual no longer send players to next.mekbay.com. **Fetch hosts checked:** the page's only MekBay connection (`custom_units.js` `MEKBAY_WS`, and the CSP `connect-src`) was already `wss://mekbay.com/ws`, so nothing there changes. `tools/make_mekbay_units.py` still reads the unit catalog from `next.mekbay.com/online-assets/generated/` (a build-time source for `mekbay_units.json`; both hosts answer for that path, but whether the two catalogs carry identical unit ids was not compared), and `CREDITS.md` names that address: left as they are.

### 2026-12-19 (CR-MEKBAY-WORDING) - MekBay link no longer called experimental; the stale CSP line fixed - REVIEW PENDING (higher-level model)

The owner, 2026-12-19, asked whether the MekBay link had worked on the real MekBay: "Yes, it works". The Manual no longer calls it experimental, the `custom_units.js` header says it was tried on the real server, and the Accounts window's "Trust but verify" note no longer says the pages have no Content Security Policy (they have carried one since 2026-12-17). Wording only.

### 2026-12-19 (CR-MANUAL-MM-VERSION) - Manual: Princess and Caspar show the MegaMek version they follow - REVIEW PENDING (higher-level model)

The owner, 2026-12-19: "princess and CASPAR could just use the MM version they come from instead of the date." `manual.js` `BOTS`: both say "MegaMek 0.51.01.14 (checked up to date against it on 2026-11-25)", from the wellness check recorded in this file (2026-11-25, session 36: both clones current against `v0.51.01.14`; before that read from MegaMek main `0cc7d65` and `7fa46c5`, commits, not releases). This text is by hand: **update it when a later wellness check is done.** The other four bots keep the build's date. Nothing records a MegaMek version after 0.51.01.14.

### 2026-12-19 (CR-MANUAL-TAB) - The Manual tab on the front page - REVIEW PENDING (higher-level model)

The owner, 2026-12-19: "The 5th tab on the front page. Put it to the left of units. 'Manual' Gives a description of the features in BattleROM, how they're supposed to work. Controls, and descriptions and sources for the bots (Including the last time they were updated.) Units is still the primary tab that is open when you load the page." and, for the layout, "Build it that way": one page of short sections, each a heading that opens on tap, closed but the overview.
- **Built:** `engine/lab/web/manual.js` (the sections, written from the current code; native `<details>`, so find-in-page searches closed sections), a `page-manual` section and first tab in `index.html`, `.man-*` styles in `lab.css`. Sections: overview (open), Units tab, Map tab, Options tab, Results tab, playing and watching, controls (desktop and phone), the map views and overlays, online play, saving and files, troubleshooting, the six bots (description, source, last updated), credits. Features and controls only, no rules text.
- **Bot dates:** not typed: `tools/make_manual_dates.py` takes the date of the last commit that touched each bot's code (`BOT_FILES`: add a new bot's files there); `tools/build_web_lab.py` writes it into the site as `manual_dates.json`, `publish_web_lab.py` expects it. A page served without a build says so. Hydra's date moves by itself when its code does.
- **Also touched:** `engine/lab/src/main.rs` (the desktop Lab's page list), `make_lab_demo.py`, `lab_results.js` (the problem report's tab list). A new bot needs: its entry in `manual.js` `BOTS` and `BOT_FILES`.
- **Custom units section** (the owner, 2026-12-19: "Is the ability to use custom units mentioned in the manual?"): added: files, Mordel.Net, MekBay, the Source menu, editing, how they travel with a game, the keys.
- **Test:** `tests/check_web_manual.py` (in `run_checks.py`'s web list): desktop and phone size, Manual first and Units still the page that opens, sections closed but the overview, headings open, six bots with sources and dates, no sideways scroll on the phone.

### 2026-12-19 (CR-DEBUG-RESET) - Debug info: a one-time reset of the saved choice - REVIEW PENDING (higher-level model)

The owner, 2026-12-19: "debug info should be off by default in the next publish", then "Add the reset". **Cause of what he saw:** nothing was on by default (`play.js` `O.dbg` has been off since 2026-12-15); each browser remembers the toggle (`bm_dbg`), so a browser that once turned it on kept it on. **Built:** `play.js` clears `bm_dbg` once and notes it (`bm_dbg_reset`); a toggle after that is kept. Debug info, widget labels, the recorder and the help notes all start off; the Verbose rules setting is a rule, not a display, and is unchanged. **Test:** `tests/check_web_watch.py`.

### 2026-12-19 (CR-DUKE-SHUTDOWN) - Duke shuts down and restarts as MakaMek's bot does, through the person's shutdown - REVIEW PENDING (higher-level model)

The owner, 2026-12-19, on the list of Duke's departures from MakaMek: "2. We have a shutdown button for humans, may as well let the bot use it. 3. Aren't we using the books attack direction already? 1 and 4 can be left out." (3: yes, Duke uses the book's attack direction; MakaMek reads its firing arcs. It stays as it is.)
- **Built:** `duke::power_request` (MakaMek's `EndPhaseEngine`: shut down at heat 25+, or 23+ with ammunition; restart only when automatic or at a 50%+ chance) answers the same question a person's power button does, in `heat::overheat_checks` (Core p.105): the same shutdown, restart roll, log lines and events. Duke decides afresh each turn, so it keeps no held-off mark and never writes a person's choices (writing one would make its unit count as a person's). A Duke shut down by heat follows the same restart rule, as MakaMek's does.
- **Tests:** `engine/core/tests/duke.rs`: the thresholds and the 50% restart rule; a hot Duke shuts down "by choice, p.105" through a real Heat Phase and restarts in a later one. Reference battles unchanged (no Duke in them).

### 2026-12-19 (CR-DUKE) - Duke: MakaMek's bot, translated, as a sixth selectable bot - REVIEW PENDING (higher-level model)

The owner, 2026-12-19: "We have permission to kidnap makamek's bot. Who the author insists is not princess derived. ... start making a translation into our code." Then: "Creator names it Duke. Give it configuration toggles like princess. Default .5 works." and "Lets keep it code compliant with the original as much as possible. So no physical attacks."
- **Built:** `engine/core/src/duke.rs` (MakaMek's `MovementEngine`, `UnitPriorityCalculator`, `TacticalEvaluator`, `WeaponsEngine`, `WeaponSelectionEvaluator`), hooked in `gladiator_bots.rs` (target, declaration, movement, move order, roster fire order, no physical attack, no spotting). The movement estimate reuses `MoveEvaluator` with a new `FireControl::sum_all` (`princess_fire.rs`): every weapon that can fire, chance to hit x whole damage, summed, so all to-hit numbers stay the engine's. Not ported: MakaMek's LLM bot.
- **Settings:** `DUKE_BEHAVIOR` (aggressiveness 5, heat limit 5, ammo thrift 3), `DUKE_REAR_ARC_FIRST`, `DUKE_FLANK_BONUS` (config.json, config_notes.json, the Options registry's new "Duke" folder); the team window shows the three as sliders (`lab_options.js` `SLIDER_SETTINGS`). "duke" is in the Lab's bot list (`runs.rs` `BOTS`), so the website's team window offers it.
- **Found on the way (cause):** the engine's generic club pick-up (`clubs::maybe_pick_up`, run for every bot that fired nothing) made Duke pick up tree clubs instead of firing; MakaMek's bot never does, so Duke is now left out of it.
- **Credit:** CREDITS.md (MakaMek section), the About text in `index.html`, the header of `duke.rs`. Keeper K12 (no physical attacks; MakaMek's default settings).
- **Tests:** `engine/core/tests/duke.rs` (in `run_checks.py`'s cargo list): a whole battle with Duke's notes and no physical attack or club, deterministic and unlike Gladiator, the aggressiveness slider read, MakaMek's defaults, the role priorities.
- **Results:** Duke against each bot, both seatings of three mirror scenarios (`hy_duel_griffin`, `hy_4v4_lance_woods`, `hy_4v4_heavy_hills`), 20 battles a seating, seed 1, `tools/round_robin.py --bots duke,gladiator,princess,bttt` (records `2026-12-19_round_robin_duke_first_look_v2`): Duke wins 22% of the decided battles against Gladiator (26 - 94), 25% against Princess (30 - 89, 1 undecided), 45% against BTTT (53 - 65, 2 undecided), and 26 - 33 against itself (Red - Blue); its strength-left margin is -0.05, -0.09 and -0.01. A first look, not a ranking (120 battles a pair).
- **Departures from MakaMek** (owner to decide whether to match): deployment (the engine's), End Phase shutdown / restart (not built), attack side by the book rather than MakaMek's firing arcs, the enemy's return fire may twist, partial cover's leg discount; listed at the top of `duke.rs`.

### 2026-12-19 (CR-AE-EXPLOSIONS) - Explosion graphic and sound for area-effect weapons - REVIEW PENDING (higher-level model)

The owner, 2026-12-19: "Weapons that produce AE damage should have an explosion graphic when they go off as well as an explosion sound. Size should be based on the blast radius, and how the attack is delivered. AB Mech mortars and apollo mrm saturation attacks should be a ripple of small explosions. Mines also get small explosions but at ground level. Artillery, booby traps get one big explosion that expands to the radius of damage. The explosion plays when the attack arrow reaches the target taking up the linger time ... In the case of attacks that scatter the explosion plays in the hex that attack landed in." Look and sound were left to us ("Im better at judging once i have something to look at"; "a single generic animation"; mines may "go off below the ground").
- **Engine:** a new event `BLAST` (`events.rs`: what = centre hex, sub = style, n = radius in hexes, unit = who set it off), emitted where the blast lands: `artillery::area_strike` (big; radius 1 when there is splash; when the shell lands on the unit it was aimed at the event names that unit in `other`, and the page skips it because the ATTACK event already played that blast with the arrow), a homing round that strikes (`attack_resolution.rs` `homing_blast`, big, `other` = the target), `booby::detonate` (big, radius 3, on the trap's own hex), a minefield hit (mine), an airburst and an Apollo saturation volley with a surviving missile (ripple). A scatter lands in its landing hex because the event is written where the damage is.
- **Page:** `play_playback.js` `pbBlast` / `pbHexBlasts` / `pbShotBlasts` / `blastPieces` / `drawPbBlasts` (drawn after the attack line in `play_questions.js`). The explosion plays inside the arrow's linger (`pbAttack` waits for the longer of the two); a hex shot gets its own arrow from the shooter first; a booby trap or mine in a move step plays alone with the camera on its hex. One generic animation: a ball (white core, yellow, orange) that grows and fades with a shock-wave ring on the ground; big grows to 1 + 1.73 x radius hex radii, ripple is five small bursts staggered, mine three bursts rising from below the ground. Flat view: seen from above; 3D view: the same pieces lifted above the hex plane (a projected overlay, not a mesh in the scene, so a wall does not hide it).
- **Sound:** `play_sound.js` `blast_big` / `blast_ripple` / `blast_mine` (Web Audio placeholders) through the new hook `PB.blast`; they follow the Sound switch and the volume, and the page checks stay silent.
- **Mapping:** artillery (every kind, on a unit or a hex) and booby traps = big; airburst mortars, Apollo MRM saturation, area-effect weapons that hit a unit = ripple; mines = mine. The job note put Arrow IV in the ripple group; the owner's words put artillery in the one-big-blast group and these follow his words.
- **Tests:** `engine/core/tests/blast_events.rs` (in `run_checks.py`'s cargo list); `tests/check_web_watch.py` plays all three styles on a live page, checks they are drawn and gone, and that the sound hook hears each.
- **Reference list:** the new event type needed a battle that makes it: the homing scenarios (`ev_tag_homing_a/b/c`) and `cov_superheavy` do; only their saved event files changed (`--update`), every log is byte for byte the same.
- **Not done:** the shell's flight, a mesh in the 3D scene, a differently shaped blast per weapon, damage shown with the blast (what hit still shows at the phase's end).

### 2026-12-19 (CR-BUILDING-TARGET) - A building hex is a target of its own, in the first steps; the P list brought up to date - REVIEW PENDING (higher-level model)

The owner, 2026-12-19, going through the P list: "Can we target buildings separately? If not should build it in to be prepared for later." Also: P38f "lets make the switch automatic", P37c "supposed to be auto", P37d "a mode setting for retractable blades".
- **Finding (no build needed): P38f, P37c, P37d were already as he wants them.** Direct / indirect fire switches by itself (no button); `charge::declare` calls a charge off at 13+ and a person's spikes always count; the retractable blade has its Weapons-tab mode (`blade_extend`). The backlog text was stale (it still described them as open); it now says so. P35 b, c, d, e are built too (club button, vibroblade / blade / shield modes, the `bin_tie` question, the command console pilot list); only (f) starting states is open.
- **Not closed although the owner called them done:** P37a (the Weapons tab still has ONE targeting computer switch for all weapons; see the open wish in 2a-refine) and P17 (no `.MUL` force-file loader; Mordel.Net's terms unread). P21a was taken on his word (not re-checked in code).
- **Cause of "no":** a building hex was only a hex (`hex_attack.rs`): same number, nothing says it is a building, and the adjacent auto-hit of Core p.56 did not exist.
- **Built:** `HexCtx::building` (its Construction Factor from `bldg_cf`, 90 when the file gives none); a ranged attack from an adjacent hex always hits a building (p.56); the declaration names it ("building in hex ..."); a hit logs the damage it would do to the building, a cluster weapon counting its best result (p.136). **Not built:** the damage itself (buildings are passive terrain; needs C2), a third `Aim` for split fire, a building choice on the page, bots targeting buildings.
- **Test:** `engine/core/tests/building_target.rs` (in `run_checks.py`'s cargo list).

### 2026-12-19 (CR-TALL-WINDOWS) - Windows and floor bands on the exposed part of a wall beside a shorter building - REVIEW PENDING (higher-level model)

The owner, 2026-12-19: "Que up a tall window fix." then "Build it now". Earlier the same day he had seen windows on touching facings; those could not be reproduced (the old code skipped the whole face toward any building hex), so this is the other half of the same rule.
- **Cause:** `tabletop.js` skipped the entire wall toward a neighbouring building hex, whatever the heights, so a tall building's wall above a shorter neighbour's roof (open air) stayed bare.
- **Fix:** the neighbour now hides only the stretch its body covers (from its roof down by its height); every window row and floor band whose height lies outside that stretch is drawn, so also a wall under a neighbour raised on a cliff. Walls that truly touch still get nothing. Doors, trim and signs are not drawn in 3D, so nothing else had the issue.
- **Test:** `check_web_tabletop.py`: on the real buildings board no wall piece lies inside a neighbouring building's body; on a made board (a roof-8 building beside a roof-3 one) the tall one has windows above the short roof and none below it, the short one none (fails on the old code).

### 2026-12-19 (CR-MAGSHOT-AMMO) - Magshot Gauss ammo is not explosive - REVIEW PENDING (higher-level model)

The owner, 2026-12-19, asked whether Magshot ammo should explode (the open question of CR-CORE-EXPLOSIONS): "Not explosive".
- **Cause:** `equipment.json` marked the two Magshot ammo entries (`ismagshotgrammo`, `gaussrifle(magshot)ammo`) `explosive: true` (the default for ammo) while every other Gauss ammo is false; only the battle-value code carried a MegaMek override saying false, so play and BV disagreed. The table is now the single answer; the BV override is left (it agrees).
- **Test:** `component_explosions.rs` `magshot_gauss_ammo_is_not_explosive`. The backlog item `(cr-core-explosions)` is closed.

### 2026-12-19 (CR-AMS-WIPEOUT) - Every anti-missile path destroys the attack when the result is below 2; RAMS answered - REVIEW PENDING (higher-level model)

The owner, 2026-12-19: "Any form of AMS should be wiping out the attack if the cluster roll goes below 2. Is RAMS active?"
- **Cause:** two paths that work out a FIXED result (a Swarm LRM salvo against an anti-missile system, `attack_resolution.rs` and the Swarm branch of `tac_munitions.rs`) took `max(2, 12 - 4 x systems)`, clamping a result below 2 UP to 2, so with three systems (AMS + APDS + chaff) a few missiles still connected. The paths that roll (standard attack, Apollo saturation at a hex, the bots' expected-damage estimate) already tested `roll + modifier < 2` and destroy everything; laser AMS and AMS share those paths (Core p.206: "standard anti-missile system rules apply"). Streak is a fixed result of 7 by the rule (and 12 less 5 a system when an APDS joins, p.206 / APDS entry), not a roll, so it is unchanged.
- **Fix:** `ams::fixed_result(n)` is now the one place: `None` (every missile destroyed) below 2. Both Swarm paths use it and log "below 2".
- **Test:** `engine/core/tests/ams_wipeout.rs` (in `run_checks.py`'s cargo list).
- **RAMS:** the name is a BattleForce special (Interstellar Operations: "RAMS if the element carries one or more RISC Advanced Point Defense Systems"). BattleROM has no BattleForce play, so RAMS itself does not exist; the thing it stands for, the RISC Advanced Point Defense System (APDS, `isapds`, 2 slots + ammo), IS in the equipment table, is built (`ams.rs`, one APDS plus one AMS may engage the same flight), and unit files that carry it use it in play.

### 2026-12-19 (CR-CORE-EXPLOSIONS) - Component explosions checked against Core p.96: already 2 per slot; pinned by a test - REVIEW PENDING (higher-level model)

The owner, 2026-12-19 (asked to check): which explosion rule the Magshot, Silver Bullet and Improved Heavy Gauss use, and "Boosted C3 had a 'The master had to be boosted' requirement? that was dropped. And command console's tac ops effects are either superceeded or may become optional rules someday."
- **Finding (no cause to fix):** `Equipment::new` gives any explosive item with no number of its own `2 x slots` (Core p.96, "Component Explosions"), and none of the 17 explosive weapons in `equipment.json` carries a number, so Magshot (2 slots) = 4, Silver Bullet (7) = 14, Improved Heavy Gauss (11) = 22, not the older per-weapon numbers (3 / 20 / 30). `bombast.rs` and `capacitor.rs` use the same `2 x slots`. The cap (`damage_resolution.rs` `EXPLOSION_IS_CAP` = 20, base over the cap strips the last location's armor, rear armor only on a torso) matches Core p.96, so the 22 of the Improved Heavy Gauss is cut to 20 with the armor loss.
- **Boosted C3:** the engine's network check (`c3.rs`) and the Lab's editor have no rule that a Boosted network's Master must be boosted (a boosted flag only decides which ECM degrades the unit and the +5% BV); nothing to remove. No Command Console effects are coded; none were added.
- **Test:** `engine/core/tests/component_explosions.rs` (in `run_checks.py`'s cargo list): the three values above, and no explosive non-ammo item has a number other than 2 x slots.
- **Open (not changed):** `ismagshotgrammo` and `gaussrifle(magshot)ammo` are `explosive: true` in the table while the other Gauss ammo is not. The library has no Magshot text (only its stats row, p.184), so whether its ammo explodes is not settled; the BV code already treats it as non-explosive (MegaMek). Question for the owner.

### 2026-12-19 (CR-WEAPONS-LIST) - The weapons list is a window in the left wing's area; the wing shuts for it - REVIEW PENDING (higher-level model)

The owner, 2026-12-19: on PC the list "appear[s] above the left side wing and push[es] it down"; upright phone "above the active unit bar, but below the action bar"; landscape phone the same as PC. "New plan. It automatically closes the left wing, and uses the same area for its window. The left wing can be reopened, but will cover the weapons list while open. List can obviously be scrolled down. For upright phone mode, put a lower bound so it doesn't cover the action bar. Make the weapons list window background mostly transparent."
- **Cause:** the list (menu: Weapons in the fire phase, List) was a block built INTO a panel's markup (`chromeDraw`): in the left panel under the enemy strip on a wide screen, so the wing, which fills what its panel leaves, started below it and was pushed down; in the bottom panel upright, between the action bar and the Active line. A layout that depends on another element's content cannot be tuned from outside, so the old block is removed, not worked around.
- **Fix:** `#wlistbox` (play.html) is a window of its own, placed by `layoutPanels` over the left wing's area (wide: the left column below the panel's lines; upright: the left half between the top panel and the top of the action bar, so it never covers the bar). It lies under the wing (z-index 6 against 7 and 8): a wing opened over it covers it. While the list is up the left wing is shut (`UI.listSess`, `UI.wingSaved`) and the map's clear area counts the column as taken; when the list goes (the menu's switch back to Around the target, the phase leaving fire, the battle over) a wide screen's wing goes back to how it was (upright the wings close at each phase already, so nothing is restored). The window has no background and the rows are the weapons grid's own boxes, unchanged (the owner's correction, 2026-12-19: "The Text should be the same as used in the weapon's grid. Its the window background that is mostly transparent.": no added tint or shadow); only the rows take the pointer, so the map shows and takes gestures between them. The list scrolls.
- **Checked by screenshots** (the Thunder Hawk's fire question) at 1280x700, 844x390 and 390x780; paths below. **Test:** `check_web_fireui.py`: the list is shown with rows, is in neither panel, the left wing is shut, it ends above the action bar, a wing opened over it covers it, and it goes when the menu switches back.
- **Not scripted:** the wing coming back after the fire phase ends (checked by hand on the wide layout: switching back to Around the target reopens it).

### 2026-12-19 (CR-2D-ROADS) - The 2D map draws roads between the hexes, not a dot in each - REVIEW PENDING (higher-level model)

The owner, 2026-12-19, on the live build: "The 2D map didn't draw the roads." and "It had hexes with dots in them, but not the connections."
- **Cause:** `boardart.js` (the one painter of the flat map and the Lab's map preview) drew a `road` hex as a small hexagon (0.45 of the hex) and nothing else. The board export gives a hex's features by their first parameter only, so which sides a road leaves by (the exit mask of the board file, `road:1:36`) never reaches the page; the 3D tabletop makes up for that by joining a road to the road and pavement hexes beside it, and the flat painter never had that step. It is the painter, not `drawMap`: the 2D map is a canvas drawn once, so the performance work did not touch it.
- **Fix:** a road hex is now a band from its middle to the middle of each side that has a road or pavement hex beside it, with a round joint; the neighbour is looked up on the whole map (every board of the splice), so a road crosses the join of two boards. Pavement keeps its full-hex fill.
- **Other features checked in 2D:** pavement, water (ford tint and depth), magma, hazardous liquid, rough, rubble, sand, ice, woods, jungle and buildings are all painted. **Bridges are drawn in neither view** (no `bridge` in `boardart.js` or `tabletop.js`); it is in the backlog.
- **Test:** `check_web_ui.py` paints three road hexes in a column and a lone one on a canvas and reads pixels: the band between them and the joint are road grey, the lone hex is a dot, the ground beside and a bare hex are not.

### 2026-12-19 (CR-LINE-WIDTH) - Range rings and firing-arc lines no longer grow without limit when the camera comes in - REVIEW PENDING (higher-level model)

The owner, 2026-12-19: "Range and firing arc lines blow up if you bring the camera too close."
- **Cause:** the rings and arc lines took their width from `sc(hex)`, the hex's own scale on the screen, which grows without limit as the camera nears (at the closest camera the ring was 24 px wide and its dark underlay 50 px, the arc lines 2.2 times that scale). Reproduced on the Thunder Hawk's fire question with the camera zoomed in (widths up to 24 px before, 7.4 px after).
- **Fix:** `lsc(hex)` (play_map.js) is the hex's scale capped at `LINE_SCALE_MAX` = 1.6; the lines on the ground that took `sc` for a width or dash now take `lsc`: the range rings and arc lines, the reach borders, the planned path, the destination outline, a hex target's outline and REC's rings. Text and placards keep `sc` (they should grow with the hex). The shot and attack lines already used fixed pixel widths (2026-12-06) and are unchanged.
- **Not changed:** an edge whose end lies close to the camera's near plane still runs off the screen, as the board's own geometry does there; only the widths were wrong.

### 2026-12-19 (CR-DRAWMAP-GOVERNOR) - The map marks cost a third of what they did, and the 3D quality no longer blames the chip for the page's own drawing - REVIEW PENDING (higher-level model)

The owner's recording of the live site (build 5666303e, Firefox, Intel HD 400, 1280x617 at pixel ratio 1.5, 8 units, 32x34 board, camera follow on), relayed 2026-12-19: 52 fps, 96 frames over 50 ms (worst 150 ms), `drawMap` 13.85 s (14%), 10.2 ms of the 13.5 ms of script in a followed frame, the longest frames all while a question waited, map marks jumping to 439 and 701 in some windows, and "3D quality (set automatically): level 5 of 5" with the canvas at pixel ratio 0.5. The graphics probe's median was 5.6 ms: the chip was not the slow part.
- **Cause 1 (why `drawMap` is slow and spikes):** in the 3D view every camera frame draws all the marks again, and the lit hexes of a movement question (`drawReach`) were the bulk of it: for every reachable hex a fill polygon per mode, a line per border side and a transparent tap polygon with its own listener, each made with createElementNS + setAttribute and thrown away on the next frame, off-screen hexes included (170 lit hexes = 685 marks; the 439 and 701 windows are movement questions with a long reach). Under that sat the projection itself: every point asked the camera for a 13-field string signature (`applyCam`), cloned a vector, and projected a second point just to measure a scale nobody asked for.
- **Cause 2 (why the governor blamed the chip):** the automatic quality judges the gap between two renders, and the page's own redraw (100+ ms with a movement question open) sits in that gap, so a slow redraw read as a slow chip and a quick chip was sent down to pixel ratio 0.5. The report's "level 5 of 5" beside the lowest ratio was correct (5 is the LOWEST) but read backwards.
- **Fix:** `drawReach` leaves out hexes off the screen (3D only), draws each mode's fills as ONE path and its border lines as one path per line width (steps of 0.1 of the hex scale), builds the layer as one piece of markup, and the tap on a lit hex is taken by one listener on the map (`play_map.js`, `data-reach`). `tabletop.js`: `applyCam` compares numbers, `V.P` makes no clone, `project(..., noScale)` skips the scale probe (`MapView.at`, `pt`, `hexPts`, `order` use it). The page tells the view how long its own drawing took (`MV.busy`, from `redrawNow` and the camera redraw) and `qNote` takes that out of the gap before judging. The recorder's line now reads "level 5 of 5 (lowest picture): 1 is the best, 5 the lowest".
- **Numbers (a fast machine, software GL, the Jenner's movement question on a 16x17 board):** marks 685 to 209; the draw 7.4 ms to 3.5 ms (median), the same in a camera move. A slow chip's CPU scales this up, which is where the owner's 10 to 120 ms came from.
- **Tests:** `check_web_perf.py`: 30 continuous frames 120 ms apart with 110 ms of page work leave the quality level alone, the same gaps with no page work step it down. The existing `[data-reach]` tap checks (boost, spot, fireorder, hexfire) cover the delegated tap.
- **Not done:** the marks are still drawn again whole on every camera frame; an incremental layer (move the points of the same elements) would be the next step if a slow machine still stutters.

### 2026-12-19 (CR-LEAVE-TELLS) - Leaving an online game tells the other player; a dead link always has a way out - REVIEW PENDING (higher-level model)

The owner, 2026-12-19, after testing leave and reconnect on the live site: "Reconnect is good ... Might need to make sure both the host and the joiner get a 'connection lost message.' Disconnecting is a problem. Team 2 left on purpose. Team 1 returned to lobby. Team 1 seems locked into that game, it has a reconnect button that won't start the game, and no way of resetting to a normal mode from the front page. Might need to have the leave an online game button send a message to the other teams that they've left the game."
- **Cause:** Leave only closed the data channel. To the other side that looks exactly like a dropped link, so it started its automatic reconnect (15 minutes, then a manual Reconnect) toward a room nobody would come back to, and the lobby stayed "online" the whole time: the only Leave button sits inside the Lobby box, which is shut, and the Ready slot became a Reconnect button that cannot start anything. Other ways into the same hole: a room that has closed (`roomGone`), and a partner that crashed and never returns.
- **Fix 2 (the message):** `OnlinePeer.bye()` (online.js) sends `{t:"bye"}` over the open data channel (the relay is not involved: no relay change) and closes 400 ms later. The receiver sets `peerLeft`, stops its reconnect tries (`_auto` and `retry` refuse), and the lobby (`lab_online.js peerLeft`) puts the online side away at once: game page closed, link closed, record dropped, teams back to a normal offline setup, and a line says who left (the game's save stays: "From this browser's saved game"). `leave()` now uses `teardown(sayBye)`, shared with it.
- **Fix 4 (a way out always):** while the link is down the lobby button reads "Leave online" and leaves in one press, so the front page is never locked to a dead game.
- **Fix 3 (connection lost on both sides):** the game page shows a note when the link drops and when it is back, for host and guest alike (`play.js watchLink`); until now only the "Waiting for the other player" message said so, and only while waiting for their move.
- **Tests:** `check_web_online.py`: after the guest's Leave the host's online side has ended, its button reads Host / Join, and its message says the other player left. **Not tested by a script:** the "Leave online" button with the link down and the game page's connection note (they need a dropped link; a play test).

### 2026-12-19 (CR-NAME-WARNING) - The "type your name" warning no longer covers the name box - REVIEW PENDING (higher-level model)

The owner, 2026-12-19: "When attempting to join on PC, the 'Add your name' box was covered by the warning that you need to fill in a name."
- **Cause:** the red message toast (`#run-error`) and the online box (name, status, Leave) are both pinned to the bottom edge of the info bar (`bottom: 100%`), and the toast's z-index is one higher, so a warning shown while the box is open lands exactly on top of the box. Every message `lab_online.js` sets while the box is open (the name request, "open in another tab", differing unit lists, a refused join) did the same; the runs pop-up (`.runs-pop`) is pinned the same way.
- **Fix:** `lab_online.js` keeps `--float-lift` at the height of the open online box or runs pop-up (a ResizeObserver), and `lab.css` puts the toast at `bottom: calc(100% + var(--float-lift))`, so it rises above whichever is open. Test: `check_web_ui.py` opens the box, sets the name warning and asserts the toast does not overlap the "Your name" field (phone and PC widths).

### 2026-12-18 (CR-RULES-GAPS) - Seven rules gaps from the rule-led audit (shields, quad tables, superheavy foliage, heavy flamer ammo, fall from above, Partial Wing, chain whip grapple) - REVIEW PENDING (higher-level model)

The owner, 2026-12-18: "Fix all three mediums rule gaps. Fix: Heavy flamer ammo, Falling damage, partial wings, chain whip grapple (If chain whips are already coded as active.)  Don't need to worry about stacking until we have more then just mechs in game." On shields: "Any attack that hits a location protected by the shield has its damage value reduced by the shields DA.  The DC is then reduced by 1 for every damage cluster that is blocked.  (So lots of little hits won't do damage to the mech, but will degrade the shield quickly.)" Core Rulebook pages cited in the code; each fix has its own test file (all in `run_checks.py`'s cargo list).
- **F-6 shields (Core pp.195-196), `physical_gear.rs`.** Cause: the capacity (DC) fell by the damage absorbed, not by 1 per blocked cluster, and nothing wore a shield down except blocked damage. Now: each cluster loses the shield's Damage Absorbance (DA) in points and costs it 1 DC; a critical hit to an arm actuator of the shield arm costs 1 DA and 1 DC (2 each for the shoulder); a shield slot critical costs 1 DA and 5 DC; a floating critical (FLOATING_CRITICALS on) aimed at a location a shield protects is dealt to the shield (no slot marked off, same -1 DA / -5 DC). At 0 DA or 0 DC the shield is spent (its slots go, so it no longer absorbs and its walking-MP / jump penalty is gone). DA is kept on the item (`shield_da`, next to `shield_dc`). What a shield blocks never reaches the armor, so it never counts toward a PSR. Test `shield_wear.rs`. **Not done:** "armor-piercing effects have no effect when dealt to a shield" (p.196) - a lance's AP check still runs on a shielded arm; not in this job.
- **F-12 quad Kick and Punch tables (Core p.239), `physical.rs`.** Cause: the biped tables were reused with each arm turned into a front leg, so a side punch or kick could never hit a rear leg, and a punch from the rear struck front legs. Now `quad_kick_location` / `quad_punch_location` hold the book's two tables (the bots' expected-damage table uses them too). Test `quad_tables.rs`.
- **F-13 superheavy in foliage (Core p.240 "Terrain Modifiers"), `los.rs`.** Cause: the modifier for the terrain in the target's own hex ignored the target's height. A superheavy now takes nothing for Level 1 foliage (standing or prone); woods, jungle and smoke, two levels tall, still count for it. **Read from the page, without the audit report (not reachable from here): if F-13 meant something else, it is this one function.** Test `superheavy_terrain.rs`.
- **F-11 heavy flamer ammunition (Core p.184), `ammo.rs`.** Cause: every bin's explosion came from the fed weapon's damage a shot (the heavy flamer's 4); the book says 5 per shot left. Test `heavy_flamer_ammo.rs` (fixture `flamer_mek.mtf`).
- **F-5 fall onto a 'Mech (Core p.116), `domino.rs`.** Cause: the target's height was taken as its levels minus 1 (1 standing, 0 prone); the book's heights are 2 and 1 (p.57), so the multiplier (levels fallen minus the target's height, at least 1) was one too big. A fully submerged target now takes half (p.116; the faller's half already came with its fall in water). Test `fall_from_above.rs`.
- **F-4 Partial Wing (Core p.204), `mech_state.rs`, `damage_resolution.rs`, `heat.rs`.** Cause: the first critical hit switched the whole wing off (`partial_wing_active = false`); the book takes 1 off the jump bonus and 1 off the 3 heat points per critical hit, to 0. New `partial_wing_hits` counts them. Same page, found while there: the wing's bonus MP made jump heat, but the book takes it off the distance jumped (never below the minimum) - fixed in `heat::movement_heat`. Test `partial_wing.rs`.
- **F-16 chain whip grapple (TO:AUE p.101), new `grapple.rs`.** Chain whips are active (the leg-hit trip already existed), so the arm-hit half is built. An arm hit that leaves the arm standing gets a bonus attack (the whip attack's number, -2 if the whip's owner has active TSM and the target not, -1 per weight class the owner outweighs the target / +1 per class it is outweighed); a hit grapples the two: neither moves from its hex (the movement phase is skipped with a log line), every attack between them takes -2 (ranged and physical), the whip's arm and the entangled arm cannot fire or strike at each other, the owner rolls again each later turn at the start of the Physical Attack Phase (a miss frees the target), and a destroyed whip arm, entangled arm or unit ends it. Test `chain_whip_grapple.rs`. **Own choices:** the roll keeps the first number, and the owner never CHOOSES to release by spending MP (a person's release button is a wish; BACKLOG). Not done: bots do not weigh the grapple when they pick targets.
- **Reference logs updated (`check_rust_reference.py --update`), meant to change:** `cov_shield_raised`, `cov_melee_vibro` (the shield's new log wording; the two shield reference fights keep their results), `cov_partial_wing_masc` (the wing survives its first critical hit), `cov_quad` and `cov_turrets` (the bots' physical-attack lookahead reads the new quad tables, so a quad's moves differ from the first turn on). `partial_wing_hits` is written to a unit's JSON only when not 0, so the answer-key setups still compare equal.
- **Skipped (the owner's word):** stacking for superheavies. **Not done:** "Models: go ahead and do the search" - not a build order; asked back in the report.

### 2026-12-18 (CR-CI-LEVELS) - Web-only pull requests run the targeted level; publishing runs --full; one retry for check_web_online - REVIEW PENDING (higher-level model)

The owner, 2026-12-18: "I'd be happy to include 4 and 5 too." (picks 4 and 5 of the check-speed plan, CR-CI-SPEED.)
- **4:** `run_checks.py --print-level` says `full` (engine, tools or checks changed), `pages` (only website files), `art` or `docs`; `checks.yml` runs `--full` for `full` and the targeted level otherwise (the website checks and the Lab server: no reference battles, no cargo tests). `tools/publish_web_lab.py --push` now runs `run_checks.py --full` first and refuses to publish if it fails (`--skip-checks` only when the same commit's full run just passed; it prints a warning). CLAUDE.md, PROJECT_MAP and README say so. **Coverage given up:** a web-only PR no longer re-runs the reference battles and cargo tests; a web file cannot change them, and the publish runs everything.
- **5:** `check_web_online.py` is run again once if it fails (`run_checks.py` `RETRIED`); the first failure's last 12 lines are printed as `NOTE: RETRY` lines on every run, passing or not, so a real intermittent bug shows up as a count in the logs; a second failure fails the check.
- **Test:** the retry was exercised with a stubbed runner (fails once then passes; fails twice; a non-retried check is not retried).
- **Result (public runs):** code PR #26 (full level, warm cache): 10.2 min wall, `check_web_online` 191 s green, no retry needed. Web-only probe PR #27 (a comment in a page file, closed unmerged): 8.9 min wall, 8 checks in the rust job in 183 s (no reference battles, no cargo tests), web job 8.8 min. The website group (`check_web_play.py` 325 s, `check_web_online.py` 191 s, plus the 164 s build) is now the floor; a web-only PR saves its time in the rust job, not in wall time. The web job's log file was `checks.log` in the checkout and counted as a changed file; it now goes to `$RUNNER_TEMP`.

### 2026-12-18 (CR-CI-SPEED) - Checks on two machines at once, prebuilt cargo-audit, a shorter tapped battle - REVIEW PENDING (higher-level model)

The owner, 2026-12-18: checks "are taking forever again. How can we consolidate them for faster turn around?", then "Do 1, 2 and 3" (split the long web script, a prebuilt cargo-audit, the website checks on a second machine). Measured first (public `checks` runs, 13 runs: 161-1,594 s, mean 1,272 s; the `Checks` step 1,278 s plus cargo-audit 193 s):
- **Cause 1:** the one browser script `check_web_play.py` took 723 s, and 610 s of it was ONE section: the real play page tapped through a whole 15-turn battle (about 4 s a question). Its other twelve sections take 110 s together, so the planned split into 3-4 files would have saved about 100 s, not 450 s: the sections are not the problem, the tapped battle is. **Fix:** that battle is capped at 6 turns (the solo battle below it already is, at 10); the script is 314 s locally, 397 s in CI, every assertion still passing. **Coverage given up:** the tapped play page no longer reaches turns 7-15; the same 15-turn battle is still played question by question through the engine API and compared with the desktop (section 1), and later sections tap whole battles of their own.
- **Cause 2:** `cargo install cargo-audit` compiled the tool on every run (190 s). **Fix:** `taiki-e/install-action` installs a prebuilt one.
- **Cause 3:** the Rust and website halves ran one after the other on one 4-core machine (the website group queued behind the Rust checks), and the timing-sensitive pages shared its cores. **Fix:** `checks.yml` has two jobs, `rust` and `web`, run side by side, and a third job named `checks` (the name the branch ruleset requires) that passes only when both did; `run_checks.py --only rust|web` picks the half, so the local `--full` is the sum of the two. A docs-only change skips the web job's setup.
- **Cause 4:** `checks` runs only on pull requests and a pull request cannot read another pull request's cache, only main's, which never had one: every PR compiled the engine from nothing. **Fix:** `cache-warm.yml` builds both halves on every push to main (`run_checks.py --build-only`) under the cache keys the jobs use.
- **Result (public PR 23, a cold cache): 11.6 minutes wall (rust 8.4 min, web 11.5 min) against about 21 before; `check_web_online` green (275 s).** **Warm cache (public PR 24, after cache-warm ran): 8.9 minutes wall (rust 6.5, web 8.75: build 164 s, website checks 323 s, `check_web_play.py` 323 s, `check_web_online.py` 186 s, green).** Most of what is left is the website half's one long script and the engine build. NOT done (the owner did not pick them): skipping the reference battles on web-only PRs, a retry for `check_web_online`.

### 2026-12-18 (CR-CLAN-CASE-PIN) - Free Clan CASE pinned by a test (no code change) - REVIEW PENDING (higher-level model)

The owner, 2026-12-18 (rules audit F-1, RUL-17): "Clan CASE is applied any unit with Clan based structure.  So Clan and Mixed Clan."
- **Finding:** the code already did this. `damage_resolution::get_case_tier` gives free CASE when the tech base starts with CLAN or contains "MIXED (CLAN", and `battle_value.rs` (`clan_mech`) uses the same test, as MegaMek's `Mek.addClanCase` does. No cause to fix; nothing differed.
- **Test:** `engine/core/tests/clan_case.rs`: one Griffin per tech base line (Clan, Mixed (Clan Chassis), Inner Sphere, Mixed (IS Chassis)): CASE in the torsos for the first two only; the battle value agrees between the two Clan kinds and between the two Inner Sphere kinds.

### 2026-12-18 (CR-QUADVEE-OUT) - QuadVees refused at load, like LAMs - REVIEW PENDING (higher-level model)

The owner, 2026-12-18: "Lets leave quadvee's out for the moment."
- **Cause of the oddity:** `determine_mech_type` accepted a QuadVee (a quad whose cockpit says so) as `quadvee`, but the game has no mode change, so all 13 files played as plain quads. Now the file is refused with a reason (`mtf_parser.rs`), the same path a LAM takes; the web catalog and the Lab's lists keep only units that load, so none shows in a picker. The `quadvee` branches in the rules code stay for the day they come back.
- **Test:** `engine/core/tests/quadvee_out.rs` (two QuadVee files refused; a plain quad loads). No reference battle used one.
- **Known edge:** a game saved with a QuadVee will not load its unit any more.

### 2026-12-18 (CR-HARDENED-PLASMA) - Hardened armor piloting +1 anywhere; Light and Heavy Plasma Rifle rows - REVIEW PENDING (higher-level model)

The owner, 2026-12-18 (rules audit F-2, F-3): "+1 piloting applies if its anywhere.  -1 Running only applies if its on the leg." and "stats for light and heavy plasma rifles are in core rules.  Add them, and make sure we're using the naming convention megamek would use for mtf's with them in them."
- **F-2 cause:** `piloting_rolls::special_case_modifier` (and its named-items twin) checked the LEG locations only, copying the running-MP rule beside it. Now `has_hardened_armor_anywhere`; the running-MP rule (`mech_state::running_mp_at`) and the BV rule (`battle_value.rs`, MegaMek's leg rule) stay leg-only. The PSR line of the log now reads "hardened armor" (was "on the legs"), so the reference logs were updated.
- **F-3 cause:** `mechsim/equipment.json` and `equipment_bv.json` had no row for either rifle, so a unit carrying one could not load as one (`target_heat` already knew the names). Rows added from Core p.249 / p.189 and errata v0.1 (BV 96/12 and 278/35, the second number the ammo): Light heat 4, damage 4, ranges 6/12/18, 3 t, 2 slots, 20 shots; Heavy heat 12, damage 12, 4/8/12, 9 t, 3 slots, 8 shots. Names `ISLightPlasmaRifle`, `ISHeavyPlasmaRifle`, ammunition `...Ammo` with no space (both spellings are aliases). CONFIRMED 2026-12-18: the owner sent a unit MegaMek Suite 0.51.01.15 saved with both rifles; it is rebuilt as the fixture `engine/core/tests/fixtures/rifle_mek.mtf` and `hardened_plasma.rs` loads it (weapons, ammunition, and the Weapons block's "Light Plasma Rifle" / "Heavy Plasma Rifle"). The ammunition rows already answered to the no-space name, so nothing was dropped; the earlier doubt was only that no pack unit carried either rifle.
- **Tests:** `engine/core/tests/hardened_plasma.rs` (hardened torso: +1 PSR, no running loss; hardened leg: both; a unit file with each rifle loads, numbers and target heat).

### 2026-12-18 (CR-ONLINE-LEAVE) - An online game that would not reconnect could not be left - REVIEW PENDING (higher-level model)

The owner, 2026-12-18: "Upon returning to an online game that does not reconnect. Need a return to setup option. The auto reconnect is doing such a good job it keeps trying even after you push return to set up in the menu. (Returned to set up. Commit button had a reconnect button that doesnt seem to do anything. Can not set up a new gane. Had to close and reopen the app, and push the leave online game button to finally be free to start a new offline game.)"
- **Cause (one):** the online session (link, reconnect loop, locked setup) lives in the lobby page, and the only things that end it are the menu's "Leave online game" and the Lobby box's Leave. Return to setup deliberately only HIDES the game page and leaves the session running (the game goes on behind the lobby), so with a dead link the player landed on a locked setup whose commit button read Reconnect; pressing it only restarted the loop that was already running (`peer.retry()` when `autoActive`), and the Leave button sat in the Lobby box, which is shut.
- **Fix:** (1) Return to setup with the link down asks "leave the online game?": OK leaves (ends the session and its loop, the record stays so the game can be rejoined), Cancel keeps trying in the background as before (`play_controls.js`). (2) A Reconnect press while the loop is already running opens the Lobby box, so Leave is in reach (`lab_online.js reconnect()`).
- **Not tested:** no new automated check (the online check needs two live pages; a dead link is not simulated there); `check_web_online.py` and the website checks still pass. A play test is needed: add to the PLAY TEST LIST.

### 2026-12-18 (CR-WALKON-ROOF-UNDONE) - Walk-on onto a roof allowed again - REVIEW PENDING (higher-level model)

The owner, 2026-12-18, asked whether a walk-on from the board edge may land on a roof like a start placement: "Allow walk-on roofs". The block CR-WALKON-ROOF added (`terrain_rules::walk_on_cost` refusing every building hex) is taken out; `walk_on_cost` stays as the one named seam over `step_cost(None, ..)`, so a walk-on lands on a roof or refuses on the level change, and a building's interior is never entered (a passive building hex IS its roof level).
- **Cause of the whole report:** not the movement. The roof rows were legal; the 3D tabletop drew buildings up from the roof (CR-ROOF-DRAWN), so units on them looked inside.
- **Test:** `building_entry.rs` now asserts a walking Crusader and Hussar may end a walk-on on a roof (it was the opposite). Results of the 62 reference battles must be unchanged by this undo.

### 2026-12-18 (CR-ROOF-DRAWN) - Units on a roof were drawn INSIDE the building (3D tabletop) - REVIEW PENDING (higher-level model)

The owner, 2026-12-18, of the walk-on game (CR-WALKON-ROOF): "Thats the odd part. Visually the mechs were inside the buildings, not on top of them. Starting on the roofs should ve allowed, as is walking along roofs." (So placed units may start on a roof and walk roof to roof: nothing was added against that.)

- **Cause (one):** the engine raises a passive building to its roof (`prepare_board`: level = ground + `bldg_elev`), and the board export (`history::board`) sends that roof level as the hex's `l`. The 3D tabletop (`tabletop.js`) read `l` as the GROUND and stood the building body on it, rising `bldg_elev` levels ABOVE it. A unit stands at the hex's `l` (the roof, as the rules have it), so it stood at the floor of a body drawn up from there: inside the building, and the building was drawn twice as tall as it is.
- **Fix (the page, not the engine: `l` = the roof is what the rules and every unit height use):** the body is drawn DOWN from the roof: base at roof minus its height, the roof plate on the roof, windows and bands from the new base; the tallest point of the board no longer adds the body on top. Other symptoms of the same cause: lines of sight and shot lines drawn at unit height, a unit that jumped onto a roof, and a unit placed on a roof, all use the same hex top and are now right with no further change. The flat map and the replay page draw no height, so they were not affected.
- **Check:** `check_web_tabletop.py` (section 5): on ModCan03 (9 building hexes) no part of a building rises above its roof and the body goes below the roof line; it fails on the old page (128 of 128 pieces above the roof).

### 2026-12-18 (CR-WALKON-ROOF) - A 'Mech could walk on along a building roof row - REVIEW PENDING (higher-level model)

A live online game (seed 3211963716; board [ModCan11, City (Skyscraper)] over [Scrapyard (Lava), ModCan03]; walk-on) was reported: the Crusader, Griffin and Hussar seemed to move through building hexes, and the Crusader's shot traced through them. Relayed 2026-12-18; no words of the owner on the cause.

- **Checked hex by hex (the board rebuilt from the pack, passive buildings on):** buildings ARE read (241 building hexes on that board, roofs at level 5). The Scrapyard's whole top row (stitched row 18) and its west column are 5-level buildings. The Crusader's run to 0618 and the Hussar's to 0818 are on that row's roofs: they entered at the west-edge roof hex 0118 and walked roof to roof (allowed once on a roof: same level, p.134). The Griffin JUMPED to 0521 (magma ground, over the edge buildings): legal (p.50). The Atlas (0515) and the Awesome / Hunchback ended on plain ground. The Crusader's shot left from a roof (level 5) over roofs of the same level: the line-of-sight code is right for a shooter up there; a mech on the GROUND behind that row has no line (test).
- **Cause (one):** `terrain_rules::step_cost(None, ..)` ("a unit coming from off the board") is called for two different questions. For a unit PLACED at the start a roof is allowed (RULES_REVIEW F31, "a mech's level before it enters is undefined"; the 2026-10-21 change made it so). For a unit WALKING onto the board it is not ("can't walk onto a roof from off the board", the line the Python `_entry_options` had, 2026-10-21, "Can't be entered"); the Rust walk-on code shared the one call and so lost it. A walk-on at a building edge hex stood on a roof, and everything after (roof-to-roof walking, shooting from level 5) followed.
- **Fix:** `terrain_rules::walk_on_cost` (a building hex gives None, else `step_cost(None, ..)`), used by every walk-on site: `move_options::entry_options`, `ranged_combat` (both entry loops), `drawn_route::at_entry`, `deployment::zone_walk_on`. A jump onto an edge roof still works (p.50). Placed starts (`start_hexes`, zone place) are unchanged (F31).
- **Other symptoms of the same cause looked for:** every `step_cost(None, ..)` call (nine): the five above are walk-ons; the rest are placed starts, the domino's fall hexes (limited to a drop under 3 levels, so never a 5-level roof) and the bots' placement helpers. A 'Mech PLACED on a roof by the start-hex rule (F31) can still walk roof to roof: that is the owner's earlier call, left as it is (question below).
- **Checks:** `engine/core/tests/building_entry.rs` (the reported board; run in `run_checks.py`): the board's buildings are read; a Crusader and a Hussar entering from the whole west edge never end a walking move on a building hex (fails without the fix: "walked on to 0118"); a Griffin may jump onto a roof; a building blocks the line between two mechs on the ground.
- **Question for the owner:** should a unit PLACED on a roof at the start (F31, "roofs included") be allowed to walk roof to roof? It is the same thing the report showed, reached by placement instead of walk-on.

### 2026-12-17 (CR-MULTISLOT) - Multi-slot equipment is ONE item: double heat sinks, probes, targeting computer - REVIEW PENDING (higher-level model)

The Core Rules audit (rules repo, `audits/runs/battlerom-2026-12-17/REPORT.md`, N1-N3) found multi-slot gear loaded one item per slot; the owner, 2026-12-17: "Check and fix. Solve problems, not issues." and, of the cause, "This sounds related to the equipment that takes several slots issue."

- **Cause (one, shared):** `mechsim/equipment.json` held placeholder rows (`verified: false`, "Not confirmed") that gave items one slot. The unit loader (`mtf_parser.rs`) puts a unit file's lines together into one item by the row's slot count, plus a short list of names for the sizes that vary; anything else became one item per line. Core p.92 says one hit to a slot of a multi-slot item disables the whole item and the other slots only absorb further hits.
- **Seen (run, not only read):** a Cataphract CTF-3LL (Inner Sphere double sinks, 32 points at full health): hits to the three slots of one sink took 2, then 4, then 6 points off (book: 2). A Black Hawk (Nova) F (Clan, 28): 2, 4, 6 for three hits. Full-health capacity was right in both.
- **Fix (at the source):** (1) the table: slots set for the Inner Sphere double sink 3 and Clan 2 (Core pp.253-254), Bloodhound 3, Beagle 2 (the unit files; see below), C3 boosted slave 2, C3i 2, Radical Heat Sink 3 (Core), chainsaw 5, dual saw 7, combine 4, rock cutter 5, salvage arm 2, lift hoist / arresting hoist 3, C3 emergency master 2 (the 5 to 138 unit files that carry each; one length every time); the Inner Sphere machine gun array weighs 0.5 (Core p.253, N3). (2) The loader: its list of names that size themselves is ONE list now (the BV reading's, which the BV check holds to MegaMek) and adds the targeting computer, whose size grows with the weapons it serves (`has_targeting_computer` counted it working while ANY slot lived); only talons stay a play-only entry (MegaMek's BV reads them line by line). The parts of a targeting computer a unit file puts in different locations are joined into one item (`join_targeting_computer`).
- **Everything else the same cause could reach, checked against all 4,227 unit files** (`tests/check_equipment_slots.py`): armor and structure slots and systems spread one slot to a location (stealth armor, the null / void signature systems and chameleon: `system_live` already fails when any part is dead) are not items of this kind; partial wings are a unit-wide flag (`partial_wing_active`, off at the first slot lost); MASC and Supercharger go through `system_live` (any part dead); ammo bins, jump jets, MG pairs and cargo are separate one-slot items. Not changed, thin evidence (fewer than 5 unit files each): Clan heavy machine gun array, collapsible command module, ground-mobile HPG, the Clan one-shot SRM and chemical laser rows.
- **Open question for the owner (Core p.250 vs the unit files):** the Core table prints 1 slot for the Beagle Active Probe; all 138 unit files that carry one list 2 lines. The table follows the files (a unit cannot show a 1-slot item on 2 lines).
- **Checks added:** `tests/check_equipment_slots.py` (in `run_checks.py`, a second): every multi-slot row's unit counts agree, no 1-slot row is always met as the same run of 2 or more lines, the rows the Core tables size agree with them; run against the old table it fails on the double sinks, Bloodhound, C3 rows, dual saw, rock cutter and the machine gun array weight. `engine/core/tests/multi_slot_items.rs`: real units, hits to every slot (double sink IS / Clan, Bloodhound probe, targeting computer, chainsaw).
- **Results:** the 62 reference battles are unchanged (their units come from stored scenario files, not the loader); `check_bv_megamek.py` unchanged (4,204 compared, 1 differs, as before); all 4,227 unit files still load with no new "expected N slots" warning. Games played from a unit file now lose 2 points of cooling per double sink hit, and a Bloodhound probe or targeting computer goes with its first critical hit. Needs a site publish to reach battlerom.com (the engine table is inside the browser build).

### 2026-12-17 (CR-LAST-ZONE) - A team's last start box stays on - REVIEW PENDING (higher-level model)

The owner, 2026-12-17, after finding that no start zone was ticked on his phone: "Last box stays on."

- **Rule:** a team always has somewhere to start. A tap on a team's only lit box does nothing, on the team box's grid and on the Map page's (one shared `toggleZoneBox`). Place alone counts as a start (outside the Core Rulebook mode, where Place is ignored and a side is needed). The Map page's Clear button is gone, because it was the one control whose whole job was to leave a team with none.
- **Every other way to none, same fix at the source:** `zoneOf`, which every reader of a team's zone goes through (the setup sent to the engine, the overlays, the grids, `zonesProblem`), puts the team's default side back (W, E, N, S for teams 1 to 4; later teams along the whole edge) when it finds none: a saved page or setup from before this rule, a malformed saved zone, switching to the Core Rulebook mode with only Place ticked.
- **Check (`check_web_ui.py`, phone section):** a tap on the only lit box does nothing; with two lit one can go and then the last stays; Place alone is a valid start and then stays; a team found with none (both ways above) is healed and nothing is refused; the Map grid has no Clear. The hold checks now use "the map is not ready" as their refusal.

### 2026-12-17 (CR-HOLD-TOUCH) - The hold-to-start button was dropped by real phones (pointercancel) - REVIEW PENDING (higher-level model)

The owner's diagnostic log from his Android phone (Chrome 158, Android 10), relayed 2026-12-17: some holds on Run / Watch got `pointercancel` about 26 ms in, then the window resized (the address bar moving) and blurred.

- **Cause:** `.commit` had `touch-action: manipulation`, which lets the browser take a touch over as a page scroll; on a real phone a finger that moves a little starts one, the browser cancels the pointer, and `wireCommit`'s `pointercancel` handler dropped the hold with no message. Reproduced in headless Chromium: a hold that drifts 20 px gets `pointercancel` with the old style. Separate from, and in addition to, CR-STATUS-HIDES-ERRORS (a hold that DID fill and was then refused had its message hidden).
- **Fix:** the button has `touch-action: none` (no scroll or zoom starts on it), no long-press callout or tap highlight, and its inner spans let touches through, so every hold begins on the button itself. A hold may wander 90 px (`HOLD_STRAY`) before it is dropped; a `pointercancel` or a stray finger now says so in words. The end of a hold (complete, early, strayed, cancelled) and every start-path message go into the diagnostic log (kind HOLD), so the next log from a phone shows what happened.
- **Checks (`check_web_ui.py`, phone section):** touch-action is none; a touch hold that starts on the button's own text and drifts 40 px completes (these fail with the old style); the refusal a hold ends in reaches the log; a `pointercancel` stops the hold in words and starts nothing.

### 2026-12-17 (CR-STATUS-HIDES-ERRORS) - Run and Watch looked dead on a phone: the new status bar hid every refusal - REVIEW PENDING (higher-level model)

The owner, 2026-12-17, on an Android phone: "Game isnt starting when I hold down run or watch." No rule or battle changes.

- **Cause (mine, from CR-SETUP-FRONT):** the one-line status bar let the board name, the loaded count and the buttons take their width first, so the error (and any message or estimate) got ZERO width on a phone. A start that is refused (for example "Red has no starting zone chosen" after a tap on the new start grid turned off a team's only box, "The map is not ready", "Press and hold the button to start") set its message, but nobody could see it. Reproduced on the live site at 390 px: the message was in the page with a width of 0. Run and Watch share those checks, hence both.
- **Fix:** an error is now a toast over the bar (the bar stays one line; a tap on the toast clears it); a message or the estimate takes the line from the board name and loaded count while it shows; the leftover "Loading..." message is cleared when loading ends.
- **Same cause, other symptoms:** the status message, the estimate result and the progress text were squeezed the same way; all are covered by the same rule.
- **Check that would have caught it:** `check_web_ui.py` (phone section): the bar is one line at 360 / 390 / 412 px; a short tap on Run gives a message with real width inside the screen; Run with a team's start boxes all unticked is refused in readable words on the Lab page.
- Open question for the owner (not changed): a tap on a lit start box turns it off, so a team can be left with none. The toast now says so; say if the last box should refuse to turn off.

### 2026-12-17 (CR-SETUP-FRONT) - Front page: team box, phone landscape and one-line status bar - REVIEW PENDING (higher-level model)

The owner, 2026-12-17: team box edits (X instead of Remove team, summary centred, the 3x3 start grid instead of the checkboxes, the Colour label in line with Name and Bot), a landscape phone layout, and the status bar cut down to one line. Nothing here changes a rule or a battle.

- **Team box:** a standard X at the right of the title bar (still `trm-N`, still off with two teams or online); the unit count, tonnage and BV sit in the centre of the title; the Ready flag stays beside the name. Every head field is now a label over its box, so Colour, Name and Bot labels share one line. Upright phone: Name and Bot first, Colour and Configure on the second row.
- **Cause of the checkbox look and the odd labels:** the team box had its own second copy of the start-zone control (checkboxes, `zone-mini`, three CSS blocks) beside the Map page's grid, and the head mixed inline labels with inputs of different heights. Now one `zoneGrid` builds both (the small one drops the name and the Edge / Anywhere / Clear row and writes the centre box as "P"); `paintZoneGrids` lost its checkbox branch.
- **Phone landscape** (height <= 520, width >= 600): the team list is a narrow rail down the left; in the team box the settings stack on the left (Colour, Name, Bot, Configure, start grid) and the unit list fills the right.
- **Status bar:** the idle "Ready" word and "Press Estimate" are gone. One line on every screen: board in use, "N units loaded", then a message / the estimate / an error only while there is one (messages fade after 8 s), then Cancel run and Report a problem. The board name shortens first. The Ready flag for a network game is already in the team chips and title bars.
- Tests: `check_web_ui.py` waits on `#loaded` instead of the "Ready" text. `INTEGRATION__WIRING.md` regenerated.

### 2026-12-17 (CR-AUDIT-FIXES) - Standards audit items 1 to 4: room limits, security contact, dependency alerts, branch protection - REVIEW PENDING (higher-level model)

The owner, 2026-12-17: "Fix 1 to 4" of the standards audit.
- **1. Relay room creation was unlimited** (the cause: only wrong room codes had a limit, so one script could start rooms without end and use up the free plan's daily cap for everyone). Now one address may start 12 rooms an hour (the 13th is refused with 429 and a wait; the lock is 15 minutes, doubling to 2 hours) and the whole relay 3000 an hour (5 minutes, up to 30), in the same Durable Object and lock-out shape as the guess limit (`handler.js` `MAKE_EACH_RULE`, `MAKE_ALL_RULE`; `worker.js` GuardDO keeps one state per kind). tests/check_relay_reconnect.mjs covers both. Not added: a count of every request per address, because it would put a Durable Object call in front of every poll and spend the free plan's quota faster than any script could; polls are already tied to a room that must exist. To check after the redeploy: 13 POSTs to /room from one address, the 13th answers 429.
- **2. No security contact:** SECURITY.md (reports go through GitHub's private vulnerability reporting; no name or email).
- **3. Dependency alerts:** .github/dependabot.yml (cargo and github-actions, weekly) and a `cargo audit` step in the checks workflow; the repository settings (alerts, security updates, private reporting) are switched on through the GitHub API.
- **3b. What `cargo audit` found at once (the cause of item 3: nothing had ever looked):** 9 advisories: `serde_json` 1.0.154 (stack overflow on untrusted input and two parsing faults; now 1.0.157) and `zip` 2.6.1 (extraction faults; the Lab only reads and writes its own data packs, never extracts an untrusted archive, but now 9.9.0 all the same; one call changed: an entry name is a Result). The 62 reference battles and every other check are unchanged; THIRD_PARTY_LICENSES.txt regenerated.
- **4. Branch protection** on the public repository's main: a pull request and the `checks` job are required. The sync flow already goes through a PR; `tools/publish_public.py --push` (a direct push to main) no longer works there.

### 2026-12-17 (CR-RELAY-HEADERS) - The relay's answers carry browser-safety headers - REVIEW PENDING (higher-level model)

The owner, 2026-12-17: yes to adding the two relay security headers and redeploying the relay (framing protection through Cloudflare left for later).
Every relay answer (data, refusals, the preflight) now carries `x-content-type-options: nosniff`, `content-security-policy: default-src 'none'; frame-ancestors 'none'` and `referrer-policy: no-referrer` (handler.js `CORS`). The relay only answers JSON, so no page needs any of what these forbid. tests/check_relay_reconnect.mjs asserts all three on a POST, a 404 and an OPTIONS. Deployed with `npx wrangler deploy` (the site was published first, per online_relay/README.md).
Standing order from the owner, same day: GitHub Actions checks are no longer run or waited on in the private repository (its minutes are spent); changes are synced to the public repository and checked there.

### 2026-12-17 (CR-HARDEN2) - Hardening against hijack: content security policy, relay link guard, invitation prompt - REVIEW PENDING (higher-level model)

The owner, 2026-12-17: "Add hardening to prevent being hijacked." Nothing here changes a rule or a battle.

- **Cause of the exposure:** the pages trusted whatever ran in them: no content security policy (GitHub Pages cannot send headers), two inline script blocks, ~110 `innerHTML` sites each escaping by hand, the player's Mordel / MekBay keys in localStorage, and two things the page address could do by itself. Any one injected script could have read the keys and sent them anywhere.
- **Content security policy (meta tag in index.html and play.html):** scripts only from the site itself (+ `'wasm-unsafe-eval'` for the engine); no inline script, no `eval`; `object-src 'none'`, `base-uri 'none'`, `form-action 'self'`; connections only to the site, the relay (play.battlerom.com), localhost, mordel.net and mekbay.com. The two identical inline scripts (the page-height fit) are now `app_height.js`. Inline styles stay allowed (low risk). tests/check_web_csp.py (in run_checks): static rules, both pages load with no violation of their own, and injected markup (a script, an `onerror` handler) does not run.
- **Same cause, other symptoms:** `?relay=ADDRESS` in a link sent every room code and connection offer (which carries the player's network address) to the link writer's server: only the project's relay and localhost are taken now, anything else is ignored with a message (host your own copy for your own relay). `?join=CODE` joined a stranger's game 0.4 s after the page opened: it now asks first. One unescaped value from the other player in the "games have drifted apart" card (`a.unit`) is escaped. The other ~110 `innerHTML` sites were read: every name, label and message from a unit file, a player or the network already goes through `esc`; the rest are numbers and fixed text. No `postMessage` handler, no open redirect, no cross-origin `opener` read exists.
- **Not done (needs the owner):** clickjacking protection (`frame-ancestors`) cannot be set from a meta tag; it needs Cloudflare in front of GitHub Pages (a proxy rule adding `Content-Security-Policy: frame-ancestors 'none'` and `X-Frame-Options: DENY`). The relay's own response headers (nosniff, CSP) would be a relay redeploy: proposed, not made.

### 2026-12-17 (CR-REDRAW-CLIPPY) - Clippy run and the engine profiled; joined redraws landed - REVIEW PENDING (higher-level model)

The owner (through the review session), 2026-12-17: "sic claude code on redraws"; "when's the last time clippy was run to check rust for inefficiencies?". No rule and no battle result changes (the 62 reference battles are identical).

REDRAWS (play_questions.js)
- **Cause of the three failures that made me take joining out of CR-HARDEN:** not the joining, but checks that forced `redraw()` and then read the page in the same script turn (a joined draw happens at the end of the turn). The fix is `redrawNow()` (draw at once) in play_questions.js and the same name in the checks' forced draws, plus one draw between setting two sliders in check_web_play. Measured (declplay game): 190 `redraw()` calls -> 147 draws; `chrome` 192 -> 147 calls, 871 -> 716 ms.
- **Keeper K11:** its test (check_web_hexfire.py::K11) is one of those forced draws, so its fingerprint changed (6cfcee744832 -> 3ab320b61376); only `redraw()` -> `redrawNow()`. Re-stamped on the owner's word, 2026-12-17: "Also update the keeper to unblock that."

CLIPPY AND THE RUST CORE
- **Last run before today: 2026-12-01** (Change Record "Clippy pass": 248 -> 111 warnings), by hand, not in CI. Today: one deny-level lint had crept in (`iter_skip_zero`, electronics.rs: harmless, `h != a` already excluded the origin) and is fixed; CI now runs `cargo clippy --workspace --all-targets` (errors only) so a deny-level lint cannot sit unseen. About 150 style warnings remain (47 very_complex_type, 15 too_many_arguments, ...): left for a tidy-up, none is a bug (the six identical-branch warnings mirror rule text and were read one by one).
- **Profile** (callgrind, `hy_4v4_lance_woods`, 12.7 G instructions): two causes fixed, both speed only: `move_eval::unavail_hash` hashed with std's SipHash (3.6 M calls, 1.8%) while every other map uses FxHasher (fasthash.rs); the value only picks a bucket that is compared in full. `hit_location::leg_share` scanned the hit table for "Leg" on every call (332 k calls): now the six possible answers are worked out once, by the same sum. Left, with numbers, for the owner: `mech_state::is_aes` 3.2% (called 3.6 M times from `leg_aes_working` for the piloting modifier; the slot layout never changes, so a per-mech flag set at construction would remove it), `weapon_range` / `canonical_name(..).contains("ATM")` 0.8%, memcpy 8% from 1.3 M vector growths (`realloc`, 4.5%).

### 2026-12-17 (CR-HARDEN) - Code review's findings fixed at their causes: worker pool, unbounded waits, redraws, saves, relay seats - REVIEW PENDING (higher-level model)

The owner (through the review session), 2026-12-17: fix the review's findings (robustness, efficiency, speed), root causes first, Estimate / batch worker issue first.
The review is in that session's reply; nothing here changes a rule or a result of any battle.

ROBUSTNESS
- **Worker pool has one user (engine.js).** A worker keeps ONE prepared setup, so Estimate (own setup and seed) or a second Run while a batch played swapped
  the batch's setup under it: its remaining battles were played and counted on the wrong one. `estimate` and `run` are now refused in words while a batch
  (or an estimate) holds the pool, re-checked after the awaits. check_web_lab.py asserts both refusals.
- **Waits have limits.** `relayCall` aborts after 15 s (the reconnect loop waits for each call in turn); the browser engine's query wait is 15 s (was 60) and
  refuses at once when the game has ended, failed or been closed; the page's look-up line (`QUERY_LINE`) drops a look-up whose question has gone (the root
  of the check_web_declplay stalls: the native-only fix of 3e64060 stays); a closed game's `pump` timer stops.
- **Online link.** `_raw` never throws and sends a long message (the first step carries the whole board) as numbered parts that `_part` joins (a data
  channel refuses a message over the other side's limit); the peer log keeps a 240-character form of an event, not the event.
- **Relay watch seats** (needs a relay redeploy to take effect): a full room hands the oldest IDLE seat (unanswered 15 min / answered and unused 30 min) to a
  new watcher in place, its `gen` rising and an `era` counter telling the host (lab_online.js `watcherFor`) to drop the old watcher's link; a watcher no longer
  stretches a waiting room's 15 minutes. tests/check_relay_reconnect.mjs covers both.
- Sound: resumes from any state but "running" (iOS "interrupted"), and a voice whose end never came no longer holds a place for good.
- Lab results poll: one tick at a time, stops after 10 failed ticks. Hex numbers in 3D: `continue`, not `return` (one small hex hid the rest).
EFFICIENCY
- `units_json` makes each unit's state once (was twice) and the replay step no longer builds the declared fire it threw away; the saved game's text is made
  from per-event pieces (`saveText`, play.js), so a save no longer stringifies the whole game again (the same text); the Labels toggle no longer paints
  and PNG-encodes the board again (`MV.setLabels`); the ECM timer stops when nothing animates.
SPEED
- Hex numbers in 3D are placed first and scaled only when on the
  screen; the board picture is capped at 16 million pixels and 8192 a side (a 4x4 splice was about 53 million: more than a phone makes a canvas of).
NOT DONE (judged too small or too risky to do blind): JOINING REDRAWS (a microtask `redraw`: tried, and check_web_play / check_web_hexfire / check_web_fx, which read the page right after a click, failed, so it was taken out; it needs those checks to wait one turn first, and a measurement of what it saves);
the online question fingerprint (a stringify of a few KB, measured by reading only), shrinking the worker pool
after a batch, `wasm-opt` / strip for the wasm build (needs the tool and a size measurement), a `viewTeam()` accessor for the hot-seat team, the host's watch poll
loop after the game, the relay's single-key room (128 KiB limit, not near in practice). Nothing was timed: the speed items are from reading, to be measured with Menu > Troubleshooting.

### 2026-12-17 (CR-ROOTCAUSE) - CLAUDE.md: fix the cause, not the symptom

The owner, 2026-12-17: "How do we get you to look for problems and not issues in the future?" then "Add it to the repo".

- CLAUDE.md, Working rules: new rule "Fix the cause, not the symptom": find a bug's root cause before patching; when
  several symptoms come together, assume one shared cause first; search for other symptoms of that cause and fix them
  at the source; state the cause in a sentence or two in the PR, the Change Record and the report. Docs only.

### 2026-12-17 (CR-SOUND2) - Sound wiring: select on every Last change, reselect, a press for every button; the list of sound spots - REVIEW PENDING (higher-level model)

The owner, 2026-12-17: "the "You selected something" click is being inconsistent. It plays when selecting things during the movement phase but did not
during the attack phase. in some respects its a sound that should play whenever "Last" changes. (Note, add a different sound for clicking the same
hex a second time.) toggle switch works on weapons. Other buttons did not have sound, such as the tabs in the wings. ... Go ahead and fix the wiring
side of things but leave the sound choices alone for now." The placeholder sounds themselves are unchanged (he finds them "too digital"; choosing
real ones, or a player's own, is for later).

- Cause of the missing click: the map's tap listener skips the marks that answer a tap themselves (an enemy's to-hit box, a lit hex, an attack
  line...), and the attack phase's taps all land on those. Now one capture listener on the map (play_map.js, after the drag check) plays the sound
  for every tap, whatever handles it: `select`, or `reselect` when the same unit or hex is tapped again for the same question (play_sound.js
  `sndMapTap`).
- Every control: `act` (play_controls.js) is now a wrapper round the old body (`act0`). A press that made no sound of its own plays, once handled,
  `select` if it changed the Last line (a unit chip, a pick in the inspector), else `press` (tabs, Commit, Undo, Menu, the ⋯ button). Buttons outside
  that system (the playback bar, zoom, tilt) play `press` from one document click listener. A long press plays nothing extra. Last lines changed by
  the game itself (a new question) make no sound: only the person's own taps do.
- Sound names now: select (was click), reselect, press, toggle_on, toggle_off, step, turn, rocket, land. `SND.seq` counts sound calls so a press
  never makes two.
- THE SOUND SPOTS (for a later sound-choice section; not built): wired with placeholders: select, reselect, press, switch on / off, footstep,
  facing tick, jump takeoff, jump landing. Not wired yet: weapon fire as each attack plays (PB.attackSound hook, silent), a physical attack as it
  plays, a question waiting for you (your turn), a new turn or phase, Commit sent, a unit destroyed, a fall, heat shutdown or an ammo explosion, the
  end of the game, an online opponent joining or leaving, a long press opening the inspector.
- Checks: the page checks run silent (navigator.webdriver), so no check hears these; a node stub check of the choice logic (chip = select, button =
  press, same hex twice = select then reselect, a switch alone = its own sound only).
- `tests/check_web_declplay.py`: when the stall dump came in (CI, 2026-12-17) it showed the loop never answered `stand_up`: a run where a unit
  fell waited 90 s per try until the time limit. That is the intermittent declplay hang seen on several branches. The loop now stands the unit up
  (`send({ stand: true })`, as check_web_play.py does).

### 2026-12-17 (CR-HOTSEAT1) - Two human teams in one browser: the wings and tabs follow the team being asked

The owner, 2026-12-17: "Playing both teams as a human. The engine is considering one side to be the enemy and won't show me that side's weapon tab in
the wings, even though its that team's turn."

- Cause: the play page set "my" team (`S.myTeam`) from the FIRST question of the game and kept it (it changed only after a meddle or a change of
  control). With both teams human in one browser, the second team was "the enemy" all game: its Weapons tab read "Enemy unit: view only", and the
  colours, the Selected bar's TN and range and the other "mine" checks treated it as the other side.
- play_questions.js: when the game has two or more human teams and is not online, every question (except a spot) makes the asked unit's team
  "my" team, so the wings, the tabs and the controls follow whichever human team is acting. Online play (the other team really is remote) keeps a
  fixed team; a game with one human team never changes team; bot battles and spectating ask no questions, so nothing changes there.
- tests/check_web_play.py section 13: a two-human game: every question's team is the player's own, and both teams' Weapons tabs are their controls.

### 2026-12-17 (CR-QUERYSTALL) - A look-up overtaken by the answer is refused at once, not left to time out - REVIEW PENDING (higher-level model)

check_web_declplay.py stalled at random on every open pull request (a 420 s time-out, or "no hex to move to": the next unit's lit hexes never came).
THE CAUSE (native Lab, play_session.rs `Game`): the battle takes a waiting answer before a waiting query (`wait`), so a query sent for a question
just before that question was answered (a Commit overtaking the fire screen's last preview) was never taken; the next question cleared it without a
reply, and its sender waited out the full minute. The page's queries wait in one line (play.js `QUERY_LINE`), so every look-up after it waited too.
`Slot::drop_query`: answering a question, or posting the next one, refuses a query not yet taken ("no question is waiting", which the page already
treats as a query that did not happen). The browser build (wasm/web/engine.js) hands its worker each query and answer in the order sent, so it never had this. Test: `query_tests` (20 s wait before, 0 s
after).

### 2026-12-17 (CR-WATCH6) - A watched battle gets the unit state a player's page gets: move path, TMM, pilot skills, weapons, slot names, heat, attack lines - REVIEW PENDING (higher-level model)

The owner, 2026-12-16, watching a bot battle with Spectate: "A unit moved. I paused and selected that unit. The unit's path was not shown, the units TMM
on the placard was not shown. For some reason the Piloting and gunnery on the selcard show ?/? ... Shooting phase, similar issue. Attack lines are
drawn, but the persistent attack lines that can be long clicked to see details of the attack are not." 2026-12-17: "the spectator issues may not be
all inclusive. You might be fixing issues, but not the problem that caused the issues."

THE CAUSE: a player's page learns everything about the units from its questions (each carries `units_json`, the fire, mines and smoke, and the fire
declared so far). A page that only watches (Spectate, an online watcher) gets no questions: it built its units from the replay file's header with
placeholders (MP 0, max heat 30, no skills, no weapons, no slot names, no heat sinks) and then took only each replay step's damage and position. So
every display that reads a question's unit state was blank or wrong there, the four reported and also the Weapons tab ("No weapons listed."), the
Criticals tab's slot names, the heat numbers (sinks, heat from moving, heat risks), the armour pip kinds, the C3 lines and the ammunition counts;
the fire and smoke on the ground were also cleared at every declaration.

- Engine (play_session.rs): `board_state` is what a question carries of the board (units, effects, declared, hex_declared; `declared_json` builds
  the fire lists, now shared). Every question uses it, and each fed step (but an attack's own result, which a player's page also sees only at the
  phase's end) carries its units and effects: the first step all units with their slot names and weapons, later steps only the units the step
  changed (about half the size). Each fed fire declaration carries its unit's declared attacks, the to-hit parts included. orchestrator.rs
  `keeps_routes`: a played game that only watches keeps the moved routes (a game with a person's units did already; batch runs keep none). Replay
  files are unchanged.
- Page: play_questions.js `takeBoard` is the one place a page takes the board's state, from a question or (play_playback.js `pbApply`, `pbBoot`) a
  watched step; a watched battle collects the declared attacks into the board's attack lines (`pbWatchDecl`, `syncDeclared`, long press for the
  numbers) through the fire phase and clears them when the next phase starts; play_map.js `inMovement` counts a watched movement phase, so the
  placards show the TMM of the units that moved.
- tests/check_web_watch.py: the path, the TMM, every unit's skills and MP, weapons, slot names, heat sinks and armour kind, the lasting attack lines
  with their numbers, and their clearing.

### 2026-12-17 (CR-MENURETURN) - Return to setup on the Menu's top level (REVIEW PENDING (higher-level model))

The owner, 2026-12-17: ""Return to setup" in the menu should be in the top level of the menu, below report a problem. (I use it the most, may as well
make it easy to push.)" The game page's Menu (play_panels.js `drawMenu`): Return to setup leaves the Game section and sits under Report a problem,
outside the sections, one tap from the Menu.

### 2026-12-16 (CR-SOUND1) - Basic sounds: click, switch, step, facing tick, jump (placeholders) - REVIEW PENDING (higher-level model)

The owner, 2026-12-16: "Lets get basic sounds wired in too. click for selecting an object ... Switch being flipped for a button that toggles. (Like
selecting a weapon in the weapons grid) Walking sound (I personally think a bass drum type sound) It activates ever hex the unit moves into, muted
version when it spends a tick changing facing. Rocket and thump sound for jumping. sounds needs to be a background element. Its best if its not
noticed, it just provides audio feedback that something is happening."

- play_sound.js (new, loaded after play_playback.js): `sndPlay(name)` plays click, toggle_on / toggle_off, step, turn, rocket, land. All are
  PLACEHOLDERS made by Web Audio on the spot (no files, nothing to license) until the owner picks real sounds; a file named in `SND_FILES` (folder
  `sounds/`) replaces its placeholder once loaded. Quiet by default (25% volume, heard as percent squared), each sound dropped if it comes too soon
  after itself (40-150 ms), at most 6 at once, nothing while the page is hidden, nothing under the page checks (navigator.webdriver). The audio
  starts on the first touch or key (browser rule). A sound can never stop the game (every call wrapped).
- Where they play: a tap on a unit or hex on the map and a unit chip (click); the weapon boxes, the physical attack boxes, the jump and stand-up
  toggles, the Menu's on / off items (switch up when it turns on, down when off); every hex a move enters (step), every facing tick (turn, quieter),
  a jump's arc (rocket) and landing (land). Movement uses play_playback.js hooks, so the person's own moves and the other side's sound the same;
  new hooks `PB.turnstep`, `PB.jumpstart` beside `PB.footstep` (now with `jump`), all through `pbHook`.
- Menu: a new Sound section (closed like the others): Sound on / off, Volume 10 / 25 / 50 / 75 / 100% (saved: prefs `snd`, `sndv`).
- The new file is in play.html, the Lab server (main.rs), build_web_lab.py, publish_web_lab.py, make_tabs_mockup.py and check_web_tabletop.py.
  Weapon sounds (`PB.attackSound`) are not part of this.

### 2026-12-16 (CR-MORTARWEB) - 'Mech mortar units, and five more kinds of equipment, are on the website

The owner, 2026-12-16 (issue 1 on the public repo, from the in-game report button): "I filtered by Mech Mortar 8, I expected to find the Crossbow D, I did not." Then: "The weapons have basic functionality, they should be included. (Also I have custom units with mech mortars and they were not being filtered out)"

- Cause: the eight 'Mech mortars (IS and Clan, 1/2/4/8) still had `special_rules: true` in mechsim/equipment.json, so the engine's unit notes said "equipment with special rules not yet fully modeled", and tools/build_web_lab.py leaves every such unit off the website (the owner, 2026-11-15). Six stock units were hidden: Crossbow D, Osteon A, Woodsman D, Ha Otoko-HR, Minsk 2, Antlion LK-3D. Shaped charge and airburst rounds are built (CR-TOAMMO, 2026-12-13); anti-personnel, flare, semi-guided and smoke rounds fire as shaped charge and are not offered as a choice.
- mechsim/equipment.json: `special_rules` false on the eight mortars (the `special_rules_ref` page note is kept).
- Why custom units were not filtered: the website's filter runs once, when the stock unit list is built (build_web_lab.py). A custom unit (custom_units.js) is checked in the browser only for whether the engine can read it; the engine's notes are shown to the player, and nothing is left out for them. The stock list and custom units now agree on mortars.

The owner, 2026-12-16, on the list of what else the website hides: "1-6. Fix HVAC's along the way."

- mechsim/equipment.json: `special_rules` false on the HVACs (/2, /5, /10), the iATMs (3, 6, 9, 12), the Nail/Rivet Gun, the three TSEMPs (cannon, one-shot, repeating), IS and Clan reactive armor and the Mek Taser. Each one's rules are built: HVAC misfeed and the heavy smoke behind the firer (attack_resolution.rs calls advanced_weapons.rs `hvac_misfeed` and `hvac_smoke`; reference/logs/cov_hvac.txt), iATM IMP rounds, nail gun, TSEMP effects roll, reactive armor, Taser. Smoke is drawn on both maps (tabletop.js, mapview.js).
- 67 stock units come back to the website in all, the six mortar units included: Antlion LK-3D, Aquagladius AQS-3, Ares ARS-V1 Hades, Atlas AS-700 Jurn, Black Hawk (Nova) X, Blade BLD-XR, Catapult II CPLT-L7, Celerity CLR-04-R, Cephalus B, Crossbow D, Doloire DLR-OD, Dragonfly (Viper) Z, Ebony MEB-12, Gauntlet GTL-1OC, Gyrfalcon 4, Ha Otoko-HR, Hauptmann HA1-OT, Hellion G, Huron Warrior HUR-WO-RX4, Icarus II ICR-2R and ICR-2X, Koshi (Mist Lynx) Z, Mad Cat (Timber Wolf) Z, Man O' War (Gargoyle) X, Marshal MHL-3MC, Mauler MAL-4X 'Todesbote', Men Shen MS1-OG, Minsk 2, Mongrel MGL-T1 and T2, Morrigan 3 and 4, Mortis MS-1P, Nova Cat I, Osteon A and Prime, Owens OW-1G, Pariah (Septicemia) A-Z and Z, Phoenix Hawk L PXH-11K, Poseidon PSD-V2, Prefect PRF-3R, Raptor II RPT-2X and 2X2, Raven II RVN-5X, Ryoken (Stormcrow) Z, Ryoken III-XP C, Savage Coyote Z, Shadow Cat F, Sunder SD1-OG, Templar TLR1-ORISC, Tenshi TN-10-OB, Thor (Summoner) Z, Trebuchet TBT-K7R, Turkina Z, Victor VTR-Cr, Vindicator VND-3LD (Dao), Warwolf (Prime, A, B, C, H), Woodsman D, Yinghuochong YHC-3Y, Zeus X ZEU-X, X2 and X4.
- Still hidden (the owner left groups 7-11): fluid guns and the vehicular grenade launcher (no effect on 'Mechs yet), units with cargo, industrial or primitive armor and structure, other unrecognized components, and LAMs.
- engine/core/tests/cl1_setup.rs, stage6_attach.rs, cl2_history.rs: a `special_rules` mark taken off since the Python answer key froze (rust false, python true) is that change, not a difference.
- advanced_weapons.rs header: no longer lists hvac_smoke as untranslated (it was built and wired; the note was stale).

### 2026-12-16 (CR-TWIST2, CR-ORDER1) - The automatic torso twist shows while planning; each phase starts in last turn's order

The owner, 2026-12-16: "Without being able to manually torso twist, the engine allowed me to plan fire on the awesome with both front and rear mounted weapons. When one was declared and the automatic torso twist activated: The Sprite should show the torso twist, weapons that are no longer valid to be shot would change their state in the weapon's grid. (The logs show that the rear weapons did not fire.)"

- play_questions.js `fireStance`: with no twist or flip picked by hand, the stance the shot will take is worked out from the plan as it stands (the plan's stance for several targets, else the engine's own pick: the first stance that leaves the fewest planned weapons out). `plannedStance` returns it in the target step, so the sprite, the arc lines, the twist arrows and the FLIP tag follow it before anything is declared. Tapping the body's facing while the automatic stance is twisted holds the torso ahead (a manual 0).
- play_panels.js `weaponState`: a planned weapon the stance leaves out of arc is greyed (manual twists too, where it stayed lit); a tap takes it off the plan (play_controls.js). The Fire! count, heat and the attack card leave it out, and `fireGo` does not send it (a target left with none drops out; the stance goes with the new first declaration).
- The owner's line of sight question (Griffin to Awesome through the 1108/1109/1208 corner): Core p.57, Intervening Terrain, counts a hex the line barely touches at a corner. The engine follows it; the owner: "Keep it by the book". No change.

The owner, 2026-12-16: "Activation sequence should go in the same order as was declared last turn. (Its currently having the last unit moved activate first.) ... The same logic applies to the Firing phase, tracked separately, for activation order."

- play_questions.js `ACT`: the page notes the order the person's units moved, and declared fire, each turn; at the next turn's move order and fire order questions the unit selected to begin with is the first candidate in last turn's order (a unit that did not act comes after). Turn 1, or a page reloaded mid-game, keeps the old default.
- tests/check_web_fireui.py: 1b (the automatic twist turns the sprite; a planned weapon it leaves out greys, is not counted and comes off the plan with a tap) and 4b (activation order).

### 2026-12-16 (CR-SPECTATE1) - A Spectate toggle in the action bar when only bots play

The owner, 2026-12-16: "If team 1 and 2 are bots, Context button slot 1 can become a Spectate button. Toggling it will set the run counter to 1. The refined
method is to not need to add the Human Team 3... (Adding a 3rd team to view a game is a non obvious solution. This fixes that problem.)"

- lab_units.js: the action bar's spare slot reads Spectate when no team is a person's and two teams have units (canSpectate). It is a toggle (pressed
  look, aria-pressed); on, the big button reads Watch and the Runs counter shows 1 and greys out, as for a game with a person; off, Run N and the count
  come back. The phone Map tab's Preview map still takes the slot on that tab; a lobby's Ready takes it while one is open.
- lab_results.js playGame: with Spectate on, the game handed to the play page gets an empty person's team ("Spectator") and one battle; the setup page
  shows no Team 3. lab.js keeps the toggle with the saved setup.
- Checks: check_web_ui.py asserts the toggle, Watch, the counter, the handed-over setup, the way back, and that a person's team takes Spectate away;
  its phone check expects Spectate in the spare slot off the Map tab.

### 2026-12-16 (CR-PLACARD2) - Placards sit outside the base with leader lines and always show bars; declared attack boxes show the weapon count; arc zig-zags on the ground

The owner, 2026-12-16: "transparent placards are too transparent. Placards should not be in the same space as the unit they represent... draw a line connecting
the base to the placard. They should not be in the hex of another unit as well. Lines should avoid crossing, and they should not cover each other. Add the armor
and structure bars to a placard regardless of how far away it is... red fills in the space where they got shorter... light red/dark red for armor/structure."
"Simplify the attack arrow's box to just the number of weapons in the attack. Make the attack arrows of previously declared attacks a bit wider."
"The firing arc zig zags should stay on the ground layer of the map rather then be displayed on top of terrain... They should still be visible under terrain."

- play_map.js: each placard is placed by a small search (12 directions, 4 distances from the base) that costs overlap with any unit's base (and its
  figure in 3D) or another placard as forbidden, and a leader line that crosses another line or passes over another unit as expensive; placards
  further out than the base edge get a leader line (dark under-stroke, team colour, a dot at the base). Card fill opacity .96; the bars are always
  drawn (the small-card cut-off is gone, the card is never scaled below 0.6). Each bar's track is its lost colour: light red #f28b82 for armor,
  dark red #a3262a for structure (BAR in play_map.js; the Unit card's armor diagram uses the same colours).
- play_questions.js drawMyAttacks: the declared attack's box shows only the number of weapons; the arrow is wider (3.6 with a dark 5.6 under-line).
  The planning arrow (the shot being set up) keeps its "count · to-hit" box.
- play_questions.js edgePath: firing-arc borders, range rings and a weapon's arc outline are drawn at the board's ground level (level 0) in 3D, not on
  each tile's top, so they stay connected across level changes; the overlay draws over the tabletop, so they show through raised terrain.
- Checks: check_web_view.py asserts every unit has one placard, no placard covers a unit's base or another placard, no leader lines cross, each placard
  has three bars with the lost colours; check_web_fireorder.py asserts the declared arrow's box is a bare number and its line is wider than 3.

### 2026-12-16 (CR-WATCH5) - A published build loads whole; a browser check of per-declaration playback against a bot
- Asked: the owner, 2026-12-16 14:17 UTC: "The attack animation is now waiting until everything has been declared and then playing everything in order.
  ... I declare, it plays the animation. The enemy declares, it plays the animation for that attack." His game ran 18 minutes after the publish
  that carried CR-WATCH4 (per-declaration playback).
- Found: the engine sends each declaration before the next question (CR-WATCH4); a scripted human-vs-bot run shows it. The site's files were
  each cached for 10 minutes on their own and loaded by plain names, so a page opened soon after a publish could run new scripts with the old
  engine or the reverse; the old page played every attack at the phase's end, as he saw.
- Changed: `tools/build_web_lab.py` `stamp_build`: every script, style sheet and engine file the built pages load (the lazily loaded 3D view
  and 'Mech pictures included) is asked for as `name?v=<build>`, so a page runs one build whole. coi-sw.js keeps its plain name.
- Test: `tests/check_web_declplay.py` (new, in the web group): a person against a bot; in a weapon attack phase the bot's declaration plays
  between two of the person's declarations, and the person's own plays before their next question.

### 2026-12-16 (CR-TMM1) - The moved unit's TMM box shows the number alone

The owner, 2026-12-16: "The TMM information next to the placard during the movement phase does not need the "TMM" label. Just say +#, whatever the # is."

- play_map.js: the box beside a moved unit's placard reads "+2" (was "TMM +2"), a zero as "+0"; the box is narrower to fit. The Unit tab's flag line keeps "TMM +N".
- Found on this PR's checks: custom_units.js `readFacts` cleared the picker's status line when its background read of linked designs ended, so "2 units added" could vanish if the read finished just after an Add (check_web_custom "the picker says what was added"). It now clears only its own "Reading N linked designs..." line.

### 2026-12-16 (CR-PERF3) - Rebuilding the 3D board no longer throws away its shader programs; a unit's move rebuilds only what it touches (REVIEW PENDING (higher-level model))
- The owner's second performance report (build 717cb6d2, camera follows off): median frame 16.7 ms and 11.3 frames a second on average (was 2.5),
  but a ~1 s frame about every second, still there at the lowest quality (639x307 pixels, pixel ratio 0.5), so not the screen size. Every long
  frame held "redraw (everything)" and "3D units sync"; the quick ones did not. The automatic quality had judged those frames and gone to level 5.
- Cause (tabletop.js): every unit move changed the occupied hexes, and setOccupied rebuilt the whole board (buildStatic); every units sync
  rebuilt the units. Both disposed the old group at once, and three.js deletes a shader program as soon as no material uses it, so the next draw
  compiled every program again. Compiling shaders is slow on Windows graphics (ANGLE over Direct3D), and the time shows in the draw call.
- tabletop.js: V.retire takes an old group out of the scene and disposes it after the next draw (V.flushRetired in V.render), when the new
  materials hold the same programs. The trees, jungle, rocks, rubble, dunes and buildings are a group of their own (V.buildProps); setOccupied
  rebuilds only that group, and only when a hex whose holder changed has woods, jungle, rough, rubble or sand (the props that stand back around a
  unit). The floor picture and the mine and lost-limb symbols are drawn once and kept across rebuilds (spriteTex).
  setUnits keeps the last list's key and rebuilds the units only when a unit changed (the page sends them on every redraw).
- Automatic quality: the two frames after a rebuild (V.rebuilt) are not judged. A level left for being slow can be tried again after ten quick
  judgements in a row (about 30 s of quick drawing); a level left twice stays left this visit. A device that stored a low level starts there and
  steps back up on quick frames.
- The owner's third report (human vs bot, still build 717cb6d2): 44 frames a second while a question waited, but the view stayed at level 5, the
  level remembered from the slow session, because it draws only now and then while he decides and judged only continuous drawing. Now a visit
  starts one level better than the remembered one, and 36 single redraws drawn in under 10 ms each (12 at a time, three judgements) try the level
  above, once a visit and never one already left. The same report showed about 1000 line-of-sight shade polygons made again with every 3D frame
  (drawMap up to 173 ms): the shade is one path now, a subpath per shaded hex, for the hexes on screen only (play_questions.js drawLosShade);
  check_web_view.py counts the subpaths.
- perf_rec.js: the board, props and units rebuilds are measured ("3D board rebuild", "3D trees and rocks rebuild", "3D units rebuild"); every
  row of WHERE THE TIME WENT says how many times it ran; the report counts the new shader programs built while recording (and how many in frames
  over 250 ms), a long frame says how many it built, and the timeline shows the programs, geometries and textures the graphics chip holds.
- tests/check_web_perf.py: rebuilding the board and units builds no new program and loses none; the old groups are disposed after the next draw;
  a rebuild's frames are skipped by the judge; a move on clear ground rebuilds nothing of the board, into woods or rough only the props; stepping
  back up to a level left once takes the longer run, to one left twice never; the report has the new counts.
- The owner, 2026-12-16: "Get that done, plus whatever you can on keeping the frame rate and graphics decent. Merge and publish all of them when ready."
- Found by the speed check (2026-12-16): the playback's camera follow took a frame's time stamp that lay before the loop began as a negative step, and a negative step turned the camera away from the action without bound (tilt in the billions of degrees after a recorded bot battle). The step is now never below 0, in the playback loop, the 3D follow and the flat follow. check_web_perf checks the camera stays within its limits after the recorded playback, and waits for the follow to settle before counting frames; it reads the whole canvas for a drawn pixel.
### 2026-12-16 (CR-FLIP1) - The FLIP tag clears when the arms come back

The owner, 2026-12-16: "check to see if the "Flip" tag lingers. That should only show up for a moment during the firing phase and then reset. So either the bots keep flipping their arms for no reason, or something is odd."

- Cause: a step's unit record (history.rs `unit_state`) carries `flip` only while the arms are flipped. Playback (`pbApply`, play_playback.js) and the REC layer's past board (tt_layer.js `enter`) laid the step's record over the unit as it was, so a `flip: true` once seen was never taken off: in a watched battle it stayed for the rest of the game, in a played one until the next question, and REC showed it at steps before the flip.
- Fix: both start the unit from `flip: false` before the step's record. The engine was right (arcs.rs `end_turn` puts the arms back in the End Phase).
- The bots are not flipping without reason: across the reference logs they reverse arms 34 times against 1318 torso twists, each with a target in the rear arc.
- The other flags, checked the same way (the owner: "Are there any other things that will bug out similarly?"). A step names every other field each time (hex, facing, twist, prone, shutdown, destroyed, heat, pilot hits, armour, crits), so PRONE, OFF, the twist arrow and sprite, heat and destroyed set and clear with the steps; `flip` was the only field a step leaves out when off. Moved, move mode, TMM and the Narc / iNarc pods are not in a step at all: the live game takes them from each question's full state, so they are right at every question and are not drawn in a watched battle or on a past REC step. One wrong line came out of that: the Unit tab's flags said "not moved yet" for every unit in a watched battle and at every past REC step, where whether it moved is not known. Those units now carry `moved: null` (pbBoot, replayBoot, REC's past board) and the line is left out (`tabFlags`).
- Guard: tests/check_step_state.py (a second, no browser; run by run_checks.py on every change) reads the fields history.rs `unit_state` adds only sometimes and fails if pbApply or REC's past board lays a step over a unit without resetting each one first.
### 2026-12-16 (CR-FOLD1) - Unit search ignores accents

The owner, 2026-12-16: "Gùn is the name of one of the mechs. Problem is, I don't have that kind of U on my keyboard. Can we normalize letters so
that searching for gun returns Gùn?"

- `foldText` (lab.js): lower case, NFD with the combining marks dropped, and the letters that do not come apart (ø, æ, œ, ß, đ, ł, þ, ð, ı)
  spelled out. Used on both sides of the Unit Browser's name search (chassis, model and name), the custom units list's name search
  (custom_units.js), and the advanced search's tech and book fields. "gun" now finds Gùn GN-2O and its variants.

### 2026-12-16 (CR-PERF2) - The 3D view sets its own quality, and a settled camera stops drawing (REVIEW PENDING (higher-level model))
- The owner's performance report (Firefox, Intel HD Graphics 400, 150% screen scaling, bot watch, 2.5 frames a second): 76% of the time was the 3D
  draw call (307 ms a frame) on a 1917x922 smoothed canvas, 161 draw calls, 84k triangles; playback logic under 1 ms. His call on the fix
  (2026-12-16): "Some of those go into the why would this even be a setting? Not drawing when nothing happens seems like a duh. In this case,
  I think automation is the way to go."
- tabletop.js, AUTOMATIC 3D QUALITY: five levels (pixel ratio up to 2 with smoothing; ratio 1 with smoothing; ratio 1 without; 0.75; 0.5;
  repeats dropped on an unscaled screen). Only frames drawn one after another are judged (camera turning, a unit moving), over 24 frames or 3 s;
  slower than 50 ms a frame steps down one level, quicker than 20 ms three times running steps up, never to a level left for being slow this
  visit. The level is remembered on the device (localStorage bm_q3d). Smoothing is fixed when a WebGL canvas is made, so V.makeRenderer puts a new
  canvas and renderer in the old one's place (the scene carries over). No setting in the Menu; Debug info and the recorder report show the level.
- tabletop.js, DRAW ONLY ON CHANGE: the view already drew only on request; the playback's camera follow asked for a frame every frame even after
  the camera had arrived. aimApply now asks only when the camera moved (by its 0.001 signature).
- perf_rec.js follows a swapped renderer, marks each quality change and adds a "3D quality (set automatically)" line.
- Not done: merging more draw calls. Trees, rocks and the other props are already instanced (one draw per kind); whether the remaining draws
  matter on the owner's chip shows in his next report, once the pixels are fewer.
- tests/check_web_perf.py: a settled follow asks for no frames; a slow judgement steps down; the no-smoothing level makes one new canvas that still
  draws; quick frames step up but not to a level left for being slow; Debug info shows the level. It prints a TIMES line (fps, median frame,
  quality reached) that the CI log keeps.
- Fixed while merging main: CR-FIX3's comment on the torso twist ran over `pic.renderOrder = 4; g.add(pic);`, so no unit picture was added to
  the 3D scene (caught before it was published). The code is back in front of the comment, and check_web_perf.py now checks every unit on the
  map has its picture in the scene.
### 2026-12-16 (CR-FIX3) - Torso twist turns the sprite, the PRONE flag clears when a unit stands in playback, the home screen app fits its window

The owner, 2026-12-16: "When a mech torso twists the sprite on top should change its facing to match. I saw a unit move while the prone tag stayed
on for the movement. When using the widget to open battlerom, the bottom of the screen is out of bounds. Rotating to landscape and back fixes it."

- Torso twist: `torsoFacing(u)` (play_questions.js) is the legs' facing turned by the twist picked for the shot being planned, else the engine's
  `twist`. The flat map's sprite (play_map.js) and the 3D picture (tabletop.js, new unit field `torso`) turn to it; the hex base, its white
  arrow and its front stripes stay with the legs, and the amber twist arrow is unchanged.
- Prone in playback: a move step's state landed only after the hops, so a unit that stood up hopped along its route still flagged PRONE (and on
  the half-height 3D base). `pbMove` now clears `prone` before the first hop when the step's events hold a successful STAND_ATTEMPT.
- Home screen app: the Lab's `.window` (and the phone picker, the About and custom dialogs) and the play page's `#app` were sized by 100dvh / 100%,
  which a full-screen app can keep at its first size when the window settles after launch. A small inline script in both pages' heads sets
  `--app-h` to `innerHeight`, measured again on resize, rotation, return to the page, display-mode change, and a few times in the first 3 s
  (a quiet change also sends one `resize` so the play page's own layout follows); the heights use `var(--app-h, 100dvh)`. Not seen on a phone
  from here: the owner's home screen launch is the test.

### 2026-12-16 (CR-PERF1) - The performance recorder, and a Troubleshooting section in the Menu (REVIEW PENDING (higher-level model))

The owner, 2026-12-16, after the frame rate fell to 1 while he watched two bots in the 3D view: "Could we add such a think to watch a game and
generate a report on whats going on? Then give the report to you?" and "add another category to menu. 'Trouble shooting' add the new tool
there, and move debug info and widget labels into that category."

- `perf_rec.js` (new, play page): Menu > Troubleshooting > Record performance starts it, the same item stops it and shows the report (Copy /
  Download, bug_report.js). While it records: every frame's length; the page's own work by name (redraw, drawMap, chrome, syncTabletop,
  drawUnits, drawSelCard, drawDebug, renderReport, feedLog, buildMap, pbApply, take: wrapped at start, put back at stop; the 3D view's render and
  its WebGL draw call through the new `MV.three()`); a 50 ms heartbeat timer and how late it fires (page thread busy vs the browser waiting on
  drawing); a graphics probe every 2 s (one pixel read back after a 3D draw: the wait for the chip); per second: frames, worst frame, element
  count, overlay marks, draw calls, triangles; markers for questions, engine steps fed (kinds, turn, size) and page errors. The report: device
  and options, frame summary, where the time went, by what the page was doing (playback with the camera following or still, waiting on the
  engine, a question waiting), the 12 longest frames with their scripts, a 5 s timeline, markers. No team, unit or player names.
- The earlier sync log (Menu > Online > Download the online log, `onlineLogDownload`) is unchanged: it records network events, not frames.
- Menu: new section Troubleshooting (Debug info, Label the widgets moved from View, Record performance / Show the last performance report).
  The Options tab has the same three under a Troubleshooting heading. Report a problem offers the performance report as a download when one exists.
- Found while building (not fixed here, for the report to confirm): the engine already plays in a Web Worker (playworker.js), so its thinking
  does not hold up the drawing; per frame of playback the page rebuilds the whole SVG overlay (drawMap, also on every camera frame through
  `onCamera`), and drawMap calls drawDebug, which with Debug info on reads the layout and counts every element; a watched battle re-renders the
  whole battle report on every step (`pbApply` -> `renderReport`), which grows with the battle.
- `tests/check_web_perf.py` (new, in the website checks): a watched 2-turn battle in 3D at 1x with the camera following, recorded through the
  Menu action; checks the section, the report's parts, the counts, that stopping restores everything, no names; prints the whole report.

### 2026-12-16 (CR-WATCH4) - Playback follows the declarations as they are made, a held fire included (REVIEW PENDING (higher-level model))

The owner, 2026-12-16 (human vs bot): "I'd fire 1 unit. One of there's would reply. My next 3 units skipped fire due to no LOS. Then all 3 of the
enemies units fired in a row. Turns and thus the animation should happen when a unit declares its action. (So I fire 1. It fires 1. I don't fire 1.
It fires 1.)" The engine's order was right (sides alternate, loser of initiative first); the page was shown the attacks only as RESOLVED, after the
whole phase was declared, and a unit that held fire had no step, so the other side's remaining attacks came one after another. No rule changed.

- `Battle::decl_feed` / `history::decl_item`: in a play session each fire slot, as it is declared, makes an item {"step": {"k": "decl", "of":
  "fire", "unit", "targets", "fired"}, "events": the records it wrote (its ATTACK rolls, a HOLD_FIRE)}; a slot that holds has no targets. A
  physical attack that is made has one too ("of": "phys"; a unit with none is not shown in that phase). Not a replay step: the replay, its step
  numbers and the branches addressed by them are unchanged.
- `play_session.rs` `flush_decl`: the items go to the page before the person's next question and before the next replay step, numbered by the
  step they follow ("i") and their place after it ("d"). With secret declarations they wait for the phase's last declaration (the first
  resolved attack's step sends them). `lab_online.js` `feedOut` sorts them by (i, d), so a host sending a game again repeats none.
- `play_playback.js`: an attack plays from its declaration item (each target in turn, its weapons from its own records); a held fire turns the
  camera to the unit and its card reads "Holds fire" with the engine's reason for 0.6 s (PB_HOLD); the resolved fire and physical steps are not
  shown again. The phase-wide ATTACK buffer (PB.decl, CR-WATCH2) is gone: each item carries its own.
- Checks: `core/tests/play_session.rs` (declarations sent in order, holds included, with their weapons, before the attacks are resolved, and
  matching the resolved attacks in order); `tests/check_web_watch.py` (a held fire is shown).

### 2026-12-16 (CR-WATCH3) - Playback: the camera follows by turning where it stands (pan and tilt), not by moving (REVIEW PENDING (higher-level model))

The owner, 2026-12-16: "using movie technical terms. I want to Pan and Tilt to follow the action. What is currently happening is Dolly and Truck. The
location of the camera stays constant (Unless moved by the player.), It's angle is the variable that changes to track motion." The plan (no zoom;
far action may sit above the middle; big swings at a capped speed; no spin near the spot under the camera; the flat view slides only as needed;
a hand on the camera ends the following) went to him first; he answered "Build and publish. This is turning iterative based on feel."

- `tabletop.js` `aimStart` / `aimStep` / `aimBack`: the eye's place is noted at the start of an action; each frame sets yaw and tilt so the look
  from that same eye meets the action's point, and the target and distance follow from them, so the eye never moves. Turning eases in (0.12 s lag)
  and is capped at 240 degrees a second (times the playback speed), the short way round; tilt stays within 0..70 degrees (past that the action
  sits above the middle); within 2 hexes of the spot under the eye only the tilt changes. No clampT on the target while aiming (it would move the
  eye at the table's edge). At the end it turns back to its first angles in 0.25 s. Any other change to the camera (the player's hand) ends the
  following for that action and there is no turning back.
- `mapview.js` `followStart` / `follow` / `followEnd`: the same calls for both views. The flat view, seen from above, has no angle: it keeps still
  while the point is inside the middle of the clear area (18% margins), slides only as far as needed, and glides back at the end.
- `play_playback.js`: `pbFollow` turns the camera toward `PB.aim` (the moving piece's hex, the jump's or the line's tip) every frame; before a move
  or an attack it waits up to 0.9 s for the camera to get there (`pbSettle`), so a swing round to something behind reads as a turn. Replaces the
  centreOn / lookBetween / camGet / camSet calls (kept in mapview.js, no longer used by playback).
- Checked: the aim arithmetic in Node (the eye stays at the same place to 0.01 for targets on every side and past the tilt limit). Not checked in
  a browser here (no Chromium in this container); `check_web_watch.py` runs the playback in CI.

### 2026-12-16 (CR-WATCH2) - Playback: every attack lists its weapons; held fire is not shown; the attack line draws twice as fast (REVIEW PENDING (higher-level model))

The owner, 2026-12-16, on the live playback: "Also the attack information is not consistently being shown in the SelCard. Attack draw can be faster.
(Though linger time seems good so far.)"

- FOUND: the engine rolls every attack of a phase before it resolves the first (attack_resolution.rs), so the phase's ATTACK records all come in its
  FIRST attack step's event slice and the later steps carry only HIT records. The page took each attack's weapons from its own step, so in 3 bot
  battles (seed 7) 243 of 327 attack steps showed an empty card. Of those, 98 were held fire (HOLD_FIRE: no line of sight, no weapon can bear):
  a line was drawn though nothing was declared.
- FIX (`play_playback.js`): `PB.decl` keeps the phase's ATTACK and PHYS_ records from every fed step, shown or not (any step that is not an attack
  ends the phase); an attack takes its own from them. An attack with none (held fire) is not shown. Checked against the 3 recorded battles: no
  attack step that fired is left without weapons; physical attacks were already right.
- Line: 0.05 s a hex, 0.2 to 0.6 s (was 0.1 s, 0.4 to 1.2 s). The time on screen after the line lands is what the first pacing gave (0.3 to 1.1 s).
- `tests/check_web_watch.py`: every attack shown lists its weapons.
- Not changed yet: the camera turning in place (pan and tilt) instead of sliding; the plan waits for the owner.

### 2026-12-16 (CR-WATCH) - Watching a bots' battle: a player with no units watches, the engine feeds each step live, the page plays the other side's moves and attacks back at a pace that can be followed; online watchers (REVIEW PENDING (higher-level model))

The owner, 2026-12-15: "The base idea is to be able to watch 2 bots fight, which means slowing down their actions to something that can be followed. The
side benefit is you can have players without forces watch a game between humans as well. This means the game needs to accept starting with more
players then there are teams." Camera: "when the other team takes an action, you see what action is taken by tilting the camera to focus on it and
then returning to camera's original position", a unit's base hopping hex to hex and turning, an attack line growing from the attacker with the
camera on its front, the weapons listed in the unit card; "Maybe .3 seconds per movement action ... no movement takes longer then 5 seconds";
"Eventually I'd like an audible 'Foot step' sound per hex moved". 2026-12-16: "Attack arrows being animated ... longer arrows should take a bit longer
to get to the target. But there should be a minimum time on screen so the attacks list can be recognized. Think max time is 2 seconds, maybe."
- **More people than teams** (`play_session.rs` `take_human_teams`, used by the Lab's play_check / play_start and the browser build's play_run and
  engine.js `asBots`): a Human team with no units is a watcher. It leaves the battle and still counts as a person. The Lab's Watch button had never
  worked ("team Watcher has no units"); it does now. Test: `a_watcher_with_no_units_counts_as_a_person_and_leaves_the_battle`.
- **The live step feed** (`history.rs` `feed_item`, `Link::feed`, `Game::poll_feed`, play_poll's `feed_from`; browser build: playworker.js posts
  `{ev: "feed"}`, engine.js keeps it): every step of the battle (its state, its events: MOVE_PATH, ATTACK, HIT ...) reaches the page as it is played;
  the first carries the board, units and teams. Test: `a_watched_battle_feeds_its_steps_as_they_happen`.
- **Playback** (`play_playback.js`, new; the owner's answers 2026-12-16: "Declarations." / "Yes, play out your own actions." / "Camera tilt happens every
  time the opponent declares an action, then returns to you as you plan your own action."): every move and attack plays, his own too. A move hops
  along its path, 0.3 s a hex, 5 s at most for the whole move; a jump is one 0.8 s arc. An attack is shown as declared: its line grows from the
  attacker, 0.1 s a hex (0.4 to 1.2 s), the weapons with their to-hit numbers in the unit card, 1.5 to 2 s on screen in all (longer for more
  weapons); what hit shows at the phase's end as before (a fire or physical step changes nothing on the map). Physical attacks the same. For the
  other side's actions the camera follows and goes back after each one; his own actions play where he is looking; a watched battle follows
  throughout. A bar: Pause, Step, speed 0.5x to 4x, Skip, Camera follows. Hooks for later sounds: `PB.footstep` (one call a hex) and
  `PB.attackSound` (one call an attack). Page tests run at full speed unless `bm_playback` is 1.
- **Camera calls** (mapview.js / tabletop.js `lookBetween`, `camGet`, `camSet`).
- Test: `tests/check_web_watch.py` (a watched bots' battle to its end: map from the feed, the bar, a unit moving hex by hex, a growing attack line, the
  weapon rows, the sound hooks, no page error). Not run here (no browser in this container); the GitHub checks run it.
- **Online watchers** (the owner, 2026-12-16: "Build it."; the brief: "more players than teams, ready check from everyone"). A third person types the
  room's short code under "Watch a game" (online.js `watchFlow`). The relay (`online_relay/handler.js`, WATCHERS) has up to 8 WATCH SEATS per room:
  the watcher leaves an offer on a seat, the host's page lists the waiting seats with its token and answers each (lab_online.js `watchPoll`: every
  5 s in the lobby's first 10 minutes, then 20 s; in a game 15 s while a watcher's link is lost or in the first 3 minutes, else 90 s; an older relay
  is not asked again). Each watcher is linked to the host's page only. The watcher sees both teams, the map and the options, all locked, and the
  people (`roster`, from the host, also shown to the guest); it has its own Ready, and the host starts the game only when both players and every
  connected watcher are ready. The host's game page sends its battle's steps (play_playback.js `pbTake` -> `ON.feedOut`) and the end
  (`ON.feedEnd`) as numbered game events on each watcher's link, so a dropped link loses nothing (`sync`); a watcher who joins late gets the whole
  battle so far, shown without animation until it has caught up (`PB.behind`). The watcher's game page (play.html?online=1&watch=1,
  play_report.js `onlineWatchBoot`) runs no engine and plays the steps as the Lab's Watch does. A watcher's lost link comes back by itself on its
  own seat (online.js `_autoWatcher`). A host page that was reloaded starts a new stream (`feedId`), and the watcher's page starts again from it;
  steps a returning host page shows again are sent once (`i`). A watched battle never writes this browser's saved game (`SAVE.watching`; the
  Lab's Watch too, which used to). Tests: the relay part in `tests/check_relay_reconnect.mjs`; a watcher in `tests/check_web_online.py` (joins,
  sees the setup locked, holds the start until ready, ends with the host's result through the cut, the reload and the rejoin).
  **Needs a relay redeploy** (worker.js and handler.js: the watch seats) before "Watch a game" works on the live site; until then "Watch a game" says
  "Watching is not available on this server yet.", and the host's page stops asking after one try.

### 2026-12-15 (CR-ABBREV) - Short names from the width sheet, no MP on the turn arrows, action bar on the bottom, Runs arrows, tabs, Debug info off (REVIEW PENDING (higher-level model))

The owner, 2026-12-15: "Go ahead and work on the abbreviation pass and the just added MP label removal. All buttons on the action bar should be aligned
bottom. The Runs button on the front page needs up and down arrows to help bring attention to that is a setting. Main Tabs need higher contrast,
they're kinda grey on grey if they're not selected. ... The Debug info option in the menu should be default off. (Friend couldn't figure out how to
make it go away.) Go ahead and work on these, merge and publish when they're done." And earlier: "The MP counts next to the turn arrows during the
movement phase are to be removed."
- **Short names from the sheet** (`tools/weapon_name_widths/make_web_names.py` -> `engine/lab/web/weapon_names.js`, GENERATED): every row of
  `weapon_name_widths_v3.xlsx` (Weapons & Equipment) at each width 35..6, tied to its equipment entries (equipment.json aliases, so "ISERLargeLaser",
  "IS ER Large Laser" and "CLERLargeLaser" all find their row; "Clan/IS" rows serve both); five rows tied by hand (aPDS, C3 Master, C3 Master
  (Boosted), Enhanced PPC, Prototype AC/2). One-shot launchers the sheet has no row for take their base row with the sheet's rule 6 marker
  (" (OS)", "OS", "o"). `wnFit(name, width)` gives the sheet's form for a width; `<span data-wn>` is fitted to its box (longest form that fits,
  refitted on new content, clicks and resize). `run_checks` checks the file matches the sheet where openpyxl is installed.
- **Where**: the weapon boxes (8 characters on a phone, up to 11 on a big screen, by the old scale), `shortName` (8: physical boxes, device boxes),
  the record sheet's crit lists, destroyed list and weapon lists (fitted to their box), the Lab's unit sheet crit slots and the crit survival map,
  the combat report (the sheet's full names in place of "ISERLargeLaser"). A name the sheet has not got keeps the page's old short form.
- **Ammo tags** (play_panels.js `ammoTag`): the Ammo types tab's grid tags (Heat, SG, MagP, T-Std ...), with the sheet's per-family exceptions
  (MML Thndr / SwrmI, Clan or MML MineC, Narc Home, Clan Narc Expl, artillery HE). Shown when the round is not standard, and always for the families
  the sheet tags always (ATM, iATM, Arrow IV, artillery, mortars): those boxes now show "Std" with standard rounds.
- **Turn arrows** (play_questions.js `arrowRing`): the MP labels are gone (backlog item 18 withdrawn); path step labels stay.
- **Action bar** (play.html): the left and right groups, the round icon buttons, the MP readout and the centre column align to the bottom.
- **Runs** (index.html, lab_start.js `runsStep`, lab.css): up and down arrows beside the number step through 1, 2, 5, 10, 20, 50, 100 ... 100000;
  a tap elsewhere on the button opens the box to type a number, as before.
- **Main tabs** (lab.css `.tab`): unselected tabs are the button face colour with dark text and a border, a lighter hover; the selected tab as before.
- **Debug info** (play.js): off by default; the Menu switch still turns it on. check_web_view.py now checks it starts off and still shows the window size when on.
- **Menu sections** (the owner, 2026-12-15: "Menu probably needs drop down sections that open when you click on the catagory title. (The ones with arrows
  that point at the title, and then point down when the catagory is expanded."; "Add the sections. Figure out defaults later."): the game's Menu
  (play_panels.js `drawMenu`, `MENU_OPEN`) has its five headings as titles that open and close: Weapons in the fire phase, Look, View, Online (online
  games), Game. The setup page's Menu (index.html `details.msec`) has Resume game on top and three sections: Files (open game, open run, save run),
  App and accounts (Add to home screen, Accounts and custom units, About), Diagnostic log (download, copy); Report a problem stays outside the
  sections at the bottom of both menus, one tap away (keeper K10 checks the game's Menu has it). The arrow
  points right at the title when closed, down when open. Default for now: every section starts closed; the game's Menu keeps open ones open until the
  page is closed. The menus still scroll (their max height and overflow are unchanged). Tests that open an item now open its section first.
- Not checked in a browser here (no browser in this container); the GitHub checks run the page tests.

### 2026-12-15 (CR-INSTALLFIX) - Add to home screen: whole on the screen, one clear line per browser (REVIEW PENDING (higher-level model))

The owner, 2026-12-15 (on a PC, Firefox): ""Add to homescreen" is appearing just below the menu button, half off the screen. Its instructions are
unclear when using firefox." and "be nice if it could just install with a Yes/No prompt in the pop up."
- **Half off the screen** (`lab.css` `.dialog.install`): the general `.dialog` rule's `margin-left: -190px` (for dialogs centred with
  `left: 50%`) moved the box 190 px left of where openDialog placed it (60 px), so half of it was off the left edge. Margin 0, no resize.
- **Yes/No prompt**: where the browser has its own install window (Chrome, Edge, Samsung Internet: beforeinstallprompt) the Menu item
  already opens it directly, with no instructions (CR-HEXLOGO). Firefox and Safari have no such window that a page can open.
- **One line per browser** (`lab_start.js`): Firefox on Windows (143 and later): the web apps button in the address bar; Firefox on
  Android: Add app to Home screen; Edge: Apps > Install this site as an app; Chrome: Cast, save, and share > Install page as app (Android:
  Add to Home screen > Install); Safari on a Mac: File > Add to Dock; iPhone / iPad: Share > Add to Home Screen. Firefox on a Mac or Linux
  cannot install web apps (Mozilla's support page, "Use web apps in Firefox for Windows"), so the item is hidden there.
- **Brave and other browsers** (the owner: "Brave and other browsers?"): no browser is named to decide whether the Yes/No window opens; any
  browser that fires beforeinstallprompt gets it (Chrome, Edge, Opera, Samsung Internet per caniuse; Brave and Vivaldi are Chromium but not
  confirmed). For the fallback line Chrome and Edge are named only from `navigator.userAgentData.brands` (Brave, Opera, Vivaldi also say
  "Chrome" in the user agent); any other browser gets the general line, which adds that Chrome and Edge can install BattleROM.

### 2026-12-15 (CR-HEXLOGO) - Hex logo, installable app, games in the same tab, help text and "Lab" out (REVIEW PENDING (higher-level model))

The owner, 2026-12-15: "Take the Battlerom SVG already in use and place it over a chamfered hexagon based on the top of our level hexes on the map.
Color should be light, possibly a metallic gray ... slightly taller then the Battlerom (maybe 15% taller?) ... For the purposes of my button put
those over a black background with the "Holo tables" grid running through it. For the logo the black background is excluded." Also: a home
screen / desktop button like Mekbay's that opens full screen; "get rid of the yellow alpha banner"; "Kill all the help text again ... just the
name"; "Non networked games need to stop making pop ups"; "Not return to Lab. you missed a combat lab reference."
- **Logo** (`tools/make_brand_icons.py`, the only source of these files): the BRM-5 box over a flat-top hex (first 15% taller than the box, now 7.5%; see below), its top face
  set in 0.17 of the radius as a bevelled level hex is (tabletop.js), six chamfer facets lit from the upper left, light metallic gray, a soft
  shadow. `logo.svg` (transparent; the favicon) and the title bar's data URI in `lab.css` (the lockup box widened to 60x52).
- **App icon**: black, the holotable grid (cyan, every third line stronger), a faint glow, the hex logo: `icon-192/512.png` (any),
  `icon-maskable-192/512.png` (the whole hex inside the 0.4 safe circle), `apple-touch-icon.png` (180), `favicon-32.png`. PNGs need `pip install resvg-py`.
- **Installable** (`manifest.json`, both pages' heads): start at the setup page (`./`, was play.html), fullscreen then standalone, the icons above,
  iOS home-screen tags (status bar black). No new service worker (coi-sw.js only adds headers; nothing is cached, so a publish is never stale).
- **Same tab** (`lab_results.js` `openPlay`): Play and Resume open the play page in this tab, not a new one; Return to setup comes back to the
  tab that was open (`lab-page` in sessionStorage, `lab_start.js`). An installed app needs this too: a new tab would leave the app's window,
  and on an iPhone a home-screen app's storage is its own, so the setup could not be handed over. Online games keep the lobby's frame.
- **Help text** (`lab_options.js` Configure window): munition names only (no "(x0.8 shots)", no effects), no TAG tooltips, no Core page
  tooltips on the console warrior and half load, the starting-states and Narc notes gone. **Alpha banner** gone (the ALPHA tag stays).
- **Box on the hex's bottom edge** (the owner, 2026-12-15: "Align the bottom of the hex with the bottom of the box, as if both are sitting on the
  same surface"); its shadow falls beside it. Then "keep the current top margin constant": the margin above the box stays 7.5% of its
  height, so the hex is now 7.5% taller than the box. "The hex should fill the button, but its the box that gives the visual highlights":
  the hex's corners reach 0.49 of the icon's size from the centre (any, apple). "if possible keep the hex inside the non cropped area too":
  the maskable icon's corners at 0.39, inside the 0.4 circle no phone crops.
- **Add to home screen** (the owner: "Probably the menu for now"): a Menu item on the setup page of the browser build, hidden in the installed
  app; it opens the browser's own install window where there is one (beforeinstallprompt), and otherwise says where the command is (iPhone /
  iPad: Share > Add to Home Screen; Mac Safari: File > Add to Dock; others: the browser's menu).
- **Menu scrolls on a short screen** (the owner: "Menu does not scroll down in wide screen phone mode"): the setup page's Menu gets a height
  limit under its button and scrolls (`lab.css`, `lab_start.js`); the play page's menu (already scrolling) holds the touch to itself.
- **"Lab" in what the player reads**: Back to the Lab -> Return to setup (play menu, Report, end card, no-game cards); time travel, Get Results,
  replay, bug report and online texts say setup / Results tab / desktop program. Left: the desktop build's "start CombatLab" messages (its
  program file is still combatlab.exe) and old save-file keys read for compatibility.

### 2026-12-15 (CR-DOMAIN) - battlerom.com points at the game (REVIEW PENDING (higher-level model))

The owner: "Domain has been verified. Go ahead and continue on your own." Done in Cloudflare (zone battlerom.com, DNS only): A x4 and AAAA x4 for the apex to GitHub Pages, CNAME www to logajam.github.io, TXT `_github-pages-challenge-logajam` for GitHub's domain verification. The relay's own record (`play`) was not touched. `tools/publish_web_lab.py` `SITE_DOMAIN = "battlerom.com"`: every publish writes the CNAME file, which is how the Pages custom domain is set (the session's GitHub proxy does not allow the Pages settings API). The Cloudflare token needed Zone > DNS > Edit added (the owner did that). See INTEGRATION__BATTLEROM_DOMAIN.md.

### 2026-12-15 (CR-ROOM5) - Room codes back to 5 characters (not yet live: rides with the next publish and relay update)

The owner: "I'd drop it back down to 5 characters. we're not protecting anything important, just discouraging casual interlopers."
- `online_relay/handler.js` `CODE_LEN` 5 (was 7 since CR-RELGUARD); README, the Trust panel text and the tests say five. The 32-letter alphabet,
  the secrets on a joined room and the lockout (5 wrong codes a minute, 1 minute doubling to an hour) are unchanged.
- Odds with 100 rooms waiting: each guess hits about 1 in 335,000; one address gets about 150 guesses a day, about 1 in 2,200 a day.
- Not done on purpose: counting a guess the moment it arrives (guesses sent at the same time can each pass the check before the
  earlier misses are counted, so a few slip past the 5-a-minute limit). The owner's call: casual interlopers only.
- Tests: `check_relay_reconnect.mjs`, `check_web_online.py`.

### 2026-12-15 (CR-TEAMLIST) - Team list: Unit and Model columns, skill arrows, fits a phone; every bin configurable

The owner, 2026-12-15: "a units Name and its Model are still not in separate columns in the team list or the add unit list. The Gunnery and pilot
values should have up down arrows ... Every ammo bin should be configurable, even if the only option is the one ammo type that is available to the
weapon. This includes One shot weapons ... A Mine dispenser gets 2 ammo bins so it can carry multiple ammo types as per the rules."
- **Team list** (`lab_units.js`, `lab.css`): Unit and Model are their own columns (from the unit file's chassis and model; a changed unit's model
  says "(modified)"); Gunnery and Piloting are a small number box with up and down arrows (greyed at 0 and 8), and those two columns are exactly
  box plus arrows wide (`--step-w`) with no resize handle, so Configure and Remove stay on screen on a phone held upright (360 to 412 px).
- **Add unit / account list** (`custom_units.js`, `index.html`): Unit and Model columns (a saved force keeps one name column).
- **Ammunition** (`ammo.rs`, `describe.rs`, `fire_modes.rs`, `lab_options.js`): the Configure window shows a menu for every bin, one-shot weapon and
  mine dispenser, even with one round to pick; no half-load box for a one-shot weapon or a dispenser.
  - ATM bins (Core p.186): standard, ER or HE in any bin (the same shots a ton, p.252); an improved ATM adds IMP and IIW (MegaMek; not in the
    rulebook library). The bin's name, damage a missile and explosion follow the choice.
  - One-shot launchers (Core p.182: "any munition type available to that launcher type"): the base launcher's rounds; the single shot fires the
    round chosen (`take`, `bin_kinds`). Streak and rocket launchers have standard only.
  - Mine dispenser: one choice, Conventional. **The book differs from the ask:** TO:AUE p.136 gives a dispenser 2 shots "of the same mine type",
    chosen before play, so a dispenser is one menu, not 2 bins; and only conventional mines are built (`mine_dispenser.rs`). The owner to confirm.
- Tests: `describe.rs` tests (Crossbow C, Commando COM-9S, Vandal LI-OB from the unit pack); `check_web_ui.py` phone check (columns fit at 360, 390,
  412 px; the arrows step and grey out); `check_web_custom.py` expects the new columns.

### 2026-12-15 (CR-METER) - A lost or finished game's page asks the relay far less, and a busy relay says so (release Batch A2-A3)

The owner: "How would we reduce the request metering even more? Like, why is a finished game sending requests at all?"
- Before: a page whose link was lost kept asking the relay every 5-6 seconds for as long as it stayed open, game over or not (about 17,800 requests a
  day as host, 14,400 as guest).
- Now (the owner: "Game in progress. Give up after 15 minutes of retries. Fast retries for the first 2 minutes, slower to the 5 minute mark, occasional
  to 15"; then "5 seconds, 15 seconds, 30 seconds seems about right"): `online.js` `RETRY`. 0-2 min: host and guest every 5 s, the host with a fresh
  offer each 30 s; 2-5 min: every 15 s, an offer each minute; 5-15 min: every 30 s, an offer each 2 minutes; then nothing, and the page shows
  Reconnect (the same schedule again). Before a game
  starts the same schedule stops at 5 minutes. A FINISHED game's page does not reconnect by itself at all (`afterGame`, set by the lobby's game-over).
  A page whose partner never comes back sends 68 requests (host) or 56 (guest) in a game, 43 or 36 before one, then none. A connected page sends only the room's keep-alive,
  3 an hour during a game. If one player comes back after the 15 minutes, the other presses Reconnect.
- A relay that answers with Cloudflare's own page (the free plan's daily limit or an outage: 429 or 5xx with no JSON) shows "Online play is busy right
  now. Try again later, or use the long codes." The host falls back to the long codes as before.
- Test: `check_online_rejoin.mjs` part 5 (the three windows, the 15 minutes under 200 requests, no reconnect after the game).
### 2026-12-15 (CR-RELGUARD) - Relay guess limit, 7-character room codes, fewer relay requests (release Batch A1-A2)

The owner, 2026-12-15: "What's a good guess limit and how do we decide?" (paranoia check F2: 5-character codes, no limit).
- **Codes:** 7 characters from the same 32-letter alphabet (34.4 billion codes, was 33.5 million). Host and guest secrets stay 15 characters.
- **Secret-only reads:** once a guest has joined, a room's offer is read only with `?g=` (guest) or `?t=` (host); the reply poll always needs `?t=`.
  Open to anyone with the code: a waiting room's offer and its first reply, for 15 minutes.
- **Guard per network address** (`handler.js` `guardMiss`/`guardCheck`, `worker.js` `GuardDO`, migration tag v2): a wrong code or wrong secret is a
  miss; 5 misses inside a minute lock the address for 1 minute, doubling each lock up to an hour, forgotten after an hour without one. Locked: 429
  with Retry-After. "No reply yet" is not a miss. The local relay (`dev_server.js`) uses the same rule in memory.
- **Sizing:** with 100 rooms waiting at once (generous), one address gets about 150 guesses a day (about 35 the first hour, then about 5 an hour);
  each guess hits 1 in 344 million, so about 1 in 2.3 million a day per address. Even the free plan's whole 100,000 requests a day spent on guesses
  is about 1 hit in 3,400 days. Before: about 0.3 hits a day at that rate. A hit shows a waiting host's connection code or takes the guest seat in
  the 15 minutes; it cannot read a game. Left: someone spending the free quota (100,000 a day) to stop online play; the guard does not stop that.
- **Metering (`online.js`):** relay calls carry no JSON header, so the browser sends no extra preflight request (about half of all relay requests
  before); the host's reply poll asks every 1.5 s for the first minute, then every 4 s until the room's 15 minutes are up (was 1.5 s for 10 minutes).
- **Order for going live:** publish the site first, then redeploy the relay (an old page's reply polls carry no secret). README says so.
- Tests: `check_relay_reconnect.mjs` (secret-only reads, the lockout and its doubling and reset, spread-out misses, waiting polls); `check_web_online.py`
  expects 7 characters. Trust panel "Known limits" updated.

### 2026-12-15 (CR-NAMES) - The game's leftover "Combat Lab" names become BattleROM; CI on GitHub Actions (release Batch A4, B1)

The owner, 2026-12-15: "Step 1 of that is to make sure any vestiges of 'Combat Lab' are removed."
- Browser storage keys `combatlab.*` are `battlerom.*` (moved once on first load, `bug_report.js`); the custom units store is `battlerom-custom`
  (copied from `combatlab-custom` once, `custom_units.js`); the module is `battlerom.wasm`; saved games, runs and online logs are written as
  `battlerom_*` and both names are read; download names, the diagnostic log header and messages say BattleROM; the publish commit message too.
- Kept on purpose: the desktop program (crate `combatlab`, CombatLab.exe and its packaging), links to the repo github.com/Logajam/battletech-combat-lab
  (its real name), the editor's match for files "Modified in Combat Lab", and history in these records.
- battlerom.com: the steps for the owner's session are in INTEGRATION__BATTLEROM_DOMAIN.md; `publish_web_lab.py` writes a CNAME once `SITE_DOMAIN` is set.
- `.github/workflows/checks.yml`: `tests/run_checks.py` (`--full` when code changed) with Playwright Chromium, on every pull request; a website check
  that skips fails the run.

### 2026-12-13 (CR-AMMO1) - Configure unit window lists every ammo bin, with rounds and a half-load box (REVIEW PENDING (higher-level model))

The owner, looking at a Crossbow C: "6 tons of ammo for its ATMs. The configuration window is saying it has none." Cause: the window listed only bins that offer a choice of munition, and an ATM's standard / ER / HE rounds are three bins (Core, the ATM entry: each munition type requires its own bin), so it printed "No bin ... has a choice". Not an engine loss: the ammo was always there in play.
- `describe.rs` `unit_bins` now returns EVERY ammunition bin with its rounds (`shots`); `choices` is empty for a fixed bin. (`torpedo` is `Some(false)` on ordinary bins after `attach_ammo`; the test is `== Some(true)`.)
- `lab_options.js`: the table has Location, Ammunition (a select where the bin has a choice, else the bin's name), Rounds and Half load (checkbox); merged with CR-AMMOUI's no-Bin-column layout. Message when none: "This unit carries no ammunition."
- Half loads (Core p.37 "Ammo Bin Loads", the owner's checkbox idea): FORCES "ammo" key `"<loc>:<slot>:half": "1"`; `ammo::halve_bin` halves the rounds rounded down, run BEFORE a munition choice so the multiplier applies after the half load, as the book says (`setup.rs`).
- Sweep of all 4,227 unit files' bin kinds: ATM, LB-X (cluster is its own bin), MML (LRM and SRM bins) and Streak / Ultra / Gauss / MG / Thunderbolt / MRM bins have no choice, by design or by the current table. OPEN QUESTION for the owner (backlog): "Artemis-capable" LRM / SRM bins and MML bins also show no munition choice, because `bin_choices` ignores any bin with a kind; the book (pp.192-193) lets LRM / SRM launchers use special munitions.
- Test: `start_states.rs` `a_half_load_halves_a_bins_rounds_before_a_munition_multiplier`.

### 2026-12-13 (CR-AMMOUI) - Ammo names on the play page, Configure unit, the unit sheet's overlap, the phone team list (REVIEW PENDING (higher-level model))

The owner (play test of CR-TOAMMO): a unit configured with several ammo types kept the file's bin name "in the weapons tab or the critical tab. It should" show the round; "in the configuration window the 'Bin' column is redundant. The selected ammo is the bin"; on an upright phone the team window's Configure and Remove buttons "need to be scrolled to"; in the edit unit stats window "the weapons list at the bottom is overlapping with the other and ammo zones".

- **Bin names carry the round.** `mech_state::loaded_name` gives "<file name> (Airburst)" for a bin loaded with anything but the standard round; `display_crits_loaded` does it for a location's slots. The play session uses them for the Crits tab and the weapon bin lists, and `display_crits` itself now does too, so the battle log (slot hits, "Current crit slots", ammo explosions, "shots left" notes) and the results' critical-slot map name the round (the owner, 2026-12-13: "Battle Logs and the results should also use the correct name"). No suffix where the file's own name already says it (Artemis-capable, Narc-capable, Inferno, Homing). The 62 reference battles are identical: no reference unit carries a changed round, so no `--update` was needed.
- **Configure unit:** the Bin column is gone; each bin is one drop-down whose entries read "<bin>: <round>" (`lab_options.js`).
- **Unit sheet overlap:** the sheet's equipment picker shares the class `.picker` with the Units page's unit picker and took its fixed height (58vh, up to 480px), so its folders spilled onto the Weapons and equipment list; `.sheet-scroll .picker` now resets it (`lab.css`).
- **Phone team list** (600px and narrower): skill boxes one digit wide, no spin buttons, tighter cell padding, BV column 5 characters; the Configure and Remove buttons show without scrolling (checked at 390px wide).
- Test: `to_ammo.rs` (13 now).

### 2026-12-13 (CR-TOAMMO) - TO:AUE ammunition: 'Mech mortar rounds, MML rounds, Copperhead shells (REVIEW PENDING (higher-level model))

The owner: "MML's, Copperhead, and Mech Mortars: Air burst and armor piercing. Get those built and published please." He had just tried to field a 'Mech mortar design: "It said it had no ammo, and wouldn't even let me configure the ammo."

- **Why the mortar had no ammo / no ammo choice.** Mortar ammunition is named by its round (MegaMek: `Ammo SC Mortar-8` shaped charge, `AB` airburst, `AP` anti-personnel, `FL` flare, `SG` semi-guided, `SM` smoke). (a) The Lab's unit editor (`lab_editor.js` `ammoBase` / `ammoFits`) matched ammunition to a weapon by name, and "SC Mortar-8" never matches "Mech Mortar-8", so the mortar's ammunition was not offered for it. (b) `ammo::bin_choices` knew no mortar, so the configure window offered nothing. (c) `ammo::parse_bin` read only the SC code: an AB / AP / FL / SG / SM bin fed no weapon at all (a mortar loaded with one counted as dry). All three fixed. (A unit file that carried SC bins, such as Osteon A, always worked in the engine.)
- **Mortar rounds.** SC (shaped charge = armor-piercing: 2 damage a shell in 2-point groups) is the round a mortar fires when none is named (TO:AUE p.185) and is the engine's "standard" mortar round, as before. NEW: **airburst** (p.185; `ammo.rs` `mortar_munition`, `hex_munitions::airburst`, `attack_resolution::resolve_airburst`): fired at a HEX, never at a unit (`fire_modes::kind_options` skips it); a hit puts the whole volley over the hex with no Cluster Hits roll: 1 damage a shell (the rack: 1 / 2 / 4 / 8) to every unit in the hex, friend or foe, in 1-point clusters; never takes the -4 for an immobile target (`hex_attack::weapon_tn` and its parts line); a miss goes nowhere (no scatter: the entry has none; smoke and flare scatter, and are not built). The configure window offers "Shaped charge (armor-piercing)" or "Airburst" for every mortar bin (`ammo::bin_choices`). The ammunition explosion of an airburst bin is the standard one (2 a shell, as shaped charge).
- **Anti-personnel, flare, semi-guided and smoke mortar bins** now keep their own names (`mortar_ap`, `flare`, `mortar_semiguided`, `mortar_smoke`; before they fed nothing). They are NOT built: they fire as shaped charge, loudly (`stubs::stub_mortar_round`, the "mortar_round" stub count), and are not offered as a choice.
- **MML rounds** (Core pp.190-193, TO:AUE pp.180-184): `ammo::bin_choices` now gives an MML bin the rounds of the launcher it is loaded as. LRM mode: standard, Narc, semi-guided, heat-seeking, anti-radiation, follow-the-leader, magnetic pulse, incendiary, mine clearance, swarm, swarm-I. SRM mode: standard, Narc, inferno, acid (AX), heat-seeking, anti-radiation, magnetic pulse, mine clearance, tandem-charge. No thunder (an MML 9 is under class 10, Core p.193); no Artemis-capable bins (the choice is only for plain bins, as for LRM / SRM). The rounds' effects were already keyed on the munition name, so a battle with MMLs loaded with each round was played (12 battles each, no crash, tandem-charge criticals seen in the log). Smoke and Harpoon not built (the owner: smoke "superseded"; Harpoon skipped).
- **Copperhead** (TO:AUE p.167, Sniper and Thumper artillery PIECES, not their cannons): "function as Arrow IV homing missiles", the direct-fire damage from the piece (Sniper 10, Thumper 5; table p.226), the area-effect damage to the hex stays 5. A bin named "... Copperhead Ammo" (`ammo::parse_bin` suffix) loads them; the configure window offers standard or Copperhead. Everything that was keyed on the "homing" round for an Arrow IV now asks `weapon_profiles::is_homing_round` (homing or copperhead): `hex_attack.rs` (rounds, flat number 4+, close payload, blind fire), `artillery.rs` (distant rounds, `resolve_homing`), `fire_modes.rs` (the bots' shortcut at a TAG-designated unit; no new bot rule). A Narc pod's "homing" is a different thing and is untouched. NOT BUILT: Long Tom (the engine has no Long Tom artillery piece at all: `weapon_profiles::artillery_kind` knows Arrow IV, Sniper and Thumper; its Copperhead is 15). No unit in the library carries a Copperhead bin; the round exists for the editor and the configure window.
- **Lab:** labels for the new rounds, and for magnetic pulse, incendiary and mine clearance, which showed as raw names (`lab_options.js`); a mortar's "Standard" reads "Shaped charge (armor-piercing)".
- Tests: `engine/core/tests/to_ammo.rs` (12), scenarios `to_mortar`, `to_mml`, `to_copperhead` in `engine/reference/scenarios.zip` (built by `tools/make_to_ammo_scenarios.py`).
- Results of reference battles: none expected to change (no reference unit carries these rounds); the full run is in the merge note.

### 2026-12-13 (CR-SOON6) - Soon plan, Batch 5: crash record in the save, paranoia check, Trust but verify, secret declarations (REVIEW PENDING (higher-level model))

- **1. Crash record in the saved game** (`play.js` `api1`): a step the engine refuses still leaves the event list (a resume must not replay it), but is now kept with its error as `SAVE.crash` ({step, kind "answer" | "query", error, after}); the next accepted step clears it; `saveFile` writes it as `crash`, `play_report.js` reads it back, Report a problem shows a "Crash recorded" row. `check_web_play.py` sends one bad answer and checks the record is in the file and not among the replayed events. NOT built: the Lab's crashed-battle replay (E7 b), the smaller follow-on item; it stays in the backlog.
- **2. Paranoia check**: written findings in `INTEGRATION__PARANOIA_FINDINGS_2026-12-13.md` (for the owner to read). Fixed in this branch: F3 two inflate calls without a size limit (`online.js` `inflateCapped`, `custom_units.js` `inflateB64`), F4 no size cap on an online message. Open: F1 no Content Security Policy, F2 the relay's room code has no guess limit (relay redeploy only when asked), F5 secrets duplicated into IndexedDB, F6 the shared dice seed, F8 no crate scan here.
- **3. Trust but verify**: a button and panel in the Accounts and custom units box (`index.html` `cu-trust`, `custom_units.js`), written from the findings (what is stored where, where it is sent, how to check, the public source, taking a key back, the known limits).
- **4. Secret simultaneous declarations** (house rule, Options tab, default off, `SECRET_DECLARATIONS`): requests that list declared fire carry `secret`; the page (`play_questions.js`) then draws only the viewer's own team's declared attacks (arrows, target-number boxes) until the phase's declarations are done. Local and online. HONEST LIMIT: it hides the other side's declarations from the page, it does not seal them. Both machines still receive the other player's answer when the engine asks for it, so a modified page could read it. True commit-then-reveal needs an engine that can take both sides' declarations before applying either (a two-pass declaration step): a design call for the owner. Only the ranged-fire declarations are listed to the page today, so the TAG and Physical phases are not hidden by this yet (their declarations are not drawn as arrows for the other side).
- Test: `play_session.rs` `the_secret_declarations_switch_marks_the_requests_that_list_declared_fire`.

### 2026-12-13 (CR-SOON5) - Soon plan, Batch 4: starting states, C3 on/off, tied ammo bins, command console crew (REVIEW PENDING (higher-level model))

The owner's calls: E (C3 is not set up in the game; its equipment gets an on/off in the Weapons tab, back on it returns to its network), F (multiple crew now: a console spot in the Weapons tab, a pilot dropdown showing each pilot's skill and hits).

- **1. Starting states per unit** (Core pp.180, 185): the Configure unit window lists the unit's activated gear and weapons (on / off) and its bombast lasers (charged / uncharged). A FORCES entry's `start` ({key: bool}; keys: an `ACTIVATED` kind, `item:<id>`, `bombast:<id>`) is applied in `setup.rs` `apply_start_states` after the unit is attached; a key the unit does not carry is ignored; nothing chosen = as before (bots unchanged). `describe.rs` `unit_start` feeds the window (`unit_eval` answer `start`), `runs.rs` passes it on, the page keeps `u.start`.
- **2. C3 on/off**: `equipment_systems::activated_item` now lists C3 computers (p.198 note). `electronics::dead` already counted switched-off items, so `c3.rs` drops the unit from its network while the computer is off and takes it back when it is on (the setup's links are never touched). Bots never switch, so their battles are unchanged.
- **3. Tied ammo bins** (p.107): `BotSet::pick_bin` (default None = the seeded random stub as before), `HumanBots::pick_bin` (heat phase), `PlayCtl::pick_bin` asks the `bin_tie` question; `heat.rs` threads `bots` through `resolve_heat_phase` / `ammo_step` / `check_ammo_explosion` / `choose_exploding_bin` (`choose_exploding_bin_with` takes the pick as a closure, for the test). Page: `HANDLERS.bin_tie`, answer `{bin: k}`.
- **4. Command console crew** (p.203): `Mech.secondary_skills` + `console_b_pilots`; the second warrior has its own Gunnery / Piloting (Configure unit window, shown only for a unit with a console; FORCES `crew2`; default = the pilot's), swapped with the seat by `swap_warriors` and adopted by `console_takes_over`. A person's wish (`UnitChoices.console_pilot` "A" / "B", Weapons-tab dropdown with each warrior's skills and hits, `equipment.crew`) decides the End Phase swap in `stubs::stub_console_swap` (before the first move it takes hold at once); with no wish the old `when_needed` stub rules. The spotting benefit, ammo-explosion and fall rules were built before. Saved games keep the new fields (`mech_json.rs`).
- Test: `engine/core/tests/start_states.rs` (5 tests), added to `run_checks.py`.
- Not built: tripod crews (the owner: "Tripods operate under their own rules"); a per-warrior ammo-explosion line in the log beyond the existing rules; BV with the second warrior's skills.

### 2026-12-13 (CR-SOON4) - Soon plan, Batch 3 item 1: stand-up moves and charges drawn from waypoints (REVIEW PENDING (higher-level model))

The owner: "Go ahead and get standing and charge routes drawn from waypoints. Jumping at least uses the shortest path. (For now.)"

- Engine: `Pick.stand` (the facing stood in, MP left after the stand). `drawn_route.rs`: `UnitWalk::of_standup` (a stand-up move is a run on the MP left), `of_pick`, `stand_chain`/`finish_stand` (tries the six facings), `finish_charge` (the drawn walk, then the charge step from the last waypoint). A charge's cost is walk + charge step; `orchestrator.rs` `move_route`/`walk_path` follow the drawn route for both.
- Query: `way` takes `attack` (a charge) and, in the stand-up question, answers for the MP left after the stand. `chosen_of` accepts waypoints with a stand-up move and with a charge.
- Page: stand-up moves allow waypoints; a charge keeps the waypoints already drawn (`chargeAns` sends them) and previews its path and MP through the `way` query. A jump keeps the destination alone (shortest path).
- Test: `engine/core/tests/drawn_stand_charge.rs` (2 tests), added to `run_checks.py`.

### 2026-12-13 (CR-SOON3) - Soon plan, Batch 3 (part): club pick-up, eject from the ground, MP on facing arrows, entry cost in the Hex tab, minefield clearing, moved-path lines (REVIEW PENDING (higher-level model))

- **Pick up a club (item 3):** `UnitChoices.club_pick`, `clubs::maybe_pick_up`: a person's unit never picks one up by itself now; the Hex tab's "Pick up the <kind>" button (`sw-club`) asks for it, it replaces firing that turn, and the wish lasts one turn. `equipment.modes.club` says whether one lies here. Bots unchanged.
- **Eject from a prone 'Mech (item 4):** the stand-up question's answer takes `eject: true` (Hex tab "Eject" button beside "Stand up"); `orchestrator.rs` `do_move` ejects instead of staying prone.
- **MP on facing arrows (item 2, part):** `play_questions.js` `arrowRing` `labelOf`: each turn arrow reads its MP.
- **Entry cost and risks in the Hex tab (item 2, part):** new LOOK query `entry_look` (`play_session.rs` `common_tools`; exempted from the saved record in `play_session.rs`, `seat_link.rs`, `play.js` `isLook`, like `phys_look`): the unit's cost of entering a hex from the neighbour nearest it (`terrain_rules::step_cost`, the move search's own number) and its risks (water, rubble, magma). Test `what_entering_a_hex_costs_can_be_looked_up`.
- **Minefield clearing (item 5):** `hex_munitions::clear_by_blast` (Core p.156): a hex struck by artillery (`artillery::area_strike`) or by a standard missile volley of 15+ rated damage fired at it (`hex_attack.rs`, counted as declared to clear) makes each controller roll 2D6; any 5+ removes every minefield in the hex. Test `tests/mine_clear.rs`. Stand-in: a missile volley of 15+ is taken as declared to clear whenever the hex holds a minefield (a person is not asked), and its rating is rack x damage (SRM 2, others 1).
- **Moved-path lines (item 6):** `Battle.moved_route` (kept only in a game with a person in it), `units[].route` in every question, `drawMoved` on the board: faint dashed line for each unit that moved, brighter and solid for the selected one. A jump, charge or stand-up shows a straight line between its two ends.
- **Not built (item 1, drawn routes):** waypoints for stand-up moves, the choice among a jump's equally short paths and a drawn route for a charge. Each needs the engine's route tables (`way_query`, `drawn_route.rs`) taught the starting state of that kind of move; carried on in the backlog.

### 2026-12-12 (CR-SOON2) - Soon plan, Batch 2: targeting-computer aimed shots, equipment modes, shield question (also in Movement), semi-guided indirect, declared attacks in full (REVIEW PENDING (higher-level model))

- **Aimed shot with a targeting computer (item 1, the owner's call B):** `attack_resolution.rs` `person_aim` / `aimed_tn_adjust` / `Adjuster.aim_mobile`: a unit with a targeting computer may aim at a MOVING target (not the Head, not pulse weapons, +3 for a mobile target, the TC's -1 dropped); `decl_req_json` says `aimable` / `aim_tc`; the Weapons tab has a "Targeting computer" row that toggles aim for every weapon that can aim (`play_controls.js` `tcaim`; the Head button is hidden). Test `tc_aim.rs`.
- **Equipment modes (item 2, calls D and part of E):** `player_choices.rs` `vibro`, `blade_extend`; `stubs.rs`: a person's charge always uses spikes; `physical_gear.rs` `blade_punch` honours "keep retracted"; Weapons tab rows for Vibroblade and Retractable blade. Test `equipment_modes.rs`.
- **Shield question (item 2, call C):** new person decision `raise_shield` (`BotSet` / `RangedBot` / `PhysicalBot`, `HumanBots`, `PlayCtl`, kind `shield` on the page); `physical_gear::declare_raise` asks first and falls back to the `STUB_RAISE_SHIELD` stub (bots unchanged). `UnitChoices.shield_mode`: "choose" (default, pop-up each attack phase) or "auto" (raises the first arm); a Shield row in the Weapons tab.
- **Shield in the Movement phase (call D):** `orchestrator.rs` `do_move` ends with `physical_gear::raise_in_movement` (a person is asked, kind `shield`, phase "Movement"; bots are not: `RangedBot` / `PhysicalBot` / `BotSet` `raise_shield` answer None for them). `Battle.shield_moved`: a shield raised there stays through the ranged phase (`declare_raise` keeps it) and is the only one a charge or death from above counts (a unit that declared one gets no new shield in the attack phases; `charge.rs` already puts the shield's absorb on the charger's damage). Lances on charges were already built (`charge.rs`).
- **Charge button greyed at 13+ (item 3):** `play_panels.js` context box: a charge whose every stop needs 13+ shows "Charge (13+)" disabled (the engine already calls such a charge off in the Physical phase and the unit attacks another way).
- **Semi-guided indirect fire and the partial-cover leg rule (item 5):** `electronics.rs` `control_for`: indirect semi-guided missiles at a TAG-designated target drop the spotter's line, movement and attacking modifiers and the target hex's terrain (p.193; the +1 for indirect stays; no cluster bonus, no -1); `attack_resolution.rs`: semi-guided missiles at a TAG-designated target ignore partial cover at the location roll too, so a leg hit is not lost to it (p.66). No dedicated test yet.
- **Declared attacks in full (item 4, part):** `Battle.decl_math` (engine, per weapon: attacker, unit or hex, number, items; never the roll), sent as `parts` on each weapon of `declared` and as a new `hex_declared` list; `play_questions.js` `syncDeclared` draws hex arrows with a count and the best number (`▸ 3 · 7+`) and the inspector's Attack tab shows each weapon's full math for other units' attacks and for attacks at hexes. Not built: the TMM box's long-press math.
- **Not built yet:** the TMM box's own math; per-weapon aimed-shot buttons and the aimed-shot cancel (backlog 2a-refine).
- Checks: `--full` at merge (see the PR).

### 2026-12-12 (CR-SOON1) - Soon plan, Batch 1: ammo bin, mortar at a hex, weapon box names, placard boxes, TMM colour, Debug info, install icon (REVIEW PENDING (higher-level model))

- The owner answered calls A-G and said to work through the lists (`INTEGRATION__SOON_PLAN_2026-12-12.md` Part 5).
- **Ammo bin holds until empty (item 1):** `fire_modes.rs` `decide`: a picked bin that has run dry (`shots_left` 0) no longer decides the round, so the weapon returns to its mode or automatic choice (the hex path already dropped it through `ammo::bins_for`). No new test yet: `decide` needs a planner harness.
- **Placard TMM box (item 5, P24):** `play_map.js`: outline and number take `modeCol(u.move_mode)`, the move arrows' own colours (colour-blind palette included).
- **Debug info (item 6):** `play_panels.js` `drawDebug`: frames per second (a requestAnimationFrame loop that runs only while Debug info is on), effect and node counts, the WebGL version and renderer.
- **Install icon (item 7):** `manifest.json` (full-screen start), `icon-192.png`, `icon-512.png` (drawn by script), the tags in `play.html`; `build_web_lab.py` and `publish_web_lab.py` list them. The local Lab server does not serve them (its pages are text built into the program); the published site does.
- **Mortar at a hex (item 3):** `hex_attack.rs` `prepare` / `weapon_tn` / `item_parts`: a 'Mech mortar that SEES the hex now also considers a friend's spot (`best_hex_spotter`) and takes it when that is the lower number (`HexCtx.mortar_spot`, as `attack_resolution` does at a unit); before, a hex with a line of sight never looked at a spotter.
- **Weapon box names (item 4):** `play_panels.js` `shortName`: eight characters (was five) and the number is kept; "Micro" is Mc so Medium and Micro Pulse / ER lasers differ; LB 10-X AC / 5-X AC, Streak and Extended LRM sizes, TSEMP Cannon and the iNarc no longer clash (checked over every weapon of the 4,345 unit files: no two different weapons share a name; spellings of one weapon still do, as they should); phone box text 10 to 11 px. `lab_units.js` `nameKey`: spellings of one weapon ("Light Auto Cannon/5", "LAC/5", "i Narc", "Machine Gun Array") are one entry in the unit filter. Not done: "the LRM-Artemis form in the ammo menu" (the menu already reads "LRM-10 Artemis"; which form is meant is a question for the owner).
- **Placard boxes (the owner, 2026-12-12, in chat):** a long press on a to-hit box opens the inspector at its math (with no weapon in focus: the base number, item by item); the last-selected placard is never faint; a committed attack's info box lists each weapon's math; YOUR OWN units wear the to-hit and range boxes in the fire phase (`play_session.rs` `target_preview` returns `friends` = base number, range and items; `play_questions.js` `drawTnPill`). Not done: the math of attacks against hexes and of other units' declared attacks (the engine's declared record holds names and numbers only: with the hex arrows, Batch 2), and the TMM box's own math.
- **Item 2, not changed:** every caller of the piloting roll already names its items (`name_psr`), so the plan's "5 lumped rolls" was out of date; the unit card TN box is not built (which box is meant is a question for the owner).
- Checks: `check_web_play.py` passed (one earlier run failed with a page error, "reading 'split'", that did not come back in the next run: not explained, watch it); wiring ok. `--full` runs at merge, as the rule says.

### 2026-12-12 (CR-LSCITE) - Life support heat threshold checked against the rules library (comment only)

- The owner asked for the heat roll pop-up's life support line to be checked in the rules library. Core Rulebook p.98 ("Head: Life Support") and
  p.107 ("Damage to MechWarriors"): 1 MechWarrior hit at heat 10-19, 2 at 20+; torso-mounted cockpit 1 at 1-14, 2 at 15+; the hits are
  automatic, no roll to avoid them. The engine already does this. Total Warfare's short warrior-damage overview (pp.36-43) says 15+ and 26+;
  the Core Rulebook is followed. Only comments in `heat.rs` changed; no result changes.

### 2026-12-12 (CR-HEATCFM) - Fire! asks first when the plan ends the turn in a heat roll (REVIEW PENDING (higher-level model))

- The owner, 2026-12-12: "If your overheat level after firing weapons is high enough that a Dice roll is needed to determine what happens, it needs a
  hazard warning pop up." With weapons picked whose heat would end the turn at a level that calls for a roll, Commit (a tap or a hold) opens a
  box above it: "Heat N at the end of the turn", one line per roll ("Shutdown: avoid on 6+", "Ammunition explosion: avoid on 4+", "Inferno
  ammunition explosion: avoid on ...", "Shuts down (automatic at 30)", "Life support damaged: the MechWarrior takes N hits"), and two buttons,
  Fire and Back to planning (keeps the weapons picked). People only: bots never come through Commit. Holding fire asks nothing. An armed booby
  trap still asks first; a yes there is kept for the heat question.
- The numbers are the engine's: `heat.rs` `heat_risks` gives each unit (in `units_json`, every question) the heat scale's steps with the
  unit's own numbers already applied, as the Heat Phase rolls them: technical officer, laser heat sinks on the ammunition roll, ammunition
  only while a live explosive bin of that kind is left (so Gauss ammunition and spent bins no longer raise a warning, and inferno bins no
  longer count as ordinary ammunition), life support only once hit, the torso cockpit's own table. The page's copy of the heat scale
  (`TAB_SHUT`, `TAB_AMMO`, `TAB_INF`, and its guess at live bins from the slot names) is gone; `tabHazards` reads `heat_risks`, so the Heat
  tab, the move warnings and the Fire! warning use the same numbers. End-of-turn heat is the page's existing projection (`heatIfFired`: heat
  carried in, movement heat, active systems, the weapons picked, less the unit's dissipation from the engine's question).
- Code: `play_questions.js` `tabHazards`, `fireHeatRisk`; `play_controls.js` `heatConfirm`, `commitNow`, the Commit tap and `heat-cfm`.
- Test: `tests/check_web_fireui.py` part 3c (the engine's numbers on the unit, no question below the first roll, the box on a tap and a hold,
  Back to planning sends nothing, Fire sends the fire).

### 2026-12-12 (CR-HELP) - Help text pass: no page numbers, no rule justifications, only how-to (REVIEW PENDING (higher-level model))

- The owner, 2026-12-12: "Page numbers are removed. 'Why' in terms of 'We're following this rule' is removed. Any remaining help text should be more
  along the lines of instructions on how to use a function built into the program." Applied to what a player reads: tooltips, notes, question
  texts, the Options tab and the engine's refusal reasons. Battle log lines are NOT changed (they are the battle's record, not help text; they
  still cite pages): an open question for the owner.
- Play page: page citations gone from tooltips, the Hex tab's actions (drop prone, eject, charge, DFA, TAG), the crit list, the activated-gear
  and AMS rows (the engine's `page` field is no longer shown), the charge / yield buttons, the punch / kick base numbers, the homing-round, TAG and
  spotting questions and the arm-flip arrow; the hex effect "(forum ruling)" is gone; "Only an enemy Nova CEWS jams it" is cut; the spotting
  warning now says what the +1 does to this unit. Two placeholders for unbuilt features are gone: the "Carrying: nothing" status flag and the
  greyed "Pick up a club" button (backlog P8 (b)).
- Lab: C3 editor refusals and status lines lose their page numbers; its footer keeps the how-to (drag, tap, the dashed copy) and drops the rule
  list and "the engine checks the links again"; the Nova Battle Value note is shorter; the Narc ammo note names the option as the Options tab
  shows it; the MASC "PLACEHOLDER ... until the TechManual is indexed" note reads "an estimate"; the walk-on zone note and the battle-logs note
  lose their "why".
- Options tab: `tools/make_options_registry.py` `PLAYER_TEXT` holds the words players read for the 13 listed settings (first sentence under
  the setting, the rest its tooltip): what the setting changes, with no dates, names, page numbers or config keys. `config_notes.json` is
  unchanged and stays the developers' notes. The locked Passive buildings tag now reads "Buildings are always passive terrain."
- Engine (`play_session.rs` physical-attack reasons, `spotting.rs`, `hex_attack.rs`, `split_fire.rs`): the refusal texts shown on the page lose
  their page numbers; "has fired this phase: spot before firing" replaces the rule's reason. No roll or result changes.
- Kept, with judgement: a greyed button's requirement ("needs ...", "in the TAG step before the weapon attacks") reads as how to use it, so it
  stays, without its page; question texts keep the numbers a choice depends on (MASC roll, booby trap blast, ejection).
- Checks: see the PR.
- ROUND 2 (the owner's review of the list, 2026-12-12): "Assume that the player knows the battletech rules. We don't need help text or reminders
  for that. What we need are instructions for how the program, its controls, or its features work." And: "Better to grey out controls so that
  illegal moves can not be attempted then to explain why you can't do something illegal. This applies to what I'm seeing of the lab pages as well."
  Cut every rules paraphrase and reminder that was left: the hex-effect words on a weapon box are short labels; greyed crit slots, weapon boxes and
  physical attacks carry no reason (a greyed weapon or attack does nothing when tapped, no toast); the "TAG it" / "TAG this hex" buttons are gone
  (TAG has its own step); the End Phase wording on activated gear, Blue Shield, AMS, the Nova network and the "Later changes wait" line is gone
  (a waiting change shows "pending"); the charge / auto / yield tooltips are gone; the heat-scale tick tooltips, the arm-flip and twist-arrow
  explanations, the spotting "+1" sentence, the MASC / jump-booster rule texts, the eject and booby-trap rule texts, the jam "(it does not fire
  that turn)", the radical heat sink "or the system is destroyed" and "Switches take effect in the next Heat Phase" are gone; numbers a choice
  depends on stay (next MASC roll, booster jump MP, blast rating, stand-up roll).
  CHARGE GREYS THE WEAPON: a weapon set to charge by hand this turn is greyed in the fire grid (`weaponState` in `play_panels.js`); auto-charge
  does not grey it.
  Lab: the C3 editor greys the slots a held unit cannot fill (it already did) and a drop there does nothing, with no refusal sentence; Battle
  Value explanations are gone (C3 / Nova "+N%" status lines, the Nova BV note, the C3 tooltip and the small ⁺ on the unit's BV: the BV shown
  already includes the bonus). Options tab: a book rule's switch shows its title only; the program's own settings say in a line what they do
  (`PLAYER_TEXT` "" now means no text, not the developer note).
  Kept: how-to for controls (Strike order, Next target order, heat limit, ammo bins, the C3 drag-and-drop footer, Auto-configure's warning),
  the homing-round question (the owner: "It is the question"), the crit legend's colours, "Unjam" and "Artillery at this hex" pointers to where the
  control is. Engine refusal strings (spotting, physical) stay as they are: the Spot button already shows only when the unit can spot.
  PICK UP A CLUB (backlog P8 (b)): not built for a person. As the code reads, `clubs::maybe_pick_up` runs after every unit's ranged declaration,
  person or bot, so a person's unit that fires nothing in a woods, rubble or severed-limb hex picks a club up by itself. Building the button: a
  person choice in `UnitChoices`, `maybe_pick_up` obeying it for person units, and a "Pick up a club" button in the Hex tab's "In this hex you
  can also" in the fire phase when `found_here` is not empty and the unit can wield one.
- PUBLISHED 2026-12-12 (the owner: "Go ahead publish then", "Install and publish"): private main cd3b947 (PR 458, with the hex Nemesis pods of
  PR 456 / 457) went to the public repository (`publish_public.py --push`, sync commit 917316ad) and the site to gh-pages
  (`publish_web_lab.py --push`, "from main cd3b9475"). The relay was not redeployed.

### 2026-12-12 (CR-HEXPOD) - Nemesis pods fired at a hex lie there and draw fire; pod flags on units and a pod mark in hexes (REVIEW PENDING (higher-level model))

- The owner, 2026-12-12: "weapons can fire at any target. And in the case of Inarc, Nemesis pods that are fired at a hex still attract fire. (Might need an
  icon for something with a narc pod attached to it." Its source, per the owner: "The actual ruling is from the forums"; the core rulebooks' "'Mech" "can
  describe any type of unit or target ... the writers were lazy and just substituted in mech as the most common case." The rules library (Core p.194,
  TW p.142, TacOps AUE) describes Nemesis on a tagged 'Mech only, so this follows the owner's word, not a page.
- Engine (`electronics.rs` `HexPod`, kept in `b.chaff.hex_pods`): an iNarc Nemesis pod that hits a hex (`hex_attack.rs` `shot`; a miss goes nowhere)
  lies there for the battle, works from the next phase (`activate_hex_pods` at the end of the Weapon Attack Phase, as on a unit), and is hostile to
  every team but the one that fired it. Any other Narc / iNarc pod at a hex: "The pod lies in the hex with no effect". The weapon's hex effect
  reads "nemesis pod".
- What it draws: (1) `nemesis_redirect` now returns `NemesisPull::Unit` or `NemesisPull::Hex`; a pod hex on the line between an enemy attacker and its
  target (not either end), in the attacker's line of sight, competes with Nemesis-tagged friends by distance (nearest wins, a tie rolled). Narc,
  Artemis IV and semi-guided missiles drawn into the hex strike the ground: no effect. (2) `artillery.rs` `homing_payload`: a pod hex next to the
  intended target joins the 1D6 1-3 draw; drawn, the round bursts in that hex (5 area-effect damage to everything there, like a TAG-designated hex).
  With no pod in a hex every roll and log line is as before (the 62 reference battles are unchanged).
- Page: the unit's live pods come with each unit (`pods`: [kind, working, fired by]); the map shows a state flag a kind by the unit (NARC, ECM POD,
  HAYWIRE, NEMESIS; faint until it works; its tip names the kind and who fired it), the unit card lists them with the other state flags.
  `effects.pods` ([hex, fired by, working, team]) draws a small pod mark in the hex's lower-left corner in the firing team's colour (`drawHexPods`).
- Your PC game's save, replayed: the three iNarc Nemesis shots at hexes 0615, 0914 and 0412 now leave three working pods.
- The owner settled the three choices on 2026-12-12: missiles drawn into a pod hex do nothing, even with a unit standing there, and a hex pod lasts
  the battle ("Both stand, merge"). On other pods: "Technically any of them could sit in a hex. But Nemesis is the only one likely to do anything.
  Narc and ECM would be edge cases for a set of rules we haven't added yet." So only Nemesis does anything in a hex; the code says so, and the log
  for another pod at a hex now reads "The pod lies in the hex with no effect: only a Nemesis pod does anything in a hex."
- Checks: new tests in `inarc_pods.rs` (a hex pod draws only its enemies' Nemesis-affected missiles, from the next phase, on the line, nearest wins
  against a tagged friend) and `homing_hex.rs` (a pod hex next to the target draws the homing round on 1-3 over 20 seeds). `run_checks.py --full`:
  build, the 62 reference battles (unchanged), check_events, every cargo test, combatlab zone_mode, check_lab_server, check_play, wiring, relay,
  rejoin and keepers pass. The 15 website checks could not start (no Chromium here: this machine blocks browser downloads); the new map code was
  checked with a scratch harness (one flag a kind, a working pod wins, a faint mark until the pod works, the firing team's colour).

### 2026-12-12 (CR-REJOIN) - Online games survive closed browsers: rejoin through the same room, on both sides, after a long gap (REVIEW PENDING (higher-level model))

- The owner (after closing the browser with "close all" ended a game): "Probably need the real rejoin ... Real trick is to have both players disconnect at
  the same time and still reconnect 30 minutes later ... Immediate goal is an incredibly robust system to keep a game going despite the efforts of the
  idiots who will find all the wrong buttons to press on accident. And yes, we are resource limited."
- Hosting: the relay is a Cloudflare Worker with one SQLite Durable Object per room, on the free plan (100,000 Durable Object requests a day,
  100,000 rows written a day, 5 GB stored; over a limit, calls fail until 00:00 UTC). It carries only the connection handshake; moves go
  browser to browser. Nothing here needs a paid feature.
- Relay (`online_relay/handler.js`, `worker.js`): a joined room lives a DAY from its last use (was 3 hours); new `POST /room/CODE/touch` (host token
  or guest secret) restarts that day; the first reply gives the guest its own secret, and every later reply needs it (a third person with the code,
  or the host's own second tab, cannot take the guest's seat). The Worker no longer passes `Math.random`, so codes and secrets come from the secure
  generator (code review S11 meant this, but `worker.js` overrode it).
- Page (`online.js`): once a game is under way the automatic reconnect never gives up while the page is open: 5 minutes of fast tries, then slow
  ones (host: a fresh offer every 3 minutes, polled every 5 s; guest: the room polled every 6 s). This replaces the owner's 2026-12-11 "5 minute
  reconnect limit" for games under way (the lobby keeps it). A room the relay says is gone stops the tries and says so. `restore` / `touch` /
  `retry`; a `sync` that shows the other side holds more of our moves than we kept is reported (OUT OF STEP card), not hidden.
- Lobby (`lab_online.js`): when a game starts, the browser keeps a record (`combatlab.online.game`: room, secret, seat, names, setup, seed). A page
  that opens with it and the game's save goes straight back into the lobby and the game and reconnects through the same room. Guards: Leave in a
  game asks first and keeps the record; Host / Join with an unfinished game offers to go back, and starting a new one is asked twice; the
  Reconnect button tries the same room first (the connect window only when the room is gone); one page at a time (`navigator.locks`), so a second
  tab leaves the game alone. The record goes when the game ends.
- Play page (`play.js`): the moves this side sent are written into the save at once (`online.out`), with the move, so a page that comes back
  sends again exactly what the other side lacks.
- Checks: `tests/check_relay_reconnect.mjs` (half an hour and a day away, touch, the guest secret), new `tests/check_online_rejoin.mjs` (no browser:
  restore, resend, ahead, touch, room gone, an older relay), `check_web_online.py` gains a both-pages-closed rejoin (needs a Playwright browser,
  not on the machine that built this). Long term (play where both sides are not online together): the relay would keep the moves themselves
  (a room's event log), and a page would post and fetch them instead of a live link; the room, secrets, record and outbox here carry over.

### 2026-12-12 (CR-TWIST) - Torso twist and arm flip as the unit's state, the arrow under the twist arrows, the iNarc bin at a hex, the save's query copies (REVIEW PENDING (higher-level model))

- The owner, from a two-device online game (PC and phone saves of the same battle): the twist arrows "did not appear until after a weapons shot had
  been declared"; for a secondary target "the Torso twist reset. It should not. It is a state that exists regardless of weapons fire. It is
  supposed to automate to support what the player is trying to do, not fight against it"; "on the PC the targets were both in the side arc";
  a "weird arrow indicating turningness" to remove, with "the flipped Flag showing up on the placard when you push the arrow pointed to the
  rear"; an iNarc "loaded with Nemesis from the 2nd bin, but was firing Haywire".
- **iNarc fired Haywire with the Nemesis bin picked** (`hex_attack.rs` `chosen_round`): the save shows the iNarc's first shot of turns 1 to 3
  went at an empty hex. A shot at a hex took its round from the weapon grid's mode alone (Haywire), and `ammo::take` then drew from a bin of
  that mode, so the bin picked (Nemesis) was shown but not used. A picked bin now decides the round at a hex, as `fire_modes::decide` does at
  a unit. Replaying the PC save at turn 3: the hex row now reads nemesis, and the log has the Nemesis pod fired. New test
  `ammo_options.rs::a_picked_bin_decides_the_round_fired_at_a_hex` (fails on the old code).
- **The arrow of the way the torso points let taps through** (`play_questions.js` `arrowRing`, `play_map.js` tap filter): it had
  `pointer-events:none`, and on a far-back camera (the PC) the twist arrows grow up to six times, so the black arrow lies over the hexes just
  ahead; two taps on it made that empty hex the target. The save fits that: each turn's first target was an empty hex one or two hexes ahead
  (0615, 0914, 0412), no twist was ever sent, and the two enemies stayed in the side and rear arcs. In the twist rings (fire phase, TAG
  step) it now takes its own taps and says the stance. The turn arrows of Movement are unchanged.
- **Twist arrows from the start of the unit's fire** (`twistReq`): they were drawn only from the target in view; a first target in view with
  no shot left none. They now come from any target the screen has numbers for.
- **The twist stands for the secondary targets** (`drawTwistArrows`, `stanceNow`, `twistLocked`): the engine already kept the first
  declaration's twist or flip for the other targets (p.64), but the page drew the black arrow at the body's facing, so the twist looked gone.
  It now shows the declared stance and takes no new one ("it stands for the rest of this turn's fire"). The arc lines already followed it.
- **The plan's twist** (`planStance`, in `fireGo`): with weapons on more than one target and no twist or flip picked by hand, the stance that
  leaves the fewest planned weapons out of arc, from each target's numbers as a first target, goes with the first declaration. With none
  better than the unit as it stands, the engine picks for the first target as before; a twist picked by hand is never overruled.
- **The arm-flip arrow** (`flipArrow`): the curved arrow is gone; the flip is a straight arrow in the ring pointing to the unit's rear (no twist
  points there). Pushed, the unit shows FLIP by it on the map and "arms flipped" on the selected-unit card at once (`plannedStance`), as
  does a twist picked by hand. Keeper K11's promise text changed with the owner's words; its tests did not.
- **The two saves differed** (`play.js` `api1`): the save recorded each query by reference, and the fire screen keeps adding target hexes to
  the list it sent, so the PC's earlier previews listed later hexes. A copy is recorded now. Harmless to the battle (the hexes only shape a
  preview's numbers); the phone's copy, sent over the link, was right.
- Not changed, a rules question: whether an iNarc may be fired at an empty hex at all (BACKLOG section 3).
- Checks: `run_checks.py --full`: build, the 62 reference battles, `check_events`, every cargo test (with the new one), `check_lab_server`,
  `check_play`, wiring, relay and keepers pass. The 15 website checks could not start here (no Chromium in this session: "Executable doesn't
  exist"), so the play page is not checked in a real browser; its new logic was checked with a scratch harness (arrows from the start, the
  black arrow's tap, the rear arrow, a secondary target's locked stance, the plan's twist).

### 2026-12-12 (CR-K10Z) - Report a problem opens above the Viewer again: the window's z-index floor (keeper K10) (REVIEW PENDING (higher-level model))

- Found by the full run before the merge: `tests/check_web_ui.py` (keeper K10) failed on `main` since the report button came back: from the
  Viewer, the report window opened UNDER the Viewer, so its close button could not be clicked ("element not stable" was Playwright's way of
  saying it was covered; `elementsFromPoint` showed the Viewer's frame on top). Cause: `lab_editor.js` `wireRaise` gives every dialog an
  inline `z-index` from a counter that starts at 31 (`raiseWindow`, `lab_units.js`); an inline value beats `#report { z-index: 70 }` in
  `lab.css`, so the report got 44, below the Viewer's 50. Real bug for a player too: the report was invisible behind the Viewer.
- Now: a window can name a floor in `data-z-min` (the report: 70); `raiseWindow` uses the larger of the counter and the floor, and the
  counter climbs to it so windows raised later stay above. No test was changed; no engine change.
- Checks: `check_web_ui.py` 101 checks pass (it was 1 failed), `node --check`, `web_wiring.py --check`; full run below.

### 2026-12-12 (CR-PODS) - Ammunition names in the Configure unit window: Narc pods named as pods, "(with TAG)" moved to a tooltip (REVIEW PENDING (higher-level model))

- The owner: "lots of things seem to have a "With tag" attached to them, even a narc ammo type. This seems either incorrect or redundant", then
  "Make that fix". The label map in `lab_options.js` (Configure unit, Ammunition) keyed names by the choice alone, and `ammo.rs`
  `bin_choices` gives a Narc / iNarc launcher's bins the key "homing" too, so the Narc homing pod read "Homing (with TAG)".
- Now: a bin that carries pods (its choices include "explosive") names them Homing pod, Explosive pod, ECM pod, Haywire pod, Nemesis pod
  (the last four showed their bare keys before); the Arrow IV homing round and semi-guided LRMs read "Homing" and "Semi-guided", with the
  TAG need in the option's tooltip. Names only: the saved choice keys and the engine are unchanged.
- Checks: `node --check`, `web_wiring.py --check`. The browser checks could not run in this session (no Playwright browser here).

### 2026-12-12 (CR-BETA) - The immediate closed-beta items: back-turn-back routes, the report over a fire question, REC panels, the ammunition tests, help notes, the BattleROM name (REVIEW PENDING (higher-level model))

- The owner, on the 12 immediate items of the trimmed gripe list: "See what you can solve of that 13. Then well see what needs my input."
- **B2, lateral shift overrides a back-turn-back path** (`drawn_route.rs`, `play_session.rs` `way_query`, `play_questions.js`): a drawn route
  kept only the cheapest arrival facing at its last waypoint, so stepping back, turning and stepping back again was always flattened into a
  back-lateral shift (same hex, wrong facing). `Chain` now keeps every arrival facing (`ends`); `reach_back` and `finish_with` search from
  each, so the turned facing is offered at its own cost and walks back-turn-back. The `way` answer carries each reach entry's legs at the
  destination, and the page draws the route of the facing picked. Person-drawn routes only: the bots do not use this code. New test
  `back_turn_back_keeps_its_facing_beside_a_back_lateral_shift` (fails on the old code).
- **PP1, the combat report opens over a fire-phase question** (`play_report.js` `releaseLog`, `play_panels.js`, `play.html`): while a fire-phase
  question of the person is open, new report lines no longer open the report; the Report button turns yellow with a dot instead, and the
  report still opens by itself at the next phase. Keeper K1 (queue release) is unchanged.
- **REC-b, a past REC step still showed live data** (`play_panels.js`, `tt_layer.js`): every `chrome()` redraw now runs inside `TT.enter()`
  when REC is on a past step, so the panels read that step's units, not the live ones. `TT.enter()` no longer nests. Left in the backlog: the
  page reload on entering a candidate timeline, and the localStorage size.
- **T1, `ammo_options.rs` did not compile**: its hex shots are ported from the removed `hex_fire` to `hex_attack.rs` (`prepare`, `fire`,
  the split-fire state); 11 tests pass and the program is back in `run_checks.py`'s cargo test list.
- **P39 (first part), developer notes on the play page**: Menu > View > "Help notes" (`O.help`, off by default) shows the notes marked `hlp`;
  the first wording pass shortened or hid items 2, 3, 5-8, 12-16, 18, 28, 29 and two tooltips that named the engine or a P-number. The Auto
  eject row now shows only its head-ammunition warning. The owner's editing pass and the front page's own help notes are still open (backlog P39).
- **The BattleROM name** (the owner, BATTLEROM_UI: remove "Combat Lab" and "Meddle" except the slogan): the front page's title and About box,
  the user-facing "Combat Lab" strings in the Lab, Results, online and editor messages, and the REC layer's "Meddle here" / "Hold Meddle"
  / commit label now read BattleROM and Modify (`data-tt-do="modify"`, `modifySpec` / `modifyHere`). Kept: the slogan "Meddle.", the
  program name CombatLab.exe, the save format's `meddle` key and the engine's Rust names (old saved games must still load).
- Front page: the map list's DEV sentence (map pack unpacking) is gone.
- Not done here, waiting on the owner: the homing "goes back to the unit" bug and the Arrow IV ammunition choice (not reproduced from the code;
  his saved games are needed), the real two-device test and the relay redeploy (the relay's own check passes; a script for the device test is
  in the project's shared files, `battlerom/two-device-test-2026-12-12.md`), the phone passes for Accounts / Options / Results.
- Checks: `run_checks.py --full`: build, the 62 reference battles (unchanged), events, every cargo test program (with `ammo_options`), the Lab
  server, play, wiring, relay and keepers pass. The browser checks could not run in this session (no Playwright browser here): they need a
  run on a machine with one before this is published.

### 2026-12-12 (CR-WALKON) - The Core Rulebook deployment walks each team on from its own chosen side (REVIEW PENDING (higher-level model))

- The owner: "Core rulebook walk on option. Would still be constrained by the starting sides chosen per team. The other 4 options are mostly
  to control how bot on bot battles are run (My team is set to west. I just started in the south, and in the East in the last 2 games.)"
- Cause: in the "rulebook" mode the page sent no zones (`lab.js` `setup`), so the engine fell back to `DEPLOYMENT` home_edge
  (`orchestrator.rs` `deploy_teams`): the deployment roll and `HOME_EDGE_CHOICE` (random) picked the edges, whatever the team's side.
- Now: the page always sends each team's zone and the mode; `runs.rs` `Plan::zones` in "rulebook" mode keeps the team's own boxes every
  battle, forces walk-on and drops Place (a team with no side ticked takes its default: team 1 west, 2 east, 3 north, 4 south). The Map
  page's zone grids stay live in that mode (only Place is off), the map preview shows the walk-on zones, and the mode's note and name say
  so. Switch / Fixed / Rotate / Random are unchanged. New test `the_core_rulebook_mode_walks_each_team_on_from_its_own_side_every_battle`.
- Battle results: the 62 reference battles are unchanged (they use the btsim configs, not the Lab). Lab batches run in the Core Rulebook
  mode now start from the teams' chosen sides instead of rolled edges, so their numbers differ from earlier runs in that mode.
- Checks: `run_checks.py` (build, reference, events, cargo tests, `combatlab zone_mode`, Lab server, play, wiring, keepers) pass; the
  browser checks could not run in this session (no Playwright browser here).

### 2026-12-12 (CR-AUDIT) - Gripe list audit and trim: the backlog checked item by item against main (REVIEW PENDING (higher-level model))

- The owner: "Ok, audit time. How many gripe list items are actually relevant." Then, on the counts: "Trim it". Every open item in
  Sections 1-6 of `INTEGRATION__BACKLOG.md` (234 items; the REVIEW QUEUE and PLAY TEST LIST were not part of it) was checked against the
  CODE on main (3b56507, with PR #448), not against its own text. Verdicts: 109 relevant, 36 partly done, 45 done, 33 stale (a duplicate,
  overtaken or overruled), 11 that the code cannot settle (the owner's calls, real-device tests, unreproduced bugs). The per-item table, with
  the evidence for each verdict (file, function, commit), is kept outside the repo in the project's shared files
  (`battlerom/gripe-list-audit-2026-12-12.md`).
- **Removed, done:** Section 1: PSR log labels (B3), the combat log close button and the PC landscape report, the TAG question format (the
  TAG step is its own weapons phase, #396), a prone 'Mech one level tall, the REC copy buttons, the lobby Ready notice and resuming a left
  game, backward steps in a drawn route, the two inspector slips seen 2026-12-08. 2a: P26 and P28 (the P38 tabs), P31 and P32 (built
  2026-12-11; only the relay redeploy is left, now under P6), P37 (e) (= P38c), the 2026-11-22 list items (12), (22), (6-8), and the
  design-record items (8), (11), (15). 2b-2e: the saved game's order-format version, the run file's Lab version, distant Arrow IV at a hex,
  inferno SRMs setting woods alight, the iNarc pods, G18, C1 (forced withdrawal), the Initiative Die, the three MECHSIM leftovers, the
  unit icon (MegaMek sprites). Sections 3-6: P21 (e) one spot a unit, the TO audit status and its gap lists (1)-(5) and (7), the special
  ammunition gaps list.
- **Removed, stale:** the overruled "report covers Commit" (REC), GLADIATOR WALK-ON (deployment rewritten 2026-12-10), the MegaMek bridge
  bugs (bridge parked), TURN CAP (kept as H4), the `equipment.json` category reader's note, P33 (the audit is complete; its gaps live in
  P35-P37 and Section 6), P38e (the tabs are live), the 2026-11-22 items (9), (23), (28), design-record items (1), (6), (12), (17), (21),
  P15c (= P15a), P17c and E2a (3) (= C6), N10g (= Section 4 B), E-bench's BV predictor (= Section 5 R), E3 / E3a (= TOKEN / SHELL ART),
  the TO gap items (6), (8), (9) (= REMEMBER LATER), A7 (= the STUBS line and S3-4), H5 (its first-pass code is gone), C7 (b) (= N7), G21
  (kept as A8's clause), E4 folded into P7.
- **Cut to what is left:** TN breakdowns, the report opening by itself, the REC layer, RECONNECT (the manual path test), AMS for a
  person (the heat line), DEPLOYMENT (depth, stuck depth, home edge), DRAWN ROUTES (jumps, stand-up, charges), P35 (c) and (f), P36, P38c,
  P27, P29, P21 (a), P22 / P3d, the design-record audit (2), (4), (7), (19), (23), (24), O1, NOT OFFERED, P6, P11, P2 / E7 (a), N10, C3,
  E2a (2), CL18, the equipment audit's NOT YET CHECKED, A8, A9, T16, R, P33 (d), C4, C7 (f). C5 / T9 (b) now names what it gated (the
  unit editor's construction rules), since the rules library has the TechManual. P39 drops its notes 20-24 and 26 (gone with the Actions
  tab). The STUBS line notes `stub_distant_artillery` has no caller.
- **PROJECT_MAP Section 4a** "Not modeled": TAG, the forward-arc primary target, pushes and turrets are built; only hidden-unit
  point-blank shots stay.
- Not changed (found on the way, left for the owner to ask): `play_controls.js` still says "Ejection is not built yet" (manual ejection is
  built); the `hex_munitions.rs` header still says inferno fires in woods are not built; the `drawn_route.rs` header is out of date;
  `stub_distant_artillery` is dead code. Docs only: no checks run (CLAUDE.md, "only run the suite if the code changed").

### 2026-12-12 (CR-P34) - Twist or flip just before TAG, an arm-flip arrow, and a FLIP flag (REVIEW PENDING (higher-level model))

- The owner: "P34 is just a build. We should also add a "twist arrow" for flipping arms. Do we have state flags on the placards (like a prone
  flag. Or a flipped flag.)" Rules: Core p.53 (a TAG designator may twist the torso or flip the arms just before it fires the TAG, and may not
  twist or flip again that turn); pp.61-62 (one twist or one flip a turn; flipping needs no hand or lower arm actuators and no weapons split
  across arm and torso; not while prone; flipped arm weapons fire into the rear arc).
- **Engine** (`tag.rs` `TagStance`, `twist_stances`, `declare_stance`): for a person's unit that may designate and has not locked a twist
  or flip, each twist and the flip is tried in turn and gives its own TAG targets and hexes. The `tag` question (`play_session.rs`) carries
  them as `stances`; the answer may add `twist` or `flip: true`, which is declared and logged before the TAG roll and then stands for the fire
  phase (`arcs::declare` locks it). `human_bots::choose_tag` asks a person even when only a twist or flip would bring a target into reach.
  Bots never twist before TAG, so their battles are as before.
- **Arm-flip arrow** (`play_questions.js` `flipArrow`): a curved amber arrow inside the twist arrows, sweeping from the unit's front round
  its side to the rear; black once chosen. Drawn wherever twists are offered (the fire step, and the TAG step with `drawTagStanceArrows`).
  The fire declaration accepts `flip: true` (`hex_attack::ARM_FLIP` stands for the flip in a hex shot's choice). The weapon list greys the arm
  weapons a flip cannot bring to bear.
- **Flags** (`play_map.js`, `play_panels.js`, `history.rs` `unit_state` `flip`): PRONE and OFF now stack with a new FLIP flag by the unit,
  a small amber rear marker sits on the base of a unit with flipped arms, and the selected unit's card lists the torso twist and "arms
  flipped". Replay records gain `flip` only when the arms are flipped.
- Tests: keeper K11 (`engine/core/tests/keepers.rs::keeper_k11_a_person_twists_before_tag`, and a page half in `tests/check_web_hexfire.py`
  that was written but not run: the session had no browser).

### 2026-12-11 (CR-REPORT) - Report a problem is back, and fills in the GitHub issue by itself (REVIEW PENDING (higher-level model))

- The owner: "Report a problem button disappeared when we changed the front page look. It needs to come back. Preferably with as much automation
  of data collection as we can manage to put into the github issue report. Think the viewer version can either put it in the menu, or we turn
  the logo into a button." Why it went: the 2026-12-02 front page (ebb99f9) moved the old status-bar button (12051d8, 2026-11-14) into the Menu,
  where it was easy to miss, and no check pinned it. Keeper K10 pins it now.
- **`web/bug_report.js`** (new, both pages, loaded early): keeps the page's last 12 errors (uncaught errors, failed promises, `console.error`)
  and builds a new-issue address for Logajam/battletech-combat-lab: the player's questions first, then a table of the build (`build.json`), the
  page address without its query or hash (a `?join=` code rides there), engine (browser / desktop / demo), browser and system read from the user
  agent, an app's built-in browser (`BTINAPP` from `coi.js`, or the same list), screen, window and visible size, touch, installed-app mode,
  cross-origin isolation, time open, and what the page adds; the recent errors; extra blocks; the user agent. Web addresses in error text are cut
  to their path. Nothing personal: no names, account keys or ids, language, time zone. GitHub refuses long addresses, so it stays under 7,000
  characters: extra blocks go first (from the last), then the user agent, then the oldest errors.
- **No GitHub account** (the owner, 2026-12-11: "Add fallback, then merge"): a pre-filled issue only works for a player signed in to GitHub, and
  most closed-beta players will not be. Both pages now offer Copy report and Download report under the GitHub links (`BUGREPORT.text`, `.copy`,
  `.download`): the same report as plain text, whole (nothing cut to fit an address), to send to the person who invited them, with the game
  file. Copy falls back to the old copy command where the clipboard is refused (an app's built-in browser). Web check (not a keeper) in
  `check_web_ui.py` after K10.
- **Front page**: a Report a problem button back on the info line (its old place, beside Cancel run), the Menu item (now `report-mi`), and one at
  the right of the Viewer's bar (`viewer-report`; the dialog now opens above the Viewer, z-index 70). The dialog (`openReport`) adds the tab, game
  mode (local / online role and link), the open run (team sizes and bots, batch seed), the battle in the Viewer, crashed battles with seeds, and
  the run setup with team names, custom unit files and their account sources taken out. Its buttons: Save run to a file, Download the diagnostic
  log. The crash flash covers the new button and the Menu item.
- **Play page** (also the Viewer's REC replay, which is this page): Menu > Game > Report a problem opens a card (`problemCard`): a link to the
  filled-in issue (game mode, turn and phase, dice seed, answers recorded, branch, view) and buttons to download the game file (the battle
  record, too big for the address) and, online, the online log. Team names are left out (an online team is named after its player).
- Viewer choice: the Menu, not the logo. The play page's title bar shows the word BattleROM, not the logo, and its Menu already holds the
  game's other file actions; the front page's logo is left as it is.
- File lists: `engine/lab/src/main.rs` PAGES (32), `tools/build_web_lab.py`, `tools/publish_web_lab.py`, `tools/make_lab_demo.py` (inlined first).
  Wiring regenerated.
- Checked: `bug_report.js` in Node with a fake Android Messenger phone and a `?join=` query: the code never appears, errors are deduplicated, a
  20,000-character extra block is cut with a note, 30 long errors still fit (4,407 characters). Website check K10 (`check_web_ui.py`) written,
  NOT run here (no Chromium in this session): to be run with `--full` before the merge.
- Review: the user-agent parsing in `browser()`, what `labReportFacts` / `problemCard` include, and the cut order in `url()`.

### 2026-12-11 (CR-INAPP) - Open-in-your-browser notice for apps' built-in browsers (REVIEW PENDING (higher-level model))

- The owner: a game link sent in Facebook Messenger opened in Messenger's own browser; the front page worked, but the play page said it could not work. Likely cause: a battle needs a shared buffer, which the site (GitHub Pages, no isolation headers) gets only through the `coi-sw.js` service worker, and an app's built-in browser often cannot run it (iPhone in-app browsers reportedly cannot register service workers). Offered: the notice alone, the notice plus a host that sends the headers, or a play mode without the shared buffer. The owner: "Id just go for the prompt to use a real browser".
- **`web/coi.js`**: knows an app's built-in browser by its user agent (Messenger, Facebook, Instagram, WeChat, LINE, Snapchat, TikTok, LinkedIn, any other Android app's "wv" browser). When such a page is not isolated and the service worker cannot help (none, refused, already tried, or in control without isolation), a notice at the top asks the player to open BattleROM in the phone's own browser: an Open in Chrome button on Android (an `intent://` link that falls back to the same address), the steps for the app's menu on an iPhone, the link in a field, Copy link and Close. The front page's link is the page itself, so a `?join=` code goes with it; the play page's is the Lab's front page, because a battle set up in the app's browser lives in that browser's storage. `window.BTINAPP` gives the app's name and the notice to `engine.js`.
- **`web/engine.js` `playStart`**: in such a browser, Play brings the notice back and its error says that battles can't run inside that app's browser and to open BattleROM in the phone's own browser. Other browsers keep the old message. The desktop Lab does not load `coi.js` and is unchanged.
- Checked: a simulated browser (jsdom) with Messenger on iPhone and Android, Facebook and Instagram user agents, with no service worker, a refused one, an earlier try, and one in control: the notice shows with the right link and button, closes, and comes back from Play. It does not show for Chrome or Safari, for an isolated page, or while the service worker is still installing on a first visit. **Not checked on a real phone**: the Open in Chrome link and the menu wording of each app should be tried in Messenger itself.
- Review: the user-agent list in `coi.js` `inAppName`, and the notice's timing against the one reload the service worker makes.
### 2026-12-11 (CR-E2) - Code review group E, the last four: E6, E7, E8, E10 (REVIEW PENDING (higher-level model))

- The owner, on the four left open by CR-E: "Do the other four".
- Checked: all 81 scenarios of `engine/reference/scenarios.zip`, 2 battles each, seed 1, with logs, run with `BTSIM_CHECK_CACHES=1` (every kept cache checked against a fresh computation, panic on a difference): the output is the same as main line for line, no panics. `tests/check_rust_reference.py`: 68 PASS. Timing, best of 3, one thread, main to branch: 12v12 Gladiator (2 battles) 23.9 s to 20.3 s, Hydra 4v4 hills 5.0 s to 4.7 s, Princess v Gladiator 4v4 2.65 s to 2.35 s, Hydra 2v2 grass (40 battles) 38.4 s to 36.0 s, Griffin duel unchanged.
- **E6** (`fire_modes::Planner::weapons_of`): a planner made with `new_shared` (only the move-scoring planners, `move_eval` FireSide and `move_select` RangedFor) keeps its attacker's `get_weapons` list until `forget()`. This relies on the attacker's equipment not changing while a move is being scored; with `BTSIM_CHECK_CACHES=1` every use is compared with a fresh list. Also: `mech_state::is_aes` has an exact quick path for plain ASCII names (tail and length checks before the full normalised search), and `mech_shields` prefilters with `ascii_has_spaceless`, which searches without building a buffer. Tests `name_check_tests` compare both against the old code over every equipment name and alias.
- **E7** (`legate::combine`): the memo table is no longer copied for each foe; the keys are listed once and each state's cell read once.
- **E8** (`Scenario::battle`): the parsed config, board and units are kept with the JSON they came from and reused only while all three inputs are still equal to the current ones, so a caller that changes a Scenario's fields gets a fresh parse. Cloning a Scenario gives an empty cache. With `BTSIM_CHECK_CACHES=1` the kept copy is compared with a fresh parse.
- **E10** (`web/engine.js`, `web/worker.js`): the batch coordinator now runs in its own worker (`worker.js` command "call") instead of on the page; every coordinator call is awaited. Each worker handles its messages one at a time. If the coordinator panics it is restarted with the same defaults and the call answers with an error. Checked in a Node stand-in for the browser (old and new code side by side on check_web_lab's 6 setups, the unit editor, a bad setup, info, estimate, play check, cancel and a replay): every answer is the same. Longest page freeze during a 1,000-battle batch: 208 ms before, 19 ms after; batch time about the same. **Not checked in a real browser**: Playwright and Chromium can't run in this environment, so `tests/check_web_lab.py` should be run before this is published.
- Review: the `new_shared` planner lifetime assumption (E6), the Scenario cache's equality check (E8), and `worker.js` restart on panic (E10).

### 2026-12-11 (CR-E) - Code review group E: speed, results unchanged (REVIEW PENDING (higher-level model))

- The owner: "... Then Group E, except E1. That planning step gives them the guess they need to plan their first actual move." E1 (skip the bot plan for a person's team) is left as it is.
- Checked: all 81 scenarios of `engine/reference/scenarios.zip`, 2 battles each, seed 1, with logs: the output is the same as before these changes, line for line. Timing, 4 battles on seed 3 one after another: 12v12 Gladiator 14.4 s to 11.8 s, Hydra 4v4 hills 4.7 s to 4.0 s, Princess v Gladiator 4v4 2.3 s to 2.1 s.
- **E2** (`physical::options`, `superheavy_options`): the Mech is borrowed, not cloned, on every call. The punch, kick and club lists are made first from the borrowed Mech and the weapon list last, then put in the same order as before (`build_opts`).
- **E3** (`move_eval::Classes::of`): the answer is kept by its input (target arcs, facing), so a repeat costs a lookup instead of a new list of arc keys.
- **E4** (`move_eval::FireSide::score`): the unavailable-weapons list is found by a hash of (arc key, held weapons, water case) with no copies, then checked in full; the score memo is keyed by the list's number instead of the list.
- **E5** (`MoveEvaluator::evaluate`): the leg-cover setting is looked up once per call, not per candidate.
- **E9** (`tt_layer.js`): the replay layer keeps one log and where it stood after each step, instead of a copy of the log so far at every step.
- **E11** (`play_questions.js` `drawLosShade`): line-of-sight answers already had for the question waiting are used again. The engine's trace is unchanged: limiting it to weapon range would change which hexes the shade darkens.
- **E12** (`smoke::end_phase`, `hex_munitions::smoke_iv` / `inferno_iv`): the board's caches are cleared once after a ring or list, not once per hex.
- Not done: **E6** (cache `get_weapons` per unit) needs a version counter kept by every change to a unit's equipment, the planned FireTable; **E7** (option labels) and **E8** (`Scenario::battle` re-reading the setup) were already in the backlog with small payoffs, and E8 would need a cache that goes stale when a caller changes a Scenario's fields; **E10** (browser batch coordinator in a worker) is a larger rework with an unmeasured payoff.

### 2026-12-11 (CR-S) - Code review group S: stability and speed (REVIEW PENDING (higher-level model))

- The owner: "... Then group S." No dice draws or batch results change (cov_brawl_4 and hy_2v2_grass, 10 battles, seed 7: same output as before).
- **S1** (online): a player's switches are greyed out while the other player's question shows (`play_controls.js` `equipBody`, `setSwitch`; `S.theirs` set in `play_questions.js` `take`). A switch set then was applied at a different point of the battle on the other machine.
- **S2**: every play query carries a number and its reply the same number (`play_session.rs` `Slot`, `Game::query`; `engine.js` `PlayGame`). A query that times out is withdrawn if the engine has not taken it, and its late reply can no longer answer the next query.
- **S3** (online): `info` now gives `build` (COMBATLAB_BUILD) and `engine` (desktop or browser); the lobby's hello carries them. Two of the same kind with different builds are refused with a message; a desktop Lab with a browser is allowed with a warning (whether their maths differs is unverified). Saved games do not store the build yet (backlog note on a rules/app version).
- **S4**: zone deployment no longer panics when a zone is full: the units that do not fit walk on (`orchestrator::deploy_zones`), as the home-edge path does.
- **S5**: leaving the play page closes its game (`pagehide`, not when the page is kept for back/forward). Lab `play_close` and `Game::close` end the waiting battle's thread; browser `play_close` ends the worker. Game numbers come from a counter, so a closed game's number is never reused. Test: `play_session.rs` `a_closed_game_frees_its_battle`.
- **S6**: float sorts use `fcmp::fcmp` (same order; a NaN sorts last and is reported once) in place of `partial_cmp(..).unwrap()`, which panicked on a NaN.
- **S7**: a whole-number option refuses 2.5 (`runs.rs` `check_option`).
- **S8** (online): an answer from the other player that this engine refuses stops the game with a message (OUT OF STEP) instead of going on unnoticed (`play_questions.js` `remoteLoop`).
- **S9**: seeds and battle numbers are read by one function each (`dice::parse_seed`, `dice::parse_sim`): a seed may be a number or text, battle 0 is refused. The browser worker's default battle is 1.
- **S10**: a query the engine refused is taken out of the save (a resume replayed it); a failed save to the browser's storage says so once. The save's branch nesting is not changed (it would change the save format).
- **S11** (relay, code only, not redeployed): room codes and host tokens from `crypto.getRandomValues`; a body whose Content-Length is over the limit is refused before it is read. `tests/check_relay_reconnect.mjs` passes.
- **S12** (browser): a message too long for the play worker's shared buffer is refused with an error instead of being cut; `wb_alloc` / `wb_free` use the allocator with the exact size.
- **S13** (Lab server): a lock poisoned by a caught panic is used, not a second panic; a 30 s read timeout on connections.
- **S14**: the play thread's stack is 8 MB, not 64 MB (the browser plays whole battles on 1 MB).

### 2026-12-11 (CR-GB3) - Forced withdrawal with the Core crippled list, switch off (REVIEW PENDING (higher-level model))

- The owner, 2026-12-11, on forced withdrawal: "Core list, switch off". New switch FORCED_WITHDRAWAL, false by default; with it off nothing runs and results are identical (checked on cov_brawl_4 and hy_2v2_grass, 10 battles each). Backlog C1.
- **Crippled** (Core p.228; `withdrawal.rs` `crippled_core`): two engine hits; two destroyed limbs including a leg; a destroyed side torso. A standard or compact fusion engine rolls Piloting (with damage modifiers) the first time a side torso goes: success ignores it for the battle, the torso still counts as one lost limb, a second torso is not ignored, no fall. Checked after every phase (`after_phase`). The End Phase "CRIPPLED" line of the battle summary still uses the BattleMech Manual list (`mech_state::is_crippled`).
- **Withdrawing** (Core p.230): `move_options::movement_options_snap` cuts the moves down for a withdrawing unit (for every bot and the person's route list): no standing still, at least half the MP of the mode used (rounding up), and ending at least one hex closer to the home edge; if nothing qualifies, a move that ends closer, else any move that is not standing still. It still attacks. A withdrawing unit that starts its move on its home edge and can move leaves the battlefield (destroyed, cause "Withdrew (Forced Withdrawal)"). Two turns in a row without getting closer: it surrenders in the End Phase (destroyed, cause "Surrendered (Forced Withdrawal)").
- Home edge: a walk-on unit keeps its `home_edge_row`; a placed unit now keeps its edge (or zone border) there too, only when the switch is on. A unit the scenario placed with no edge withdraws toward the board edge farthest from the enemy.
- Simplifications: "half its MP moving closer" is checked by MP spent and end hex, not step by step; the half Victory Points for getting off the home edge are not counted (no Victory Points in the engine); a "Centre (own ground)" zone's edge is the whole border.
- Saved state: new `withdrawal` unit field, written only once withdrawal starts (UNIT_FIELDS, mech_json). Dice: the torso roll draws 2D6 only with the switch on.
- Tests: `engine/core/tests/forced_withdrawal.rs` (4), added to run_checks.py.

### 2026-12-11 (CR-GB) - Code review group G-B: physical weapon table choice, retractable blade punch, explosions in special structure (REVIEW PENDING (higher-level model))

- The owner: "... Then G-B." Forced withdrawal (G-B3, backlog C1) waits on his call (which crippled list; bot movement) and is not in this entry.
- **G-B1** (Core p.81 footnote 4; `physical.rs` `weapon_options`, `PHYSICAL_WEAPON_TABLE_CHOICE`): a hatchet, mace, retractable blade, sword or vibroblade attack may be declared on the Punch or the Kick Location Table at +4. Offered as two more options for each such weapon ("... on the punch table" / "... on the kick table"), only when the levels do not already force a table (then no +4, p.77). The bots value them like any option; in a smoke run they kept the standard table.
- **G-B1, found on the way**: a physical weapon with any of its slots hit is no longer offered (a critical hit destroys the equipment); `weapon_options` used to list it while one of its slots was still unhit.
- **G-B2** (Core p.195; `physical_gear::blade_punch`, `blade_in_arm`): a punch that hits from an arm carrying a working retractable blade extends it: one critical hit check in the location struck (the usual check from structure damage makes the second), then 1D6: on a 1 the blade is destroyed (its top slot is hit). Simplification: every unit always extends the blade (the book lets the controller choose; no choice is offered yet). 107 unit files in the pack carry one.
- **G-B4** (Core p.205; `damage_resolution::apply_explosion`, `case_contains`): explosion damage to composite structure removes two pips a point and to reinforced structure one pip per two points, after the cap, through `armor_rules::consume_structure` as other damage does. Standard structure is unchanged. Not built: composite's last-pip rule across two locations.
- Results change where a punch from a blade arm hits, where a damaged physical weapon used to be offered, and where composite or reinforced structure takes an explosion.

### 2026-12-11 (CR-GA) - Code review group G-A, the rest: Narc indirect fire, Initiative Die; foliage and Gauss ranges checked (REVIEW PENDING (higher-level model))

- The owner: "... Then group G-A." (G-A1 is its own entry, CR-GA1).
- **G-A2, Narc-guided indirect fire** (Core p.70 and p.193): with no line of sight and no spotter, an attacker whose indirect-capable launchers carry Narc missiles may fire them at a target with a working Narc homing pod of its own. The number takes indirect +1 and the target hex's own terrain (and water partial cover, as any indirect attack); no spotter modifiers; only Narc missiles fly (`fire_modes::kind_options` drops the other rounds for that pair). With a spotter, a Narc round fired indirectly leaves the spotter's modifiers out too (its number is lowered by the difference). An indirect Narc shot never takes the direct -1 / +2 cluster bonus (`electronics::control_for`). New Battle field `narc_indirect` (in the bridge state), cleared with `indirect_pairs`. Test: `engine/core/tests/narc_indirect.rs` (3), added to `run_checks.py`.
- **G-A3, Core foliage**: nothing built. No board in the map pack (MegaMek format) marks Core's foliage terrain; all 72 low-foliage hexes are light woods marked `foliage_elev 1`, which play as TO:AR Level 1 Foliage (CR-A3, the owner's call). Core foliage differs only in giving a standing 'Mech in the hex no +1.
- **G-A4, Silver Bullet / Improved Heavy Gauss minimum ranges**: already in the data since P39a (2 and 3, Core p.248). Nothing changed.
- **G-A5, Initiative Die** (Core p.39, optional): new switch `INITIATIVE_DIE`, default false (`config.json`, `config_notes.json`, Options > Rules; `options.json` regenerated). `forces::turn_initiative_order`: the holding side adds its die to its roll and tie re-rolls; the winner gives its die up; the side that lost by the most gains a die at 1 or turns its own up (max 6). The deployment roll does not use it. New Battle field `initiative_die` (in the bridge state); the turn log names the die. Test: `engine/core/tests/initiative_die.rs` (2), added to `run_checks.py`. Off by default: no change to results. Not built: the mission rule that the Attacker wins the first two turns (Core missions chapter), which the engine does not model.
- Results change only where an attacker with Narc missiles has no line of sight to a Narc-podded target.

### 2026-12-11 (CR-GA1) - Ice, snow and fire on the map (REVIEW PENDING (higher-level model))

- The owner: "... Then group G-A." (code review item G-A1: map terrain modifications the engine read but did not play). Survey of `data/maps.zip`: 122 `ice:1;water:4` hexes, 306 `snow:1` hexes (MegaMek's thin snow; one board is titled "Thin Snow"), 58 `fire:1` hexes, on five boards.
- **Ice** (Core p.124 with errata v0.1, p.111 footnote 8): no PSR to enter; any PSR made while standing in an ice hex is +1 (`piloting_rolls::ice_modifier`, added in `roll_psrs` and the stand-up roll, shown as "standing on ice"). Ice over water plays as ground with no depth (`terrain_rules::prepare_board` drops the water feature). Simplification: the water under the ice is not reachable from open water elsewhere (p.124 allows it; no map in the pack needs it).
- **Snow**: thin snow (`snow:1`, TO:AR) has no effect on 'Mechs and already keeps a hex from burning (`hex_attack`). Deep snow is not built: a map that marks it is refused with a message. Core's snow heat bonus and avalanche are not applied (the maps mark thin snow); backlog.
- **Fire** (Core pp.123-124): hexes the map marks on fire start the battle burning (`orchestrator::start_battle_with` via new `hex_attack::set_fire`), with the outside heat and the light smoke a burning hex gives. `ignite` now uses `set_fire` too, so a fire started by a weapon also counts as light smoke (it already did for inferno). This changes results where weapons start fires.
- `board_parser` knows the three feature names (39 now). Smoke test: three battles each on an ice board and a fire board, no crash; the fire board logs 58 hexes burning.
- Meant to change results on maps with ice or fire, and where fires are started.

### 2026-12-11 (CR-A3) - Level 1 Foliage switch, on by default (REVIEW PENDING (higher-level model))

- The owner, asked how the 72 woods hexes the map pack marks `foliage_elev 1` should play: "One level, switch on".
- New switch `LEVEL_1_FOLIAGE` (default true; `config.json`, `config_notes.json`, Options tab under Game setup > Rules): TO:AR p.34's optional Level 1 Foliage. Woods or jungle marked `foliage_elev 1` rise one level, not two (`los.rs` `woods_height`, used where woods block or intervene). Movement cost and to-hit modifiers are unchanged, and such woods never give partial cover (in the engine partial cover comes only from ground level, so nothing more was needed). Off: `prepare_board` drops the mark and every woods hex is two levels high (Core p.57).
- `prepare_board` takes the switch as a third argument; the tests that call it pass true.
- Meant to change results on maps with those hexes (line of sight through low woods).

### 2026-12-11 (CR-B) - Code review fixes, group B: piloting rolls, rear transfer, DFA, falls on the head, floating TAC (REVIEW PENDING (higher-level model))

- The owner: "... Then group B." (the Dec 11 code review, rules repo branch `review/battlerom-code-2026-12-11`).
- **B1** (`piloting_rolls.rs` `preexisting_modifier`, `DamageState`, `damage_items`): the damage-already-taken modifier now reads the 'Mech as it is NOW, so damage from an earlier phase of the same turn counts (Core p.110 and its example). An Attack Phase PSR reads the damage standing at the START of that phase (`pre_attack_phase_snapshot`); the phase's own new damage is its trigger, not counted twice. `mech_items` keeps naming the same items (the test that pins items = modifiers passes).
- **B2** (`psr_leg_actuators`, `foot_actuator_hits`): a destroyed foot actuator adds no PSR modifier and forces no Attack Phase PSR (Core p.99; PSR table p.111). `destroyed_leg_actuators` still counts it for MP and the jump trigger. The snapshots store the PSR count.
- **B3** (`damage_resolution.rs` `keep_rear_on_transfer`): damage from a rear hit transfers to the next location's REAR armor (p.89), both when the struck location is already gone and after it is destroyed. It used to go to front armor.
- **B4** (`dfa.rs` `to_hit`): -2 against a prone target (p.77; p.80 lists DFA among attacks on prone 'Mechs); shown in the DFA log line.
- **B5** (`resolve_weapon_phase_psr`, `dfa_holds_fall`, new unit field `dfa_psr_failed`, in UNIT_FIELDS and the JSON): a 'Mech with a DFA declared that fails a PSR in the weapon attack phase does not fall then; its DFA misses in the physical phase and it falls as for a failed DFA, in the target hex (p.79). The DFA also misses when the MechWarrior is unconscious (p.79), not only when all crew are.
- **B6** (`damage_resolution::head_hit_pilot`): a fall cluster or hazard damage group that hits the head costs the MechWarrior one hit (p.117, any 1+ damage to the head; torso cockpit excepted), as weapon and physical hits already did.
- **B7** (`stand_up_tries`, `orchestrator.rs`): standing up no longer rolls a running PSR at once; a unit that stood goes through the normal end-of-movement checks, so a damaged gyro or hip PSR comes only if its move is a run (p.51, p.98).
- **B8** (`note_lost_without_damage`): structure lost when a limb is blown off by a 12 or an arm goes with its side torso is not damage taken and no longer counts toward the 20-damage PSR (p.97, p.88).
- **B9** (`psr_auto_fail`, `roll_psrs`): an unconscious MechWarrior (non-tripod), all crew unconscious, or a shut-down 'Mech fails every PSR automatically in every path (p.110, p.117). The +3 "pilot unconscious" (that number is TO:AR's ejection table, not a PSR modifier) is gone.
- **B10** (`attack_resolution.rs` `resolve_hit`, floating criticals): a 2 on an already destroyed location still gets its floating re-roll (p.95), and the TAC's critical check moves inward past destroyed locations and is marked destroyed when this hit destroys it, as the standard TAC does (p.94).
- Rules fixes meant to change results: dice draws and replays differ; reference battles re-recorded at merge where they changed.

### 2026-12-11 (CR-A) - Code review fixes, group A: target movement, immobile targets, indirect fire in water, water on high ground (REVIEW PENDING (higher-level model))

- The owner: "Going to assign you the job of fixing battlerom. From the report start with group A." The report is the Dec 11 code review (rules repo, branch `review/battlerom-code-2026-12-11`, `reviews/battlerom-code-review-2026-12-11.md`).
- **A1** (`attack_resolution.rs` `target_tmm`): an immobile target's -4 is now ADDED to the movement modifier for the hexes it moved this turn, instead of replacing it (Core p.63 and its example: ran 7 hexes, made immobile in the Ranged Attack Phase, physical attacks take +3 and -4; p.64). Affects every attack that uses `target_tmm` (ranged, physical, charge, DFA, domino, electronics). A unit that moved and then became immobile in the same turn was up to 6 points too easy to hit.
- **A2** (`combat.rs` `fc_to_tmm`): the Target Movement table's last band, 25 or more hexes +6 (18-24 stays +5; Core pp.68-69). Also feeds charge damage (Core p.78 uses the TMM) and the bots' move scoring. Test `combat::tests::target_movement_bands`.
- **A4** (`attack_resolution.rs` `indirect_cover`, `spotting.rs` `sight`): indirect fire ignores partial cover EXCEPT a target's cover from water (Core p.70): a target standing in Depth 1 water now keeps its +1 and its leg protection against indirect attacks, and the spotter's line modifier no longer carries partial cover (it used to add a hill's cover through the spotter's line). The TN breakdown shows it as "target's partial cover in water". Building cover is still not built.
- **A5** (`los.rs` `evaluate_as`): a water hex blocks or intervenes at its SURFACE level, not its bed (Core p.57: a hex with a level and a depth has its level at the water surface). Woods, fields and smoke keep their own heights; the units standing in water still measure from the bed.
- **A3** (MegaMek woods tagged `foliage_elev:1`, 72 hexes in the map pack) is TO:AR p.34's optional Level 1 Foliage, not Core foliage: asked the owner whether to build it (switch, default) before changing anything.
- These are rules fixes meant to change results: the reference battles were re-recorded at merge (`check_rust_reference.py --update`) where they changed.

### 2026-12-11 (P39g) - Start an online game from a saved game (REVIEW PENDING (higher-level model))

- The owner: "Starting up a multiplayer game from a save would be next." (P32)
- Lobby (`lab_online.js`, `index.html`): once two players are connected the HOST sees "Start from a saved game..." (a file, or the game kept in this browser) and "You play [team]". The file goes to the guest over the connection in pieces (40,000 characters each). Both players then see the save's two teams, map and options, locked for both (nobody edits a saved game's setup). The host's team is the one a person played in the save unless they pick the other; the guest gets the other. Ready works as always; the dice are the save's own, so no seed is made. A save with other than two teams is refused in plain words. "Back to the Units tab" drops the save.
- Engine: a `branch` event with `"at_resume": true` and a `control` list (`timeline.rs`) hands those teams over at the first decision after the saved part has been played back (`Control::check_resume`, called from `HumanBots::is_h`), whatever step that is. The new query `{"q": "takeover"}` says the step it happened at; the page writes that into its own copy of the list as an ordinary `after_step` (play_questions.js `loop`), so a later save, a page that returns, or a second resume replays the same game. A team that was a bot in the save and is now a person plays from the saved point; a team that was a person keeps its recorded answers. Test: `a_team_can_be_handed_over_at_the_saved_point` (the at-resume list and the same list with the step written in are one game).
- Play page (`play_report.js` `startOnline`): a saved start plays the list back with the engine and numbers its questions from the first live one on both machines (`SAVE.baseline`, saved in the file's `online.base`, so a page that comes back keeps the same numbers). The two pages compare fingerprints from the first question as in any online game.
- Test: `check_web_online.py` plays a one-person game to a save, loads it into the lobby, checks seats and locks, plays on with the guest taking over the bot's team, and compares the two battles (same log, same units, each player asked only for their own team, no out-of-step report).
- Not done: a save with more than two teams; picking seats for a save whose two teams were both bots; sending the saved game to a player who joins late (the host loads it after both are connected).

### 2026-12-11 (P39f) - Automatic reconnect for online play, 5 minutes (REVIEW PENDING (higher-level model))

- The owner: "Go for automatic reconnect ... I'd give it only a 5 minute reconnect limit. After that they can reload from a saved game if they have to." (P31)
- Relay (`online_relay/handler.js`, `worker.js`): the host's first POST also returns a secret `token`. A room that has been joined lives 3 hours from its last use (a handshake's room still 15 minutes). `POST /room/CODE/offer {offer, token}` leaves a NEW offer (403 with a wrong token); offers are numbered (`gen`), the old reply is forgotten, and a reply for an old `gen` is refused (409). Older pages still work against it (extra fields only). Test: `tests/check_relay_reconnect.mjs` (part of `run_checks.py`).
- Pages (`online.js`): a link that is lost (data channel closed, ICE failed, 20 s of silence) starts `_auto()` by itself when the link was made through the relay: the host re-offers in the same room, the guest watches the room for a newer offer and answers it, the channel opens and `sync` re-sends whatever the other side lacks (events are numbered: nothing lost or doubled). Tries again with a growing pause for 5 minutes (`AUTO_MS`), then the manual Reconnect window is what is left (it still works, and starting it stops the automatic tries). `Leave` never reconnects. The lobby, the waiting message and the Menu say "reconnecting by itself" while it works.
- Test: `check_web_online.py` cuts Dana's connection in the middle of the battle: both sides are back through the same room in about 2 s with nothing typed, and the battle then ends with identical logs on both.
- NOT done: the live relay at play.battlerom.com still has the old code until it is redeployed (`npx wrangler deploy` in `online_relay/`; the owner to say go); a Lab page that is reloaded (not just the game page) loses the link and needs a new room (that is what the saved-game start, P32, is for). Long-code (no relay) games get no automatic reconnect.

### 2026-12-10 (P39e) - To-hit numbers in G.A.T.O.R. order, every item named, nothing shown that is not there (REVIEW PENDING (higher-level model))

- The owner: "When showing the math for how the TN was come up with (whenever a TN is shown), do not show modifier titles that are not present ... And do show every separate item. Follow the GATOR format" (Core p.63: Gunnery, Attacker movement, Target movement, Other, Range). New `engine/core/src/tn_parts.rs` names the items; every list is `[label, value, letter]`, nothing that is zero (the skill line always stays), sorted G, A, T, O, R, and closed by a leftover "other" line only if the names failed to add up (tests pin it at nothing).
- Engine: a unit target's weapon rows (`play_session.rs` `row_parts`) and a hex target's rows (`hex_attack.rs` `row_parts`) carry `parts`; physical attacks carry `parts` too (`physical::base_parts_for`, base items plus the attack's own modifier). The base number is split in `attack_resolution.rs` (woods, planted fields and smoke on the line and in the target's hex, partial cover, heat, prone target, stealth, damaged sensors, firing prone, tripod gunner, haywire pod, spotting, EMP, indirect through a spotter, secondary target, active probe); `Adjuster::parts` splits the weapon's own change (pulse / heavy / mortar / rocket modifiers, arm actuators, arm AES, aimed shot, targeting computer, C3 range and hostile ECM, firing under water, stealth armor at range); the range band and a minimum-range penalty are two lines; the round's own change is "ammunition: <round>". `Adjuster::adjust` is now the sum of `parts`, so the two cannot differ.
- A bug this showed: the old breakdown listed partial cover twice (the line-of-sight number already holds it), so a shot behind cover showed an "other -1". Fixed by the split.
- Page: `tnTableHtml` / `tnPartsTable` (`play_panels.js`) draw the table with a letter column; the long-press to-hit view shows it for weapons and for physical attacks.
- **The combat log too (the owner: "Update all calculated TNs to the new standard and rerecord the reference battles")**: every line that works a to-hit number out now writes it as `G gunnery skill 4 + A you ran 2 + T target's movement 1 + O ... + R medium range 2`, nothing that is zero in it (`tn_parts::text`): the `[Ranged]` base line, each weapon's "needs N (...)" line, the hex lines (base and per weapon), the TAG line (`weapon_attack_parts` rewritten), the `[Physical]` lines (`physical::base_parts_for`), and the piloting rolls (Movement and Attack Phase PSRs, stand attempts, careful stand, bog-down, magma, domino: `piloting_rolls::mech_items` names the standing items, `Battle::psr_items` carries a caller's own). A PSR from a caller that has not named its items shows one "modifiers for this roll" line. Tables a person looks up (MASC, shutdown, consciousness) are not calculated and stay.
- **Reference battles re-recorded** (`check_rust_reference.py --update`, 68 logs). Checked that NOTHING but wording changed: with each TN line reduced to its number the 68 old and new logs are identical (every roll, hit, damage and result), and no log has a leftover "other" line.
- Tests: `tests/play_session.rs` (every declaration of a whole scripted battle: the parts add up, none is zero, no leftover, gunnery first), `tests/hex_attack.rs` `a_hex_shot_is_shown_as_its_separate_items`, `tests/check_web_fireui.py` section 3b (the real page's table).

### 2026-12-10 (P39d) - C3 Remote Sensor Launcher (REVIEW PENDING (higher-level model))

- TO:AUE p.111 (`engine/core/src/c3rs.rs`, tests `engine/core/tests/to_c3rs.rs`). The launcher fires only at a HEX, as a Narc launcher (unit-target lists leave it out). A hit leaves a remote C3 sensor in the hex; it switches on the NEXT turn and works for 3 full turns after the launch turn, as a stationary C3 SLAVE of the network named before the shot. It counts toward the Master's Slave limit (3, or 3 per spare Master computer) and the 12-unit network limit; a sensor launched into a full network has no effect. A miss or a roll of 2 destroys the pod. An enemy weapon able to do more than 2 damage that hits the sensor's hex destroys it; such an attack takes +2 (small size) on top of the usual numbers and the hex's -4. The pod bins (ISC3Sensors) explode for 2 per unfired pod. In `c3::best` a working sensor is a member whose hex distance and line of sight count; hostile ECM over the sensor or its Master degrades it as for a Slave.
- **The owner's corrections, same day:** the ammo is 4 pods a TON (a slot is a ton: 4 pods, 8 damage if it blows). Every team network with room is a choice (the launcher's own first): one is automatic, several show as the weapon grid's MODE button on the launcher ("net:<Master>"), the same control as picking a missile type; no new window. A sensor needs a margin of success of 2 to be hit by an attack on its hex (the hex's own number is unchanged). The maps draw each sensor: a diamond with an antenna in its team's colour, faint until it switches on, with the C3 wave to its Master (`effects.sensors`, `play_map.js drawSensors`). Not yet seen in a browser.
- Limits: no bot fires it (bots never target hexes); Hydra's move estimate (`c3::Partners`) ignores sensors.

### 2026-12-10 (P39c) - Results of the last played game linger in the Lab (REVIEW PENDING (higher-level model))

- The owner: "A completed live game should have its results linger in the results tab even after the viewer is closed." `lab_start.js` `openPlayedGame()` now keeps every finished played game under the stored key `bm_last_played` (without its replay if the browser's storage is full). A plain Lab load with no fresh handover shows that last record in the Results tab (no tab switch; the status bar says so); "Get Results" still jumps to the tab. Only the played game lingers; a batch run's results do not. Wiring index regenerated. Also fixed here: `stage6_attach.rs` allows the new `weapon_range.min` missing on the frozen Python side (as `cl1_setup.rs` does).

### 2026-12-10 (P39b) - Tactical Operations missile rounds, heat widget, probe brightness, depth-0 water (REVIEW PENDING (higher-level model))

- **Rounds** (`engine/core/src/tac_munitions.rs`; chosen per bin in the unit's setup, labels in the Lab): tandem-charge SRM (a critical check at -2 for each warhead that strikes armor; bin explodes for 3 a missile), swarm and swarm-I LRM (misses go on to the nearest other unit beside the last target, once each; a missed first shot sends the whole flight on; ECM rules as the book), magnetic pulse (no damage; +1 on the target's weapon attacks through the next turn; +1 heat per 5 LRM / 3 SRM warheads on a fusion unit), Bola Narc pod (leg: piloting roll +1, no kick, -1 MP next turn; arm: +1 to hit with it; no effect on head / torso), incendiary LRM (flight 20% smaller, bin explodes as inferno, counts as inferno at a hex for fires), mine clearance (a hex-only missile like thunder; cuts every minefield's density by the volley's rated damage).
- NOT BUILT, the owner: TO smoke LRM / SRM ("Not different. Superseded."). Limits are listed in the backlog TO audit item.
- **Heat widget** (fire phase): counts every active system that adds heat (engine damage, Null-Signature / Chameleon / Void / Stealth, Nova, Taser interference); the Strike button's heat budget counts it too. (`heat::active_system_heat`, `other_heat` in the declaration request.)
- **Probe effect brightness:** the active probe's effects are now scaled so the slider's 100% looks like the old 75% (the owner: 50%, then corrected to 75%). The probe's centre glow never followed the slider and is unchanged.
- **Depth 0 water:** no hazard warning on the Commit box; tinted light blue on the flat map and the tabletop.
- **Swarm and Bola made exact (the owner, same day):** a swarm's second target swaps in its own movement, state and terrain (`attack_resolution::target_side_part`), its AMS / chaff engage it with the book's rule (no -4; the number that attack it is read off the table, then 8 on that column), and an AMS over the first target works the same way; a Bola pod in an arm adds +1 to that arm's physical attacks as well as its weapons (`physical::options`).
- **Weapons grid with no shot:** in the fire phase the grid now shows even when nothing can be shot at the target in view: every weapon is greyed with a dash for its number (the layout tells the player which unit they are controlling; the dash says there is no shot). `play_panels.js` `attackBoxes`.
- **Charge / DFA skips the weapon phase for a person:** a unit that declared a charge or a death from above in Movement is no longer asked for a target in the Weapon Attack Phase (it can only hold fire, pp.78-79; the owner, 2026-12-10); the log says so. A booby trap goes with it (the owner, same day: skip it too). `play_session.rs` `target_aim`.
- **Booby trap blast report:** each unit hit now logs its hex and its RADIUS from the blast (0 same hex full damage, 1 adjacent half, 2 a quarter, 3 an eighth). The owner saw an adjacent unit reported as 2 hexes away; the engine could not be made to do that (tests: all six neighbours of four hexes, and every hex within 4 steps of one, are at the distance they should be; an adjacent unit takes half), so if it shows again the new line names both hexes.
- **Colours and lines:** the active probe is violet (`#b48cff`; its yellow merged with the run hexes); the booby trap's grid box reads BOOBY TRAP in full; C3 / C3i / Nova links are undashed waves again; the jamming dashes are drawn only on screen and the probe / ECM animations rest when the camera is right up close.
- Tests: `engine/core/tests/to_munitions.rs` (8). `cl1_setup` allowance noted in P39a.

### 2026-12-10 (P39a) - Tactical Operations equipment: devices, missile rounds, minimum ranges (REVIEW PENDING (higher-level model))

The owner: "Lets audit Tactical Operations for equipment, weapons, and ammo that still need to be implemented", then "Core rules supersedes tactical operations" and a list of what to build. The audit is in backlog Section 3; what was built:
- DATA: Silver Bullet Gauss minimum range 2, Improved Heavy Gauss 3 (Core p.248); these two can change reference battles that use them. ELRM half-rack rule: dropped by Core (the owner), not built. Compact heat sinks were already built.
- LASER HEAT SINKS (TO:AUE p.128): +1 on the roll to avoid a heat ammunition explosion (`heat.rs`); the night / dusk half waits for weather (backlog).
- ELECTRONIC WARFARE EQUIPMENT (p.123): ECM and probe, 3 hexes (`electronics.rs`, `smoke.rs`; "one at a time" not enforced). RECON CAMERA (p.150): a TAG that only spots (`tag.rs`, equipment.json weapon entry).
- CHAFF POD (p.111, `chaff.rs`): a cloud for the turn: light smoke, a one-hex ECM field for everyone in it, and an anti-missile screen against missile hits (not standard MRMs, not rocket launchers). BOOBY TRAP (p.109, `booby.rs`): armed in the ranged or physical phase, goes off after the attacks: the unit is destroyed, area damage by the engine rating, halving each hex to 3. MINE DISPENSER (pp.136-137, `mine_dispenser.rs`): 2 shots of 10 damage, conventional field only, in the start or end hex of the move, once a turn per dispenser. C3 EMERGENCY MASTER (p.110, `c3em.rs`): takes over its Master's Slaves when the Master is lost, 6 working turns.
- MISSILE ROUNDS (pp.180-181, `electronics.rs` `control_for`, offered in `ammo.rs` `bin_choices`): heat-seeking (heat penalty, burning target and hex), follow-the-leader (+2 to hit, +1 cluster, one location, plain in ECM), anti-radiation (-1 / +1 against an emitter, +2 / -2 against a quiet target). COMMUNICATIONS EQUIPMENT as tons (`equipment_systems::comms_tons`; 1 ton per slot when the line has no size, the owner).
- PLAYER CONTROLS: chaff pods and mine dispensers are boxes on the weapons grid in the TAG phase (a new `device` question before any TAG roll; tap the hex, tap the dispenser, Commit); the booby trap is a hazard-masked box on the target step, declaration and physical grids, with a red DETONATE confirmation at Commit. No question boxes (the owner). Bots use the devices by simple rules of Claude's own; no more bot rules until the bots are taken up.
- Tests: `to_missiles.rs`, `to_devices.rs`. NOT BUILT: the rest of the munitions (tandem-charge, swarm, magnetic pulse, Bola Narc, smoke, incendiary, mine clearance), the C3 Remote Sensor Launcher, the other mine kinds, the 3-point explosion of an unfired chaff pod.

- Test note: `cl1_setup.rs` (Rust scenarios against the frozen Python fixtures) now lets `weapon_range.min` be missing on the Python side, because the new Silver Bullet and Improved Heavy Gauss minimum ranges are an ordered change the answer key predates. Nothing else in that comparison was relaxed.

### 2026-12-10 (P39) - deployment: walking on is the default, zones limit the entry edge, Centre is manual placement, Switch sides / Rotate; the MegaMek bridge is parked (REVIEW PENDING (higher-level model))

The owner: "core rules walking onto the board is the default. For our purposes the zones define the limits of the edge that a unit can enter from. Center becomes the manual placement button ... Fixed sides, switch sides, rotate, and random are all separate options intended for bot on bot runs." "Switch sides is the default" (each side takes the other's zone limits every battle). "Rotate changes the rules": each team cycles through its own boxes, W and E the defaults, clockwise to the next, so 3 boxes against 2 give 6 starts. "Lets just let the bots pick their own ground and see what happens." "Full back burner on the bridge. Remove it from the tests."
- WALK ON IS THE DEFAULT: `DEPLOYMENT_PLACED` is now false in `config.json` (it reverses the owner's 2026-11-19 "placed is standard kit"; Core p.37 walk-on). A scenario saved without the key still reads as placed. The 62 reference battles were re-played and saved (`--update`) because their deployment changed.
- ZONES ONLY LIMIT THE ENTRY: in `orchestrator::deploy_zones` every zone walks on; the "Walk on" tick is gone from the Lab. DEPLOYMENT_DEPTH 0 stays, and the units start deeper only when terrain stops them (DEPLOYMENT_STUCK_DEPTH), as before. Corner boxes were already half of each of their two edges (the owner 2026-11-17).
- CENTRE = PLACE: the Lab's Centre box is the "Place" button (`zone.place`): that team's units start anywhere on the map and the engine does not limit them (bots pick their own ground; a person places by hand through the existing deploy hook). Old setups with only the centre box ticked, or `walk_on` false, keep working.
- MODES (`runs.rs::Plan::zones`, bot-on-bot; the Lab's new default is "Switch sides"): `switch` = the old "rotating" (teams trade zone setups each battle and back); `rotating` = new, `rotation_cycle` (clockwise NW N NE E SE S SW W from the team's default side: W team 1, E team 2, N team 3, S team 4); `fixed`; `random` (with the opposite tick). Tests: `zone_mode_tests` in `runs.rs` (the owner's 3-against-2 example).
- WALK-ON ROUTES (the owner: "get option 1 working. We'll spend the time to get it right"): a unit still off the map plots a route through waypoints like any other move. `drawn_route.rs`: `UnitWalk::at_entry` (the walk starts on an edge hex and facing; `off` = the entering step's MP, counted in every total), `entry_chain` / `finish_entry` (tried from every edge hex and facing, the cheapest total wins), `Pick::entry` (the edge hex and facing a drawn route enters at; `route_path` puts the "enter" step first), `entry_gate` (the edge hex's own PSRs and hazard). `play_session.rs`: `way_query` takes the edge, the answer path and both `way` queries allow an entry. The play page (`play_questions.js`, `canWay`) offers waypoints to an entering unit. Tests: `core/tests/entry_route.rs`, `check_play.py` (waypoint on a walk-on game), a walk-on block in `check_web_fireui.py`.
- THE PAGE TESTS: `check_web_fireui/view/hexfire/play` test the play page, not deployment, so they pin the old placed-at-home-edge start with `options: DEPLOYMENT_PLACED true` (same dice and geometry as before). Monte Carlo, Raven v Atlas, both Gladiator, 50 battles each: walk-on default mean 7.3 turns (5 of 50 over in 2 turns or fewer); both teams on Centre 8.8 (4); Red Centre / Blue east third 6.9 (6); old placed-at-edge 9.6 (1). No "instant murder ball": walk-on battles are somewhat shorter, 1 in 10 ends in 2 turns.
- BRIDGE PARKED: `megamek_bridge/`, its game tools, the parity check and its doc moved to `parked/megamek_bridge/` (README there); `check_bridge_parity.py --quick` is no longer in `run_checks.py`. The Rust `bridge.rs` and `btsim decide` stay (compiled, unused).
- NOT BUILT (back burner, the owner: "if its more work than its worth"): a 16x17 Random map entry that re-rolls a map every battle; the idea of random in each place of a 2x2 grid of maps stays in backlog Section 2.

### 2026-12-10 (P38r) - bombast lasers may start charged; an AMS that engages an Apollo saturation salvo costs its heat (REVIEW PENDING (higher-level model))

The owner answered the four open questions of P38q: Nemesis timing "it doesn't say, I'm asking the greater community" (left as is: resolved at the hit); bombast starting charged "Yes"; bots charging and using special pods "Yes, but we'll deal with it later" (not built); "If AMS activates it costs heat. Buildings is a future rule question for later."
- START CHARGED (Core p.185): the setting `STUB_BOMBAST_START` ("uncharged" default / "charged"; a loud counted stub in `stubs.rs`, on the Options tab) sets each bombast laser's charge when the battle is set up (`bombast::attach`, called beside `capacitor::attach`). A scenario saved before the knob existed counts as uncharged.
- AMS HEAT (p.206): each AMS that engages an Apollo saturation salvo at a hex now adds its heat to its unit's turn (`Battle::ams_heat_owed`, paid at the end of the ranged phase). Buildings and the people inside them stay unbuilt (the owner: a future rule question).
- Tests: `bombast_charge.rs` (start setting), `apollo_saturation.rs` (AMS heat).

### 2026-12-10 (P38q) - bombast and capacitor charge as a choice with Auto-charge, HAG flak mode, the iNarc ECM / haywire / Nemesis pods (REVIEW PENDING (higher-level model))

The owner: "bombast charge and capacitor are mode options too. Give an auto charge option that activates whenever you don't fire the weapon as well. Flak mode is also a mode option. We should have what's needed to get the other iNarc ammo working as well. Anything obvious go ahead and build."
- BOMBAST (Core p.185; new `bombast.rs`, mirrors `capacitor.rs`): the weapon's Charge button (a bombast laser is `chargeable` now) charges it instead of firing; a charged laser fires only as "8c / 12c / 16c" (any Damage Value, NO extra to-hit number; heat as before) and the charge is spent by the shot; a critical hit to a charged laser that was not fired explodes it (2 per slot, p.96). Charging costs no heat (the rule gives none). The bots never charge (their battles are unchanged).
- AUTO-CHARGE (`UnitChoices::auto_charge`, by weapon name): a button on the weapon row and on the equipment switches; the weapon charges on every turn it is not fired and not charged yet. Works for PPC capacitors (`capacitor::declare`) and bombast lasers. It rides on the existing `set` query / switch (`auto_charge: [names]`).
- HAG FLAK (p.184): a second mode of a HAG ("flak mode (no targeting computer)", kind `hagflak`). Its -3 to hit applies only to aerospace, VTOL and combat-drop targets, which the engine does not have, so on the ground it only gives up the targeting computer.
- iNARC PODS (pp.193-194): `NarcPod.kind` ("homing" | "ecm" | "haywire" | "nemesis"); `ammo::parse_bin` and `choose_bin_munition` load an iNarc bin with ECM / haywire / Nemesis pods (a Narc bin: homing or explosive). ECM pod: the carrier counts as inside a hostile ECM field (`electronics::in_ecm_hostile_to`, `c3::in_hostile_ecm`), no radius. Haywire pod: +1 to the carrier's ranged attacks (`firing_conditions`) and it cannot spot (`spotting::can_spot`). Nemesis pod: Artemis IV, Narc and semi-guided missiles aimed past a Nemesis-tagged FRIEND on the line of sight strike that friend instead (`electronics::nemesis_redirect`, nearest first; resolved when the shot hits, see the question list); a homing Arrow IV near the intended target is drawn on 1-3 (`artillery::homing_payload`). All pods work from the phase after they hit.
- Tests: `bombast_charge.rs`, `inarc_pods.rs`.

### 2026-12-10 (P38p) - Apollo saturation is a hex attack, as Core p.197 says (REVIEW PENDING (higher-level model))

The owner (equipment audit): "Apollo is a mode choice. It can either fire at a target, or it can have its mode switched to saturation and fire at a hex. Either way it modifies the operation of the MRM it's attached to."
- Before: the saturation mode was offered against a UNIT and did area damage to that unit only. Now: against a unit an Apollo MRM has only standard fire (the MRM -1 cancelled); at a HEX (the ordinary hex target of the firing phase) it has the saturation round (`hex_attack::rounds`, `saturation_hit`). Saturation is an area-effect attack: no immobile -4 (`weapon_tn`), a miss does nothing (Apollo's listing has no scatter, p.181), a hit rolls the cluster table with no MRM -1, each AMS of any unit in the hex engages the whole salvo (-4 each; all units there count as targeted), a third of the missiles that connect is AE damage (5-point groups) to EVERY unit in the hex, friend or foe.
- Removed: the unit-path saturation plan (`fire_modes::kind_options`) and branch (`attack_resolution.rs`). Bots that used saturation on a unit therefore play standard fire now; the 62 reference battles were re-run (see the merge note).
- NOT BUILT: the defenders' AMS heat and the building and its people (buildings are passive terrain).
- Audit corrections: Light AC/2 and /5 ARE in the data and fire (my first audit note said otherwise: a name-matching slip). RULES_REVIEW G16 / G18 rewritten: AC special rounds and Arrow IV rounds are built; left are the iNarc pods, the bombast / capacitor choices and HAG flak.
- Test: `engine/core/tests/apollo_saturation.rs`.

### 2026-12-10 (P38o) - ECM flares for Artemis and Narc attacks; the engine blocks them by radius (REVIEW PENDING (higher-level model))

The owner (after P38n): "ECM would also flare if a weapon attack was declared through it that cuts Artemis or blocks Narc."
- Core p.200 (library `weapons-equipment-part2.md`): ECM spoils Artemis IV / V when the attacker OR the target stands inside the hostile field, and a Narc pod's homing when the pod's target does; "merely drawing LOS through an ECM radius has no effect". So the flare follows that, not a line merely crossing the field: `play_fx.js fxHot` adds, for every attack of the latest turn and the one being declared now, a flare at the field hex where the attack first runs into the field (at the target when both ends are inside).
- The engine sends `artemis` (a launcher with a working Artemis link) and `narc` (a Narc launcher) on each unit (`play_session.rs units_json`).
- ENGINE NOW FOLLOWS THE BOOK BY RADIUS (the owner, same day: "The engine should always follow the book unless I specifically override it ... The guy next to the guy with ECM gets protection too"): `electronics::in_ecm_hostile_to` asks whether a unit stands within the radius of ANY working ECM of the other team (6 hexes, 3 for a Nova CEWS); `artemis_blocked(b, attacker, target)` is true when the attacker or the target does (or the attacker is stealthed as before), `narc_blocked(b, owner, target)` when the pod's carrier does. Before, only a target that carried ECM itself was covered. The 62 reference battles are unchanged (none has this case). Test: `tests/ecm_by_radius.rs` (next to the carrier covered; 6 hexes in, 7 out; a field is not hostile to its own team).
- Test: `check_web_fx.py` (flare for an Artemis and a Narc attack on an ECM carrier, none for a unit with neither).

### 2026-12-10 (P38n) - field effects on the map: ECM, Active Probe, still network waves (REVIEW PENDING (higher-level model))

The owner asked for effects for Active Probes and ECM and a quieter network line, then shaped them over a long mockup session (artifact "Mockup: network, ECM and probe effects on the map"): "Visual effect + border is our language"; "subtle background effects that only brighten when the unit producing them is selected", except that ECM brightens where it cuts a link. He then said "build, merge and publish", and asked for on/off and brightness options ("players can adjust to their own taste").
- Engine: each unit in `units_json` now carries `ecm_r` (`electronics::hostile_field` / `field_radius`: 6, or 3 for a Nova CEWS; 0 = no working ECM) and `probe_r` (`smoke::probe`: Beagle 4, standard 5, Bloodhound 8...; 0 = none).
- `engine/lab/web/play_fx.js` (new; drawn from `drawMap` under the links and units; names `FX`, `fx*`; in the Lab server, the website build and the publish lists): everything is SVG on the page's own projection, so it works in the flat map and the 3D tabletop.
  - ECM: a wall on the field's outer edge (four bands, opacity ~ (1 - height)^1.7, gone at 3 levels; 3D only; shimmers), a ground line with a dark edge, and jamming DASHES inside the field: short thin horizontal dashes that stay horizontal on the SCREEN, 8 fixed patterns looped 5 times a second (no random numbers). Resting strength 22% for the border; the dashes rest at 25% of that.
  - Active Probe (own team only): hex rings spreading slowly (9 s, three at once, started from the clock so a redraw does not restart them), a centre glow that fades to nothing by 95% of the radius, a soft rim along the edge (the glow's fall-off in reverse, a fifth of the centre's strength at rest), a thin border with a dark edge, and a wall like the ECM's.
  - Interference: where hostile ECM cuts a network link (an end inside its radius), the ECM's wall and ground line near the first field hex the link runs into flare, with a glow on the ground.
  - Units being looked at (selected, acting, last tapped) come up to full strength; the rest sit at 22%.
- Network links (`play_map.js drawNetLines`): the radio wave stays (the owner: "didn't even notice the links, which means you did it right") but is STILL, at one third opacity (about 0.83 when an end is the unit looked at), with a dark outer edge so it reads on grey ground; dashed for C3i, dotted for Nova.
- Options (Menu and the Options tab): "Field effects" on/off and "Effect brightness" (cycles 50 / 75 / 100 / 150 / 200%); stored as `fx` and `fxb`. A cycle button rather than a slider, as the tabletop looks are.
- The effects are drawn from the live state only; the REC replay does not carry `ecm_r` / `probe_r`, so they are not drawn there yet.
- Test: `tests/check_web_fx.py` (new, in `run_checks.py`'s website set): two Revenant UBM-2R4 (Guardian ECM + Beagle) and a Griffin; flat and 3D: the engine sends 6 and 4, the fields are drawn, the dashes are horizontal and change, three rings, the wall only in 3D, the waves do not animate, one unit at full strength and the other resting. The look itself (strength on bright and dark maps, cover hiding ground effects, buildings) needs the owner's eyes.
- Not done: the replay (REC) view; ground effects hidden behind tall cover in 3D (the SVG sits above the board, so they are not hidden, but they also do not follow raised terrain); a "bright map" colour switch (the dark edge on every line is used instead).

### 2026-12-09 (P38m) - the network editor, built from the mockup; Auto-configure (REVIEW PENDING (higher-level model))

The owner approved the mockup ("That works"), then asked for an Auto-configure button ("kind of a stub ... Add a warning label that it is kinda dumb"), extra networks made automatically for excess units, and the whole thing built, merged and deployed with the website.
- THE EDITOR replaces the card-and-line drag editor in the Configure team window (`lab_options.js` `drawC3` + `c3e*`): units listed with sprites by what they carry (Masters, Slaves, C3i, Nova, read by `describe.rs` `unit_c3`: kind, Master computers, Nova); C3 = Company slot, three lance slots, three Slave slots each; C3i = six sockets round a hexagon, every link drawn; Nova = three sockets; drag or tap-then-tap; a small x on each placed unit; "Add another network" and Remove for each kind. A Master with spare Master computers leaves a ghost lance leader for each (the owner: "a ghost lance leader for each spare master it has"); another Master replaces a ghost; the ghost lance's Slaves link to the unit itself.
- The layout is `t.c3nets` (kept with the team); `c3eSync` writes the links the engine reads (`u.c3`: parent_ui / net; Nova nets are named N1..). A team restored from a saved run has links only: `c3eFromLinks` rebuilds a layout. A removed unit shifts the layout (`lab_units.js` -> `c3eUnitRemoved`). The page enforces the rules of `c3.rs` `illegal_links` (never Masters and Slaves in one lance, all-Master lances, 12 units, C3i six, Nova three, no mixing) and says why when it refuses; the engine checks again at the battle's start.
- AUTO-CONFIGURE (`c3eAuto`): the Master with the most computers (then the highest BV) is the Company commander; lance commanders in BV order (the commander's spare computers are ghost lances); Slaves, highest first, to the lance with the lowest BV total that has room; more units than one network holds start more networks (C3i and Nova in chunks of six and three, a lone last unit takes one from the one before). Undo button; a loud warning note says it is kinda dumb. Slaves left over (no Master, or every lance full) are reported.
- Lab BV (`lab.js` `c3Increase`) now includes the Nova rule (+5% per Nova on the team, two or more needed, at most +35%, no network needed), as the engine's.
- The configure window is taller (84% of the screen, at most 900 px) so the list and the slots are on screen together; a drag cannot scroll the window, tapping can.
- Test: `tests/check_web_c3.py` (new, in `run_checks.py`'s website set): taps, a drag, refusals, an all-Master lance, the x, the 12 limit, ghosts, C3i and Nova networks, Auto-configure (company choice, BV order, even lances, extra networks, Undo), no page error.
- FLAKY PLAY CHECK, FOUND AND FIXED (2026-12-10): `check_web_play.py` failed on a loaded machine ("weapons can be assigned...": `weapons 0, label Hold fire`; "a wing opens from its tab"). Debug runs (three at once made it fail every time) showed the page DID offer the weapons (LRM 10 and PPC, in range, TN 11), so it was not the firing arc: the tap on a weapon box and on the wing's tab came while the inspector (opened by the long press on a number) was still closing after Escape, and was swallowed. The check now waits until the inspector is closed (and 300 ms) after each Escape; three runs at once all pass. The deploy-arrow wait added the day before stays (it is harmless and the arc fix does make a missed arrow matter). The check's expectations are unchanged.
- Not done: bots setting Nova/C3 networks themselves; Nova checked against Interstellar Operations when it is indexed.

### 2026-12-09 (P38l) - C3 tree rules audited against Core p.198-199; Nova Battle Value (REVIEW PENDING (higher-level model))

The owner: "double check the rules to ensure that every possible legal configuration works (and filter out illegal configurations)"; then "the BV multiplier on units with Nova increases by 5% per Nova on their team to a cap of 35%. Unlike other C3 systems they do not need to be networked".
- AUDIT (Core p.198-199, library text): the tree rules now live in one pure function, `c3.rs` `illegal_links` (the Lab's network editor will ask the same question). Two LEGAL shapes the old check refused: (1) the book's "All-C3 Master Network": a lance's Slaves may all be replaced by Masters, even under a company Master (the old check said "a company network has only two levels"); such a Master is a leaf. (2) a company Master carrying TWO Master computers (the diagrams' "MM"): one runs the company, one its own lance, so it may control Masters and Slaves at once. Refused as before: a fourth unit, Masters mixed with Slaves under a one-computer Master, a link to a Slave, a loop; new: a fourth level, and more than 12 'Mechs in one network (the later units are dropped, in unit order).
- ECM (p.199): a Master controlled by a company Master is degraded when that company Master is in hostile ECM (only those directly connected to it); before only Slaves were.
- NOVA BV: `c3.rs` `nova_bv_increase`: a unit carrying a Nova gets +5% for each Nova unit on its team (itself counted), at most +35%, with no network. Where it also sits in a C3 network the larger bonus applies (assumption, the owner has not said whether they add). A lone Nova earns nothing: two or more are needed (the owner, same day). Where a Nova unit also sits in a C3 network the larger bonus applies (the owner: "Sure").
- A unit with MORE than two Master computers (the owner, 2026-12-09: "a unit with multiple masters when placed in the company slot will send a ghost lance leader for each spare master it has"): each spare computer is one more lance of its own. `illegal_links`: a unit with k computers holds up to 3(k-1) Slaves and 2k+1 Masters (the company's lance Masters, which the ghosts take slots from, plus three leaf Masters per own lance). The engine's links name only the unit, not which of its lances a Slave belongs to, so the editor keeps the exact lances and the engine checks the totals.
- Tests: `tests/c3_rules.rs` (legal and illegal shapes), `tests/c3_nova_bv.rs`; both in `run_checks.py`. The editor itself is still the mockup (artifact "Mockup: Configure team (C3 and C3i networks)"); the Lab's `drawC3` is unchanged.

### 2026-12-09 (P38k) - advanced search: all equipment read, MekBay studied (REVIEW PENDING (higher-level model))

The owner: a C3i search found about 30 units, not about 180; "we should look at MekBay to see how they handle aliases".
- `describe.rs`: a unit's search list now holds everything it carries (from the engine's own reading of the file: weapons AND the equipment written only in the critical slots), each item once however many slots it fills, by the engine's name; heat sinks, ammunition, armor and structure types are left out; a generic name ("ER Medium Laser") resolves to the unit's own tech base's item. C3i: 177 units (178 files name one). List cache number 14.
- MekBay (MegaMek/mekbay, read 2026-12-09): no alias table of its own; MegaMek resolves each mounted item to ONE catalog entry and MekBay indexes its display name (IS and Clan share it; tech base is its own filter). The equipment filter is `multistate` (include / exclude / all-of) and `countable`; Network (`c3`) and weapon type are their own filters. We already do the first by the same route (the engine's alias table comes from MegaMek's lookup names). Left for the owner's call: a Network filter (C3 Master, Boosted Master, Slave, Boosted Slave, C3i, Nova), a weapon-type filter, and an exclude ("none of") mode for equipment.

### 2026-12-09 (P38j) - advanced search: "C3 Slave Unit" spacing, field kept out of autofill (REVIEW PENDING (higher-level model))

The owner's phone screenshot: the equipment suggestion read "C3Slave Unit", and the keyboard's key / card / pin shortcuts showed (Gboard's own autofill strip; the page holds no password or payment field). `lab_units.js` `weaponLabel` puts a space between a digit and a capitalised word ("C3 Slave Unit", "C3i Unit"); the weapon field says `autocomplete="off"`, `autocapitalize="off"`, `spellcheck="false"`, which asks the browser not to offer autofill there (Gboard may still show its shortcuts).
The owner then asked for a drop-down menu like MekBay's, being uncomfortable near saved personal information: the browser's <datalist> is gone from the equipment search; `lab_units.js` `showWeaponDrop`-style code in `drawAdvWeapons` draws the page's own list under the field (names containing what is typed, spaces / hyphens / capitals ignored, tap to choose; `wlistLabels`, `.wdrop` in lab.css). One <datalist> is left: the cause-of-death filter in the results (`lab_results.js`, `cause-list`).

### 2026-12-09 (P38i) - C3 network lines and drag set-up, master highlight, PSR labels, firing arc (REVIEW PENDING (higher-level model))

The owner's list after the C3 master work.
- NETWORK LINES on the play map (MegaMek's way): `c3.rs` `map_links` gives each unit `c3_to` (`play_session.rs` `units_json`); `play_map.js` `drawNetLines` draws a line in the team's colour with a dark edge: solid for Master-Slave, long dashes for C3i, dots for Nova, faint when a link is not working (an end shut down, off the board, stealth). A person sees their own team's networks.
- DRAG SET-UP (MekBay's way): the team configuration window's C3 table is now a card for each C3 unit; drag from one card to another to link them (`lab_options.js` `drawC3`). Slave or lance Master to its Master whichever way it is dragged; C3i units to each other (up to six); click a line to take it away; the page stops a fourth Slave, a loop, and standard C3 with C3i. The engine still re-checks at the battle start.
- A C3 MASTER now lights up in the TAG step: the page knew only names ending in "TAG" (`play_panels.js` `isTagItem`, same rule as `tag.rs` `is_tag_name`).
- PSR LABELS: `battle.rs` `psr_unit` (set by `with_piloting`), and `piloting_rolls.rs` `roll_psrs` puts the unit's name in every PSR line that lacks it. Log text changes: the reference logs were re-recorded with `--update` (61 logs; every difference is a PSR line gaining its unit's name, checked line by line).
- FIRING ARC: a weapon with no firing arc on the target, standing or with any torso twist / arm flip, was offered with a number and could be picked; the log then said it did not fire. `play_session.rs` `weapon_rows` now gives such a row no number and `in_range` false (`no_arc` true); the toast says why. Test: `tests/play_session.rs` checks every pickable row bears on the target's hex.
- Web checks: `check_web_fireui.py` now deploys facing south (its units sat facing away from the enemy: the very case the arc fix refuses) and `check_web_fireorder.py`'s long-press check accepts any weapon name.
- Answered, not changed: MML ammunition. Bots and any unit whose person has not picked take the kind with the most expected damage at that range (`STUB_MUNITION_POLICY` "greedy"; LRM or SRM mode priced per target).

### 2026-12-09 (P38h) - a C3 master works as a TAG (REVIEW PENDING (higher-level model))

The owner: "C3 masters of any variety include the same functionality of a TAG... Add the tag functionality." Core p.199: a C3 Master (not Slaves) duplicates TAG; p.200: TAG rules; p.199: C3i has no TAG capability; TO:AUE: the Emergency Master cannot act as a TAG.
- `tag.rs` `is_tag_name`: a plain or Boosted master (any spelling, "with TAG" included) counts as a TAG, with the 5 / 9 / 15 range brackets the equipment table already gives it. So a master takes part in the TAG step like a TAG: it can designate an enemy or a bare hex, a hit spots for indirect fire and designates for homing. It is also no longer offered as an ordinary weapon in the fire phase.
- Test `tests/c3_master_tag.rs` (added to `run_checks.py`); keeper K9. The 68 reference battles are unchanged (none carries a master). Not changed: bots designate with a master by the same stubs as for a TAG.

### 2026-12-09 (P38g) - advanced search: linked units searchable, one name per item (REVIEW PENDING (higher-level model))

The owner: a search by equipment found none of his own (Mordel / MekBay) units, and the equipment suggestions listed the same item twice ("C3 master" twice; "C3" is written without a space).
- Cause 1: a linked unit's list row has only name, tons and BV, so any filter on equipment, armor, tech... turned it away. `custom_units.js` now has the engine read each such unit's file (`unit_eval`, cached by the file's update stamp) when a filter needs it, a few at a time, redrawing as it goes ("Reading N linked designs for the search..."). The suggestion list also gains their equipment.
- Cause 2: unit files spell one item several ways. `describe.rs` writes each Weapons line as the engine's own name for the item (`lookup_equipment`, with "(Master)" read as "[Master]"); the unit list cache number went to 10. Labels keep "C3" together (`weaponLabel`); the match ignores capitals, spaces and hyphens (`nameKey`), so "C 3" and "c3" both find it; the list shows each name once (`wlistHtml`).
- The owner's ruling: a C3 master of any variety can TAG; there are only two kinds, C3 Master and Boosted C3 Master. `describe.rs` `c3_master_name` folds every master spelling into those two for the search list (list number 11). NOT BUILT: the master spotting / TAGging in play (backlog).

### 2026-12-09 (P38c, slice 3) - Nova CEWS: network, ECM, probe, heat (REVIEW PENDING (higher-level model))
Built from the owner's pasted rule text (Interstellar Operations; not in the library, so no page cited) and checked against MegaMek's source (net of at most 3
nodes, a change applies from the next round, Nova ECM only hits Nova networks, probe range 5, which the owner corrected to 3).
- ENGINE. `equipment_systems.rs`: `is_nova`, `nova_in_use` (the first Nova that is neither destroyed nor switched off; none while shut down), `nova_heat`
  (+2 while one works, inside `stealth_heat`, so every heat line already counts it), `nova_connect` / `nova_reset` / `apply_wanted_nova` (the person's
  wish `UnitChoices.nova_net`: applied at once before the unit's first move, otherwise in the End Phase, so a link works from the next turn). Nova is an
  activated item (off = no ECM, probe, network, heat). `electronics::is_ecm` counts it; `smoke::PROBE_RANGES` gives it 3 (the owner, same day: Nova ECM and probe reach only 3 hexes, `NOVA_RANGE`, `electronics::field_radius`). `c3.rs`: `Kind::Nova`
  (C3i rules; at most 3 units a network, not cut off by Null Signature / Chameleon, degraded only by a hostile working Nova within 3 hexes).
- PAGE. Weapons tab: "Nova network" block, two drop-downs of the team's Nova units + Connect + Reset network (`tabNova`, `nova-link` / `nova-reset`,
  `novaSwitch`); the switch handler takes `nova_link` / `nova_reset`; `equipment_json` has `nova`.
- A Nova unit now jams, probes and heats for the BOTS too (the rule was missing before), so battles with a Nova carrier can change. The 68 reference battles still PASS (none carries a Nova).
- TEST: `activated_gear.rs` `nova_cews_networks_follow_the_persons_links`.
- NOT BUILT: Nova on fighters / small craft; the bots do not set Nova networks (their units start unlinked unless the setup names `"c3": {"net": ...}`).

### 2026-12-09 (P38c, slice 2) - the rest of the activated list, Blue Shield and AMS in it (REVIEW PENDING (higher-level model))
The owner's calls: build the whole list; C3 needs networks, not an off switch; the heavy flamer is not activated (the first list wrongly had it: my
search printed a stale heading, Core p.184 "Gauss rifles" carries the Activated line); weapons that can be off "make it so" (an extra mode button);
AMS is a plain on / off switch engaging the most damaging attacks first (already how `ams.rs` orders it; the owner's call, not the book). Built: items are
switched by id (`systems_off` key "item:<id>", `equipment_systems::activated_item`): Gauss rifles, improved heavy laser, machine gun array (a
deactivated weapon is skipped by `get_weapons`, so it cannot fire, is not engaged or listed; a hit on it causes no component explosion), and the gear:
ECM suites / Angel ECM (`electronics::live_ecm`, via `electronics::dead`, which now counts a switched-off item as dead: Artemis and Apollo links, C3),
active probes (`smoke::probe`), the Watchdog, Apollo, Artemis IV / V. The page: a Weapons tab row of an activated weapon has an Active / Off button,
and the list at the bottom of the tab now holds everything switchable plus Blue Shield and each AMS (moved out of the Equipment list). The wish
applies at once before the unit's first move, else in the End Phase. The ECM wish key of slice 1 ("ecm") is now the ECM item's own id. Tests:
`tests/activated_gear.rs` (ECM, Gauss). Bots never get a wish: nothing changes for them.

### 2026-12-09 (P38c, slice 1) - activated gear a person can switch: stealth family and ECM (REVIEW PENDING (higher-level model))
The owner: the "Activated" gear of Core p.180 shows at the bottom of the Weapons tab so the player controls it; "during deployment, changes to that list
are applied from the beginning of the game; afterwards their state changes according to the timing of their rules" (p.180: reversed in the End Phase).
Built: `equipment_systems::ACTIVATED` (stealth armour, Null-signature, Void-signature, Chameleon LPS, ECM suite), a person's WISH per kind
(`UnitChoices.activated`, set by the new "activated" equipment switch), applied AT ONCE while the unit has not yet moved in turn 1 and otherwise in the
End Phase (`end_turn` -> `apply_wanted_activated`); the engine sends the list (`equipment.activated`: kind, name, page, on, want) and the tab draws it, saying
"will switch ... in the End Phase" while a wish waits. `ecm_live` now honours an ECM switched off (`systems_off`, the same list the bots' stealth switching
uses, so stealth was already honoured). Bots get no wish: their battles are unchanged. The rest of the p.180 list (probes, C3 / C3i, Artemis, Apollo,
Watchdog, Gauss, improved heavy laser, machine gun array, heavy flamer) is shown greyed: each needs its "off" effect built (Backlog P38c). Test:
`tests/activated_gear.rs`. The earlier mockup-only On / Off buttons (`p38gear`) are gone.

### 2026-12-09 (P38d) - play_tabs.js folded into the page files (REVIEW PENDING (higher-level model))
Code-only tidy-up, nothing the owner should see. `play_tabs.js` is gone: the tab pages, wings and inspector are in `play_panels.js` (where the
functions they replaced stood), the heat-hazard tables and `hazardList` in `play_questions.js`, `warnText` in `play_controls.js` (the old
`warnTextBase` / `hazardListBase` are now `planWarning` / `routeHazards`, and the composites call them). The 53 `p38` / `P38` names are
`tab...` / `TAB_...`; the CSS classes, the `data-act` names and the stored preferences keep their p38 names so nothing stored is lost. Dead code
deleted: the old tab lists (`TABS`, `INSP_TABS`, `INSP_OF`, `UI.wtab`), `inspHtml`, the old Unit / Target / Move / Weapons / Heat pages of
`pageHtml`, and what only they used (`critsHtml`, `weaponModesHtml`, `weaponsTab`, `armorTab`, `ammoText`, `isDistant`); the `wtab`, `whead`,
`itab`, `ictx` cases of `act`, which `tabAct` already handled first (`whead`, a flick on a wing's header, cycled that dead list: it no longer
does anything). Dropped from `lab/src/main.rs` PAGES, `play.html`, `build_web_lab.py`, `publish_web_lab.py`, `make_tabs_mockup.py`.
Found on the way (two buttons that had NO home since the tabs went live earlier today; the old Move / Heat pages were their only place): BACK UP
(the owner, 2026-11-27) is back on the Hex tab's "In this hex you can also" while a unit is moving, and the HEAT LIMIT FOR FIRE! plus / minus is back
under the Status tab's heat bar (your own units). `check_web_hexfire.py` now looks for Back up on the Hex tab (`tabPage`) instead of the deleted
Move page; the assertion is the same. The owner: look at where they sit. WIRING regenerated. Backlog P38d removed.

### 2026-12-09 (P38b) - the Status tab's physical attacks at any time (REVIEW PENDING (higher-level model))
The owner: "own-side numbers only". New LOOK query `phys_look` (`play_session.rs` `common_tools`, exempted from the saved record where `history` and
`los_from` are): the engine's own `physical::options_at` against a made-up standing 'Mech, same level, in the hex ahead, plus `base_tn` with no
target part. So actuator damage, the unit's piloting / movement / heat modifiers and the real damage show in any phase; the target's movement,
terrain and arcs are added only in the Physical Attack Phase (the tab says so). A push needs a real target and is not listed. `play_tabs.js`
asks again when the unit's hex, facing, crits, heat or the phase change; enemy units keep the page's book base numbers. Backlog P38b removed.

### 2026-12-09 (P38a) - the engine says which weapons are destroyed (REVIEW PENDING (higher-level model))
The play page used to guess a weapon was gone (its location destroyed, or a hit slot with the weapon's name), so two of one weapon in one
location could not be told apart. `units_json` (`play_session.rs`) now sends `destroyed` on each weapon row: true when a hit slot carries THIS
item's id (`equipment_systems::destroyed_ids`) or every location it sits in is destroyed (`Location.destroyed`); and `jammed` (`Item.jammed`).
`play_tabs.js` `p38wDead` reads the field (a fire-phase declaration row, which has none, is looked up in the unit's own weapon list by item id).
No engine behaviour changed, only what is sent. Backlog P38a removed.

### 2026-12-09 (the P38 tabs live) - the tabs mockup becomes the play page's code (REVIEW PENDING (higher-level model))
The owner: "Ok, convert into live code and publish." The mockup's `p38.js` / `p38.css` (reference_art, reviewed through v6) are now
`engine/lab/web/play_tabs.js` (loaded last) and a block of `play.html`'s styles. The wings and the inspector share five tabs (Hex, Status,
Weapons, Armor, Crits); Weapons ends with the equipment switches, and the Flush flag opens it there. The engine now sends each unit's armor and
structure kind as the unit file names them (`units_json`: `armor_kind`, `structure_kind`), replacing the mockup's two hard-coded units. The mockup
builder copies the live file (the p38 files are deleted). Open: BACKLOG "P38 LEFTOVERS".

### 2026-12-09 (flush in the firing phase; wings and action bar; last updated to the minute) - the owner's review of the pinned bars (REVIEW PENDING (higher-level model))
The owner: "Coolant pods and RHS, we'll move that choice to the firing phase, which is the point of that flush flag. I'd only bring up a choice window
at the end of the physical phase if they did not already flush, and external heat or heat from engine damage newly received this turn during the
firing or physical phase was applied pushing them above their heat tolerance setting." Rules: both are engaged in the Heat Phase (Core pp.102-103,
208); only the moment the person chooses moved.
- ENGINE (person-controlled units only; bots unchanged): a person's coolant pods never flush on their own (the old "Automatic" mode is gone for them);
  the flush (a pod, or radical heat sinks) is for this turn only and is cleared after the Heat Phase (`heat.rs` `resolve_heat_phase`). The pod to
  flush can be chosen by id (`UnitChoices.coolant_pod`; `equip::use_coolant_pod` takes it if still unused). The End Phase question (`play_session.rs`
  `end_phase`) is asked for cooling only when no flush was chosen, heat the person could not foresee arrived (outside heat, or engine hits taken
  since the Weapon Attack Phase began: `UnitChoices.fire_engine_hits`, set in `attack_resolution.rs`) and the expected end heat
  (`heat::expected_end_heat`, now counting engine, outside, stealth and capacitor heat) is above the person's heat tolerance (`tolerance` switch,
  the page's heat limit, default 4); jams and a held shutdown still ask as before. `equipment_json` lists the pods with their locations.
- PAGE: the Flush flag opens the active unit's inspector at the equipment section; coolant pods are ONE line with a dropdown (Hold / Flush LT this
  turn ...), radical heat sinks show the roll they need when switched on ("needs 6+ on 2D6 or the system is destroyed"); the flag lights when the
  turn would end above the tolerance. The heat limit is sent to the engine when changed.
- WINGS / ACTION BAR: upright, the wings sit between the Selected and Active bars, and opening a wing closes the report (and the report closes the
  wings), so the two can no longer cover each other (the owner's deadlock). The action bar is pinned to the main map area between the side columns
  (closing a wing no longer moves the buttons); the heat widget no longer stretches (`play.html`).
- P30: "Last updated" in the Lab's title shows the build time to the minute in the reader's local time (`tools/build_web_lab.py` stores UTC +
  short commit; `lab_start.js` `lastUpdated`).
- BACKLOG: P21 (d), P18 and P3a ("we're doing this organically") removed at the owner's word; the homing bug reworded (the bug is the game going BACK to
  the unit that had committed); turn arrows removed (they work as intended); the "split" page error removed (it came from my screenshot script).
- `tests/check_play.py`: the kitchen game chooses the flush in the firing phase and checks a pod is spent; voluntary shutdown is set by switch there.
- The owner's second look (same day): unexpected heat counts from the firing phase only ("Heat from the movement phase is already recorded and
  mentioned in the heat widget": `UnitChoices.fire_outside_heat`); the inspector's header is one line (page, hex, unit, why) instead of repeating the
  Selected bar; on a wide screen the turn / phase counter is the right column's top line (a counterweight to the Menu bar; the map's copy is hidden);
  the unit card is pinned to the main map area (it lay over the unit list with the right wing closed); turning wide -> upright clears the panels'
  wide heights (the Active line sat over the Menu line) and closes the wings. Mockup v4 published (same artifact). Checks now wait for the branch's
  merge (CLAUDE.md, the owner's word).
- Third look (same day): NO TITLE BARS (the owner: "remove the inspectors title line entirely ... the inspector comes out of the last line"; the
  report's title "in the active unit bar"): the inspector's header is hidden (its foot grip is the drag handle) and the Last bar's Inspect button
  is its Close; the report's header is hidden and the Active bar carries its title (`syncRepBtn`, `S.repTitle`). The report is the inspector's size
  (half the map area; the short-screen 2/3 is gone). The action bar is scaled DOWN to fit its box between the side columns (`place` in
  `layoutPanels`; it spilled into the wing columns on a phone held sideways). Mockup v5: "Phone sideways" 915 x 370.
- Fourth look: GRIPS on the inspector (its foot) and the report (its head), bars like the wings': a tap toggles half / full height of the area
  between the bars, a flick grows / shrinks (`ihead` tap, new `rgrip` act, `#report[data-full]` in `fitReport`). Mockup v6: the Armor drawing
  fits the inspector's height (never under 150 px) with the armor / structure kinds stacked beside the head; crits three columns in the inspector,
  two in the wings; both phone views the same phone (412 x 860 upright) at one scale.

### 2026-12-09 (pinned unit bars, tabs mockup v3) - the unit bars fixed to the map area; the tabs after the owner's review (REVIEW PENDING (higher-level model))
The owner: "permanently lock the Active unit and the selected unit bars into the top and bottom of the map area ... the inspect and the report buttons
are always in roughly the same spot"; the camera widget "overlaps the menu button" on a phone held sideways; phone upright "not showing the menu bar".
- LIVE PAGE: on a wide screen the Last (Selected) and Active lines leave the side panels for `#selbar` / `#actbar`, pinned to the top and bottom of
  the map area between the side columns (upright they already were the top panel's last line and the bottom panel's first). The map insets count
  them; the action bar sits on the Active bar. The inspector hangs from the Selected bar (half the map area, full = down to the Active bar), so the
  Menu bar is never covered; the report rises from the Active bar between the side columns (`tt_layer.js` `fitReport`). The camera widget is placed
  at the main map area's upper left, right of the left column whether its wing is open or not (cause of the overlap: a closed wing gave its column
  to the clear area, and the widget followed it onto the Menu bar).
- MOCKUP v3 (`reference_art/battlerom_ui/tabs_mockup/`): five tabs (Actions folded into the Hex tab's "In this hex you can also"; to-hit math its
  own inspector view), Weapons as name + location / ammo choice / modes (audit in BACKLOG P38 v3), armour rows centred with front / rear fill
  order and per-hit chunk outlines read from the log, every crit slot listed in two or three columns, Status with armor bars, crits taken and the
  heat hazard (shutdown, ammunition, inferno p.192, life support; also on the Commit warning and the move's hazard list; only the highest heat
  step of each effect applies, Core p.104). Signed: Claude.

### 2026-12-09 (website build) - the live site's unit list was stale; the build and the publish can no longer ship one (REVIEW PENDING (higher-level model))
The owner: the phone shows no Unit / Model split; suspected a branch reverting to an older build (also the TAG / hex regression).
- FOUND (the public `gh-pages` commit, "from main dbb95b8b", 2026-12-07 15:07): its `combatlab.wasm` is byte-identical to a fresh build of
  dbb95b8 (#402), and its pages match dbb95b8's; only `catalog.json` was stale (0 of 3,905 units with chassis / model). Nothing on `main` was
  reverted (PRs #400-#424 checked file by file). So the TAG / hex behaviour on the site IS #402's code: a bug to reproduce, not an old build.
- CAUSE: `build_web_lab.py` read the lists from a desktop Lab on fixed port 8797; with an older Lab still running there, the new one panics
  on the taken port (its error went nowhere) and the old one answered.
- FIX: the build reads the lists from the address its own new server prints (refuses if it prints none); always rebuilds the desktop Lab,
  `--skip-wasm` too; refuses a list with chassis / model for under 95% of units. `publish_web_lab.py --push` refuses unless the checkout is
  `origin/main` exactly and clean, and refuses `--skip-build`. Unit search reads chassis + model ("as7" finds the Atlases). Signed: Claude.

### 2026-12-08 (tabs mockup v2) - the P38 tabs on the REAL play page, played from a recorded game (REVIEW PENDING (higher-level model))
The owner: v1 was "only loosely based on the code"; "try again, this time using the actual engine code as a baseline". The live site is untouched.
- HOW: `tools/make_tabs_mockup.py` copies `engine/lab/web`'s play page unchanged and adds `mock_engine.js` (answers `play_poll` / `play_answer` /
  `play_query` from a recording; `#step-N` plays it up to answer N) and `p38.js` / `p38.css`, which replace `drawWings`, `drawInsp`, `openInsp` and
  wrap `act`. Porting = moving p38.js into `play_panels.js` / `play_controls.js`.
- A RECORDING OF A PLAY-PAGE GAME did not exist (saved games are set-up + seed + orders and need the engine). `tools/record_play_game.py` (+ `.js`)
  makes one: Combat Lab server, Rakshasa MDG-1A (page) vs Shadow Hawk SHD-2H (Gladiator), seed 23, driven to turn 4 (44 calls).
- THE TABS: Hex / Status / Weapons / Armor / Crits / Actions everywhere; wing subject Mine / Selected, kept per phase and side in a stored pref;
  inspector tab picked from context with the reason in its header; Status stacked (facts, flags with "Carrying", heat bar with the Core p.103
  steps, weapons, armour, crits); Weapons = today's mode table with a TN column and shorter ammo-bin buttons, then equipment; armour as
  the owner asked (our boxes, one pip per point, MekBay pip shapes, kind in the header); crits in three columns, short names, no trailing empties.
- MOCKUP-ONLY: armour / structure kind is hard-coded for the two units (lilac dashed outline = not sent by the engine yet); the page's debug lines
  are off. Live-page issues seen on the way are in BACKLOG Section 1. Signed: Claude.

### 2026-12-08 (keepers) - features the owner asked for are pinned so they cannot quietly disappear (REVIEW PENDING (higher-level model))
The owner: "My problem for the moment is features that seem to disappear. For example there was a point where I could target the ground with TAG. Then we updated the code for artillery and suddenly an older discontinued method that did not let me target the ground was reinstated. ... Do you have a method to avoid mutation like that?"; to the method proposed: "Please do."
- WHY IT HAPPENED (read from the record): the 2026-12-06 TAG change was page-only and its test checked the tap, not that a TAG really lands on an empty hex; on 2026-12-07 the engine refused every bare hex (the TAG step was skipped) and the old Mech / Hex toggle was still there. Nothing failed, because no test held the thing the owner cared about, and a decision kept only in this record does not stop the next session.
- THE METHOD: `INTEGRATION__KEEPERS.md` (new) lists KEEPERS (the owner's words + a test that plays the promise, its code fingerprinted) and TOMBSTONES (methods he replaced: their names or files must not come back). `tests/check_keepers.py` (new, ~1 s) checks that every keeper's test exists, is run by `run_checks.py`, and is unchanged since its stamp; that no keeper on main has vanished from the list; that no tombstone has come back. Re-stamping a changed keeper needs `--owner "<date>: <his words>"`, written into its history. `run_checks.py` runs the guard on every change, docs-only included.
- KEEPERS K1-K8 (TAG at an empty hex; artillery does not target units; the 18+ hex distant shot; homing found on arrival; the homing question; homing blind fire; firing at a hex inside the fire phase; spotting as an action). New end-to-end tests in `engine/core/tests/keepers.rs` (K1 plays the person's TAG question through `HumanBots` with no enemy on the board; K2 `kind_options`; K3 fires a distant shot and lands it next turn), added to `CARGO_TEST_ARGS`; the page halves are marked sections of `check_web_hexfire.py`. Proved: with the pre-fix TAG gate put back in `human_bots.rs`, K1 fails; a loosened assert, an un-sanctioned re-stamp and a revived `data-act="tagaim"` each fail the guard.
- TOMBSTONES T1-T3: the TAG Mech / Hex toggle, the separate "fire at a hex?" question (`hex_fire.rs`), the spotting question and chooser; comments at `play_panels.js`, `hex_attack.rs`, `tag.rs`.
- Two adopted tests no longer skip themselves quietly (`homing_hex.rs` blind-fire, `hex_attack.rs` spotting action): a missing setup now fails. Engine behaviour unchanged (tests and comments only).
- Rules: CLAUDE.md working rule, PROJECT_MAP Section 7 (standing prompt), BACKLOG Section 8 (a confirmed play-test item gets a keeper). Signed: Claude.

### 2026-12-07 (P25) - "LAST UPDATED" beside ALPHA in the title bar (REVIEW PENDING (higher-level model))
The owner: add a "Last updated" tag next to the alpha status. `tools/build_web_lab.py` writes `web_lab/build.json` (the date of HEAD's commit and its short name); `lab_start.js` reads it and the title bar says "ALPHA . LAST UPDATED 2026-12-07" (hover: the build). The desktop Lab has no `build.json` and shows ALPHA only. Test: `check_web_ui.py`.

### 2026-12-07 (TAG at a bare hex) - the TAG step offers empty hexes when the team's weapons can use them (REVIEW PENDING (higher-level model))
The owner: the TAG step was skipped when no enemy was in line of sight, but a homing round (or any indirect shot) wants a hex.
- WHEN A BARE HEX IS WORTH A TAG (`tag.rs` `hex_use`; the owner's list): artillery of any type, artillery cannons, or Thunder ammunition on the team -> any hex; LRM 15 or 20 (any flavor) on the team -> a hex with a minefield (mine clearing, Battlefield Support rules: a Type M attack worth 15+ declared at the hex). `hex_targets` lists the empty hexes in line of sight, forward arc and TAG range, with the number.
- A hit makes a `HexSpot` with `tag: true` (spots the hex for indirect fire, p.70, with no Spotter Attacking +1; kept through the turn's spot declarations) and homing rounds find it (`HomingCand.hex`, 5 area-effect to everything in it, p.190). Bots are unchanged (`gladiator_bots.rs` answers None when there is nothing to TAG); the Lab's TAG question carries `hexes`, a person's answer `{hex}`.
- The page: a tap on a listed hex picks it (tap again to put it away), a line and number badge, Commit says "TAG! hex ...". The Mech / Hex toggle button is GONE: the TAG step follows the shooting phase's tap cycle (first tap the unit, next its hex).
- The TAG combat report opens when the TAG step is over, not after each TAG roll (`play_report.js` `releaseLog`).
- Tests: `homing_hex.rs` (a TAG-designated bare hex), `check_web_hexfire.py` (pick, put away, held report).
- FIX THE SAME DAY (the owner's second save: the TAG step was still skipped): `hex_targets` asked `weapon_tn` for the TAG's number, which refuses a weapon the hex step marks unavailable (TAG is left out of it), so every hex was dropped. `tag.rs` now lifts that mark for the TAG; `homing_hex.rs` has the test that would have caught it.
- Not done: TAG at a hex with buildings/terrain specifics beyond line of sight; bots do not TAG hexes.

### 2026-12-07 (play test round) - homing question vs the report, Next target in the TAG step, Back up, the unit picker (REVIEW PENDING (higher-level model))
The owner's saved game (Thunder vs Logajam, turn 2) and play tests.
- THE REPORT POPPED OVER THE HOMING QUESTION: `play_report.js` `GROUP` had no entry for the new question kind, so `releaseLog` treated it as a movement question and released the held ranged-phase lines (opening the combat report). `homing: 1` joins the fire questions. The "repeat attack phase" in the save was the ordinary further-target question after a hex attack (the Viking's second target); its re-asked declaration was the engine refusing the Arrow IV a second time (already fired).
- NEXT TARGET in the TAG step (`tagnext`): the next TAG target, nearest first, camera to it.
- BACK UP: the Move tab offered it only once the engine had asked the `movement` question; during `move_order` (looking units over, the usual flow) it was missing. Now shown whenever a unit is being planned. A tap on a hex the route finder lights because the unit can BACK into it (Back up off) used to do nothing (the forward way query had no route); `pickDest` now switches Back up on and plans the backing move (`check_web_hexfire.py`).
- UNIT PICKER (the owner's play test): Arrow IV spelled once and no weapon twice in the advanced search; the advanced search also applies to the account list (linked units were sitting on top of the filtered list; a filter on a field a linked unit has no data for turns it away); Unit and Model are two columns capped at 15 and 20 characters (95th percentile of the library, rounded up to 5; the account list keeps one name column at 30); the table no longer stretches; the account list gets the preview eye, double-click / double-tap to add, long press for the sheet; icon and eye columns stay in view when the list scrolls sideways.
- Not tested: a person playing the homing question through a live game, online.

### 2026-12-06 (homing question) - the player assigns each homing round to a TAG-designated target; homing at a hex nobody sees (REVIEW PENDING (higher-level model))
The owner: "the question format is an appropriate way to give players agency" (his answers: asked on the turn the round ARRIVES, even if its firer holds fire; every designated target is listed, hexes included; one target is assigned without asking; no target: a line in the combat report; bots keep the nearest; online the launcher's owner is asked). Item 7: homing rounds may be fired at a hex the firer cannot see, with no spotter, as a default-ON option.
- THE QUESTION (`kind: "homing"`, `Screen::homing_target`; page `HANDLERS.homing`, in the question box where the hazard pop-up stands): one per round, after the firing unit has committed its fire plan, "round n of m" and how many are left; a button per target (a designated hex shows as the hex, with its distance from the hex the round was sent to). A close round (7-17 hexes) is asked inside the plan's commit; a DISTANT round (18+) arrives in the next turn's Ranged Attack Phase, right after its firer's own slot (`artillery::resolve_homing`, called from `run_ranged_phase`; a firer that holds fire is still asked; a firer with no slot is swept at the phase's end with the nearest). The TAG designations counted are the arrival turn's.
- `homing_payload` now takes the list from `homing_candidates` (every designated target within 8 hexes of the hex, nearest first) and a `pick`; none: "it fails" line; one: assigned silently; several: `pick`. The bots' answer is index 0 (the nearest) through `RangedBot` / `BotSet` / `Controller::homing_target` (defaults 0; `bridge.rs` needs nothing: it keeps the default). The distant homing round is no longer rolled in `resolve_pending`; the other distant rounds are unchanged.
- OPTION `HOMING_BLIND_FIRE` (default true; Options tab, Rules): an Arrow IV carrying homing ammunition may be fired at a hex with no line of sight and no spotter (p.190); a standard round at such a hex still needs the spotter (refused with a reason). The person must pick the homing round in the weapon's ammunition choice (the default is standard). The owner suspects errata: switch it off to get the old reading.
- Tests: `homing_hex.rs` (pick chooses; one target no question; blind-fire allowed for homing, refused for standard), `check_web_hexfire.py` (the question's buttons and its answer). Not tested: a person's full play-through of the question in a live game, online.

### 2026-12-06 (homing) - homing Arrow IV rounds fired at a hex, the payload worked out on arrival (REVIEW PENDING (higher-level model))
The owner: "lets get homing ammo working correctly" (Core p.190); the payload idea is his: the 8-hex search for a TAG-designated target happens only when the round ARRIVES, no target: it fails and nothing happens; a hex itself can be TAG-designated (the 20 hurts nothing, the 5 still hits what is in the hex). Files: `engine/core/src/artillery.rs` (`homing_payload`, `HOMING_SEARCH`, the pending shot's arrival), `hex_attack.rs`, `fire_modes.rs`, `engine/lab/web/play_panels.js`, `tests/homing_hex.rs` (new), `tests/check_web_hexfire.py`, `tests/run_checks.py` (now also runs `hex_attack` and `homing_hex`).
- Homing is a ROUND for a hex, listed beside standard / smoke / inferno (default stays standard); its number is the flat 4+. It goes the distance like any round (7-17 hexes now; 18+ lands next turn, `PendingStrike.munition = "homing"`).
- ON ARRIVAL (`homing_payload`): the nearest enemy a friendly TAG designated this turn within 8 hexes of the hex (no line of sight needed); none: the round fails, no scatter. A designated 'Mech: 2D6, 4+ is 20 direct-fire damage to it (its facing against the firer) and 5 area damage to the rest of its hex; 3 or less, 5 area damage to everything in its hex. A designated HEX: 5 area damage to everything in it. A distant round needs the TAG on the ARRIVAL turn.
- UNITS: for a PERSON an Arrow IV, whatever it carries, has no shot at a unit any more (its box is greyed on a unit target; `play_session.rs`). The BOTS keep the old shortcut (homing straight at the designated 'Mech, same 4+ / 20) so the three `ev_tag_homing_*` reference battles and the HOMING_HIT event coverage stay as they were (the first full run after the change showed them differing; they are unchanged with the shortcut kept for bots). Moving the bots to hex homing is a later job.
- NOT TESTED beyond the payload and the page's list: a distant homing shot's arrival over a turn; a bot's use of homing (see the check results below).

### 2026-12-06 (Arrow IV and TAG round) - TAG-spotted hex, tap cycle to the hex, homing number, the TAG step as a weapons phase (REVIEW PENDING (higher-level model))
The owner (play test): A) a second tap on a hex with an enemy 'Mech in it did not reach the hex; B) no Arrow IV grid when the hex was targeted by hand (hex designated by TAG, a 'Mech in it); C) clicking the unspotted 'Mech showed the Arrow IV as able to fire, with the 'Mech's movement in the number; D) homing ammo not listed; E) the ammunition choice gone on the launcher's next turn; and the TAG step as a separate weapons phase. Files: `engine/core/src/spotting.rs`, `play_session.rs`, `engine/lab/web/play_map.js`, `play_questions.js`, `play_panels.js`, `play_controls.js`, `tests/hex_attack.rs`, `tests/check_web_view.py`, `tests/check_web_play.py`.
- A: the tap cycle in a hex with enemies is now unit(s), then THE HEX, then back to the first unit (`hexTap`).
- B (cause): a TAG hit spots the UNIT (p.70), not the hex, and an Arrow IV at a hex with no line of sight needs a spotter of the HEX, so the hex was refused ("no friendly unit spots it"; the weapons grid never opened). `best_hex_spotter` now also takes a friendly spot (TAG or a spotting action) on a unit standing in the hex; a TAG spot adds no spotter-attacking modifier. Test: `a_hex_holding_a_unit_a_friend_spotted_is_spotted_too`.
- C: the Arrow IV row at the 'Mech was the HOMING round (the unit was TAG-designated and the launcher carries homing ammunition; the engine allows that, a standard round is refused at units). Homing is rolled on a flat 4+ with no target movement (the resolution did that already); the row's number now says so (it showed the ordinary number).
- D / E: NOT CHANGED, see the backlog (homing at a HEX as the book has it is not built; E was not reproduced: with this loadout a hex row lists all four bins).
- TAG STEP: the grid (TAG is the one live box showing the picked target's number, every other weapon greyed; a click picks the nearest target or puts the pick away), taps on the map as in the fire phase (first tap picks the 'Mech, the second aims at its hex when the engine gives that a number), a line with the range and the number; Skip TAG as before. Page only; the engine's question is unchanged. Test: `check_web_play.py`.
- The combat report's missing right bound and unreachable Close in landscape: left alone (the owner will ask again once he knows how he wants it).

### 2026-12-06 (Arrow IV round) - distant shots with any round, Arrow IV range bands, target numbers above 12, seen-unit hexes lit, longer dashes (REVIEW PENDING (higher-level model))
The owner (screenshot): an Arrow IV at hex 1304, 23 hexes away, no line of sight but spotted, was refused with "out of range or arc"; no range bands for the Arrow IV; light every hex holding a seen target; bigger dashes on the shot line; show target numbers above 12. Files: `engine/core/src/hex_attack.rs`, `artillery.rs`, `bridge.rs`, `play_session.rs`, `engine/lab/web/play_questions.js`, `play_controls.js`, `play_panels.js`, `tests/check_web_hexfire.py`.
- CAUSE of the refusal: the launcher's 18+ hex "distant" shot (p.182) was built for the STANDARD round only. The unit had SMOKE loaded, which the engine held to the close shot (7-17 hexes). The owner: "The artillery does not care what ammo is loaded, only that the round goes down range." Now any round of an Arrow IV goes the distance. The pending shot carries its round (`PendingStrike.munition`, saved as a tenth element in `bridge.rs`, older saves read as standard); on landing, smoke / inferno come down as their hex effect (`hex_munitions::land`), a standard round as area-effect damage.
- The refusal's toast now gives the engine's own reason (the row's `why`) instead of always "out of range or arc".
- RANGE BANDS: an Arrow IV has no weapon range table, so its row had no bands and no rings. It now carries minimum 6, close shot to 17, and the distant shot beyond (no limit), so the rings and the arc lines (which end at the weapons' reach) work for it.
- LOS SHADE: a hex holding a unit that can be seen (a 'Mech's height shows over a rise) is lit even when the hex itself is not in sight.
- SHOT LINE: dashes 10 6 px (was 5 4), one constant `SHOT_DASH` in `play_questions.js`. I read "8 to 10 per hex" as pixels; it is the one place to tune.
- TARGET NUMBERS: a number above 12 is shown as the number (it was "x"); the engine no longer clamps the row's number at 16 for display (the base number it starts from is still clamped at 16 inside the engine).
- NOT TESTED: the distant smoke / inferno landing itself (no unit with an Arrow IV in the cargo tests' mirror scenario); the Arrow IV bands are tested on the page (`check_web_hexfire.py`).

### 2026-12-06 (LOS shade, arc lines) - the shade follows the hex-target rule; the arc lines end at the weapons' reach (REVIEW PENDING (higher-level model))
The owner (screenshot): a hex behind a higher hex was not darkened, though a shot at that hex was refused ("no line of sight to hex 1305 and no friendly unit spots it"); and the firing-arc lines could stop at the weapons' longest range. Files: `engine/core/src/play_session.rs` (`los_from`), `engine/lab/web/play_questions.js` (`drawArcLines`), `tests/check_web_view.py`.
- CAUSE of the gap: `los_from` asked "is a STANDING 'Mech in that hex in sight?", so a hex just behind a rise counted as seen when a 'Mech's height would show over it. A shot at a hex uses the hex's own level (Core p.58, `los::trace_los_to_hex`), which refused it. The shade now uses that same trace, so shade and shot agree. A unit standing in a dark hex can still be seen over a rise (spotting is by height), so a placard may sit in a dark hex.
- ARC LINES: an edge of the front|side and side|rear borders is drawn only while some weapon that can bear on a hex either side of it (any twist or arm flip) has a long range that reaches it. With no weapon list the lines run on as before (30 hexes).
- TEST: `check_web_view.py` cuts every range to 1 hex and checks the arc lines get much shorter (694 -> 44 characters of path). No test for the shade's elevation case (needs a board with a rise: not built).

### 2026-12-06 (range rings) - the minimum ring takes in the hex at the minimum; a dark underlay for the rings (REVIEW PENDING (higher-level model))
The owner: the brackets looked like inner edges: the last hex of the minimum range was left out, and no line showed long range's outer limit. Files: `engine/lab/web/play_questions.js` (`drawRings`), `tests/check_web_view.py`.
- MINIMUM RING: it went round distance `min - 1`. The book's penalty is `min - distance + 1` for every distance up to AND including the minimum (`weapon_selection.rs` `min_range_penalty`), so the hex at the minimum is penalised too; the ring now goes round distance `min`.
- LONG RING: the code already drew it at the outer edge of the hex at long range, but in MegaMek's darkest green (60,150,60) it was hard to see on green ground. Every ring now has a black, half see-through underlay; the colours are unchanged. (Without a screenshot of his board this is my reading of "no line": if a line is still missing, send a picture and the debug box.)
- TEST: `check_web_view.py` checks that every bracket of the weapon in focus has its ring on an underlay. Passed (rebuilt page).

### 2026-12-06 (tooling) - crossed-wires check and the wiring index (REVIEW PENDING (higher-level model))
The owner: "Aren't we supposed to have a list of every function, what it reads, what it produces, and what it's wired into? ... Go ahead and build your tools."
`INTEGRATION__CALL_GRAPH.md` is a module-level import graph of the retired Python engine (2026-10-18); nothing covered the website's scripts, which share ONE
global scope, or the wiring by name string. Two failures of 2026-12-06 came from that: `const SQ3` declared in two files (the play page did not load), and
a new engine query (`los_from`) that had to be exempted from the saved record in four places found one failed 12-minute run at a time.
- `tools/web_wiring.py`: `--check` (a second) fails on a top-level name declared twice on a page (const / let / class: the page does not load; function /
  var / `window.X`: the later file silently wins) and on a stale index; `--write` regenerates `INTEGRATION__WIRING.md`; `--names` lists every global. It reads
  the scripts each page loads (play.html, index.html). Tested on the exact line that broke (`const R = ..., SQ3 = ...`), on destructuring and strings, and by
  putting the clash back (it fails with both file:line).
- `INTEGRATION__WIRING.md` (generated): the top-level names per file; the engine queries (who sends each, JS lines that test its name, Rust lines that
  answer or exempt it); the `data-act` actions (handler `case`, senders; flags a sender with no handler); stored preferences; the `O.` options.
- `tests/run_checks.py`: runs `--check` whenever page files changed (light, a second). `CLAUDE.md` Start here item 4: look a name up before adding one.
- LIMITS: only column-0 declarations count (inside an IIFE or block nothing is global); a declarator on a continuation line of a multi-line `const` is
  not seen. The index is by name, not a per-function "reads / produces" list (not built; grep answers "who calls it").

### 2026-12-06 (bug round 5, part 2) - the play page's view round: line-of-sight shade, range rings, debug info, labels, target card (REVIEW PENDING (higher-level model))
The owner's list (backlog P22), built:
- CLOSED WING (landscape, `play_panels.js` `layoutPanels`): a closed wing gives its column back: the panel shrinks to its own lines, the map's clear area
  (`UI.ins`) and the action bar grow into the column. Before, the column stayed reserved and blank.
- A TAP ON A UNIT CENTRES THE CAMERA in every phase (`unitTap` in `play_map.js`, `chipTap` in `play_controls.js`); before only hexes did.
- DEBUG INFO (Menu, ON by default; `drawDebug`, `#dbg`): window and map size in pixels, orientation, insets, 3D camera (looks at, yaw, tilt, distance,
  position: `MV.camInfo`), the on-screen scale at the active unit. For Claude to read in screenshots. LABEL THE WIDGETS (Menu, off; `drawIds`, `#ids`): a
  tag with the code's identifier on every widget (Menu left out).
- FIRE LINE: the dashed attacker-target line (and the declared / past attack lines) now lie at table level and use fixed-pixel widths and dashes, so the
  camera's angle and distance no longer change them (they were scaled by each hex's perspective scale and drawn at the unit's base height).
- TARGET CARD (`drawSelCard`): a caret shows open / closed; the to-hit number and the range from the active unit sit in the placard's two light boxes
  beside the Pilot / Move / Heat lines; its armour and structure bars are now the placards' LEFT / RIGHT bars (they were single bars: answer to the owner's question).
- LINE-OF-SIGHT SHADE (`drawLosShade`, Menu "Line-of-sight shade", on): the weapon's range no longer darkens the map; every hex outside the active unit's
  line of sight does. Engine query `los_from` (`play_session.rs` `common_tools`: `los::has_los` from a hex at the unit's own height to a standing 'Mech's;
  Core p.57). In movement the origin is the LAST WAYPOINT placed (`S.way`), else the unit's hex. `los_from` is a look, so the order record skips it
  (like `history`; it had made the saved game one event longer and failed the desktop resume check).
- RANGE RINGS (`drawRings`): each bracket (short, medium, long, and the minimum-range ring) is outlined along the outer edge of its outermost hexes on the
  hex borders, in MegaMek's colours (GUIPreferences: min 255,100,100, short 100,255,100, medium 80,200,80, long 60,150,60; colour-blind mode keeps its palette),
  only where the weapon can bear (its arc with the twist it may declare). The weapon's own arc is a white zig-zag on the hex edges (dashed where only a
  twist or arm flip reaches). The four arc borders of the active unit (`drawArcLines`) are hex-edge zig-zags too (sectors by the angle of the hex centre;
  a hex on a ray belongs to the sector nearer the front).
- TESTS: `tests/check_web_view.py` (new, in the website set). Found on the way: a name clash (`SQ3`) broke every play page until renamed.
- TO WATCH / NOT DONE: a weapon's range is still shown only for the weapon in focus; "the widget as the placard's close-range inspection mode" is parked in
  P22; the shade asks the engine once per origin hex (one query per waypoint).

### 2026-12-06 (bug round 5) - BV of custom units, Ready flag on the team chips (REVIEW PENDING (higher-level model))
The owner's two-window online test (A, B) and one request:
- A / B: A CUSTOM UNIT HAD NO BV (a holdover from the last visit; online, neither side's BV reached the other page). CAUSE: a unit that carries its own
  text has no BV until the engine reads it (`unit_eval`); the answer was written onto the object that asked (`modifiedEntry`, `lab_editor.js`), which is
  often gone when the answer arrives (a copy made by `withAmmo` for ammunition / C3, a team rebuilt by the other player's message, a reload from the save).
  FIX: `askMissingBv` puts the answer on EVERY entry of that text in `lab.teams` as it stands then; `fillMissingBv` (called at the end of `drawTeams`)
  asks again for any unit still without one; one ask per text at a time, a text the engine cannot read is asked about once. Not yet play-tested by the owner in
  two windows (the web checks pass: online, lab, custom, ui, play, tabletop).
- READY FLAG ON THE TEAM CHIPS (`lab_units.js` `drawStrip`, `paintReadyFlags`; `lab.css`): the team strip's chips show the same "Ready / Not ready" flag as
  the team boxes' title bars.
- Checks: `python tests/run_checks.py` 7 of 7 (one run showed 1 failed before; the cause was not seen and the re-run was clean; `check_web_play` is slow, 411 s).

### 2026-12-05 (bug round 4) - Online Ready, lobby roster, report over the action bar, Next target / Next unit, Strike and ammunition fixes (REVIEW PENDING (higher-level model))
The owner's bug hunt, one round. Each item with its cause:
- HOLD PLAY WHILE CONNECTED STARTED A HOTSEAT GAME (`lab_units.js` `startNow`): the big hold-to-start button still ran `playGame()` online. Now, connected,
  it IS the Ready button (label and off state follow the lobby's Ready button; `ON.press` in `lab_online.js` does what the action bar's Ready does). A
  READY FLAG sits in each team box's title bar (`paintReadyFlags`, painted from `status()`): "Ready" / "Not ready"; the game starts when both are ready.
- LOBBY BUTTON: the box now lists everyone connected (name, host / guest, link state, ready state: `renderRoster`). LEAVE closes the box (it stayed up,
  and the Lobby button only started a new connection, so nothing closed it). The player's own TEAM NAME BOX is editable again online and goes through the
  same path as the name field (`nameChanged`: hello, team names, push). Test: `check_web_online.py` (roster, rename from the team box reaches the host,
  Leave closes the bar, the big button reads Ready, the flags).
- HAZARD POP-UP (`play_panels.js` `layoutPanels`, `play.html`): centred on the Commit button; Go and Back to planning are equal width so the line
  between them is the box's middle and sits over Commit (kept on screen at an edge). Test: `check_web_boost.py` measures it.
- COMBAT REPORT (`tt_layer.js` `fitReport`, `play_report.js`, `play_panels.js`): covers the bottom half of the map area, full width, down over the action
  bar (upright: down to the bottom panel; landscape: to the screen's bottom). Its Close is the Report button in its usual place (it turns into Close
  while the report is open; the header's own Close button is gone). `check_web_play.py` updated: the report now covers the commit button on purpose.
- NEXT TARGET (context button 3, firing phase; `sweepOrder`, `nextTarget` in `play_questions.js`): enemies by BASE to-hit number lowest first (the
  engine's `base_tn` from the preview), equal numbers in a CLOCKWISE sweep round the shooter starting straight ahead, then nearest. READING TO CHECK WITH
  THE OWNER: he wrote "Base TN from close to far"; base TN carries no range, so this orders by the number and uses the sweep and distance for ties.
  NEXT UNIT (same button, movement phase): steps through the units still to move (`stepStrip`), camera to each.
- CAMERA: a selected enemy or hex is now centred at the camera's own angle and distance, also in the fire phase (`lookAtTarget`, the hex-fire and
  physical questions, `selectMover`): no more framing the shooter and the target together.
- STRIKE TIERS 1 AND 2 DID NOTHING (reproduced: a Thunder Hawk with three Gauss rifles, two of which cannot bear without a twist): both tiers picked only
  weapons bearing without a twist; tier 3 uses the best twist. Now tiers 1 and 2 fall back to the best twist when no weapon bears without one
  (`strikeTwisted`, `bestTwist`), with a toast saying so.
- TARGET NUMBERS DID NOT FOLLOW AN AMMUNITION CHANGE (reproduced: an LB 10-X, standard and cluster bins): (a) the weapon row's number left out the
  chosen round's own modifier (`play_session.rs` `weapon_rows`: now adds `plan.tn()`, as `Planner::value` does); (b) picking a bin did not change the shot
  kind the number was worked out for (`fire_modes.rs` `decide`: a person's bin pick now chooses the matching shot kind; `apply_weapon_settings` clears the
  bin when a mode is picked). Bots are untouched (their results must stay identical: the reference battles).
- TESTS: `tests/check_web_fireui.py` (new, in `run_checks.py`'s website set): Next target order and camera, Strike tiers, the cluster bin's number, Next unit.
- NOT DONE / TO WATCH: the hazard pop-up and report were measured in a phone-sized window only; the old `look()` framing remains for the first view of a turn.

### 2026-12-05 (long game) - A blink no longer kills the link's state; dead links are noticed; Reconnect is easy to find (REVIEW PENDING (higher-level model))
The owner's logs of a 20-minute host-PC / phone game on the frame build: it "was going good until the disconnect", and the phone would not offer Reconnect.
The frame fix held (17 minutes with no receive problem). Both logs show the same chain:
- A one-second WebRTC "disconnected" blink (host at 494 s, phone at 851 s) set the link's state to "closed" for good, although events kept flowing.
  The game's 4-second re-sync nag runs only while the state is "open", so from then on a lost event could never be asked for again; the phone's last
  line is it waiting for the host's answer, and the host's last three events never arrived. The link then died for real and nobody was told.
- FIX (`online.js`): "disconnected" counts as lost only after 10 s; "connected" or any message that arrives puts the state back to open; a heartbeat
  (ping every 5 s) marks a link with 20 s of silence as lost, so a link that dies quietly shows Reconnect; the Menu always offers Reconnect (marked
  "if the game is stuck" while open); the waiting message carries a Reconnect button when the link is lost; the nag asks again whatever the state says
  (`play_questions.js`). Test: one side stops hearing (channel left open): "closed" at 25 s, "open" again when messages resume.
- NOT TESTED: a real network drop and reconnect on the phone. The reconnect itself (both players in the dialog at once) is unchanged.

### 2026-12-05 (phone game) - The online game runs in a frame over the lobby, not in a second tab (REVIEW PENDING (higher-level model))
The owner's play-test logs (host PC, phone): after a minute of play the phone's game stopped receiving; the host's log showed its events sent and
never answered, the phone's `got: 0` with no `recv` line. Switching the phone to the Lab tab and back un-froze it (the owner), which confirmed the cause.
- CAUSE: the game page borrowed the connection from the Lab page that opened it (`window.opener.__online.peer`); every incoming message was handled
  by that page, which the phone put to sleep in the background. Sending (a plain call from the game page) kept working, receiving did not.
- FIX: `lab_online.js` opens the game as a full-screen frame over the lobby (`openGame`, when the game starts); `play.js` reads the connection from
  `window.parent` (`OWNER`, `FRAMED`) and leaves through `toLab`: Menu > Lab hides the frame (the game goes on behind the lobby, Return to game shows it),
  Leave closes it, Watch replay / Get Results open a new tab (reloading the Lab underneath would drop the connection). No pop-up is needed now.
  A game page opened as a tab is still understood. `check_web_online.py` follows (frames, not pages) and gained the hide-and-return step.
- NOT TESTED: a real phone. The frame runs in the same tab as the connection, so the sleep cannot reach it, but only a game on the phone shows it.

### 2026-12-05 (log read) - Online: the two pages answered each other forever (REVIEW PENDING (higher-level model))
The owner's first diagnostic logs (host PC on Firefox, phone as guest): both show the same loop. Host: 66 `team` in, 67 `setup` out; phone: 78 `setup`
in, 77 `team` out; every cycle redraws the teams, zones, boards and options (1144 redraw calls in two minutes). It began right after a linked
(Mordel / MekBay) unit was added. This is the cause of the lists springing back, the pop-ups closing, the view flipping back and the redraw churn.
- CAUSE: a linked unit travels in the setup as text without its Battle Value, so the receiving page asks the engine for it (`modifiedEntry`,
  `lab_editor.js`), and the answer calls `save()` + `drawTeams()` a moment AFTER the message was applied. That save looks like an edit by the player,
  so the page sent its team back; the other page applied it, asked again, saved, and sent again, without end.
- FIX: (1) filling in a Battle Value is quiet (`lab.quiet`): it saves and redraws but sends nothing; (2) `push` never sends the same message twice in
  a row (`lab_online.js`, forced on entering and reconnecting). Test with a stand-in link and one linked unit: 24 messages in 8 s before, 1 after.
- THE UNIT THAT APPEARED BY ITSELF on the idle host: the phone's log has a linked-unit add at 94.4 s, so it was most likely the phone's unit arriving in
  the opponent's list. Not proven; the log's unit counts per team (empty in this build, fixed) will show it next time.
- STILL OPEN: the Source list closing and the phone's sideways scroll springing back may be this loop (every redraw rebuilds them) or something
  else. Test again on this build before anything more is changed.

### 2026-12-05 - Diagnostic log; the opponent's list no longer snaps back (REVIEW PENDING (higher-level model))
The owner's round 3 (host PC, phone joined): the phone's list springs back after a scroll; the button that shows the opponent's list flips back an instant
later; the Source list opens for an instant and closes on both; the host's PC list springs back; and a unit appeared on the host by itself while idle.
"How can we get a log of what exactly is happening in the engine I can give to you?"
- LOG: `engine/lab/web/lab_log.js` (new, loaded first; in `PAGES`, `build_web_lab.py`, `publish_web_lab.py`). Always on, in memory only (last 6000 lines):
  every scroll position with its time, a JUMP line when a list goes back up with no touch / wheel in the 400 ms before, every redraw and add with the
  functions that called it, timers made, fetches (address only), messages to and from the other player, focus, resize, DOM rebuilds of the drop-downs
  and lists, unit counts per team once a second (a unit that appears by itself shows there with the message or call before it), account-load decisions.
  No keys or ids. Menu > "Diagnostic log: download" (or "copy") gives a text file to hand over.
- FIXED (found by test, not by the log): `applyLocks` put the page back on the player's OWN team at every redraw, so any message from the other player
  (about every edit) snapped a viewer of the opponent's list back. Now the view is set once when the lobby opens. Viewing the opponent's team closes the picker,
  and adding to a team that is not yours is refused with a message (`lab_online.js`).
- NOT FOUND: why the Source list closes, why the lists spring back, and what adds a unit while the host is idle. No timer or code path adds a unit; it
  must arrive as a message or a click the log will show. First thing to read in the log: `JUMP`, `ADD`, `net-in` and the `teams=[...]` counts.

### 2026-12-04 (bug hunt 3) - Linked accounts: one load a day, a failed one counted too (REVIEW PENDING (higher-level model))
The owner: Mordel and MekBay are linked on the host, MekBay on the joiner. "They should only update their unit lists once a day when the website is
accessed. There should be no continuous checks because those units should be stored locally."
- `custom_units.js`: the day now counts from the last ATTEMPT (`mordel-try` / `mekbay-try` in the browser's store), so a load that failed (offline,
  429, MekBay not answering) is no longer tried again at every visit and tick away at the picker; its error is shown from the stored note. One load
  at a time per account (`a.busy`). Refresh still forces one. The lists were already stored locally; this stops the repeats.
- LOUD FAILURE (the owner: "let the load fail loudly"): a failed load now shows in the page's red alert line and the picker's status ("Mordel.Net could not be
  loaded: <why>"), on the visit it happened and on later visits that day, until a load works or Refresh is pressed.
- Test: a stand-in Mordel server, three visits in a row: one request in all, whether it answered or failed.
- Still open: the host's main-page bounce (Change Record, bug hunt 2). Please test again with this build.

### 2026-12-04 (bug hunt 2) - Account loads no longer rebuild the picker every second (REVIEW PENDING (higher-level model))
The owner's second test: the joiner could add units and change the Source, but the picker list jumped to the top after a second without scrolling;
the host could not change the Source at all, saw the same list bounce, and the host's main page also bounced to the top about 1.5 s after scrolling.
- CAUSE (found): the MekBay / Mordel account loads (they start by themselves when the Lab opens, and refetch once a day) call `changed()` on every
  progress tick. `changed()` rebuilt the Source drop-down (closing it if open: the host could not pick a source), the Add-to drop-down and the whole
  linked-units table each time. Reproduced with a stand-in Mordel server answering a page every 1.5 s: the Source list was rebuilt every tick.
- FIX: `custom_units.js` rebuilds the Source list only when its text changes and never while it is open (it catches up on blur); the linked-units
  table is redrawn only when its rows or ticks change, and keeps its scroll; `lab_units.js` `drawAddTo` rebuilds only when its text changes and
  `drawBrowser` keeps the Library list's scroll when the rows are the same.
- NOT FOUND: the main page's own bounce. With a real browser-to-browser WebRTC link the Units page stays still when idle (no messages, no redraws),
  and under the account-load ticks it did not move either. If it still happens: which Source was chosen, were Mordel / MekBay linked on that PC, and
  was the picker open?

### 2026-12-04 (bug hunt) - Online lobby: scroll bar bounce and the guest's "dead" Add units pop-up (REVIEW PENDING (higher-level model))
The owner's bug report from a live PC-to-PC game, both players on the Units tab: the host's scroll bar went down a bit and bounced back up; the
guest could open the Add units pop-up but not use it. Both reproduced in the browser with two Lab pages joined by a stand-in connection, on the
old code, and checked fixed on the new.
- NAME / READY BOX: `lab.css` forced the Online box (name field, status line, Leave) open for as long as a game was connected (`:has(#online-leave...)`).
  It floats over the bottom of the page, so it covered "+ Add unit" and the bottom of the pop-up and swallowed their clicks (the browser test reports
  "online-box intercepts pointer events"). It now opens only from the Lobby / Host / Join button, closes on a click elsewhere, Escape, or when the
  connection is made (`lab_online.js`). Ready / Not ready stays on the action bar; the status line is in the Lobby box.
- SCROLL BOUNCE: every redraw of the teams (each edit by the other player) emptied the columns, then set each list's scroll position while the page
  was half built, so the browser clamped the page's scroll to the top; `drawStrip` also called `scrollIntoView`, which scrolls the whole page.
  `drawTeams` (`lab_units.js`) now sets the list positions after all columns are in and puts the page's scroll back; the team chip is brought into view
  inside the strip only. Test: host scrolled to 142, guest adds a unit: host was thrown to 10, now stays at 142.
- NOT DONE: tested with a stand-in for the WebRTC link, not a real two-computer game; the guest's own report ("could not interact") was explained by
  the box covering the buttons, not by a second fault, so please ask them to try again.

### 2026-12-04 (later) - The logo is a vector (REVIEW PENDING (higher-level model))
The owner: "We need the vector version to deal with different screen sizes ... get er done."
- `engine/lab/web/lab.css`: `.logo` now draws `reference_art/battlerom_ui/brm5_viewer/brm5_logo.svg` (a data URI, about 48 KB, 11 flat colour
  layers) instead of the 104 px PNG, so the title bar's logo is sharp at 52 px, 34 px on phones and any larger use. Sizes and the HTML are unchanged.
- The SVG was made with `reference_art/battlerom_ui/brm5_viewer/vectorize.py`, written for this (a package install was not allowed here): palette from
  the render, stacked colour layers, boundary loops, Douglas-Peucker, no tracing library. How to remake it is in `reference_art/battlerom_ui/README.md`.
  It is a trace of a render, not a hand-drawn mark: a designer's own version would be cleaner.

### 2026-12-04 - The BattleROM logo goes in the title bar; the BRM-5 prop viewer is saved (REVIEW PENDING (higher-level model))
The owner: "Plug it into the 'logo goes here' spot of BattleROM's title bar" and "Store the artifact too so its not lost."
- LOGO: the placeholder in `engine/lab/web/index.html` is now an image; `.logo` in `lab.css` draws a 104 px transparent PNG of the BRM-5
  recorder (3/4 view, rescue orange with slate bumpers) as a data URI, so no new file is served (the pages are built into the program with
  `include_str!`, which cannot hold a picture). Sizes are unchanged (52 px in the lockup, 34 / 28 / 26 px on phones); the clipped corner,
  bevel frame and "Logo goes here" text are gone. No Rust, no engine, no `PAGES` change.
- SAVED: `reference_art/battlerom_ui/brm5_viewer/` (PRIVATE, like the rest of `reference_art/`): `index.html` (the saved source of the
  claude.ai Artifact "BRM-5 BattleROM 3D CAD & Exterior Prop Viewer"), the logo PNGs at 52 / 104 / 156 / 512 px and the hero render;
  `reference_art/battlerom_ui/README.md` says what they are.
- COLOUR: yellow and black reads like a well-known power-tool maker's colours (a friend's catch), so the box is red-orange with slate
  bumpers (the owner picked option B of four).
- NOT DONE: a vector version of the logo; the logo for the website's own page (`engine/wasm/web`) is not checked separately (it has no
  placeholder).

### 2026-12-03 - Play-test fixes: artillery at hexes only, distant shot at a hex, Spot button, Jump / Flush tabs, TAG in the attack format (REVIEW PENDING (higher-level model))
The owner's play-test list, one batch.
- ARTILLERY (Arrow IV / Thumper / Sniper) fires at HEXES only: the plans against a unit (close shot, distant, smoke, inferno, thunder) are gone
  from `fire_modes.rs`; the one case a unit is the target is a homing round at a TAG-designated unit. TO's special-case rule is not built.
  A hex 18+ hexes away is a DISTANT shot (`hex_attack::effective_round`, `artillery::announce_at`): announced now, lands next turn (p.182); with
  no line of sight it still needs a spotter, so `spotting::reaches_indirectly` no longer stops at 17 hexes. The weapons tab lists artillery
  damage and range (`weapon_profiles::artillery_numbers`).
- REFERENCE BATTLES CHANGED ON PURPOSE (`check_rust_reference.py --update`): three of the 62, the ones whose artillery shot at units:
  `zone_4v4_princess_v_caspar_hills`, `ev_tag_homing_c`, `ref_Bombardier_BMB-05A_vs_Cataphract_CTF-3LL_seed4`. The bots' artillery module
  (`princess_artillery.rs`) aims through a unit target, so bots no longer fire standard artillery: a bot decision for the owner (hex aiming for bots).
- Spot button: counts only the unit firing now (`play_session.rs`), not any friend that could spot.
- Page: the heat widget keeps its size (idle slots for context buttons 1 and 3; context button 3 is new, idle), a folder tab on its upper right
  edge ("Jump" for a jumper; "Flush" for coolant pods / radical heat sinks, grey / hazard / green), the heat count fits a phone; TAG is an attack
  (target by tap, context button 1 flips 'Mech / hex, Commit designates or skips; `tagCand`, `tagPick`); a prone unit's tabletop base is one level.
- Checks: full gate: the 62 reference battles with the three updated, parity, cargo tests, the website checks all pass; `check_web_online.py` timed
  out once under load (92 s) and passed alone.

### 2026-12-03 - P21 (b) FIRE ORDER: the person picks who declares fire next, the way movement works (REVIEW PENDING (higher-level model))
The owner's design (Core p.56 Declaration Order, p.39): firing order uses the movement method. The initiative loser goes first, then
the winner, one unit at a time back and forth; any unit that has not yet declared can be picked; seeing declared fire is fine
(arrows fill the board as units declare); the results are not calculated until every unit has declared. A first design with a
pop-up question was rejected ("a dead end"); this is the replacement.
- Engine: `run_ranged_phase` asks `RangedBot::fire_slot(b, slot, tail)` at each slot; a person with at least two human units
  still to declare is asked a `fire_order` question (`human_bots.rs`, `Decision::FireOrder`) and the picked unit swaps into the slot.
  Bots, one-unit teams and uneven tails keep the old order, so reference battles are unchanged.
- The `fire_order` request carries the target data of every candidate; preview / set / spotters / spot queries name a unit; the
  answer may carry the plan (`target`), which the unit's own target question then takes (`ask_with`). Only Commit declares.
- Every request carries `declared` (attacker, target, weapons with target numbers; no rolls, no hits), kept in `Battle.fire_declared`
  and cleared at the phase's start and end.
- Page: the fire-order question is shown as the target screen of the first unit in line (`S.req.fo`); a tap on a unit, placard or
  team-list entry selects it (`foSelect`; nothing is sent); Commit declares. `syncDeclared` rebuilds the arrows from the engine's list;
  a long press on one lists weapons and target numbers.
- Tests: `play_session.rs` (two new), `check_web_fireorder.py` (new, in the gate), `check_play.py`, `check_web_play.py`,
  `check_web_online.py`, `check_web_spot.py` updated for the new question kind.
- Limits: attacks aimed at a hex show no arrows (no target numbers for hex weapons); dice are still drawn at declaration in the engine
  (hidden from the page); a spot toggled while looking at one unit stays if another is then picked.
- Repeats of `--full` on the merge with D8 (2026-12-03): 3 runs, 2 passed (709 s, 587 s); one failed in `check_web_online.py` waiting 40 s for its
  online connection while three browsers ran at once. Alone, the check passed 3 of 3; its connection wait is now 90 s.
- Found, not fixed: `engine/core/tests/ammo_options.rs` does not compile (removed `hex_fire`); backlog bug added.

### 2026-12-03 - BACKLOG TIDY, ROUND 1: the P list checked against what is built (docs only)
The owner went down the P list. Removed as done: P1 (custom units from the player's files: Change Record 2026-12-01 / 2026-12-02)
and P3 (long presses; P3a, the state diagram and rulebook audit, stays). Shrunk to what is left: P6 (built, in testing),
P17 (works; left: a `.MUL` file loader, which a code search found was never built, and Mordel.Net's terms of use). P7 moved
to Parked. New P22, the Situational Awareness pass (not yet scheduled), takes P18's two open items and P3d. P5 got the owner's
design (Menu item, explanatory pop-up, link to the GitHub download). Left as they were: P9, P12, P13, P14 (wish list),
P19, P20. P10 (3D tabletop) removed as done (the owner: "pretty much done"; anything forgotten goes back on the list later, probably in P22).
Its leftovers, kept here so they are not lost: phone layout polish, the cut-away tuned on real play, road exit directions (the
board export drops the `road:1:36` mask), tree height from `foliage_elev`, a two-placard design (DECISION_HOMES Section 10),
an LOS line from the engine, the Lab map preview sharing the renderer, the holo palette clear of the movement colours, art for
terrain the engine does not model. Waiting on the owner: P11, P15. No tests run: docs only.

### 2026-12-03 - D8: A FASTER CHECK SUITE, `--full` from 1337 s to ~1100 s (~800 s with the flaky --web-beside), the same checks (REVIEW PENDING (higher-level model))
The owner (2026-12-03): "add those ideas to the todo list. I'll have sonnet test them out later" (backlog D8). Measured on this 4-core
machine, `run_checks.py --full` right after an engine change (the core's source touched, so the engine rebuilds), BV check off as usual.
- BEFORE (one run): 1337 s. Reference battles 191 s (a build in it), bridge parity 96 s, events 2 s, `cargo test` 206 s (a build in it),
  Lab server 165 s (the Lab binary rebuilt in it), play 4 s, website group 674 s (its per-check seconds were not printed).
- AFTER, as kept (website group AFTER the Rust group): 1096 s, 7 of 7 passed. Build step 308 s; reference 178 s, bridge parity 94 s, events 2 s,
  `cargo test` 45 s, Lab server 13 s, play 3 s; website group 454 s (online 288, play 453, ui 61, lab 23, tabletop 25, the other five 3-12).
  With `--web-beside` (website group alongside the Rust group): 799 s, 778 s (both after an engine change), 519 s (no engine change) passed, but 2 of
  the 5 beside-runs FAILED (below), so it is NOT the default.
- WHY IT WAS SLOW (idea 2, confirmed): (a) NOT a feature-set difference: `btsim_core` has no features and builds the same for every
  check. The rebuilds came from `COMBATLAB_BUILD`: `runs.rs` bakes it into the Lab binary (`option_env!`), `build_web_lab.py` set it
  to the commit hash and every other check's `cargo build -p combatlab` did not, so each kind of build made the other's binary stale
  and the Lab was relinked with fat LTO (about 80-140 s each time) over and over (Lab server check, the website checks, the web
  build). (b) `cargo test --release` built each of its 14 test programs with fat LTO over the whole engine, about a minute each (~290 s
  of build, ~55 s of that to run the 53 tests). Cargo's `--test` build does not share artifacts with `cargo test`, so building tests
  with `cargo build` first does not help; tried and dropped.
- WHAT CHANGED: (1) `tests/run_checks.py` `build_everything()` runs first: `btsim` + `combatlab` in one cargo call, then `web_lab/` when
  `check_web_ui.stale()` says it is out of date (this builds the wasm module), with ONE `COMBATLAB_BUILD` (the commit hash) in the
  environment for every later check; and, beside it, the `cargo test` programs (cargo locks one build folder at a time, and the
  tests now have their own, `target/checks`, so the two chains overlap). It prints as one `build` line. (2) `engine/Cargo.toml`: a new
  profile `checks` (release, no fat LTO, 16 compile units) for `cargo test`; the same 53 tests pass, the shipped `btsim` / `combatlab`
  stay on `release` with full LTO. `CARGO_TEST_ARGS` in `run_checks.py` is the one list of test programs (build and run share it).
  (3) The website group still runs after the Rust group (`--web-beside` puts it alongside, see FLAKINESS). Its ten
  checks start three at a time, the longest first, and `check_web_ui.py` no longer has to run alone first. Each check's seconds print on
  a `TIMES:` line after the group's line.
- COVERAGE UNCHANGED: the same 7 steps and the same 10 website checks run and pass; the 62 reference battles and the bridge parity
  came out identical (no `--update`); `cargo test` runs the same 14 programs, 53 tests. `ammo_options.rs` (8 tests of the s39 ammunition work)
  is NOT among them and did not run before either: it does not compile (it imports `btsim_core::hex_fire` and `Battle::hex_fired`, both
  gone with the hex-attack rework); recorded in the backlog.
- FLAKINESS: beside the Rust group the timing-sensitive pages starved: `check_web_play.py` failed once (run 1, "Cannot read properties of null
  (reading 'x')" at `holdCommit`, the Commit button not enabled in time) and `check_web_ui.py` once (run 5, "the map tab opens"): 2 failures
  in 5 runs. After the Rust group (the kept default) 1 run, passed; one run is thin evidence, so repeat it a few times. `--web-beside` stays
  as an option.
- NOT BUILT: (4) a lighter website set for routine changes is the owner's call (backlog D8). `check_web_play.py` is the longest check
  (~320 s alone; ~270 s of it is one battle played through the page, section 3; sections 6-12 are ~17 s each) and could be split into
  two probes, but its sections share state and the split was not made without a careful read; `check_web_online.py` plays a whole
  online game (~330 s) and cannot be shortened without changing what it covers.
- Checks: `run_checks.py --full` 7 of 7 passed in the final run.

### 2026-12-03 - SWITCH PRUNE, ROUND 2: the Cluster Hits Table built in, bot tuning and stubs off the Options tab, known gaps listed (REVIEW PENDING (higher-level model))
The owner (2026-12-03), answering round 1's questions: AMS for a person, deployment ("an entire other work session") and domino
dodge for a person (needs a hazard warning) are known gaps; Narc homing stays an option; "Group 6. Agreed"; "Blank should be
the default Seed option"; "I am concerned that the cluster table is somehow an option. Yes. Build it in."; "hide the stubs.
Just include them in the 'We need to make this better' list".
- Engine: `damage_resolution::CLUSTER_SHOTS` / `CLUSTER_HITS` replace the CLUSTER_HITS_TABLE setting (numbers generated from
  it; every scenario and fixture carried the same table) and `Config`'s cluster cache; `FOE_CHOICE` and
  `ESCALATING_CYCLE_ON_ODD_TURNS` built in. Settings: 77.
- Lab: the Options tab lists 11 settings (rules, deployment, `VERBOSE`, Princess's sliders): `HIDDEN_FOLDERS` / `HIDDEN` in
  `tools/make_options_registry.py`; the Configure team window says "no settings to change here" for a bot with none. The seed
  box starts blank on every visit (`lab.js` restore no longer brings back a typed seed; a loaded setup still fills it).
- Backlog: Section 1 "Known gaps from the switch prune" (AMS for a person, deployment, domino dodge for a person); the stubs
  to-do lists the built-in decisions and the hidden knobs; D7 done (removed). `INTEGRATION__RETIRED_SWITCHES.md` Section 5.
- Checks: `run_checks.py --full`: 7 of 7 passed (959 s); the 62 reference battles and the bridge parity unchanged.

### 2026-12-03 - SWITCH PRUNE, ROUND 1: 153 settings down to 80; the lost experiments recorded and their code removed (REVIEW PENDING (higher-level model))
The owner (2026-12-03), on Claude's grouped list of switches: Group 1 (nothing read them) "can all go", the kill curve only if it has
an idea for the Results tab; Group 2 (the experiments) "Save a record of the experiment and results, but otherwise kill the code";
Group 3 (other movement searches) "Can be removed from active code if present, but archive how they're supposed to work. Bot
intelligence will be an active field of research again someday"; "keep the stubs. we need them to function. Getting them fixed
should be on the todo list"; floating criticals and fight to the death stay visible options; passive buildings visible but greyed
out ("not really a choice"); cluster pooling removed; charges, DFA, clubs and aimed shots "just... rules"; TSM's heat floor "part
of the bots". Claude did the same with the AMS heat limit (the same kind: bot set-up).
- The record: `INTEGRATION__RETIRED_SWITCHES.md` (new): every removed setting, what it did, the results it got, where the old code
  is, and its old description word for word. The kill curve's useful idea (a per-'Mech toughness figure measured with the real
  damage rules) is backlog D6.
- Settings removed from `engine/defaults/config.json` / `config_notes.json` (73): the Python leftovers nothing read (33, the kill
  curve's 6 among them), the Legate experiments' 18 (herding, cohesion, team value, exchange, peril, stack) and `MOVE_ORDER`,
  the movement alternatives' 7 (`if_then`'s 2, Short-Short, grid spin, the ratio objective and its epsilon, search starts),
  and 8 rules switches (`POOL_CLUSTER_DAMAGE`, `CHARGES`, `DFA`, `CLUB_PICKUP`, `AIMED_SHOT_LOCATION`, `TSM_MIN_HEAT`,
  `AMS_HEAT_LIMIT`; `MOVEMENT_OBJECTIVE` counted above).
- Rust: the guards that stopped a battle when an untranslated experiment was switched on (`legate::check_switches`, the
  `MOVE_ORDER` assert in `orchestrator.rs`, the `if_then` panic in `move_select.rs`); Short-Short's two grid branches; the grid
  spin fixed at clockwise; the lifetime score always (the ratio form stays only as a Side's starting value and the no-foe
  fallback, `move_select::RATIO_EPSILON`); `move_select::SEARCH_STARTS` = 1; cluster pooling (`attack_resolution::Pool` and the
  bridge's note); charges, DFA and club pick-up always allowed (`move_attacks`, `move_select`, `play_session`, `hydra`, `clubs`);
  constants `attack_resolution::AIMED_SHOT_LOCATION` ("Center Torso", a bot decision now on the stubs to-do),
  `setup::TSM_MIN_HEAT` (9), `ams::AMS_HEAT_LIMIT` (13).
- The Lab: the Options tab lists 64 settings, every one live; a LOCKED setting (`LOCKED` in `tools/make_options_registry.py`,
  `o.locked` in `lab_options.js`) is shown greyed out with "only choice for now" and the reason on hover: passive buildings.
  `tests/check_lab_server.py` uses `FLOATING_CRITICALS` / `FIGHT_TO_THE_DEATH` for its option checks.
- Docs: CLAUDE.md (movement searches), PROJECT_MAP Sections 5 and 6, BOTS.md, RUST_PORT.md point to the record. Backlog: D4 done
  (removed), D6 (toughness figure) and D7 (round 2: Narc homing, domino dodge, deployment, bot tuning, run settings: the owner's
  questions) added, the stubs item now a to-do, A4 / A5 / A6 updated.
- Checks: `run_checks.py --full`: 7 of 7 passed (1,067 s); the 62 reference battles and the bridge parity unchanged.

### 2026-12-03 - HOUSE CLEANING: stale files, unused Rust code, packed trial records, the two big page files split, the Change Record archived (REVIEW PENDING (higher-level model))
The owner (2026-12-03), from Claude's list of house-cleaning ideas: "6,8,7,3,4." (In that order. Item 2, the token / shell art, is a shelved
side project to KEEP: backlog Section 6. Item 1, the experiment switches, waits for a joint pruning session with the owner.)
- (6) Deleted: `archive/bttt_removal.patch` (BTTT has been back since 2026-11-25; `archive/README.md` says how to find it in git history),
  `reference_art/battlerom_ui/parked_fire_screen_B6_B7_B8.patch` (made for the weapon list the weapon grid replaced; the ideas stay in the
  backlog), `tools/port_diff.py` (compared Python and Rust traces; the Python is gone). Every other tool is in use; the token tools stay.
- (8) Rust: 15 functions nothing called (`recharging_ids`, `expected_damage_engaged`, `simple_key`, `bttt::end_state`, `can_charge`,
  `bogs_down`, `can_ground_move`, `stay_damage`, `describe_state`, `StructureType::from_dump`, `query_envelope`,
  `query_max_forward_count`, `resolve_movement_phase`, `Num::is_int`, `physical_gear::_unused`), two stubs that only kept an import alive,
  the imports left unused; three Python-comparison tests that no longer built or passed and were in no check (`stage2_los.rs`,
  `stage3_units.rs`, `bv_check.rs`; the BV is checked against MegaMek by `check_bv_megamek.py`). `stage1.rs` and `stage2_pathfinder.rs`
  still pass and stay. The 68 reference battles are unchanged.
- (7) Trial records of 1 MB or more are stored gzip-packed (`<name>.jsonl.gz`, `python tools/trial_records.py --pack`): 76 MB -> 21 MB
  on disk. `trial_records.py` gained `resolve` / `exists` / `read` / `open_append` / `find`, and every tool that reads or adds to a
  records file goes through them (`fair_duels.py` and so `duel_value.py` / `feature_test.py`, `benchmark_bots.py`, `benchmark_report.py`,
  `replay_undecided.py`, `search_events.py`). Checked: every packed file reads back byte for byte, `fair_duels.done_cells` gives the same
  cells for every label, appending to a packed file works. Git history keeps the old plain files (rewriting history was not done).
- (3) `play.js` (2,552 lines) is six files and `lab.js` (2,590 lines) seven, cut at their section headers and loaded in order by
  `play.html` / `index.html` as plain scripts sharing one global scope, as before: `play.js`, `play_map.js`, `play_panels.js`,
  `play_questions.js`, `play_controls.js`, `play_report.js`; `lab.js`, `lab_units.js`, `lab_options.js`, `lab_map.js`, `lab_results.js`,
  `lab_editor.js`, `lab_start.js`. No line of code changed (the parts rejoin to the old files, checked); an acorn check found no code
  that runs at load time calling a function of a later part. The parts are listed in `engine/lab/src/main.rs` (PAGES 29),
  `tools/build_web_lab.py`, `tools/publish_web_lab.py`, `tools/make_lab_demo.py` (inlines the seven lab parts) and
  `tests/check_web_tabletop.py`. Docs that say "play.js `fn`" mean the page's code: grep the `play*.js` files.
- (4) Change Record entries up to 2026-11-18 moved to `INTEGRATION__CHANGE_RECORD_TO_2026-11-18.md` (5,658 lines -> 1,391 live).
  CLAUDE.md: archive the oldest weeks again when the live file passes about 3,000 lines.

### 2026-12-03 - THE BACKLOG IN ONE FILE: every list merged into `INTEGRATION__BACKLOG.md`, finished items purged (docs only)
The owner (2026-12-03): "Merge then purge. Lets consolidate the lists to a specific location in the project. Then go through the lists
and purge any task that has already been completed." MERGED into `INTEGRATION__BACKLOG.md` (1 Bugs, 2 Wishes and features by area,
3 Rules checks and readings the owner may overrule, 4 Bots, 5 Research, 6 Parked, 7 REVIEW QUEUE): PROJECT_MAP Section 0's backlog
(P, O, N, H, R, A, B, C, D, E) and REVIEW QUEUE, PROJECT_MAP Section 4 (open items, known issues, readings, stubs, map terrain),
the open rows of RULES_REVIEW (G16, G18, G21, G22), TASK_SPECS (T16's leftovers), COMBAT_LAB_V2_TASKS (CL18, CL21),
BATTLEROM_UI_CHECKLIST (still open), PLAYER_DECISIONS Sections 24 and 25, UI_FLAWS (P18). Those files now say they are records.
CLAUDE.md and PROJECT_MAP Section 7 now send new bugs, ideas and review lines to the backlog. Labels are kept (P20, H3, CL18...).
PURGED as done or obsolete (each had a DONE / FIXED / BUILT / RESOLVED mark, or was checked against the code): P2 (but for the
two E7 (a) leftovers), P3b, P3c, P4 (folded into P15), P5a, P8, P15 steps 1-3, P16, the step walker, the sprite licence, the
ground-targeting known issue, P20 (built), O2, N1-N6, N8, N9, N10's built rounds and hex fire, D1, D2, E2 / E2a's built parts and
E2a (5), E2b, E5, the benchmark stages, R's finished tests; the Lab window-sizing note (the windows are gone since the 2026-12-02
front page); the stub table and "rules gaps" note of the Python era; the resolved readings and decisions (MECHSIM v Core,
movement objective, crew six hits, the drifted answer key, the Rust v Python answers, the session 35 work order, minor bug fixes,
the online relay (deployed), MASC / supercharger, jump entry, reactive armor, the laser insulator, ejection and shutdown, the
movement-PSR end hex (drawn routes roll each PSR where the route puts it)); the Rust review's Python-only crashes; the Python-era
"other open items", weapon data gaps, cross-cutting hazard and source-project items that are built (LB-X / Ultra / Rotary,
shields, Clan CASE) or Python-only; map terrain now playable (only bridges, fuel tanks and elevators still stop a map);
PLAYER_DECISIONS Section 24 items done (1-5, 10, 11, 13, 15-21, 24, 24a), 26 (the REC layer) and 27 (the front page's Viewer);
the owner's 2026-11-06 topic list. From the REVIEW QUEUE: (t) (reviewed in session 24) and (s39-hexfire) (`hex_fire.rs` was
removed when P20 replaced it). TASK_SPECS: T5, T6, T11, T12, T13, T14 removed (done, or the Python is gone); T10 marked
Python-era. CORRECTED on the way: backlog B listed MegaMek's bot layer (stealth, Null / Void Signature, radical heat sink, RAC
unjam, aimed shots, the audit) as still to clone, but T16 built it and was merged 2026-11-20; only its A/B, the stealth test and
the bridge wiring are left. The lists as they were: git history, main at `df62a86`.

### 2026-12-03 - Spotting: one tap on the action bar, hazard-bar outline, the bar's order; 'Mech mortars use a spotter with line of sight (REVIEW PENDING (higher-level model))
The owner (2026-12-03), after the first spotting build: "No chooser. When a spot button is pressed the target you have selected now becomes spotted. Push it again to unspot."; "Megamek marks a hex with a spotted target inside it with a hazard bar outline"; "If they spot first the TN's for their attacks increase accordingly. If they fire first and then try to spot the hazard warning pops up."; the placard's temporary buttons need not spot ("Let it be a context button on the action bar instead"); the action bar's order is "Widget Button. Option 1 button, Commit Button, Option 2 Button, Undo and cancel in a vertical stack", Commit always in the centre and bigger than the rest; Strike belongs to the weapon buttons and only sits above Commit; and "I Mech Mortars can use a spotter even if they have a direct line of sight." BUILT (Claude): (1) PAGE: the chooser, the badge, the dotted line and the placard's Spot button are gone. In the target question the action bar's option 1 is a Spot toggle (shown only when the unit firing now could spot the target in view for a friend, or already does): one tap makes that unit spot it (yellow), a second tap unspots. A spotted target's hex gets a yellow-and-black dashed hazard-bar outline. If the unit already has weapons assigned, the hazard warning lists their new to-hit numbers (OK, or Unspot). The inspector keeps Spot / Unspot. The bar: widget (heat / MP), option 1, Commit (centred on the bar, the biggest), option 2 (the "more" button), Undo over Clear; Strike floats above Commit. Look-ups to the engine go one at a time (a spot raced a preview before). (2) ENGINE: a spotter that ends its turn without firing has its spots' +1 for "spotter attacking" taken off automatically (p.70; `attack_resolution.rs`, `ranged_acted`; the person's spot no longer carries a "will fire" word). A 'Mech mortar that sees its target takes the better of direct fire (+3, TO:AUE p.136) and indirect fire through the best spotter (no +3; the spotter's terms instead), chosen automatically and logged (`Adjuster.mortar`); and one that CANNOT see its target ignores a spotter worse than firing alone (indirect +1, no spotter +2, the target hex's own terrain; the owner: a jumping spotter behind a tree) (`attack_resolution.rs`, `HexCtx.mortar_alone`; reference battles unchanged); a person cannot yet switch a weapon to indirect fire by hand. Only the unit firing now can spot (units fire in initiative order; the question went to the owner). Tests: `check_web_spot.py` (order, centring, one tap, warning, outline, unspot), `hex_attack.rs`. Signed: Claude.

### 2026-12-03 - Spotting is an action of the fire phase; TAG only when it can help (REVIEW PENDING (higher-level model))
The owner (2026-12-03), after seeing the spotting question: "We're nixing that method. Way too cumbersome." His design: (A) "if there are units on your team that could benefit from spotting, only then do TAG and Spotting become options"; (B) "Tag still gets its on sub phase inbetween movement and shooting"; (C) "Spotting is a special action. Its the player's job to assign spotters before the Indirect fire units are assigned targets", from a temporary button next to the target's placard, a context button on the action bar and the inspector; and "If for some reason the unit has assigned weapons before spotting a hazard warning pops up saying what the New to hit numbers for their attack will be." BUILT (Claude): the person is no longer asked a spotting question. While any of their units is asked for its target, the page may make any of their units that has not fired yet a spotter of the target in view (enemy or hex): engine queries `spotters` and `spot` in `target_query` (play_session.rs), rules in spotting.rs (`set_person_spot`, `spot_terms`, `spot_users`, `spots_json`, `spotters_json`). Offered only when a friend still to fire has no line of sight of its own and an indirect weapon that reaches (`spot_users`; the preview counts each target's spotters, and the Spot buttons show only when that count is above 0). Every spot carries what it adds to a friend's indirect attack (Core p.70: indirect +1, the spotter's movement modifier, terrain along the spotter's line, +1 when the spotter also fires; a TAG spot has no Spotter Attacking +1): the requests carry `spots`, drawn as a blue dotted line and a badge "◉ +N" by the target (tap: change it). A spotter that fires takes +1 on its own attacks: if the unit being asked has weapons assigned when it spots, a warning lists their new to-hit numbers and offers "spot and hold fire" instead. Rules kept from the book (p.70 decides the +1 by whether the spotter attacks; the engine rolls each unit's attacks as it declares, so the spot carries the person's word): a unit that has fired cannot start spotting (its shots were rolled without the +1); one whose turn ended without firing spots with no +1; one that hit with TAG spots that target only. TAG (A, B): still its own step before the Ranged Attack Phase, asked for a person's unit only when a friend has semi-guided LRMs or homing Arrow IV rounds (the designator's own count) or another friend can fire indirectly (`spotting::tag_helps_team`, human_bots.rs). Bots unchanged (they still choose spots at the start of the phase): the reference battles are identical. KNOWN CHANGE: a saved game from before this change in which a person answered a spotting question no longer loads (the engine no longer asks it). Tests: `core/tests/hex_attack.rs` `the_spotting_action_needs_a_friend_who_can_use_it`; `tests/check_play.py` (the kitchen game spots through the query); new `tests/check_web_spot.py` (on a hilly board: the Spot buttons, the chooser, the badge, the warning). The chooser, badge and placard button were replaced the same day (entry above). Signed: Claude.

### 2026-12-03 - A hex is a target in the fire phase: aim, fire, spot (P20; REVIEW PENDING (higher-level model))
The owner (2026-12-03, P20): "Firing at a hex is not a unique and separate action. It happens during the firing phase." BUILT (Claude): the separate "fire at a hex?" question and `hex_fire.rs` are gone; `hex_attack.rs` makes a hex an ordinary target. The person picks it in the normal target step (tap an empty hex twice, or the inspector's target button), assigns any weapons in range and arc, and every shot rolls to hit as usual; heat and ammunition are spent as for any shot. Rules used (Core Rulebook): a hex is a valid target (p.56); line of sight to a hex: the hex next to the target blocks only if higher than it (p.58, `los::trace_los_to_hex`); the target hex's own woods or smoke add nothing (p.66); an immobile target, -4, and +1 as a secondary target (p.64); Arrow IV +4 with no range or immobile modifier, artillery cannons never -4, a miss scatters (pp.182-183); thunder missiles -4, a miss scatters (p.193); indirect fire at a hex a friend spots (p.70; a spotter can now spot a hex, one target a turn, p.62). What a hit does: Arrow IV area effect / smoke / inferno, thunder lays a minefield, inferno missiles and heat weapons add toward a fire; any other weapon logs "No effect: the ground does not care." and prints no damage. Fire (p.123): 4 heat or 4 inferno missiles in one phase, from any attackers, light woods, jungle or a building at the end of the phase; ice, mud, snow or swamp stop it (a building excepted); a building needs class x levels in heat (p.136). BOOK vs THE OWNER: the owner said weapons "that produce heat" can light fires; the book limits that to weapons that make heat in the target (flamers, plasma) plus inferno missiles, so a laser or PPC lights nothing; the book is followed. Bots never target a hex (every new `RangedBot` hook has a default that keeps a unit target): all 68 reference battles are identical. NOT built (noted in the code): damage to a building from a hex shot, rapid fire / capacitor shots at a hex, rain, arc lists in the hex weapon rows. Tests: `engine/core/tests/hex_attack.rs` (5), `tests/check_web_hexfire.py` rewritten for the new flow. Signed: Claude.

### 2026-12-03 - Cooling shown as the real total, outlined names in the report, loaded ammunition on the weapon list; hex targeting parked (REVIEW PENDING (higher-level model))
The owner (2026-12-03), from a screenshot. DONE: (1) the unit card's "Heat 0 (sinks 12)" is now "Heat 0 · Cooling N", and the play page's dissipation (heat bar, end-of-turn forecast) is the TOTAL the 'Mech sheds a turn (`compute_heat_dissipation`: double sinks count twice, an active partial wing adds 3); it used the sink COUNT before, which was wrong for double heat sinks (`play_session.rs`, `history.rs` field `sinks`); (2) unit names in the combat report keep the team colour and get an outline of the opposite brightness (a dark blue name vanished on the dark report); (3) a weapon's loaded ammunition by kind ("Thunder x3 (24), Semi-guided x1 (8), Standard x2 (16)") shows in the Weapons tab, and a small tag with the round it will draw shows on its box in the fire phase when it is not standard. (4) the right and left pages' Unit and Weapons tabs (and an open inspector) follow the unit last tapped in the strip (`UI.view`); they were fixed on the unit the game was asking about, so the weapons list looked locked on one unit (the owner: "keeps showing 1 units weapons list even when I switch to another unit"; the cause is my reading, not reproduced; a new question about another unit puts the pages back on it). (5) the phase label at the top: the "fire at a hex?" question had no label of its own and the header read "Movement" in the fire phase (the owner: "According to that picture its still the movement phase"); it now says "Ranged attacks", and any question kind without a label takes its phase's name. PARKED by the owner: firing at a hex as part of the fire phase (any weapon, a to-hit roll, effects only where the weapon or round has one, heat weapons and inferno may light fires): the design is written down as PROJECT_MAP P20 for a higher-level model. NOT answered: why the combat report pops up over the map in the fire phase (it opens when shots resolve; P20 notes it).

### 2026-12-03 - Team-building details: All source, lit rows, Previous / Next unit, packed unit lists, a JUMP chip on the MP widget (REVIEW PENDING (higher-level model))
The owner (2026-12-03), a list of small items. BUILT (web pages only, no engine change): (1) the picker's Source list now starts with "All" (the Library and every linked account in one list; Mordel / MekBay rows and stock Library rows add together; it exists only while an account is linked); (2) a ticked row in an account's list is highlighted (the style only covered the Accounts box before); (3) ticked rows STAY ticked after "Add selected", in the Library and account lists, so the same mech can be added again and again; (4) the unit sheet of a team's unit has "Previous unit" and "Next unit" buttons: they keep the design (as "Use this design" does) and open the neighbouring unit of that team, round the ends; (5) a team's unit list packs its rows closer from 5 units (and again from 9), and the open picker is shorter, so six units show with the picker open (it showed two); (6) the play page's MP / Heat button carries a JUMP chip (red "JUMP ON" while jump mode is on), visible in the compact layout too, where the old "tap: Jump" hint is hidden. Tests: `check_web_ui.py` (lit row, add twice, Previous / Next), `check_web_custom.py` (All first, rows stay ticked). NOT BUILT: "entering the battlefield" options (the owner will hash them out).

### 2026-12-03 - Fire, mines and smoke are kept in the replay record and shown in the Replay tab (REVIEW PENDING (higher-level model))
The owner (2026-12-03): "Keeping track of extra features on the battlefield is needed. Build it." (The Replay tab is the play page's REC layer; there is no separate replay viewer any more.) BUILT: every recorded step carries "fx" = {fires, mines, smoke} (`history.rs` `effects`, the same lists the play questions carry; written only when something is on the board, so records of battles without such rounds are byte-for-byte what they were). `tt_layer.js` `enter` puts the step's list on the map for the draw of a past step and the live list back at the live end; the map redraws its sprites only when the list changes. Test: `check_web_replayfx.py` (a battle played from its seed gets fx written into its steps; the past step shows three sprites, the live end none) and the `ammo_options` test of `effects`. Not built: older saved replays have no fx (they show none); a battle's own fire hexes are not yet a smoke-style "until turn" on the map.

### 2026-12-03 - Fire, minefields and smoke drawn on the map, with moving sprites (REVIEW PENDING (higher-level model))
The owner (2026-12-03): "For the moment, add the sprite and animation for mines and fires." (and: "Eventually we'll need to consider how dynamically we track the board", not built: the board stays read-only in a battle, INTEGRATION__STATE.) BUILT: every play question (and the end of the battle) now carries `effects` = {fires: [hex], mines: [[hex, clusters]], smoke: [[hex, 1 light | 2 heavy]]} (`play_session.rs` `effects_json`; no engine rule changed, the 62 reference battles are untouched). `mapview.js` `setEffects` draws them in a new `fx` layer under the units on the flat map: fire = a pulsing glow, five flickering flame tongues and rising embers; mines = a slowly turning dashed red field, three spiked mines with blinking lights, and a white box with the damage a trigger deals (5 a cluster, p.156), which shrinks to a small red hazard triangle when zoomed out (a hex under about 30 screen pixels); smoke = swelling, rising, fading puffs (darker and more of them when heavy). The tabletop view (`tabletop.js` `setEffects`) already had flame, mine and smoke models; they now switch on from the same set. Redrawn only when the set changes. Test: `check_web_hexfire.py` (effects ride the question, three animated sprites, the count, removal). Not built: sprites in replay pages, burnt ground, a tabletop screenshot check.

### 2026-12-02 - Firing at a hex: a person can aim an Arrow IV or a thunder LRM at any hex (REVIEW PENDING (higher-level model))
The owner (2026-12-02): "Lets get the firing at a hex thing solved next. We're aiming for just being able to fire, and maybe an effect happening with the right weapons." BUILT (`hex_fire.rs`, a person's choice only; no bot fires at a hex): in the Ranged Attack Phase, before the unit target is asked, a person whose unit has an Arrow IV launcher (standard, smoke, inferno or thunder rounds) or an LRM of class 10+ loaded with thunder missiles is asked "fire at a hex?" (the new `hex_fire` question; `BotSet` / `RangedBot` / `Controller::hex_shot`). The page lists the weapon-and-round choices, tints the hexes the launcher can reach (on the board, 7-17 hexes for an Arrow IV or the LRM's own range, inside its firing arc) and takes a tap on one; Fire, or "No hex shot". The shot is its own to-hit roll (Gunnery + the attacker's movement and heat modifiers and firing conditions; an Arrow IV +4 and nothing for range or target, p.182; a thunder missile the -4 immobile-target modifier and its range modifier, p.193), spends the ammunition and the weapon's heat (added to the Heat Phase), and the weapon does not fire at a unit that turn. A hit lands on the hex; a miss scatters half the Margin of Failure (rounded up) on the Scatter Diagram, held inside the firing arc. EFFECT: a standard round is 20 area-effect damage to every unit in the hex and 10 next to it, friend or foe (pp.182-183); smoke, inferno and thunder do what the ammunition entry above says. Up to eight shots per unit per phase. NOT BUILT: distant Arrow IV fire (18+ hexes, lands next turn) at a hex; no hex shot by thunder LRMs below class 10 (they cannot lay mines); the fire screen's heat budget does not yet count a hex shot's heat when it prices the unit shots; fire and minefields are still not drawn on the board. TESTS: two more in `ammo_options.rs` (a hex shot with each round and its effect; out of range refused) and `tests/check_web_hexfire.py` (new, in `run_checks.py`'s website set: a Viking VKG-3A on the real page: the question, the tinted hexes, a shot rolled and in the log, the launcher not offered again).

### 2026-12-02 - The rest of the Core ammunition options: flak, acid, Smoke IV, Inferno IV, Thunder IV and thunder missiles (REVIEW PENDING (higher-level model))
The owner (2026-12-02): "Find all ammo options we don't model yet from Core Rules and get them working." The library's special-munitions section (Core pp.190-193) was walked entry by entry against `ammo.rs`. ALREADY BUILT: standard, Narc-equipped, inferno SRM, Arrow IV homing, armor-piercing, caseless, precision, semi-guided (direct fire), Artemis IV / V, LB-X cluster. NEW, all chosen per bin in a unit's setup (Configure unit) and fired by a person through the ordinary shot choice: (1) FLAK (AC / LAC, p.192): a cluster of the autocannon's rating (the Cluster Hits Table column), 1 point a hit, applied in 5-point groups; no to-hit change; no aimed shot. Flak's Type F bonus matters only against airborne units, which the engine has none of. (2) ACID (AX) SRMs (p.192): -1 on the Cluster Hits Table; each missile is its own group and does 3 points against ballistic-reinforced, ferro-lamellor, laser-reflective or reactive armor with 3+ points left (those armors' rules not applied), else an ordinary 2-point missile (`DamageType::Acid`, `damage_resolution.rs`). MML racks are not offered AX. (3) SMOKE IV (p.190): heavy smoke in the struck hex and the six around it, thinning to light in the End Phase of the next turn and gone the turn after (`Smoke.thin_at`, `smoke::end_phase`). (4) INFERNO IV (p.190): the hex and its ring burn and every unit in them gains 10 heat (outside heat, in the Heat Phase; none for heat-dissipating armor). FIRE is new in the engine (`hex_munitions.rs`, Core pp.123-124): a hex burns for the rest of the game and counts as light smoke; a 'Mech walking through a burning hex gains 2 heat, 5 if it stands in one at the Heat Phase; heat-dissipating armor is immune. Setting woods alight with inferno SRMs (p.123) is NOT built. (5) THUNDER IV and thunder missiles (pp.191, 193): MINEFIELDS are new (`hex_munitions.rs`, p.156): Thunder IV lays a Heavy field (6 damage groupings), a thunder LRM of class 10-15 a Light one (2), class 20 a Medium one (4), under 10 none; fields of one side in a hex combine up to 6; TN 9 / 8 / 7 by density; a unit that enters the hex on the ground, or ends a jump in it, is attacked by every field there (friend or foe): a hit rolls the front Kick Location Table for each grouping (5 points each) and the field loses one grouping. A thunder missile is a missile attack at the hex with the -4 immobile-target modifier, its miss scattering as an artillery cannon's does. LIMITS: (a person could aim these only at a unit's hex when this was written; the next entry, firing at a hex, lifts that); no bot picks any of them (a plan that deals no damage is never chosen; the Arrow IV distant shot is not offered for them); fire and minefields are in the battle log, NOT yet drawn on the board; minefields are always visible (no hidden-information rules); clearing minefields by artillery or a 15-damage missile (p.156) is not built; semi-guided indirect fire still not built; the Arrow IV homing TAG surcharge in BV (errata) still not built. TESTS: `engine/core/tests/ammo_options.rs` (8: flak numbers, acid by armor, smoke thinning, inferno fire and heat, minefield hit and miss, combining, thunder missile TN, and a whole Arrow IV launcher firing each round at a target). The reference battles: see the run noted below.

### 2026-12-02 - Armor types brought to the book (Core pp.201-202), reactive armor built, Jump tint matched to MegaMek (REVIEW PENDING (higher-level model))
The owner (2026-12-02): "Color match jumping. Then get reactive armor working the way it does in the core rules. Then double check that the other armor types in core rules are operating the way they're supposed to. If not then fix them too." RULES from the library (`weapons-equipment-part2.md`, "Structural Components: Armor", pp.201-202), cited by page only. FOUND AND FIXED in `armor_rules.rs`, `damage_resolution.rs`, `attack_resolution.rs`: (1) REACTIVE: the code halved the whole attack (round down, min 1); the book has each armor point absorb TWO points of AE and M damage, a leftover single point still destroying one (5 damage = 3 points). Now so; AE (artillery, homing splash) is its own damage type (`AreaEffect`; before it was filed as Missile). The critical side is built: a critical landing on a reactive armor slot forces a second 2D6, a 2 destroys all armor in the location (front and rear) and deals 1 more point to structure; a location holding only reactive slots rolls once and otherwise transfers; the slots count only while armor is left. (2) BALLISTIC-REINFORCED: same fault (halved); now two points per armor point from DB and M attacks. (3) LASER-REFLECTIVE: energy damage used floor(d/2) pips, so 3 damage destroyed 1 point; now ceil (2 points). Physical, AE, falls and collisions still double. (4) IMPACT-RESISTANT: only physical attacks were handled; falls, collisions and building collapses are a new damage type (`Impact`: falls now use it, before they counted as physical) and are halved rounding down (min 1); physical attacks -1 per 3 or fraction (min 1, no longer raised from 0). (5) ANTI-PENETRATIVE ABLATION: wrongly gave -2 to critical checks (hardened's rule); now a through-armor critical is ignored while armor stands, and armor-piercing checks are negated (as for hardened). (6) THROUGH-ARMOR CRITICALS now ask about the armor standing when the hit was applied (before: after it), and a hit cut to zero by ferro-lamellor cannot make one. (7) The 20-damage piloting roll counts only whole armor points (a half point of hardened armor does not). (8) Magma and hazardous liquid are a new `Hazard` damage type that no armor reacts to (they were filed as ballistic, so ballistic-reinforced armor would have halved them). CHECKED AND ALREADY RIGHT: ferro-lamellor (-1 per 5 or fraction, only while armor stands), hardened (two damage per armor point, -2 TAC while armor stands, -1 running MP, +1 piloting), heat-dissipating (half damage from heat weapons rounded up, no outside heat). NOT BUILT / NOT SETTLED: AX missiles (a 3-point missile against these armors, p.1063 of the Core weapons chapter) do not exist in the engine; stealth armor's p.209 system was not re-checked here; fire-hex heat for heat-dissipating armor (no hex-fire heat in the engine). PAGE: the Jump tint is now MegaMek's red (#ff0000; colour-blind palette unchanged), so Jump (red) and MASC / supercharger (orange) no longer look alike. TESTS: `engine/core/tests/armor_types.rs` (9). REFERENCE BATTLES UPDATED (`--update`, 114 files): the damage-type words in the logs changed (falls now say IMPACT, artillery splash AREA_EFFECT, magma HAZARD) with no change of outcome, and one battle changed on purpose: cov_imp_blue_shield, where laser-reflective armor now loses a point for the odd leftover point of energy damage (Blue ends at 275 instead of 277).

### 2026-12-02 - Engine bug pass 1: MASC / supercharger chosen with the destination, the hazard pop-up above Commit, the laser insulator (REVIEW PENDING (higher-level model))
The owner (2026-12-02): "start working through some of the engine bugs we found" (items 1, 2 and 4 of the list; the rest stays on the list). RULES (library, cited here by page only): MASC and a supercharger each give a Running MP of 2 x Walking MP when they work, both together 2.5 x, rounded up (Core pp.45, 204; the two separate rolls are on the Escalating Failure table, p.180); the roll comes when the movement mode is declared, before the 'Mech moves; MASC's failure damages a random leg, the supercharger's the engine and the supercharger is destroyed (applied at the end of the move; unchanged). Laser insulator: TO:AUE p.134.
(1) MASC / SUPERCHARGER ON THE PLAY PAGE (a person's units only; every bot is unchanged and the 68 reference battles are identical). Before: one yes / no question at the start of every move, rolled at once, so the movement screen could not reach beyond plain running and the systems were switched on whether or not the move needed them. Now: the movement question offers every hex the working systems could reach (`move_view`, `with_boosts`) and says how many systems each needs (`boost` 0 / 1 / 2 on each option, charge, `way` entry and `path`; `boost.systems` = each working system with the number its next roll needs; `boost.run` = the Running MP with 0 / 1 / 2 systems; `run` stays the plain Running MP). The answer names the systems for the move it chose (`"boost": ["masc"]`); naming none leaves the rules' default (lowest number first, MASC on a tie; PLAYER_DECISIONS row 5); a move that needs none rolls none, whatever was named; naming too few or too many, or a system that is not working, is refused in words. Only then are the named systems rolled (`equipment_systems::roll_chosen_boosters`, inside `Screen::movement`); a failure that leaves the chosen move out of reach asks the move again with the plain speed and no second try (`boost_rolled`); the failure damage is applied at the end of the move as before (`Controller::take_boost_failures`, `BotSet::person_boosts`). The old up-front "boost" question is gone from `before_move` (old saved games that contain it will not resume). A hex's need depends on the FACING it ends in (a turn costs MP), so the orange tint marks hexes where EVERY way of ending there needs a system. A prone 'Mech's stand-and-move never boosts (as before).
(2) THE PAGE: hexes that need the systems are tinted MegaMek's own MASC orange (`GUIPreferences` BOARD_MOVE_MASC_COLOR, rgb 248,140,0; Okabe-Ito orange in the colour-blind palette). Tapping Commit on a move with a hazard or a boost no longer toasts at the top of the map: the warning pops up just above the Commit button (the card the hold already used), listing the piloting rolls and terrain hazards and, for a boost, MASC and the supercharger each with its roll number and what a failure costs; when one of two systems is enough, a choice between them (lowest number pre-picked); when both are needed, both listed with no choice. Go makes the move (or hold the button as before). The inspector's old on / off row for MASC became a note.
(3) LASER INSULATOR (TO:AUE p.134): an insulator is mated to a standard laser in its own location (`electronics::attach_laser_insulators`, once per battle): the laser's heat drops by 1 (never below 1; extra insulators add nothing) and `insulated` marks it; an unmodified attack roll of 2 then calls for 2D6 and 8 or more wrecks the laser (`attack_resolution.rs`, the caseless-ammunition rule's pattern). Battle Value keeps its own count. No unit in the library carries an insulator, so no reference battle can show it; the test builds one.
TESTS: `engine/core/tests/boost_choice.rs` (3), a unit test in `equipment_systems.rs` (boosters needed), `engine/core/tests/laser_insulator.rs`, `tests/check_web_boost.py` (new, in `run_checks.py`'s website set: a 'Mech with both systems on the real page; orange tint, pop-up above Commit, choice, both-needed, only the picked system rolled), `tests/check_play.py` (the kitchen game now expects the boost offered on the movement question).
NOT DONE / LEFT FOR THE OWNER: the other layout ideas for the movement screen (bigger Commit, Undo above Cancel, a second mode button beside Commit) are still unruled; our Jump colour (orange, #ff7a3c) and the MASC orange are close, which cannot show together (jump hides walking and running) but MegaMek's jump is RED; the failure check on a re-asked move assumes the player may pick another move at the plain speed (the rules make the roll before moving, so the player would simply have known).

### 2026-12-02 - BattleROM front page, second build: the owner's nit list, linked accounts in the picker, a sturdier online return (REVIEW PENDING (higher-level model))
The owner's nits after the first build went live ("Nit picks that can be fixed the next time a build is published"), all built: (1) the title bar's right corner holds the lockup: the logo as tall as four lines of words (BattleROM / Research. / Observe. / Meddle., the last in a whimsical italic system script face), Menu and the ALPHA / DEMO tag at the left. (2) The action bar's spare slot is "Preview map" on a phone's Map tab (the Ready button wins whenever a lobby is open; `drawSpare` in lab.js, `lab_online.js` status). (3) The Add units picker sits at the top of the column of the team it adds to, as wide as that team's panel (each team is a `.tcol` column; the picker moves with the team; `placePicker`). (4) Abandoned game: the Lab goes to `play.html?resume=1&back=1` and the game page shows a one-time "Welcome back" card with a way to the main menu. (5) A team that lost every unit in a game that goes on is told once ("Your team is out", keep watching or leave): in games with several people; a person against bots gets "Battle over" as before. (6) ACCOUNTS: two sections in the Accounts box (Mordel.Net key; MekBay user id), both active at once, each with its own Link / Refresh now / Forget; both load by themselves when the page opens, at most once a day each (the saved list at once); the linked accounts are a Source in the Add units picker (Library, Mordel.Net my mechs, MekBay my custom units, MekBay my saved forces); searching all of Mordel.Net is OFF (only the player's own mechs, owner=me); one Mordel unit can be added by its number or its pasted web address (`ut=` and `id=`); the form of the address comes from the owner's example `tro.php?a=vt&ut=bm&id=100355`. (7) ONLINE RETURN ("I can escape too easily manually and can't get back"): the game page saves at once in an online game and records how many of the other player's events it applied; the Lab's lobby shows "Return to game" in the spare slot when the game page is gone, opens a new page that resumes the game from this browser's save, rewinds the connection to that count (`OnlinePeer.rewindTo`; the other side keeps every event it sent) and goes on; the game page can no longer be left by accident (the browser asks before it closes; the menu's Lab item switches to the lobby tab instead of navigating away); an online save is never resumed as a local game (Menu Resume and the automatic resume skip it). FOUND BY THE CHECK and fixed (it affected any online save): this player's answer was written to the save when the button was pressed, ahead of look-up queries still waiting in the online queue, so the saved list was out of engine order and the engine refused it; it is now written when the engine takes it (`api1`). The two machines now compare the game's own question number after a return (`gseq`, `seqBase`), and the first question after a return is not fingerprint-compared. TESTS: `check_web_custom.py` rewritten for the new Accounts box and picker (56 checks: link, source, add, reload, add-one-by-address, both at once, start-up without asking, Refresh now per account, forget); `check_web_online.py` now closes Dana's game page in the middle of the battle, returns through the lobby and compares the two battles to the end; `check_web_ui.py` (picker in its column, the lockup, the phone's Preview map). NOT BUILT: observer seats (engine), "Trust but verify" button, the paranoia check (both in `INTEGRATION__BATTLEROM_UI.md` Sections 11 and 12), Viewer playback speed, the long-press demo, phone passes for Options and Results, the real logo, and "Combat Lab" / "Meddle" clean-up. Check on a real pair of devices: Return to game after the browser drops the game tab (and what a phone does when the screen is off), the lost-event window (an answer saved but not sent), and that the lobby's connection survives the old game page's listeners.

### 2026-12-02 - The BattleROM front page: a new frame for the Lab's pages, no new capabilities (REVIEW PENDING (higher-level model))
The owner (2026-12-02): "We're not building new capabilities. We're taking what we can already do, rebranding them and rearranging the UI so that work flow is smoother", in the SL-HIS Light look, played straight; "make it live" after the preview. The guard was a feature checklist first (`INTEGRATION__BATTLEROM_UI_CHECKLIST.md`: what each part does, why, where it is wired, which check covers it); the build is EDITS to the Lab's real files (`index.html`, `lab.css`, `lab.js`, `lab_online.js`), not the mockup (`reference_art/battlerom_ui/battlerom_setup_layout.html`, `battlerom_start_flow.html`). WHAT CHANGED: (1) frame: Menu and a logo placeholder at the left, "BattleROM" and the slogan in the middle, the ALPHA / DEMO tag at the right; four tabs (Units, Map, Options, Results); one scrolling page; a FIXED action bar on every tab: Host / Join, a spare slot (the lobby's Ready button once connected), Play / Run (centre, bigger, press and hold 650 ms with a fill like the Viewer's commit button; "Run N" for bots, "Play" with a Human team, "Watch" when only an empty Human team is there), Runs (greys out and shows 1 with a Human team), Estimate; the estimate, board and error lines and the name and Runs boxes sit above it (the boxes float, so a short landscape screen keeps its page). (2) Units: one team at a time on a narrow screen, all side by side on a wide one; team chips and arrows (the right arrow at the last team is a plus that adds a team); Remove team; "Add unit" opens the old Unit Browser as a top sheet (the picker) over the force list; press and hold a unit row for its details and editor (the row tints while held, and a short tap says once per visit that holding does something); an empty bot team is left out of the game when it starts. (3) The Menu holds Resume game, Open game file, Open run file, Save run, Accounts and custom units, Suggestion / bug report (the Menu button flashes on a crash), About. (4) Map: on a phone a "Preview map" button opens the chosen map as a sheet. (5) Results: a battle opens the Viewer (a layer over the window with a Back button; it shows `play.html?replay=1`, the REC layer, with its log open) instead of the Replay tab. (6) An abandoned game comes back by itself: the first page of a visit with a game kept in the browser (`bm_save`) goes straight into it (`location.replace`, once per tab session; a link with a query and the demo are left alone). (7) ENDED: the floating windows, "Reset layout", the column grips and the browser's size memory (194 lines of dead window code removed), the reload at 900 px width (it would have dropped an online lobby when a phone turned). Fixed in passing: the phone could not scroll to the team boxes or the custom-units login fields (the page had scrolling turned off and nested scroll areas; there is now one scroller between fixed bars). ONLINE: the lock on the team count moved with the layout (no adding or removing teams in a lobby, the page shows the player's own team); the Ready button moved from Host / Join to the spare slot. TESTS: `check_web_ui.py` (grip check replaced by the chip / Remove team / picker / Play-or-Run / hold / auto-resume / Viewer checks), `check_web_online.py` (Ready from the spare slot, the team lock), `check_web_custom.py` (the Menu). `tools/make_lab_demo.py` got `--no-autorun` and its banner now says hold the Run button. NOT BUILT (D's wishlist, 2026-12-02): observer seats (the engine refuses a team with no units, so the "Watch" label has nothing behind it yet), a Viewer playback speed, pausing between bots, the fuller lobby, the long-press demo, phone passes for the Accounts dialog and the Options and Results pages, the real logo. Check: a real phone (scrolling, the picker height, landscape, the Menu and the bar), the iPhone safe areas, and that "Resume game" and the automatic resume agree when a game ends.

### 2026-12-02 - Saved forces from MekBay (C2): a force's units and pilots onto a team (REVIEW PENDING (higher-level model))
The owner: "start studying the force list problem then. We'll try to get that added in before publishing." STUDY (MekBay `next` source + the real server, read-only, the owner's id): a saved force is `listForces` (`forceList`: summaries; pages by `nextCursor` + `nextTimestamp` sent back as `afterInstanceId` / `afterTimestamp`) and `getForce` (`forceData`: `data`, `owned`). A record: `version 2`, `type "cbt"` (Alpha Strike is "as"), `units[]` ({id "~u"+22 chars, uuid = the unit's catalog UUID as 22 base64url characters (16 bytes), optional `customDesign` index, `crew[]` (a seat list, null = empty seat; a person {id, name?, g?, p?}, defaults gunnery 4 / piloting 5, which are omitted), `destroyed?`, `state?` (battle damage)}), `groups[]` (`unitIndices`), `customDesigns` ({encoding "deflate", data = base64 of zlib-deflated JSON [{uuid, format, source}], previews}), `cbt: {r}`. A stock unit has NO name, chassis or MUL id in the record: only its UUID. MekBay's catalog is public (`next.mekbay.com/online-assets/generated/units.zip`, 10,213 units, 36 MB, MegaMek's data; each file carries its own `uuid:` line; `unit-summaries.json` has chassis, model, tons) but sends no CORS headers, so a page cannot read it. BUILT: `tools/make_mekbay_units.py` makes `engine/lab/web/mekbay_units.json` (267 KB, 4,305 'Mech UUIDs: [uuid, "Chassis Model", tons]; loaded only when a force is read; re-run it when MekBay's catalog changes); `custom_units.js` gets "MekBay: my saved forces" in the Custom units box: the list (CBT forces only, Alpha Strike counted and left out, name / unit count / BV / date), then Add reads the force (`getForce`), turns each stock UUID into a name through the table and the name into the Lab's own unit (the weight breaks a tie), reads a custom design from the record itself, and puts every unit on the team with its pilot's skills (the first filled seat of `crew`); what cannot be added is named in the notes (a UUID the table lacks, a name the Lab lacks, a design that is not a 'Mech, a unit marked destroyed is added at full strength with a note). Of 4,305 MekBay 'Mech files, 3,428 match a unit of the Lab's list by name alone (no disagreement with the file-name method); 877 are units the Lab's pack does not have, and they are reported by name. TRIED FOR REAL: the actual Lab page against the owner's account listed his one saved force (an unnamed force with one custom design, a tripod) and added it ("Asymptote III-IS Mpulse iJ", 100 t, Battle Value 3049 here), engine notes shown. TRIED FOR REAL WITH STOCK UNITS too (2026-12-02, the owner saved "The 16th Rasalhague Dominion Avatars", 4 stock units): 3 added through the table with their pilots' skills (Catapult CPLT-C1 4/5, Sling SL-1G 2/7, Wendigo A 4/5); the 4th, a CattleMaster CTL-3R2 'Hunter' IndustrialMech, is named in the notes as not in the Lab's unit list. A stock unit with a pilot's skills is also tested against the scripted server (`tests/check_web_custom.py` section 6: two list pages, an Alpha Strike force, stock units through the table with skills 3/4 and defaults, a custom design from the record, an unknown UUID, every connection closed): ask the owner to save a force with stock 'Mechs and a skilled pilot on MekBay to try it. Not built: version 1 (old format) forces, vehicles, ProtoMechs and Alpha Strike, a multi-seat unit's second seat, battle damage, formations; MekBay's tie to the Lab's names for units the Lab renamed. The table copies only facts (UUIDs, names, weights) from MekBay's catalog (MegaMek data), no unit file; credited in `CREDITS.md`.

### 2026-12-02 - Custom units from MekBay (C1): read from MekBay's source, tried on its live server with the owner's account (REVIEW PENDING (higher-level model))
Drake (MekBay's author) blessed the idea but cannot help (neutrality), so the protocol came from reading MekBay's public source (branch `next`; `ws.service.ts`, `custom-unit-sync.service.ts`, `models/custom-design-policy.ts`, `utils/sha1.util.ts`; GPL, nothing copied). `custom_units.js` gains a third source in the Custom units box, "MekBay: my custom units": the player's MekBay user id (a client-made UUID, the only thing MekBay checks, so it works like a password: the box says so; kept in this browser, sent only to mekbay.com) is registered on `wss://mekbay.com/ws` (`register`: protocol 2, forcePersistenceRevision 2, a session id and request id on every message, `accountUuid` on every request, 40 ms between requests), `listCustomUnits` is read page by page (cursor), `getCustomUnits` asks for designs 20 at a time and asks again for what the reply leaves in `remaining`; a design's `data` is base64 of zlib-deflated UTF-8 text, inflated with the browser's `DecompressionStream("deflate")` and checked against its `hash` (SHA-1, base64url); deleted units are not asked for; vehicle designs (.blk) and designs that fail the check are left out with the reason; units are cached by hash in IndexedDB; the connection is closed as soon as the list is done, so the page never holds a second session on the account. Replies are matched by `requestId` (their `action` words are `customUnitsList` and `customUnitBatch`, found by asking the real server). TRIED FOR REAL (2026-12-02, the owner's id, Chromium through the proxy, read-only): register -> `userState` + `lobbyResumeResult` pushes; the list answered; "Testing 123" (a 40-ton biped the owner made on MekBay) came back in `customUnitBatch`, inflated, hash matched, the engine reads it and plays it (3 battles against an Atlas, no crash), and the real Lab page listed and added it (Battle Value 1115). The server also answered from other page origins (play.battlerom.com), so it does not appear to check where a page came from (not proven for every origin; about:blank was not tried to a result). `tests/check_web_custom.py` section 5 stands a scripted server in for MekBay (two list pages, `remaining`, a deleted unit, a vehicle, a failed hash, closing the connection). Not known: whether a second session registered under the same id disturbs the player's own open MekBay tab (nothing in the client suggests it; keep the warning); MekBay's real `appVersion` / `buildBranch` values (this page says what it is and was accepted); the custom-unit sync exists only on `next` and may change before it reaches the main site. Not built (C2): saved forces. A force names stock units by catalog UUID (no names, no MUL id) and carries the whole battle state; reading one needs MekBay's UUID-to-name catalog first.

### 2026-12-01 - Custom units on the Lab page: your own .mtf files and your Mordel.Net units, on a phone too (REVIEW PENDING (higher-level model))
The owner (2026-12-01): "Phones need custom mechs." Three sources were planned: (A) files on the device, (B) Mordel.Net through each player's own API key (Mordel's owner published the REST API for this: https://www.mordel.net/documentation.php?a=api&s=start), (C) a MekBay account's units. A and B are built; C waits for the MegaMek team (the owner is asking Drake; MekBay's server is undocumented, its user id is the only secret, and custom units / cloud forces exist only on its `next` branch). WHAT: a custom unit is a unit file carried INSIDE the team entry (`id "custom:<source>"`, the text in `mtf`, a `custom` mark and `src`), the same way an edited unit is, so it is saved with the team, sent in the setup (a saved run holds it) and traded by the online lobby (`lab_online.js` sends the setup), so both browsers play the identical text; nothing is written anywhere, so it works in the website and on a phone. `engine/lab/web/custom_units.js` (new): the Custom units box on the Units tab (a "Custom units..." button beside From file...): the key (kept in this browser only, sent only to www.mordel.net in the X-API-Key header, never in an address; the API allows calls from any page, so nothing passes through the relay), "Mine" (`owner=me`, every privacy level) or "All Mordel.Net mechs", a list fetched once (`type=bm,im` pages of 1000; the API has no name search) and cached in IndexedDB, a name and tons filter, and Add selected: each unit's MegaMek file (`/units/{type}/{id}/files/megamek`, 1 point of the key's 120 a minute) is fetched, cached by its update time, read by the engine (`unit_eval`: Battle Value, warnings) and put on the team; a 429 answer is waited out as the API says; Battle Value that differs from Mordel's by more than 2% is noted. FrankenMechs (HTTP 422), combat vehicles and ProtoMechs (.blk) are not played and are skipped with the reason. `lab.js`: `modifiedEntry` takes a `custom` mark (no "(modified)" in the name; the mark rides in `setup()` as `custom: <source>` and back through `applySetup` / `restore`); `addFiles` falls back to a custom unit when the page cannot copy a file (the website, a phone); the file picker no longer filters on `.mtf` (phone pickers grey it out). Registered in `main.rs` (`PAGES` 17), `build_web_lab.py`, `publish_web_lab.py`, `index.html`, `lab.css`. `tests/check_web_custom.py` (new, in `run_checks.py` web level): a scripted Mordel (key in the header and never in an address, `type=bm,im` and `owner=me`, a 429 waited out, the list cached across a reload), two units added with Battle Value and their own names, kept after a reload, carried in the setup to a second page, played by the browser engine, a picked file, a broken file answered in words, Forget key. Tried by hand with the owner's real key (250 units; Drudge [BASE], A3 and B6 (iHGauss) downloaded and played against an Atlas: parsed, no crash). Not done: Battle Value cross-check against Mordel on many units, the unit sheet's editor on a custom unit (opens as a modified unit; untested), saved forces from either site, MekBay (C), a zip of files, `.blk` vehicles.

### 2026-12-01 - Online play after the first real test (PC host, phone guest): lost-message resend, an online log, ?relay=off (REVIEW PENDING (higher-level model))
The owner's first real test (PC over Wi-Fi, phone on mobile data): the room code worked and the game ran to the end of turn 1's fire phase, then both sides waited. The two saved games showed the phone had Thunder's last "preview" query but not Thunder's answer; the PC had answered and gone on to turn 2. Cause not proven (a message lost with the connection still "open", or the phone stuck applying the query). `online.js`: `OnlinePeer.resync()` asks the other machine to send again everything after the last event held; `play.js` `remoteWait` calls it every 4 s while waiting for the other player (repeats are dropped by number, so it is harmless). NEW record of the connection: `OnlinePeer.note()` keeps the last 4000 lines (sends, receives, skipped repeats, syncs, state changes, every question asked here, every event applied); Menu, Online, "Download the online log" (`onlineLogDownload`) saves it, with the desync fingerprint, as `online_log_NAME.json`. `?relay=off` (online.js `relayUrl`) means no relay, the long codes; `tests/check_web_online.py` uses it for its long-code case (once the live relay was the default, that case used the real relay). `remoteWait` split into `remoteWait` and `remoteLoop` (one `loop()` after). Reconnect findings from the same test are in PROJECT_MAP Section 4 (a Leave ends the game; no resume; no cue when the other player waits for Ready). Checks 3 of 3. NOT proven on devices: that the resend cures the stall (the next stall's log will say).

### 2026-12-01 - Cloudflare: the room-code relay is live at play.battlerom.com (the owner: "start on dealing with cloudflare")
The owner gave a short-lived "Edit Cloudflare Workers" token through the secure form (to be deleted by him afterwards); Claude deployed `online_relay/` with wrangler to his Cloudflare account (worker `battlerom-relay`, Durable Object `RoomDO`, SQLite class, free plan) and set the account's workers.dev name to `battlerom`. Tested live: create room, fetch offer, post answer, fetch answer, CORS preflight, 404 for an unknown room. The owner registered `battlerom.com` (his first domain was a typo, `battllerom.com`, also on the account and unused); `wrangler.toml` now serves the worker from `play.battlerom.com` (the `routes` line must sit above the tables) and `DEFAULT_RELAY` in `engine/lab/web/online.js` is that address (the workers.dev address still works). Checks 3 of 3 (page-only change). Traffic note: only connection set-up goes through the relay (about 5 to 100 requests a game against 100,000 a day); the game itself is browser to browser. TURN (Cloudflare, 1,000 GB a month free, shared with the SFU; sources disagree whether TURN alone gets it) is not built; add it only if a real test shows players who cannot connect directly. Still open: a real two-device room-code test, the reconnect resend, and the `BattleROM/BattleROM` GitHub repo (the Claude GitHub App is not yet on that organization).

### 2026-12-01 - Published: online play fixes, short-code relay client, jump entry (the owner: wait for checks and publishing, then Cloudflare)
Main at PR 360 (7 of 7 checks, 62 reference battles unchanged) went to github.com/Logajam/battletech-combat-lab (`publish_public.py --push`) and the site to gh-pages (`publish_web_lab.py --push`). The relay (`online_relay/`) is NOT online yet, so the site still shows the long codes; next: put it on Cloudflare (the owner's choice of way is open: he runs `npx wrangler deploy`, or gives a short-lived API token through the secure form and Claude deploys), then set `DEFAULT_RELAY` in `online.js` and publish again.

### 2026-12-01 - Online play after the owner's first test: drift fixes, a short room code, and entering the board by jumping (REVIEW PENDING (higher-level model))
The owner's first online test: the connection worked; the codes were long and a pasted link opens inside Discord / Messenger; the two games drifted apart ("both teams waiting for the other"); and a 'Mech may use its jump MP to enter the battlefield on the first turn (not allowed). (1) DRIFT: `play.js` `api()` now sends a person's queries and answer through ONE line (`ENGINE_LINE`): each goes to the engine when the one before has finished and is sent to the other machine only if the engine took it (the browser engine, `engine.js` `query()`, refuses a query while another is being answered, so two quick taps used to run on the other machine but not here, and a late query could reach the wrong question); and every question's fingerprint is compared between the machines (`syncCheck`, `fpCompare`): a difference shows "The two games have drifted apart" with the question number instead of both sides waiting. The cause is Claude's reading, NOT confirmed against the owner's game: no log of it exists. (2) SHORT CODES: new `online_relay/` (`handler.js` the logic, `worker.js` a Cloudflare Worker with a Durable Object per room, `wrangler.toml`, `dev_server.js` the same logic as a local server, README with the deploy steps); `online.js` uses it when an address is set (`DEFAULT_RELAY`, or `?relay=`): the host sees a 5-character room code, the guest types it, the codes travel through the relay, nothing is pasted; with no relay (today: the owner has not put it on Cloudflare) the long codes work as before (a pasted long code or the old flow still connects). `tests/check_web_online.py` now connects once with long codes and plays the game with a room code through `dev_server.js`; the Cloudflare Worker wrapper itself is untested here. (3) JUMP ENTRY: `move_options.rs` `entry_options` adds Jump entries (the off-map hex is the first hex of the jump: the edge hex, or any hex the rest of the jump reaches from it, any facing; Core p.224); test `core/tests/jump_entry.rs` (a Black Hawk walking on, with `DEPLOYMENT_PLACED` false: 480 Jump entries offered, one taken and accepted). The 62 reference battles are unchanged (no walk-on jumpers there) and six walk-on battles with bots ran without a crash. Bug-report items from the same messages are in PROJECT_MAP Section 4 (supercharger / MASC MP and orange tint, the movement screen layout ideas).

### 2026-12-01 - Published: online play, the Strike changes and everything since PR 355 (the owner: "this is a build and publish task")
Main at PR 359 went to github.com/Logajam/battletech-combat-lab (`publish_public.py --push`, one sync commit on top of the published history, no private paths or personal emails left) and the site to its gh-pages branch (`publish_web_lab.py --push`, 29 files, 24.3 MB, forced update). Not reachable from this container, so the live page was not opened: the two-browser test (`check_web_online.py`) ran against the same build. Online play across the real internet is untried. The zip download button is not built yet.

### 2026-12-01 - Online play, step 2: connection, lobby and the lockstep game in the browser (REVIEW PENDING (higher-level model))
The owner: "this is a build and publish task". NEW `engine/lab/web/online.js` (the connection: a WebRTC data channel, codes pasted or opened from a link `index.html?join=CODE`, Cloudflare's public STUN (Google's as a spare), numbered game events kept and resent after a reconnect, the connect window), `lab_online.js` (the lobby, rows O1-O9 of UI_DECISION_HOMES 9a: a user name line and ONE "Play online" button on the Units tab; the host's page owns the shared setup and sends it whenever it changes, the guest's page sends its own team; slot 0 is the host's team, slot 1 the guest's on BOTH machines; the other player's team and (for the guest) the Map / Options pages are locked; any edit clears both Ready marks; Ready sends a commit, both then reveal a random number and the seed is the two combined; the host sends the final setup, both hand it to the play page), and in `play.js` the router: the play page (opened at the first Ready as `play.html?online=1`, the Lab tab keeps the connection through `window.opener.__online`) plays the WHOLE battle with both teams Human; a question about my team is answered by me and the answer plus my state-changing queries are sent (`sendGame`); a question about the other team shows read-only ("Waiting for NAME") and `remoteWait` feeds the engine their answers; the Menu has an Online section (state, Reconnect, Leave). The engine and the wasm are unchanged (the earlier `seat_link.rs` is the engine-side proof of the idea). TEST `tests/check_web_online.py` (in `run_checks.py`'s web checks): two browsers connect over the loopback, fill their teams, press Ready and play one battle; each page is asked only about its own team, and the two battle logs (1191 lines) and final units are identical. Checks: 6 of 7 in the full run; the 7th, this test, failed there because the scripted player crashed on a physical question with no attacks (`r.kinds[0]`), a test-script bug, and passed alone after the fix (the lobby's random numbers are now fixed in the test, so a failure repeats). A first version of the test passed for the wrong reason (nothing marked a question as the other team's, so both pages answered everything with the same script); the test now checks which team each page was asked about. NOT TESTED (no second device or STUN server here): a real connection over the internet, a dropped and resent connection (the resend code is written, not exercised), pop-up blocking on the second player's Ready (the window opens from the click). KNOWN LIMITS: the other player's weapon plans (queries) reach the opponent's machine as they are made; no commit-then-reveal for fire declarations yet; reloading the play page loses the game (the Lab tab must stay open); one team per player; no relay for networks that block a direct link (a Cloudflare Worker is the plan, PROJECT_MAP P6).

### 2026-12-01 - Online play, step 1: two seats at one game, engine side (REVIEW PENDING (higher-level model))
The owner: "going multiplayer online is our next actual goal" (P6). New `engine/core/src/seat_link.rs` (`SeatLink`, the `Net` trait, `seat_link::pair()` for tests and local play) and the test `engine/core/tests/seat_link.rs`. LOCKSTEP: each machine runs the whole battle (same setup, seed, engine) with BOTH teams human; `SeatLink` sends a question about MY team to my screen and relays my answer (and my state-changing queries, not the page's "history" look) to the other machine; a question about THEIR team reaches my screen marked `"remote": true` and the battle waits for the answer that comes over the `Net`. The engine is deterministic, so both machines see the same questions in the same order. TEST: two threads play the 2 v 2 mirror on seed 5 with a scripted person each; both end with the same winner, turns, destroyed, units, decisions, replay record and order list, and each screen was asked only about its own team (the other team's questions arrived marked remote). `ask_with` and the engine were NOT changed: no reference battle can differ (a new module only). NOT YET (next steps): the browser side (the play worker's wait must also listen to the network; `engine/wasm`, `play.js` read-only view for `remote` questions), the connection (WebRTC with a pasted code, Cloudflare STUN; later a Worker relay), commit-then-reveal for simultaneous declarations, a shared dice seed from both sides, an engine-version check at connect, reconnecting by resending the order list. KNOWN LIMIT: while the other player's question waits, only that player's answers are listened for, so this page's own queries (REC history) wait until it is its turn again.

### 2026-12-01 - Alpha Strike!!! sends the weapons the primary target cannot take to the best secondary targets (REVIEW PENDING (higher-level model))
The owner: "Third tier should look for the best secondary targets for all weapons that can't engage the primary target. If they dont have a firing solution the don't fire." `play.js` `alphaSecondaries` (after the third press's twist the page asks for the preview again, so the other targets are secondary targets with their +1, then every weapon the primary did not take goes to the enemy where it is worth the most expected damage, among those it can see, reach and bear on, with the twist chosen; none = it stays off); `dropAlphaSecondaries` takes those weapons off again on the next press (back to Strike). Tried on his saved game with a second enemy: with real previews no weapon had an arc on the second target (nothing assigned, as asked); with the arcs of that target forced open the four front weapons went to it and the anti-missile system (no shot) stayed off.

### 2026-12-01 - Strike picks only weapons that can bear on the target (REVIEW PENDING (higher-level model))
The owner (Atlas against a Hunchback, his saved game): Strike added a rear-mounted medium pulse laser with no arc on the target; Alpha Strike! took every weapon, rear ones included; Alpha Strike!!! (the third press) was right, by accident. `play.js` `strikePick` and `alphaTwist` now keep only weapons whose firing arc holds the target's hex (`bears`: as the unit stands for Strike and Alpha Strike!, with any twist or flip for the third press); a row with no arc list still counts. On his save: Strike = Gauss, LRM-20, one ER Large Laser (the heat cap leaves out the second); Alpha Strike! and the third press = the four front weapons, no rear lasers.

### 2026-12-01 - Published: public source and the website (the owner: "merge to main and publish on the live website")
Main at PR 355 (the play page flaws batches 1 and 2, sprites in 2D, weapon layout, torso twist arrows, ghost preview; 7 of 7 checks, 62 reference battles unchanged) went to github.com/Logajam/battletech-combat-lab (`publish_public.py --push`) and the site to its gh-pages branch (`publish_web_lab.py --push`): https://logajam.github.io/battletech-combat-lab/ . Not checked from here: this container cannot reach the live address.

### 2026-12-01 - Movement: a ghost of the unit previews the destination and facing (REVIEW PENDING (higher-level model))
The owner: "When placing waypoints a ghost version of the unit should preview at that location in the currently selected facing." `engine/lab/web/play.js` (`ghostSpot`, `drawGhost` for the flat map; `syncTabletop` adds one more entry, `ghost: true`, to the tabletop's unit list) and `tabletop.js` (a ghost entry is drawn see-through, without the front stripes). The ghost stands on the chosen destination, else the last waypoint, in the facing picked (the unit's own facing until one is). It is not drawn on the unit's own hex. Not done: the camera does not move to show a destination that is off the screen.

### 2026-12-01 - Manual torso twist: both arrows, and big enough to see (REVIEW PENDING (higher-level model))
The owner, looking at a human Atlas in the fire phase: "I did not see arrows around the base of the active mech to activate a manual torso twist." Two causes. (1) The arrows were drawn at the hex's own size, a dozen pixels with the camera far back (a long shot); `drawTwistArrows` now sizes them as if the hex were at least 38 px across its radius (up to 6x) and keeps them against the hex. (2) The engine offered only the twists that give this target DIFFERENT arcs: `arcs::arc_keys` drops an action whose arcs match an earlier one, so a twist that changes nothing for this target had no arrow (the Atlas got only the left twist). `DeclCtx` has a new field `arc_extra` (the dropped actions; the bots never read it, so their play does not change), `decl_req_json` adds them to the `twists` list with the same `out` weapons, and a person's `twist` answer for one of them stands for the choice with the same arcs and applies the twist asked for. Files: `engine/core/src/attack_resolution.rs`, `play_session.rs`, `engine/lab/web/play.js`. Reference battles must stay unchanged (no `--update`). THEN (the owner: "They should be using the same style of arrow used for facing changes"): the twist arrows are now drawn by `arrowRing`, the turn arrows' own routine (amber, one per way the torso may point, the black arrow where the torso points now; tapping the body's facing, when twisted, gives the automatic choice back); `arrowRing` also grows its arrows when the camera is far back, so the turn arrows are never a speck either.

### 2026-12-01 - Play page: MegaMek sprites in the flat map, the weapon layout's room (REVIEW PENDING (higher-level model))
The owner: "Weapon layout. Also sprites should be used in 2d mode too." `engine/lab/web/play.js` only. (a) SPRITES IN 2D: `drawUnits` draws the same picture the tabletop view uses (exact model in `sprites/` by `spritemap.js`, else the chassis, else the packed `mechsprites.js` set) as an SVG image turned to the unit's facing (`SPRITE_FACE`); the two script files load the first time the flat map is drawn and the map redraws when they are in; a unit with no picture keeps the plain stand-in figure. (b) WEAPON LAYOUT (`placeOverlay`): columns are never narrower, nor rows lower, than the boxes (they overlapped on a PC window), as far as five columns fit; the head row and the centre-torso row stand a gap away from the middle that grows with the box scale, so the middle stays free for the target. READ AS: the layout leaves room in its centre; if the owner meant the camera should centre the target in the middle of the layout, that is not built (the fire phase still frames attacker and target together). The Change Record's earlier screenshots used the flat view with its stand-in figures; screenshots now use `view=3d` or the sprites.

### 2026-12-01 - PLAY PAGE FLAWS LIST (P18), second batch: the inspector's five tabs, the unit card, proportional buttons (REVIEW PENDING (higher-level model))
The owner: "Start the other items, fix the .js please." His original message of 2026-11-29 is kept word for word in `INTEGRATION__UI_FLAWS_2026-11-29.md` (found in the session that wrote P18; he asked to see what he had said). Files: `engine/lab/web/play.js`, `play.html`; tests `check_web_play.py`, `check_web_tabletop.py`, `play_page_visual.js`. (a) THE INSPECTOR HAS FIVE TABS: Context (the hex and its objects, each a button: choosing one makes it the subject of the other tabs and, in the attack phases, the target), Summary (the unit's numbers, weapons, equipment, heat), Armor (the pips), Crits (the critical slots), Actions (what can be done now and the declared attacks with their to-hit numbers, the page the caller asked for first). Every older call that opened a page by its old name (`Hex`, `Unit`, `Target`, `Heat`, `Move`, `Weapons`, `To-hit`, `Attack`) lands on the matching new tab; `Options` shows as a sixth tab only when opened. The wings keep their quick pages. The two checks that named the old tabs now name the new ones (`Summary`, `Actions`, the pips under `Armor`). (b) P18 item 10, THE EXPANDED PLACARD: a card at the top right of the map area for the unit last clicked (else the active one): pilot, move, heat, armour and structure with bars, state and facing; a tap folds or opens it, a long press opens the Summary; open to begin with on landscape / PC, folded on a phone held upright. (c) P18 item 5, BUTTONS PROPORTIONAL TO THE SCREEN: the action bar grows with the window from 1x (a phone-sized window) to 1.6x. (d) `tests/play_page_visual.js` repaired (Place is the Commit button; the first mover is picked by the page); it plays a whole game, so it takes many minutes. KNOWN, NOT FIXED: the Inspect button of the Last line stays drawn over the open inspector (the REC layer keeps it on top of its panel); P18 item 4 (selected unit and target kept on the map) and the weapons ring's room for the target in the middle have no change beyond the camera centring of batch 1; the Strike fix of batch 1 was not tried on an Asymptote itself.

### 2026-12-01 - PLAY PAGE FLAWS LIST (P18), first batch cleared (REVIEW PENDING (higher-level model))
The owner: "Pull up the UI flaws list. Time to start clearing them." Files: `engine/lab/web/play.js`, `play.html`, `mapview.js`, `tabletop.js` (page code only; no engine change). Done, by P18 item number: (1) the action bar (heat / MP, Commit, Undo, Clear) floats at the bottom of the MAP area in every orientation (it was in the corners of the side panels in landscape / PC); (2) landscape / PC: the wings start OPEN, and in that layout they are columns of the two side panels instead of sheets over the map (a tap on the map no longer closes them; a phase change keeps them); (3) the clear map area is half the screen's width (each side panel a quarter, 168 px at least); (6) the map controls (zoom, fit, tilt) sit behind one gear button, open to begin with, the choice remembered; (7) W A S D pan the map (held keys, smooth, 3D and flat); (8) Strike / Alpha Strike sits above Commit (it was beside the heat display, the owner 2026-11-27); (9) the inspector's pages are at most 520 px wide; (11) the CURRENT facing is a black arrow among the turn arrows (not a button); (12) already there (the torso-twist arrows of 2026-11-27); (13) the firing-arc lines are thin, dashed, half see-through, no dark halo (read as "draw only the edges of the side arcs": the four lines are the edges); (14) Strike picked 2 of 4 medium lasers on an Asymptote because the pick clamped the unit's heat at zero BEFORE adding weapon heat, throwing spare heat sinks away; it now adds first and clamps at the end; (15) a fall or damage in the movement phase opens the combat-report pop-up with the lines that led up to it (the piloting roll and its cause). CAMERA: a centre or framing move now glides in a quarter of a second (3D and flat), any hand on the camera stops the glide; a tapped hex or unit becomes the new centre (not in the fire phase, which frames attacker and target). ALSO FIXED: the combat report opened with "Nothing to report yet" after the first redraw (its lines were cleared on opening; they are now cleared on closing). NOT DONE: (4) selected unit and target kept on the map in every orientation (the fire phase already frames both; nothing new), (5) buttons that scale with the screen and the weapons layout's room for the target, (10) the expanded placard, the INSPECTOR rework to five tabs, and the 3D-map items that need the owner's eye (P10 goal list). Checked: `run_checks.py` (pages level), screenshots at 1366x768, 844x390 and 390x780. `tests/play_page_visual.js` is out of date (it taps `place` and `pick-unit`, which no longer exist) and needs repairing before it can be used for before / after pictures.

### 2026-12-01 - Ideas list: P19 THE ORACLE, play out the game from here (docs only)
The owner: from a game position, hand both sides to bots and play it out many times; for a player, a fast read of their odds (choose the bots and the number of simulations) or a per-turn graph of win ratio; the same feature would let a check start from a constructed, feature-dense human-v-human position. His call: ideas list, not built now. Saved as PROJECT_MAP P19 (with how it fits P15 / P4, the Gladiator-and-Princess-only limit, and the open questions); the P15 wish list now points to it. No code, no tests run: docs only.

### 2026-12-01 - run_checks.py: the BV-against-MegaMek check runs only when Battle Value files change (docs and test tooling)
The owner: "Could cut out the BV vs megamek test unless we're actually messing with that system. Its a non critical feature." `tests/run_checks.py` now runs `check_bv_megamek.py` (about 2.5 minutes) only when a changed file is `battle_value.rs`, `mtf_parser.rs`, `mech_state.rs`, `equipment.rs`, anything in `mechsim/`, `engine/reference/megamek_bv.tsv` or the check itself, or when `--bv` is given; `--full` no longer includes it. Otherwise it prints "NOTE: check_bv_megamek.py skipped ... (run it with --bv)". CLAUDE.md says so. Only the selection logic changed; checked with `--list` (runs on this branch, which changed `battle_value.rs`) and a three-case test of `bv_touched`.

### 2026-12-01 - Dead code removed (the clippy list; REVIEW PENDING (higher-level model))
The owner: "Go for it." Removed what the clippy pass found unused (entry below): `aes_by_location` (`mech_state.rs`; the two comments that cited it now say in words what `arm_aes_working` / `leg_aes_working` do), `require_gladiator` and `require_duel` (`gladiator_bots.rs`), `DrawnRoute::table` (`drawn_route.rs`), the fields `Calc.clan_structure` and `Calc.walk` and the `structure` local that fed the first (`battle_value.rs`), `FireSide.w_locs` (`move_eval.rs`), `Side.psr_terrain` and `Side.eps` (`move_select.rs`; the objective keeps its own `eps`), the stray `let _ = defender` and the assigned-then-overwritten `rows` (now a deferred `let rows`, `move_select.rs`). No behaviour change meant: `run_checks.py` at engine level, 8 of 8 passed (WASM target active), the 62 reference battles unchanged, no `--update`. Clippy warnings 111 -> 103; every dead-code and unread-field warning is gone. Still open from clippy: 12 functions with 8-9 arguments, 40 complex types, `map_or` style notes.

### 2026-12-01 - Clippy pass: two false-alarm lints allowed, 111 mechanical warnings fixed by `cargo clippy --fix` (REVIEW PENDING (higher-level model))
The owner asked for clippy to be run and the room for improvement listed. First run (`cargo clippy --workspace --all-targets --release`): 248 warnings plus two deny-level "errors" that stopped the lab and btsim crates from being linted at all. Both are false alarms and now carry a local `#[allow]` with the reason: `equipment_systems.rs` `range_stealth_bonus` (`count * 0`, a deliberate table: short 0, medium 1, long 2; `erasing_op`) and `pyfmt.rs` test `g_format_matches_python` (3.14159265 is a number to format, not pi; `approx_constant`). Then `cargo clippy --fix` (machine-applicable suggestions only): 56 files, 238 -> 111 warnings (mostly `map_or` simplifications, repeated calls, redundant closures, doc-list indentation). No rule or result was meant to change. Checks: `run_checks.py` at engine level, all 8 passed, the 62 reference battles and their logs unchanged (no `--update`), bridge parity quick, events, the cargo tests, `check_bv_megamek.py`, the Lab server check; then the four website checks (`check_web_ui`, `check_web_lab --battles 4`, `check_web_play`, `check_web_tabletop`) passed after `rustup target add wasm32-unknown-unknown` (the first run skipped `check_web_ui.py` for want of the WASM target). **Standing instruction added (the owner, 2026-12-01):** activate the WASM target with `rustup target add wasm32-unknown-unknown` whenever the website checks will run (CLAUDE.md, PROJECT_MAP session setup). **Left for the owner's call, found by clippy, not changed:** dead code to delete after a look - `aes_by_location` (`mech_state.rs`; its logic lives on inlined in `arm_aes_working`), `require_gladiator` and `require_duel` (`gladiator_bots.rs`, port-time "not translated yet" guards, never called), `DrawnRoute::table` (`drawn_route.rs`, a wrapper; `table_back` is used), fields never read: `Calc.clan_structure` and `Calc.walk` (`battle_value.rs`), `FireSide.w_locs` (`move_eval.rs`), `Side.psr_terrain` and `Side.eps` (`move_select.rs`; `eps` also lives in `Objective::Ratio`), an assigned-then-overwritten `rows` and a stray `let _ = defender` (`move_select.rs` near line 847). Also: 12 functions with 8-9 arguments and 40 very complex types (type aliases / argument structs, best done with the file splits); 6 identical-block `if` chains that mirror rule structure (left as they are).

### 2026-12-01 - MegaMek version pins moved from 0.51.01.7 to 0.51.01.14 (docs and comments only)
`megamek_bridge/README.md` (release download URL and example paths), `megamek_bridge/build.sh` (usage comment), TASK_SPECS T16 ("tags up to v0.51.01.14") and the docstring of `tests/check_bv_megamek.py` (the TSV was made with 0.51.01.7; the 2026-11-25 wellness check remade it with 0.51.01.14's BVCalculator and it was identical, so the TSV itself is unchanged). The 0.51.01.14 release tarball exists on GitHub (HTTP 200, checked today); I did not download it or rebuild the bridge jar today, the 2026-11-25 wellness check did that. Comments only: no tests run. `INTEGRATION__MEGAMEK_BRIDGE.md` Section 1b keeps 0.51.01.7 because it records the B0 results of that date.

### 2026-12-01 - Section 0 trimmed: finished backlog items moved here word for word (docs only)
The owner asked for Section 0 to be updated (it was about 700 lines; the rule is to keep it short). Each item below stood in PROJECT_MAP Section 0 until today and is copied unchanged; Section 0 keeps a one- or two-line stub for each. Nothing else was moved: open items, the REVIEW QUEUE and mixed done / open items stay.

**Pick up here (session 36, 2026-11-24):** THE ANSWER KEY IS RETIRED as a standard (the owner: "The answer key is there to prevent unintended changes. Its not
there to hold us back."): `stage6_battles.rs` is gone; the guard is the reference list, `engine/reference/battles.txt` (68 battles: 62 for event coverage, every event type in at least 3, and 6 BTTT;
INTEGRATION__EVENTS.md; the Section 7 rule on naming changed battles). Event records and their search are built (REVIEW QUEUE `s36-events`, `s36-reference`). Still open from session 35: the owner's scope call on ground
targeting (Section 4 engine pass item 4: area-effect weapons only, or minefields and building damage too); the parked fire-screen ideas B6-B8
(`reference_art/battlerom_ui/parked_fire_screen_B6_B7_B8.patch`); PLAYER_DECISIONS Section 24 items 9, 12, 14, 22, 23, 26-28 and the Section 25 audit
list; DONE 2026-11-25 (REVIEW PENDING): tripod facing changes and lateral shifts, quad lateral shifts, careful stand, mechanical jump boosters for a person's units (Change Record); STILL OPEN from that batch: GROUND TARGETING (the owner: any weapon may target the ground; open: does it need a long press. Claude's recommendation: yes, a long press on the hex, since a tap selects and moves. The engine side is large: every attack function is built round a target unit, and without fires, minefields or buildings a shot at empty ground has no effect except area-effect weapons); the engine-pass leftovers (Forced Withdrawal, on hold, the TO:AR moves); the optional Initiative Die is on the wish list. All of
session 35 is merged (PR 330-333) and published (the website and the public source, 2026-11-24). Session 26's pick-up note is in INTEGRATION__HISTORY.md.

- SPRITE LICENCE (2026-11-27, SETTLED; the owner asked to stop the hang-up): MegaMek's unit images are CC BY-NC-SA 4.0 and non-commercial use is allowed, read from MegaMek's `LICENSE`, `LICENSE.assets` and `README.md`; the full wording and our duties are in `CREDITS.md` ("MegaMek's asset licence, CONFIRMED"). Using every stock unit's real sprite is therefore allowed; the only limits are keep the credit, no relicensing, no commercial use.

  - P15. STEP WALKER (BUILT 2026-11-24, session 36; REVIEW QUEUE `s36-stepwalk`): `engine/core/src/step_walk.rs`, one ground step at a time (forward, backward, turn left / right) with the
    DP's own rules; `tests/step_walk.rs` proves it agrees with `pathfinder.rs` on 41,952 routes and the whole step graph. It is the `walk_path` layer Section 4 asked for. NOT yet wired
    into the play page: **DONE 2026-11-25** (the owner: "Follow the route as drawn"; `drawn_route.rs`, Section 4). The engine also writes the route into a new event, MOVE_PATH (events list v2), for replays. Next uses: exact-route orders, the BTTT-style bot (P16), a
    replay that shows a unit's actual path. Not covered: jumps, stand-ups, charges (their own code).

  - P16. BTTT-STYLE BASELINE BOT (BUILT 2026-11-25, session 36; the owner 2026-11-24: "get a faithful version of BTTT up and running", 2026-11-25: "as faithful as possible. Give the bot every advantage its creator intended"; REVIEW QUEUE `s36-bttt`): `engine/core/src/bttt.rs`, bot name `bttt`, `btsim --bttt TEAM`, the Lab's team bot list ("BTTT"). Written from the
    algorithm and rules in P8, never from their code; the whole description is in `INTEGRATION__BOTS.md` ("BTTT"). Walks toward each enemy a step at a time on `step_walk.rs` (with BTTT's turn-cancelling rule), values every position with BTTT's formula, keeps the best path and walks it exactly. BTTT's own speeds: walk, run, MASC / supercharger, and a JUMP only when the path costs more than all of those
    and the hex distance is within the jump MP (so terrain and turns push it into a jump). BTTT's PSR arithmetic, Narc, TAG phase, spotting, arm flip and stand-up rules are in. Differences, each on purpose: the engine's to-hit numbers; no hex another unit stands in is entered; its unit order is a hash; an apparent bug (a dropped weapon still counted) not copied; Ultra / Rotary dropped whole; physical attacks are Gladiator's.
    Reference battles `bttt_red__hy_duel_griffin`, `bttt_blue__hy_4v4_heavy_hills`, `bttt_both__hy_2v2_grass`, `bttt_red__ref_Asymptote_vs_HeatGear_maxheat30_seed2` (jumping), `bttt_both__cov_masc_always` (MASC), `bttt_both__cov_arrow_tag` (TAG). BTTT against each bot, both seatings of two mirror scenarios (`hy_duel_griffin`, `hy_4v4_lance_woods`), 20 battles a seating, seed 1, `tools/round_robin.py --bots bttt,gladiator,princess,hydra,caspar` (records `bttt_faithful_2026-11-25`, after its own speed, jump, MASC, Narc, TAG, spotting and piloting rules went in): BTTT wins 24% of the decided battles against Gladiator (19 - 60, 1 undecided), 30% against Princess (24 - 56), 9% against Hydra (7 - 71, 2 undecided), 51% against CASPAR (41 - 39), and 22 - 18 against itself (Red - Blue); its strength-left margin is -0.11, -0.12, -0.14 and -0.04. Before those rules (`bttt_baseline_2026-11-25`): 18%, 31%, 11% and 39%. Two scenarios and 80 battles a pair: a first look, not a ranking, and the changes are inside the noise (the owner: 40 a seating for a decision, 400 a match-up for a fluke).

- N1. NARC HOMING AMMO RULE: BUILT 2026-11-20 (Change Record), setting `NARC_HOMING_FOR_FORCE` (on in the Lab / btsim). Per-bin
  ammo choice comes later (N5's window).
- N2. PRINCESS'S OWN SPOTTING AND ARTILLERY: BUILT 2026-11-20 (Change Record; Section 6 rows "Spot for indirect fire
  (Princess / CASPAR)", "Fire distant artillery (Princess / CASPAR)"). Left: MegaMek's separate Targeting Phase (artillery
  planned over every enemy, not only the chosen target) would need an engine phase; bridge answers do not carry the aim hex.
- N3. PRINCESS AMS ON / OFF AND AMMO CONSERVATION: BUILT 2026-11-20 (Change Record; Section 6 rows). Not ported: the
  missile-boat role term (no unit roles) and manual AMS against infantry.
- N4. REMOVE PRINCESS v0.50.07: DONE 2026-11-20 (Change Record): the setting `PRINCESS_VERSION` and its "not modern"
  branches are gone; Princess is always the modern clone.
- N5. CONFIGURE UNIT AND CONFIGURE TEAM WINDOWS: BUILT 2026-11-20 (Change Record). Engine: per-team bot settings
  (`TEAM_SETTINGS`, `team_settings.rs`), ammunition per bin (a FORCES entry's "ammo"; `ammo::bin_choices` /
  `choose_bin_munition`). Lab: "Configure team" (name, colour, bot, that bot's settings; Princess's behaviour as sliders) and a
  gear button per unit (pilot, "Edit unit stats...", ammunition per bin); the Options tab's Bot features moved there. Left: the
  C3 network setup (N6); more ammunition kinds (N10).
- N6. C3 NETWORKS: BUILT 2026-11-20 (Change Record; `c3.rs`). Rule (Core p.198-199: range from the closest networked
  'Mech that sees the target, ECM +1 / +2, a lost Master disables its network, stealth cuts a unit off, C3i; not indirect
  fire), setup (FORCES "c3", the Configure team window's C3 section), Battle Value (p.220). Not built: the C3 Master's TAG
  function, the Emergency Master, remote sensors; the bots' movement estimates do not count C3 (the attack itself does).
  The owner mentioned MekBay's way of setting up a network: not looked at yet (no network access to it from here was tried).

- N8. LEG HITS LOST TO PARTIAL COVER IN THE BOTS' DAMAGE ESTIMATE: BUILT 2026-11-20 (Change Record; setting
  `MOVEMENT_COVER_LEGS`, on). Gladiator / Hydra movement scoring only; Princess / CASPAR keep MegaMek's estimate. WATCH: two
  reference battles now reach the turn cap (team_3way_mixed, hydra_red__hy_12v12_valley) - Gladiator may hold back more against
  hull-down targets; worth a look with the stall work (A1).
- N9. CHARGING AFTER A BACKWARD STEP: BUILT 2026-11-20 (Change Record): the charge planner also sees the stops a walk with
  backward steps reaches (counted conservatively as a one-hex charge).

- D1. THE RUST TRANSLATION - DONE and reviewed (sessions 22-24; Change Record "RUST ENGINE REVIEWED"). The Python engine was
  removed 2026-11-20 (N11); its answers are the frozen answer key. The Python-only known issues (Section 4, "Known issues
  found by the Rust review") are moot unless the Rust has them too; speed leads in `engine/REVIEW_BRIEF.md`.

- E2b. THE OWNER'S TWEAKS, 2026-11-20 (session 31): DONE: drop-down options, ETA, Advanced search Close, window grips, front / rear armor, movement and distance statistics, critical slot survival (eye button), the MegaMek options list. WAITING ON THE OWNER: the prune of our options list and the sort of the MegaMek options (`INTEGRATION__MEGAMEK_OPTIONS.md`). NOTE: Total Warfare is NOT converted: the rules library holds 7 of its 17 base chunks (components, military organization, playing the game, ground and aerospace movement, index and tables) and no summary or index layer; Core supersedes most of it (the owner, 2026-10-21).

- E5. ATTRIBUTIONS AND LICENCE NOTICES - DONE (the owner, 2026-11-13: "Go ahead and add it to the project"). The project is
  GNU GPL v3 or later (`LICENSE`); `CREDITS.md` credits the owner and Claude, the MegaMek Team (data under CC BY-NC-SA 4.0,
  `licenses/`; the Princess translation from their GPL v3 code), BattleTech's owners (no rulebook text in the repo: the zip copy was removed 2026-11-13); `THIRD_PARTY_LICENSES.txt` (`tools/third_party_licenses.py`); the Lab's About box; all in the
  Combat Lab download. The owner's criteria: "a license that i dont have to do any work to use. That protects the rights of the
  people who's stuff we've used, and prevents someone in the future from trying to claim it as their own". OPEN: GPL v3 asks
  that whoever receives the program can get its source. The repository is private, so before the download goes to anyone
  but the owner, ship the source with it (or a public source link); `tools/package_lab.py` does not do that yet.

### 2026-12-01 - Backlog audit: stale lines fixed, two docs branches merged (docs only)
The owner asked for the backlog and wish list to be checked against what the code can do. Found by keyword search and reading the code, not by running behaviour. Merged in `claude/trusting-euler-pwhgye` (P17, P18, P1 widened) and `claude/beautiful-albattani-qf5njw` (MegaMek 0.51.01.14 wellness check, laser insulator known issue). Fixed in PROJECT_MAP: P2 (done: Lab Save run, play save file), P4 and P11 (first slices built 2026-11-27), P5 and the "Context" line (alpha-3 exists, private), D2 (done in Rust), C1 (crippled detection built, withdrawal not), the 91 -> 68 reference-battle count in P11. Confirmed still open: P6, P7, P9, P12, P13, P14, P17, P18, D3, D5 (no `.github/`), ground targeting in the engine, Initiative Die, evading movement, laser insulator rule, bot-memory snapshots, browser custom units. No tests run: docs only.

### 2026-11-29 - Backlog: P18 play page flaws list (docs only)
The owner's list of play-page flaws (layout, camera, turn and twist arrows, Strike picking 2 of 4 medium lasers on an Asymptote, movement events in the log, a five-tab inspector) saved as PROJECT_MAP P18 for later. Nothing built, no tests run: docs only.

### 2026-11-29 - Backlog: P17 bring your own units and forces (MekBay .mul, Mordel.net, file pick); P1 widened (docs only)
The owner asked to study github.com/MegaMek/mekbay and mordel.net's API for what the project can use. Findings and the plan are in PROJECT_MAP P17 (planning only; no code, no tests run: docs only). The owner added a direct file pick from the player's computer to P1. Not used from MekBay: its BV, rules and parsers (same as MegaMek).

### 2026-11-28 - Play page Batch 4: Clan CASE, move-card numbers, to-hit boxes, arc lines, the front chevrons (REVIEW PENDING (higher-level model))
The owner's list of 2026-11-28. (1) CLAN CASE: `damage_resolution.rs` `get_case_tier` now answers "CASE" for any Clan-tech `tech_base` (starts with CLAN, or MIXED (CLAN) with no CASE slot needed; MegaMek `Mek.addClanCase`, the rule `battle_value.rs` `location_case` already used). Two reference battles changed on purpose (`cov_mortar_indirect`, `cov_inferno_mml_atm`: an ammunition explosion in a Clan 'Mech no longer runs through to the next location); `check_rust_reference.py --update` run. (2) ATTACK LINES go when the next turn's Movement Phase starts (`play.js` `attacksOfLatestTurn`: a turn header newer than the latest attack clears them; the 11-27 reading, "when its fire phase begins", was wrong). (3) MOVE CARD NUMBERS: `play_session.rs` `route_rolls` lists every piloting roll on a route with its TN (the unit's skill + damage / gyro modifiers + the cause's: mud -1, magma +1/+4), returned by the `path` query (`rolls`) and by `way` with `rolls: true` (finishes the drawn route first, `drawn_route.rs` `route_path`); the "Run this move?" card shows one line per roll and sits just above the Commit button (`layoutPanels`). (4) TO-HIT AND RANGE BOXES (`drawTnPill`) are two light boxes stacked on the placard's right edge, to-hit on top, range below, dark text on a light fill. (5) ARC LINES run level at the unit's base height (`MV.top`, `tt.top`) instead of following each tile's top, and stop at the first point behind the camera (the "bounce off the ground" at low angles); attack lines are skipped when an end is behind the camera. (6) FRONT MARKER (`tabletop.js` `frontFace`): a black and white chevron band down the base's front face, folding out flat onto the tile and running on in front of the unit, one repeating texture; replaces the hazard-stripe panel and the yellow arrow. (7) PRONE FIRE, no change: Core p.67 lets a prone 'Mech fire every weapon not in its propping arm or legs, "using the same arc as if the 'Mech were standing", so the rear torso weapons may fire; `attack_resolution.rs` `prone_fire` does exactly that. (8) The placard's to-hit box shows the BASE number (`base_tn`, before any weapon's range band or modifier) and dims only when no weapon can reach the enemy (the owner, 2026-11-28: a short-range weapon in focus made it look as if no shot existed).

### 2026-11-27 - Play page Batch 3: names and colours, every stock sprite, bases, placards, wings (REVIEW PENDING (higher-level model))
The owner's list, look items. (1) EVERY STOCK 'MECH WEARS ITS MEGAMEK SPRITE: `tools/make_mechsprites_all.py --mmdata DIR` (a checkout of github.com/MegaMek/mm-data) copies the 3,448 top-down images `mekset.txt` names into `engine/lab/web/sprites/` UNCHANGED, with `sprites/CREDITS.txt`, and writes `spritemap.js` (exact model, then chassis); `tabletop.js` `spriteFor` looks a unit up there, loading its picture on demand (`sprites/<file>`; the desktop Lab serves the folder from disk, `main.rs` `page`; `build_web_lab.py` and `publish_web_lab.py` carry it); the 35 packed sprites stay as the fallback. Licence settled in CREDITS.md (CC BY-NC-SA 4.0, non-commercial). (2) The log, the Teams / REC text and the force-list bars name a unit by its 'Mech (two of one name keep their side name in brackets) in its TEAM'S COLOUR from set-up (`nameHtml`, `fchip`, `echip`). (3) The 3D base is two levels tall (`tabletop.js` `baseH`, follows the relief setting); the active unit has a flat yellow arrow on the tile sticking out of its front, and the base's front panel is hazard-striped with its chevron. (4) Movement placards: units still to move are solid, units that have moved step back (0.4); a unit that has moved shows `TMM +n` where an enemy's to-hit box goes, until the fire phase begins (`tmm` in the unit JSON, `play_session.rs`). (5) The wings' slide buttons show their arrows again (the `#app` rule's transparent border had been winning over the arrow colour).

### 2026-11-27 - Play page Batch 2: the fire phase tools, the report's room (REVIEW PENDING (higher-level model))
The owner's list, fire-phase items. (1) The to-hit box now sits on the RIGHT of an enemy's placard (`drawTnPill`, called from `drawUnits`) with a range box beside it (hexes from the active unit); both go dim and dashed when the weapon in focus, or with none in focus every weapon, cannot reach that enemy. (2) FIRING ARCS: `drawArcLines` draws the four dividing lines from the active unit's hex along the grid rays 60 and 120 degrees either side of the torso (solid white front/side, amber side/rear); they turn with a twist picked. (3) MANUAL TORSO TWIST: the declaration request carries `twists` (each arc action's twist, flip and the weapons it leaves unable to bear: `decl_req_json`), the page draws an amber arrow per available twist on the active hex (`drawTwistArrows`), and the answer's `twist` forces that arc action (`declaration`, `forced`); weapons that cannot bear under the chosen twist show as out. (4) STRIKE moved beside the heat display (`moreHtml`) and has three presses: Strike, Alpha Strike!, ALPHA STRIKE! (everything in range with the twist that leaves the fewest weapons unable to bear: `alphaTwist`). (5) A weapon box shows a fuller name when the boxes have grown with the screen (`weaponLabel`, `wsScale`). (6) THE REPORT stays between the panels and above the bottom band (`fitReport` in `tt_layer.js`, from the page's own `UI.ins`), takes more height on a short landscape screen, and the Report / Inspect copies appear only when something actually covers the real button. (7) A two-finger tap (and Menu > Reset controls) resets the controls; double tap on a hex is the ground-target flow again. GROUND TARGETING is NOT built in the engine: the page's tap-tap flow stays and says so (known issue in PROJECT_MAP Section 4).

### 2026-11-27 - Play page Batch 1: wrong numbers and blocked plans (REVIEW PENDING (higher-level model))
The owner's list of 2026-11-27, correctness items. (1) WEAPON TN: `play_session.rs` `weapon_rows` priced a weapon at base number + the weapon's own modifiers and left out the range band (Core p.64: short +0, medium +2, long +4, plus the minimum-range penalty), so the button showed the base number at any range; the resolution always added it. Now `fire_modes::range_mod` (the planned shot's range) or `weapon_selection::weapon_range_mod` is added. (2) FACING after a move is the one the walk arrives in (the cheapest end facing), not the starting facing; a facing the player turned by hand is kept while still possible (`play.js` `naturalFacing`, `S.facingHand`). (3) PRONE UNITS plan the whole move as if the stand succeeds: the move-order question's `reach` / `path` queries now answer for a prone unit with the stand-up view (`stand_mp`) and the stand's number; the answer's plan rides into `stand_up` as a preset answer (`ask_with`), so nothing is asked twice; Commit shows a confirmation card listing the stand roll and the route's hazards (`luckLines`, `confirmMove`); a failed stand asks again from where the 'Mech lies (the engine's own re-ask). (4) BACK UP: `drawn_route.rs` `chain_back` / `reach_back` / `finish_back` (a leg may use backward steps, walking points only, Core p.51), the `way` query and the answer take `backs` and `back_reach`; the inspector's Back up button lights the hexes the unit can back into. (5) MEDDLE in the fire / physical phase names a unit: that unit's declaration is now made FIRST of the phase (`BotSet::declare_first`, `Control::meddle_first`, `attack_resolution::first_of`), so the person meets the meddled unit at once instead of their own units first. (6) HEAT in the fire phase starts from what the unit carried in plus what its movement made and counts each weapon picked (`move_heat` in the unit JSON; `fireHeatParts`). (7) The attack lines go when the turn ends (`attacksOfLatestTurn`). (8) Past steps: the replay record's unit state now carries `crit_dead` and `sinks`, and `TT.enter` rebuilds the unit from them, so the wings and the inspector show the unit as it was at the step, not as it is now. No rule or bot decision changed; the reference battles are identical.

### 2026-11-27 - Play page touch fixes: stuck one-finger pan, weapons vs camera, reset controls, weapon scale (REVIEW PENDING (higher-level model))
The owner: one finger panned like two after a lost touch; weapon buttons interrupted camera drags; a double tap on the map should reset the controls; weapon buttons were tiny on a computer. `play.js`: the map's pointer list is cleared by a new primary pointer, by pointerup / pointercancel on the window, blur and page hide (a lost "up" left a ghost finger, so one finger counted as a pinch); `MAPBUSY()` (a finger on the map, plus 250 ms after a drag) makes the press system ignore weapon buttons, and a finger starting on the map drops any press in progress; `resetControls()` by a double tap on bare map (no unit / hex there) and a Menu item. `placeOverlay` sets `--ws` (1 on a phone, up to 1.7) and `play.html` scales the weapon boxes with it. Page code only; no engine change.

### 2026-11-27 - REC layer, Phase F: the desktop Lab (REVIEW PENDING (higher-level model))
The Lab's Play button (`lab.js` `playGame`) now works the same in the desktop and the browser build: it checks the setup (`play_check`, new in `lab/src/main.rs`), leaves it in localStorage and opens `play.html`, which starts the game itself (`play.js` `boot`: the start condition no longer needs `LAB_WASM`; the bare-page resume works on the desktop too). Saves, resume, REC, meddling, Teams, the Replay tab and Play from here are therefore the same page code in both builds; the desktop server's own `play_start` / `play_poll` / `play_answer` / `play_query` (history included) were already shared. `?game=N` (a game the server started) still works but has no saves. Test: `check_web_play.py` check 12 (desktop server: save, resume, REC, Meddle here, hold). The desktop `play_start` returns the seed as a number (a text seed from the page is used as given).

### 2026-11-27 - REC layer, Phase D: the Replay tab is the REC page; Play from here (REVIEW PENDING (higher-level model))
`play.html?replay=1` (replay mode, `TT.replayBoot` in `tt_layer.js`) shows a battle's record in the strip / Log / board with no game behind it; `lab.js` `openReplay` hands the record to it (`bm_replay`) instead of the old viewer page (kept for the demo page); a played game replays its OWN record (the play page puts `replay`, `played_orders`, `played_setup` in the Get Results file); "Watch replay" on the Battle over card opens the Lab's Replay tab (`index.html?replay=1`). Play from here (Log tab) and the Teams tab build a candidate timeline from the record's setup, seed, sim and order list (a bot battle has none: the cut is by step and the chosen team becomes the person's). Engine glue: `play_start` / `play_run` take `sim` (the board and zones of battle n), accept a text seed (a battle's seed passes JavaScript's exact-integer limit) and allow a start with nobody human when the resume list has a branch. Tests: `check_web_play.py` check 11. Known issues in PROJECT_MAP Section 4 (storage size, the reload).

### 2026-11-27 - REC layer, Phase C: meddling on the page (REVIEW PENDING (higher-level model))
Engine: an Initiative step (`k: "init"`) per turn, `meddle.unit` (`timeline.rs`; a fire / physical meddle names the unit because declarations all come before any resolution). Page (`tt_layer.js`, hooks in `play.js`): Log tab "Meddle here", Teams tab (Human / Gladiator / Princess per team, "Apply from here"), the candidate timeline (`bm_try`, `?resume=try`, no save written until the first answer is held, the commit button reads "Meddle", Live / REC closed goes back to `bm_save` untouched, Keep / Back for a candidate that ends by itself), `followTeam` (the question may be another team's). History query retried while another query is in flight (the engine answers one at a time). Tests: `core/tests/play_session.rs` `a_meddle_with_a_unit_takes_over_that_units_fire_only`; `check_web_play.py` checks 9 (meddle, Live, hold) and 10 (Teams, Keep). Known: a reload on entering and leaving a candidate; hydra / caspar / bttt not offered mid-game.

### 2026-11-27 - REC layer, Phase B (the layer, view only) (REVIEW PENDING (higher-level model))
New `engine/lab/web/tt_layer.js` (`TT`; every id / class starts `tt-`): the strip under the top bar (turn readout, turn slider, sub-phase slider, small and big arrows, Live), the report's tabs (Log, Report, Timelines), the board at a past step drawn from the replay record (`TT.enter` swaps `S.units`, `S.log` and `S.req` for ONE draw and puts them back; the live state is never written), the mover's path, attack arrows with hits and damage, the camera on the event, taps on the map ignored at a past step. Hooks in `play.js` (each a no-op with REC closed): `redraw` (enter / restore), `drawMap` (draw), end of `chrome` and `openReport` / `closeReport` (sync), `take` (refresh), the REC button, the Inspect button closes the inspector on a second press, the `history` query is not written to the save list. Deliberate changes (prompt 2.1, 2.2): `#report` is the bottom half of the screen; fixed copies of the Report and Inspect buttons stay on top of their panels. `play.html` loads the file; `build_web_lab.py`, `publish_web_lab.py`, `check_web_tabletop.py`, `lab/src/main.rs` list it. `tools/play_screens.py` takes the baseline / comparison screenshots (24 shots; REC closed: identical to the baseline except the Inspect copy on the inspector). `tests/check_web_play.py` check 8 (real pages). The old `timeTravelCard` stays for check 7 until meddling replaces it. Known issues in PROJECT_MAP Section 4.

### 2026-11-27 - REC layer, Phase A (engine): steps, the history query, branch by step, control, meddle (REVIEW PENDING (higher-level model))
`history.rs`: every step gains `k`, `unit`, `target`, `orders`, `ev`; `History::snapshot` (non-consuming). `orchestrator.rs` / `attack_resolution.rs` / `physical.rs`: a step per move, per attacker's resolved fire and per physical attack (`step_done` hooks, `Battle::step_info`; only when events are on, so ordinary battles are untouched). New `timeline.rs`: the declarative `branch` event (reseed, control, meddle by step); `human_bots.rs` asks `is_h(unit, phase)` instead of the fixed human set; `play_session.rs`: `history` query, `RecordingLink` keeps branch events and counts, `ReplayLink` / `ResumeLink` skip them. Tests: four new in `core/tests/play_session.rs`. Reference battles identical. Look at: a mid-game switch to hydra / caspar / bttt is not offered; `ev` ranges rely on events being on; per-attacker steps make the old viewer's step list longer.

### 2026-11-27 - P4 / P15 step 3: a new timeline, first slice (REVIEW PENDING (higher-level model))
Engine (`play_session.rs`): the `{"reseed"}` order event, `Link::take_reseed` (RecordingLink records it, ReplayLink / ResumeLink read it), `Screen::ask_with` swaps `b.dice` for a fresh `PcgDice`. Page (`play.js`): marks, `timeTravelCard`, `branchFrom`, `backToParent`, `forwardToChild`, REC and the Battle over card; a frozen save on hand-over (a bug the browser check caught: `pagehide` overwrote the new branch). Tests: `core/tests/play_session.rs` `a_branched_timeline_keeps_its_past_and_replays_exactly`; `tests/check_web_play.py` check 7. No result changes (no reseed, no change). Look at: one parent / child pair only; the reseed is applied at the first question after it, so dice drawn between the previous answer and that question come from the old stream.

### 2026-11-27 - P15: save file and Resume battle (REVIEW PENDING (higher-level model))
Engine: `ResumeLink` (a saved order list played back, then live; the waiting question is asked live again), `Link::live()` (the log and board wait for the first live request; `RecordingLink` forwards it), `resume` through `Game::start`, `play_blocking`, `play_start`, wasm `play_run`, `engine.js` / `playworker.js`. Page: `play.js` keeps the list (`SAVE`) and writes `bm_save` after every answer and on `pagehide`; Menu > Save game to a file; boot with `?resume=1`; Lab: Resume battle, Open game file (`lab.js`, `index.html`). Tests: `core/tests/play_session.rs` `a_saved_game_continues_to_the_same_end`; `tests/check_web_play.py` check 6. A bug the Rust test caught: a first live question without the board. No result changes. Limits and next steps: `INTEGRATION__ORDER_FORMAT.md`. Look at: the engine version is not pinned to a save.

### 2026-11-27 - P15 step 2, first slice: the order list, recorded and replayed (REVIEW PENDING (higher-level model))
`play_session.rs`: `RecordingLink` wraps the page's link and writes every question (kind, unit) and every answer / query the person sent; `play_blocking` ends with `orders` (order_format 1, engine version, seed, human teams, events). `ReplayLink` feeds a list back and stops loudly ("out of step") if the battle asks something else. New tests in `core/tests/play_session.rs`: a scripted game is recorded and replayed to the same winner, turns, units, decisions and history record; a wrong format is refused. Spec: `INTEGRATION__ORDER_FORMAT.md`. No result changes. Not yet: the save file, saving in progress, branching.

### 2026-11-27 - P15 step 1: a human game is recorded and replayable (REVIEW PENDING (higher-level model))
`play_session::play_blocking` (and `Game::start`, which now takes the team colours) records a `history::History` while the person plays (`events_on`, a mark per step, `sweep_destroyed` at the end), exactly as `Scenario::run_history` does for a bot battle; recording only reads. The end JSON gains `replay` (the record) and `replay_html` (viewer page). play.js: a "Watch replay" button on the Battle over card opens it in a frame (`watchReplay`). wasm `play_run` passes the setup's colours. Results unchanged: reference battles, play_session and human_bots tests pass; check_web_play passes. Look at: the replay shows the person's moves with the bot's turns; a long game's end JSON is larger (the whole history).
# Change Record (newest first)

Was Section 8 of `INTEGRATION__PROJECT_MAP.md`; moved to its own file on 2026-11-10 (the owner: "clean up the
project map"), word for word. New entries go at the TOP of the list, signed and dated, with page cites.
An entry marked "REVIEW PENDING (higher-level model)" is waiting in PROJECT_MAP Section 0's REVIEW QUEUE.

*(Starts fresh 2026-08-28 — prior history archived/removed, not carried forward.)*

- **2026-11-26 (Claude, session 37), THE OVERLAY UI BUILT ON THE LIVE PLAY PAGE. REVIEW PENDING (higher-level model).**
  The owner: "Go ahead and begin. The Job is done when that checklist is complete and the public website is updated." The play page
  (`engine/lab/web/play.html`, `play.js`) now has every item of `INTEGRATION__UI_SYNC.md` Section 14: the map fills the screen; enemy side
  left / yours right (upright: above / below); the camera frames the clear area (`mapview.js` / `tabletop.js` insets and a view offset);
  title line (Menu, BattleROM, REC); strips with arrows; Last and Active lines; MP / heat display, the extra button, Commit held 650 ms with
  labels, colours and the warning, Undo / Clear; weapons in the critical-table layout round the middle with split fire, long press for
  modes / to-hit; physical attacks as boxes in the limbs; attack lines dashed / solid / muted; placards fade; the base's front panel; the
  grid fades; the inspector (top half, flicks, nine tabs) and the two wings (per-phase pages). The dock is gone. Engine (human units only;
  68/68 reference battles unchanged): a failed stand is reported and the player decides again with the MP left (the owner's G3 ruling; Core
  p.51), also after a fall partway through a move; the physical question lists every adjacent enemy's attacks and the blocked ones with
  reasons (pp.77, 81-83), and a punch may go at a secondary target (p.82); a person's aimed shot at an immobile target (p.70). Not possible
  yet: attacking a hex or a building (no such engine feature; checklist H2-H4 marked [~], the page says so). Tests:
  `tests/check_web_play.py` part 3 taps the new controls; `tests/play_page_e2e.js` takes screenshots in three sizes.
  PUBLISHED (the owner asked): `publish_public.py --push`, then `publish_web_lab.py --push`; the new play page is live. The public
  history no longer lined up with the rewrite (the BTTT files were held back when it was last published), so `publish_public.py` now
  adds ONE ordinary sync commit on top of the public main in that case: never a forced push (commit a28d940 there).
- **2026-11-26 (Claude, session 37), THE OVERLAY UI: DESIGNED WITH THE OWNER, MOCKED UP, CHECKLISTED. REVIEW PENDING (higher-level model).**
  Design only (no engine or live-page code). The owner's rulings for the play UI, round by round, in `INTEGRATION__UI_SYNC.md` Sections 10-12e:
  the map fills the screen and the UI lies on top of it (enemy side left / above, yours right / below, the square between kept clear), the
  unit sheet is removed (the inspector and the wings show the rest when needed), weapons and physical attacks as boxes at fixed places in the
  active unit's critical-table layout, paired punches with a secondary target, the title line (Menu, BattleROM, REC), the map's top line
  (camera controls, turn), rounded shiny action buttons, base fronts, heat as "current (dissipation): end". A first mockup built from
  scratch was turned down ("too much like a fresh rebuild"); an attempt to run the real page in an artifact was scrapped ("a blind
  alley"). Frame mockup version 2.5 is built from the holotable mockup (`reference_art/battlerom_ui/battlerom_frame_mockup.html`, source
  `frame_build/`). Rules checked in the library for physical attacks (Core pp.77, 81-83). The build checklist is Section 14; ideas for later
  are Sections 13 / 13a (PROJECT_MAP P3d). Merged earlier the same day: the previous session's 2026-11-25 batch (PR 339) and the first
  rulings and mockup (PR 340).

- **2026-11-25 (Claude, session 36), ENGINE PASS BATCH: TRIPOD / QUAD MOVES, CAREFUL STAND, MECHANICAL JUMP BOOSTERS. REVIEW PENDING (higher-level model).**
  **The owner, 2026-11-25:** "Tripod turns and Lateral shifts are likely to be the next items to add." / "Add careful stand and mechanical jump boosters." / "We won't push to live yet, just get the fixes in." **Built:** (1) TRIPOD facing changes (any number of hexsides for 1 MP, Core p.237) and TRIPOD / QUAD lateral shifts (+1 MP into one of the four hexes not ahead or behind, facing kept; the two rear ones are backward moves, walking only; Core pp.236-238; a destroyed leg takes them away): `terrain_rules::GroundLimit` gains `lateral` and `free_facing` (set by `mech_state::ground_limit`, used at every mover site), the DP (`pathfinder.rs`, both builds) gains the edges, `step_walk.rs` gains the steps (`LateralLeft/Right`, `BackLateralLeft/Right`, `TurnLeft2/Right2/TurnAbout`), the bridge sends MegaMek's `lateral_*` steps (and one turn step per hexside), MOVE_PATH route text gains SL / SR / SBL / SBR. Walker and DP agree on every state (tests/step_walk.rs now also runs a quad and a tripod); tests/lateral_moves.rs: an Asymptote II facing S going SW then S costs 3 MP (a Walk; as a biped it cost 4). Bots use the new moves, so 8 reference battles changed (the tripod / quad ones): `check_rust_reference.py --update`. (2) CAREFUL STAND (TO:AR p.22): one attempt, the whole Movement Phase, counted as walked, -2 with more than 2 Walking MP; a person's choice (stand_up answer `careful`, a play-page button); bots stand as before. tests/careful_stand.rs. (3) MECHANICAL JUMP BOOSTERS (TO:AUE p.105) for a person's units: asked before the move (`jump_boost` question); on them the jump budget is the booster MP (also under water), no heat, same facing, no Death From Above, never together with the jets. Bots do not use them. tests/jump_boosters.rs. **Not built:** ground targeting (see PROJECT_MAP Section 0). **Page:** a Stand carefully button and a jump-boost sheet; lateral shifts have no page control of their own yet (UI session).

- **2026-11-25 (Claude, session 36), P10: THE REPLAY VIEWER GETS THE 3D TABLETOP; 3D IS THE PLAY PAGE'S DEFAULT; BTTT OUT OF MAIN. REVIEW PENDING (higher-level model).**
  **The owner, 2026-11-25:** "3D is the way to go. 2D is the fallback." / "May as well bite the bullet and get it done." (the replay viewer) / "BTTT Needs to be removed from public facing builds ... remove it from the main branch so long as it can be reinstalled later." **Built:** (1) `INTEGRATION__replay_viewer.html`: a 3D button (hidden unless `tabletop.js` is beside the page), the same renderer and unit pictures, its drawing (units, trails, heat map) done through `at / sc / hexPts` so the flat view is unchanged; camera by wheel, drag, right-drag, two fingers. (2) The play page opens in 3D when nothing was chosen; no WebGL keeps the flat map without a card. (3) BTTT removed from the engine, the Lab, the reference list (62 battles now) and the credits; `archive/bttt_removal.patch` puts it back (`git apply -R`), the publish tools still refuse while `bttt.rs` exists. (4) Sprites credited as shipped (`CREDITS.md`). (5) `tabletop.js`: `flatShading` moved to a Phong material (r128's Lambert ignored it and warned on every build). **Checked:** full run 8 of 8 (868 s) after the BTTT removal; `check_web_tabletop.py` 17 checks incl. the replay's 3D round trip; `check_web_play`, `check_web_ui`, `check_web_lab`, `check_lab_server`, `check_events`.

- **2026-11-25 (Claude, session 36), P10 BUILD STEP 3: UNITS AND OVERLAYS IN THE 3D VIEW. REVIEW PENDING (higher-level model).**
  **The owner, 2026-11-25:** "Work until complete." **Built:** the play page's map drawing moved from board-unit arithmetic to label-based calls (`at`, `P`, `HP`, `sc`; `MapView.at / pt / hexPts / scale / order`), so the same code draws in the flat map (scale 1, same picture) and over the 3D board (projected pixels; drawn again at most once a frame when the camera moves). Units are WebGL pieces: a hex base (radius by weight) with MegaMek's top-down image turned to the facing (`mechsprites.js`, 35 images, 123 KB, loaded with the 3D view; `tools/make_mechsprites.py`); placards are flat cards of fixed world size that shrink with the camera and drop their bars when small; the cut-away keeps the units and the planned route in view. **Checked:** flat view 33 screenshots the same as before (edge-pixel rounding only); `check_web_tabletop.py` 15 of 15; scripted battle played through in the 3D view with no page error (phone and desktop sizes). **Also (same day):** hex numbers and drop-lines in 3D, Menu "Tabletop looks" (relief, glass, trees, table, bevel, remembered per device), and a guard for polygons with a corner behind the camera. **Not yet:** phone layout polish, the default view (the owner's call), the replay viewer on this renderer.

- **2026-11-25 (Claude, session 36), P10 BUILD STEP 2: THE 3D BOARD IN THE PLAY PAGE (a preview; the flat view stays the default). REVIEW PENDING (higher-level model).**
  **The owner, 2026-11-25:** "Continue. Final end goal is to have this working on the public browser based version." So three.js is VENDORED with the page (not a CDN) and loaded only when the 3D view is asked for.
  **Built:** `engine/lab/web/tabletop.js` (`Tabletop.create(host, { settings })`: `setBoard`, `set`, `setOccupied`, `setFocus`, `fit`, `focusOn`, `zoom`, `panBy`, `orbitBy`, `pinch` / `pinchEnd`, `hexAt`, `project`, `preset`, `cycleTilt`, `dispose`), the tested board code of the mockup (tiles with the bevel, water as anti-hills, roads and pavement, woods, jungle, rocks, rubble, magma, hazardous liquid, buildings with windows and level bands, ramps, the holo floor) fed by the engine's board JSON; `three.min.js` r128 (MIT, credited in `CREDITS.md`); `mapview.js`: `setMode("3d" | "top")` (lazy load; no WebGL = the flat map stays) and the camera calls (`fit`, `focusOn`, `zoom`, `panBy`, `pinch`, `pinchEnd`, `orbitBy`, `hexAt`, `project`) that go to whichever view is in use; `play.js`: Menu, View, "Tabletop view (preview)" (remembered as `bm_view`, or `?view=3d` / `?view=top`), a tilt button, right-drag orbit, two-finger pinch / twist / pan / tilt, a long press on a hex finds it with `hexAt`, no browser context menu on the 3D view; the new files are loaded by the page on demand and listed in `engine/lab/src/main.rs` (`PAGES`, 11), `tools/build_web_lab.py` and `tools/publish_web_lab.py`. `tests/check_web_tabletop.py` (14 checks, in `run_checks.py`).
  **Checked:** `check_web_tabletop.py` (14 of 14: the flat view loads no three.js; `?view=3d` builds 272 tiles from the Military Base board's data and draws; wheel, pan, right-drag, twist, tilt, tilt button, fit; the hex under a point and its card; back to flat; no WebGL keeps the flat map and says so; no page error), `check_web_ui.py`, `check_web_play.py`, `check_web_lab.py --battles 4`, `check_lab_server.py` and `check_play.py` all pass, and the flat view is unchanged (33 screenshots of a scripted battle before and after, within edge pixels). Not run: `run_checks.py` in full (the Rust reference battles: the engine did not change). Software WebGL only here: no frame-rate figure for the page itself (the mockup's S22 Ultra figures: 102 fps on 4,352 hexes).
  **Not done:** the 3D view draws the BOARD ONLY (no units, routes, tints, arrows or placards: steps 3 and 4). The board export drops two things the view wants: the road exit mask (roads join neighbouring road and pavement hexes instead) and `foliage_elev` (trees are two levels). Fire, smoke, mines and limbs have no data. The display settings (relief, glass, bevel, trees, skin) have no Menu items yet (step 5).

- **2026-11-25 (Claude, session 36), P10 BUILD STEP 1: THE MAP VIEW (`mapview.js`), NOTHING CHANGES VISIBLY. REVIEW PENDING (higher-level model).**
  **The owner, 2026-11-25:** "Yes. Godspeed." (start the build of the 3D tabletop map view, PROJECT_MAP P10; the first step is the projection layer with the flat SVG renderer behind it).
  **Built:** `engine/lab/web/mapview.js`: `MapView.create(svg, { rescale })` returns the view: `centre(label)`, `pts(cx, cy, k)`, `setBoard(board, { labels })` (the terrain image from `boardart.js`, the hit polygons, the numbers; `layers` = map, dyn, top), `k()` (map units per screen pixel) with `markScale()`, and the camera `fit`, `focusOn`, `zoom`, `panBy`. The code is the old `buildMap`, `applyView`, `focusOn`, `fit`, `zoom` and the pan of `play.js`, moved. `play.js` now holds `MV` and the aliases `centre`, `pts`, `focusOn`, `fit`, `zoom`; it no longer reads the viewBox. The file is registered in `play.html`, `engine/lab/src/main.rs` (`PAGES`), `tools/build_web_lab.py` and `tools/publish_web_lab.py`. New tools: `tests/play_page_visual.js` (a scripted battle on the real page, a screenshot of every distinct state) and `tests/compare_shots.py`.
  **Checked:** 33 screenshots of the same scripted battle (deploy, move order, waypoints, zoom, fit, target, fire; 390 x 780) before and after: identical within a few edge pixels (two runs of the SAME code differ by up to 18 pixels in a thin strip by the zoom buttons). `check_web_ui.py` (65 checks), `check_web_play.py` (the browser build plays two battles, with the page's SVG structure asserted), `check_web_lab.py --battles 4`, `check_lab_server.py --battles 4` and `check_play.py` all pass. Not run: `run_checks.py` in full (the Rust reference battles: one constant in `main.rs` changed, the engine did not).
  **Not done:** the draw functions still do arithmetic on `centre()` (`x + R * ...`); they move to label-based calls in step 3. NEXT: step 2, the WebGL board, terrain and camera behind the same view (no units).

- **2026-11-25 (Claude, session 36), 3D TABLETOP MAP: MOCKUPS, DECISIONS AND BUILD PLAN (P10 REVERSED). REVIEW PENDING (higher-level model).**
  **The owner, 2026-11-25:** "Ideally what I'm trying to create is the feel of sitting down and looking at a map on a table"; holotable art direction; "I want 3D models or 2D standies someday, we don't have the art for it. Best we can do is a slightly raised Hex base, and draw the megamek sprite onto that"; flat cards for the placards that shrink with the camera; "Transparency and adjustable camera to get around tall hills"; occupied hexes outlined; two-finger camera; "we should test actual maps. standard 16x17s and 1x2, 2x1, and 2x2 splices. Make sure it scales well on bigger maps"; "Bases need to remain hexs. It helps with the concept of Front"; "bigger mechs have bigger bases"; "And yes it does reverse it. You convinced me."
  **Built (mockups only; the working page and engine are untouched):** `reference_art/battlerom_ui/battlerom_tabletop_mockup.html` (v2: perspective camera over a table, SVG) and `battlerom_holotable_mockup.html` (v3.1: WebGL with three.js r128 from cdnjs, the repo's real boards, splices to 4x4, the 32x17 file, the 50x50 blank, MegaMek top-down sprites on raised bases, cards, cut-away, drop-lines, the two-finger camera, desktop / phone upright / phone sideways layouts, a speed test). Published as private Artifacts. Credits: `CREDITS.md` (sprites).
  **Findings:** draw calls stay at 30-50 from 1,088 to 4,352 hexes (instancing). The owner's Galaxy S22 Ultra: 60 fps average, slowest 1% 16.8 ms, 2x pixels, on both 32x34 and 64x68 (the display was capped at 60 Hz); with Adaptive refresh, 64x68: 102 fps average, slowest 1% 16.8 ms. The two-finger solver holds the ground under the fingers to a few world units (simulated finger paths); a first version drifted because each frame took its anchor from the already-moved camera, and one that waited for both fingers lost the movement before the gesture type was decided. The touch events arrive one finger at a time, so the solver works once a frame.
  **Decisions and plan:** PROJECT_MAP Section 0 P10 (rewritten) and Section 5. Later the same day (v3.2): hex bases scaled by weight (about 1/2 of the hex for a light 'Mech, 3/4 for an assault); relief calibrated in inches a level from the owner's table figures (hex 1.25 in, level 0.5-0.75 in; default 0.34 in); trees, buildings and the 2-level base on one level height. Then (v3.3): the BEVEL, a slope on every edge toward a lower hex (one cap shape per pattern of lower edges, instanced, so draw calls rose from about 40 to about 130 on a 2x2 splice; to merge in the build). The relief before v3.2 was 140% = about 0.17 in a level (v2: about 0.12 in). Then (v3.6): terrain art for every tile type listed in P10 (water as anti-hills with tether lines, continuous roads from the exit mask, pavement, rocks, magma, hazardous liquid, jungle, sand, swamp, mud, grey building blocks, animated fire and smoke, mine and limb symbols), the Terrain gallery map, solid unit bases, an Animated effects switch. Draw calls on a 2x2 splice rose from about 40 to about 136 (cap shapes, terrain layers; to merge in the build). Then (v3.7): dim shore-only water outlines, road ramps, joined buildings with roof slabs, smaller rough rocks, lower fire, thicker smoke capped at 2 levels, jungle trunks / double canopy / vines, rubble as a collapsed building (chunks, slabs, girders), round-tree option. Then (v3.8): shared road ramps, hex buildings with windows and level lines. NOT DONE: the build.
- **2026-11-25 (Claude, session 36), WELLNESS CHECK: PRINCESS AND CASPAR v MEGAMEK 0.51.01.14 (released 2026-11-24, tag `v0.51.01.14`). No code change. One unexplained bridge game logged, not pursued (the owner's order).**
  **The owner:** "Megamek 51.01.14 was released today. Need to do a wellness check for Princess and CASPAR. Make sure they're up to date."
  **Result: both clones are current.** Diff of MegaMek `0cc7d65` (2026-11-18, the commit both were last checked against) to `v0.51.01.14` in `client/bot/`: 8 files, almost all TO:AR gun-emplacement siting and fire (`Emplacement*.java`,
  `MultiTargetFireControl` indirect-missile mode, `FireControl.switchMissileMode` made package-visible) - not modelled here; plus walk-on deployment fixes and a "no unit can move" guard in `BotClient` / `Princess` - not modelled here.
  `Caspar.java`, `MutualSupportPathRanker`, `BasicPathRanker`, `PathRanker` untouched. Rules code touched outside the bots: weapon-enhancement linking refactor (Artemis / Apollo / RISC / insulator), a new TO:AUE insulated-laser
  critical on an unmodified attack roll of 2 (`EnergyWeaponHandler.checkInsulator`; we have no such rule: open for the owner if wanted), PPC capacitor cross-link dropped, iNarc pod removal under Core rules.
  **Checks:** MegaMek's BV for all 4,227 units of `data/meks.zip` remade with 51.01.14's `BVCalculator`: identical to `engine/reference/megamek_bv.tsv` (made with 0.51.01.7). The bridge jar builds against 51.01.14 (one old
  deprecation warning, `GamePhase.isOffboardReport` in `GameView.java:170`). Engine build, the 68 reference battles and `check_bridge_parity.py --quick` (65 of 65) pass. Live bridge games (our engine as Red v MegaMek's Blue,
  Hunchback duel, 4 each): v Princess 4 finished (2-2, one fallback "move: prone unit with no MP"), v CASPAR 4 finished (1-3 for Red's side by team number; see below).
  **The oddity (not explained):** CASPAR game 2 ended after 2 rounds with both Hunchbacks undamaged (all armour and structure full at round 3's declaration), then MegaMek went END_REPORT -> VICTORY on its own: no chat,
  no destroyed or withdrawn unit, no reason in `unified_log`. The record shows team 2 and team 3 both "0 survivors, 0 destroyed, 0 fled" with team 3 `bv_left` 1041, and `winning_team` 3. Not a launcher cap (`--rounds` 100;
  `/victory` is sent only when the round counter reaches 1). Replaying 16 more CASPAR games to catch it timed out with no records, so it is NOT reproduced; one game in eight, not seen in the Princess set. The owner's order: log it
  and do not pursue unless it shows again. If it does: keep that game's `bridge_<label>.log` and the MegaMek `unified_log` segment, and check MegaMek's `Victory` checks at end of round (and the record's survivor count) first.
  Baseline pins still read 0.51.01.7 (`megamek_bridge/README.md`, `build.sh`, `check_bv_megamek.py`, TASK_SPECS "tags up to v0.51.01.10"); not changed.

- **2026-11-25 (Claude, session 36), BTTT: ITS OWN RULES FOR SPEEDS, JUMPING, MASC, NARC, TAG, SPOTTING, ARM FLIP AND PILOTING; the jump rule CORRECTED. REVIEW PENDING (higher-level model).**
  **The owner, 2026-11-25:** "Narc, actuator hazard, masc/supercharger. If they had their own rules for spotting or damage gyro use those. The goal is still as faithful as possible. Give the bot every advantage its creator intended." I went back to BTTT's source for each (`Mech.cpp` `SpeedNeeded`, `MASCDist`, `JumpDist`, `PSRModifiers`, `Turn`; `BotAI.cpp`; `HexBoard.cpp` `UpdateWeaponsInRange` and `CreatePacket`).
  **Corrected:** BTTT's jump is NOT "the path fits the jump MP" (my first reading, and the obstruction rule the owner added on top of it). In `SpeedNeeded` the order is walk, run, MASC, supercharger, both, and only after all of those a JUMP when the hex DISTANCE from the move's start is within the jump MP: heavy terrain, turns and obstructions push a unit into a jump by themselves, which is what the owner described. The invented obstruction rule (`land_ahead`) is gone.
  **Built in `bttt.rs`:** `Limits` (BTTT's speeds; the walk ends at a position no speed covers; a jump costs its distance; best of six facings); BTTT's turn-cancelling rule in the walk (a turn the opposite way to the step before undoes it and refunds its MP: what makes its walk-round work); BTTT's PSR arithmetic (`psr_modifiers`: gyro +3 / +6, hip +2, leg actuator +1, half the legs gone +5; the penalty is the damaged count x those modifiers plus the pilot's skill, running counts
  gyro and hips, jumping counts the leg actuators too); the MASC / supercharger penalty (10 for each turn in a row the path's booster has been used); MASC / supercharger asked for only when the best path needs them (`wants_boost`, called in `equipment_systems::resolve_movement_boosters` for a BTTT unit; the engine still rolls them); Narc (a launcher worth 20 at an enemy with no pod, 0 at one with a pod); BTTT's damage formula (0.6 of a missile
  rack's size, 0.8 with Artemis, a Streak counting every missile in the dropping ratio and its heat scaled by its chance to hit; an Ultra / Rotary at its top rate and heat); TAG weapons out of ordinary fire and BTTT's own TAG phase (`choose_tag`); spotting (`choose_spot`: nothing to shoot, spot for the nearest enemy); the arm flip for a rear-arc enemy with no twist; standing up as the whole move, walking if a damaged gyro or hip would make running risky.
  **Not replicated, on purpose:** BTTT's Value still counts a weapon it has dropped (an apparent bug; the dropped weapon's shots go to 0 but its entry stays). **Not possible here:** an Ultra / Rotary's partial shot counts (the engine's declaration carries no shot counts: it is dropped whole); BTTT's "working Artemis" is any linked one. **Checked, not changed:** its stand-up with MASC is commented out in their source.
  **Tests:** `tests/bttt.rs` (the piloting arithmetic on a real unit, a MASC unit asks for its MASC and the engine rolls it, jumps by distance, weapon dropping on controlled heat), unit tests of the speed rule; two new reference battles `bttt_both__cov_masc_always` and `bttt_both__cov_arrow_tag` (six BTTT reference battles; the 62 others unchanged; the BTTT logs re-saved on purpose); bridge parity 65 of 65; BTTT on both sides of all 81 pool scenarios plays with no panic.
  **A first look at strength after the changes:** BTTT against each bot, both seatings of two mirror scenarios (`hy_duel_griffin`, `hy_4v4_lance_woods`), 20 battles a seating, seed 1, `tools/round_robin.py --bots bttt,gladiator,princess,hydra,caspar` (records `bttt_faithful_2026-11-25`, after its own speed, jump, MASC, Narc, TAG, spotting and piloting rules went in): BTTT wins 24% of the decided battles against Gladiator (19 - 60, 1 undecided), 30% against Princess (24 - 56), 9% against Hydra (7 - 71, 2 undecided), 51% against CASPAR (41 - 39), and 22 - 18 against itself (Red - Blue); its strength-left margin is -0.11, -0.12, -0.14 and -0.04. Before those rules (`bttt_baseline_2026-11-25`): 18%, 31%, 11% and 39%. Two scenarios and 80 battles a pair: a first look, not a ranking, and the changes are inside the noise (the owner: 40 a seating for a decision, 400 a match-up for a fluke).

- **2026-11-25 (Claude, session 36), BTTT JUMPS OVER AN OBSTRUCTION (the owner's addition; first thought NOT in BTTT: SUPERSEDED the same day by the entry above, BTTT's own rule does it). REVIEW PENDING (higher-level model).**
  **The owner, 2026-11-25:** "If it walks the path, jump should happen if terrain gets in the way." BTTT itself walks round an obstruction and jumps only when its path outruns its running MP. **Built:** in `bttt.rs`, when a step forward is refused by terrain or a unit in the hex (`obstructed`: blocked or not allowed, not a lack of MP) and the unit has any jump MP,
  `land_ahead` values the hexes straight ahead within jump range as jump landings (only where `combat::build_jump_states` lets the unit land; never in a hex another unit stands in); the best is kept if it beats everything the walk and its walking round found, and takes the best of its six facings. It is one more candidate, so a jump is made when it is worth more than going round, not
  always. Units with jump MP at or under their run MP now jump too. **Seen:** the 8 v 8 valley, Reds 7 and 8 jumping 2 to 4 hexes. **Tests:** `tests/bttt.rs` (a unit whose jump MP does not exceed its run MP jumps on the valley in three seeds: it can only be an obstruction). **Reference battles changed on purpose:** `bttt_blue__hy_4v4_heavy_hills` and `bttt_both__hy_2v2_grass` (logs and events re-saved
  with `--update`); the other 64 are identical; bridge parity 63 of 63. **Not done:** landing off the line ahead (only the straight line is tried), a jump that starts after a walk (a jump is flown from where the move began).

- **2026-11-25 (Claude, session 36), BTTT JUMPS WHERE ITS PATH RUNS PAST ITS RUNNING MP (a first reading, CORRECTED the same day: the entry above has BTTT's real rule). REVIEW PENDING (higher-level model).**
  **The owner asked** "Is bttt supposed to jump?" and then "Yes" to adding it. In BTTT the bot never chooses to jump: the speed follows from the MP its path used, so it jumps only when the path runs past the running MP and fits the jump MP (jump MP above run MP). Done in `bttt.rs`: when
  jump MP > run MP the walk goes on to the jump MP; a position past the running MP is valued as a JUMP LANDING (mode Jump, hexes and MP = the distance flown, only where `combat::build_jump_states` lets the unit land with that facing); the best landing takes the best of its six facings (BTTT turns right six
  times and keeps a facing only if it beats the value so far); the pick is a Jump with no route. The counted stub `bttt_jump` is gone. **Seen:** Asymptote (walk 3, run 4, jump 5) jumps 5, 4 and 2 hexes; the Griffin (run 8, jump 5) never does, as in BTTT. **Tests:** `tests/bttt.rs` (every jump costs its distance within the
  jump MP, which is above the run MP; a jump's MOVE has no MOVE_PATH), a fourth reference battle `bttt_red__ref_Asymptote_vs_HeatGear_maxheat30_seed2` (the other 65 logs and event files unchanged), bridge parity 63 of 63. **Not done:** BTTT's penalty for jumping with damaged leg actuators or feet (only the gyro / hip penalty for running is in).

- **2026-11-25 (Claude, session 36), BTTT'S BOT RE-IMPLEMENTED: THE FIFTH BOT, A BASELINE (P8 -> P16). REVIEW PENDING (higher-level model).**
  **The owner's call, 2026-11-24:** "get a faithful version of BTTT up and running." BTTT (Raptor007) has no licence, so nothing is copied: `engine/core/src/bttt.rs` is written from its algorithm (PROJECT_MAP P8), on this project's rules. The bot is
  described in `INTEGRATION__BOTS.md` (section "BTTT") and PROJECT_MAP P16; Section 6 has three new rows (movement; target, weapons and twist; which unit moves).
  **Built:** the walk toward each enemy on `step_walk.rs`, BTTT's own value formula at every position on the way (weapon part from the engine's to-hit numbers and expected damage; its heat rule; its discounts and bonuses), the best path walked exactly (the pick carries its route; its PSRs and
  hazard are the route's own, `drawn_route::route_gate`), firing and the torso twist, a deterministic stand-in for its random unit order. `btsim --bttt TEAM`, `Scenario::bttt_teams`, the Lab's bot list (label "BTTT", no settings), `CREDITS.md` and the website's About line (ideas studied, nothing used).
  **The route now travels in the bridge's pick JSON** (`pick_json` / `pick_back`), so a replayed answer walks the same route (without it the parity check would have replayed BTTT's route as the engine's own). **Tests:** `tests/bttt.rs` (a BTTT team plays a battle and every MOVE_PATH ends at its MOVE with no backward step; the same seed gives
  the same battle and not Gladiator's; the weapon-dropping rule on controlled heat), unit tests of its geometry and to-hit line, three new reference battles (`bttt_red__hy_duel_griffin`, `bttt_blue__hy_4v4_heavy_hills`, `bttt_both__hy_2v2_grass`; the other 62 logs and event files unchanged), bridge parity 62 of 62. **A first look at strength:** BTTT against each bot, both seatings of two mirror scenarios (`hy_duel_griffin`, `hy_4v4_lance_woods`), 20 battles a seating, seed 1, `tools/round_robin.py --bots bttt,gladiator,princess,hydra,caspar` (records `bttt_baseline_2026-11-25`): BTTT wins 18% of the decided battles against Gladiator (14 - 63, 3 undecided), 31% against Princess (25 - 55), 11% against Hydra (9 - 70, 1 undecided), 39% against CASPAR (31 - 49), and 19 - 21 against itself (Red - Blue); its strength-left margin is -0.12, -0.15, -0.18 and -0.07 against them. Two scenarios and 80 battles a pair: a first look, not a ranking (the owner: 40 a seating for a decision, 400 a match-up for a fluke).
  **Not done / differs on purpose:** (jumping: done the same day, see the entry above), BTTT's MASC / supercharger streak penalty, its physical attack choice (Gladiator's is used), a hex another unit stands in is never entered, damage per hit is the engine's expected value. Unit order is a hash, not dice.

- **2026-11-25 (Claude, session 36), ROUTES ARE WALKED AS DRAWN (P15). REVIEW PENDING (higher-level model).**
  **The owner's call, 2026-11-24:** "Follow the route as drawn. I suspect the engine might not be avoiding hazards, simply accepting their cost to get to desired hexes instead of looking for a way around the hazard.
  Follow as drawn lets the humans avoid hazards at least." This replaces his 2026-11-22 ruling (the engine's own best route to the last waypoint was fine, a known issue).
  **What I found about the suspicion:** the movement DP (`pathfinder.rs`) does prefer the route with the least hazard, but only among routes that reach the same (hex, facing) for the same MP; and the play page lists only the cheapest
  MP of each (hex, facing, mode), so a hazard-free route that costs one MP more is never offered. `tests/drawn_route.rs` finds such cases on the lava boards (Caustic Valley (Lava), Devil's Bath (magma)): 4 starts where the cheapest
  way to a hex crosses magma and a waypoint gives a route of zero hazard within the unit's MP. I did NOT measure whether the bots' scorers weigh the hazard of the cheapest route against a detour: untested.
  **Built:** `engine/core/src/drawn_route.rs`: the route through the waypoints (`chain`: the cheapest way to each in turn, any facing between, the cheapest total wins), what the move can end in from its last hex (`reach`), and the
  finished move (`finish`); every number is read off a replay through `step_walk::Walker`. `Pick` gets `route: Option<Vec<Step>>` (None for every bot); the play page sends the waypoints with the move; `play_session.rs` rebuilds the route,
  refuses an answer that does not end at the last waypoint ("the move must end at the last waypoint"), and gives the route's own PSRs and hazard as the `PathGate`; `orchestrator::walk_path` walks the route's steps (so each PSR and each
  hazard is taken where the route puts it) and the MOVE_PATH event shows the route walked. The `way` query's entries now carry the route's own `hexes`, `tmm`, `heat`, `psrs` and `hazard` (before: the engine's best route's). **Tests:**
  `tests/drawn_route.rs` (routes round a hazard found on two lava boards, with the walker accepting each; a scripted person's drawn route through a waypoint off the engine's cheapest way is walked and shows step for step in MOVE_PATH, ending
  at its hex and MP), `check_play.py` (a way entry carries the numbers; a drawn move that ends elsewhere is refused in words; the right one is accepted), both added to `run_checks.py`. **No results changed:** all 62 reference logs and event files
  identical (bots carry no route), bridge parity and every website check pass (the website check needs the wasm target: `rustup target add wasm32-unknown-unknown`, installed in this container for the run).
  **Not done:** backward steps inside a waypoint leg (the tables are built without them: a hex cheapest to reach in reverse cannot be a waypoint), jumps / stand-ups / entries / charges (no waypoints), a typed order format for saved routes (P11).

- **2026-11-24 (Claude, session 36), STEP WALKER AND THE MOVE_PATH EVENT (BTTT raid, P8 -> P15 / P16). REVIEW PENDING (higher-level model).**
  **Why:** the owner asked what BTTT (github.com/Raptor007/BTTT) holds that is useful and what its bot is based on, then chose items 1 (step-by-step movement) and 2 (a BTTT-style bot). Reading showed
  the bot is original and weak (a one-turn greedy expected-damage bot; findings in PROJECT_MAP P8) and that BTTT has no licence, so the bot is to be re-implemented, never copied (P16, not built).
  **Built (item 1):** `engine/core/src/step_walk.rs`: `Walker` steps a ground move one step at a time (forward, backward, turn left, turn right) with the DP's own cost, PSR, hazard and budget rules
  (`terrain_rules::step_cost / step_psrs / turn_psrs / step_hazard`), `legal_steps`, `walk`, `route_text`. `engine/core/tests/step_walk.rs` holds it to `pathfinder.rs`: on 6 boards (hills, rough
  ground, water, lava) from 4 starts each and 4 budgets, EVERY route the DP can rebuild (41,952; 1,525 with a backward step, 503 with PSRs, 2,629 through hazards) replays to the same hex, facing, MP, forward
  count, PSR counts and hazard, and walking the whole step graph reaches exactly the DP's (hex, facing, MP) set. Refusals say why (blocked, not allowed, out of MP, no backward budget).
  **The route in the events (item 1b):** main already had the event records (session 36 part 1: destination only). New kind `MOVE_PATH` (list version 1 -> 2): the route of the MOVE before it as "HEX/S/MP"
  steps. The engine never derives a route for a plain-ground move (`walk_path` runs only when the route has terrain PSRs or hazards), so `orchestrator::move_route` finds it with the read-only `path_to`
  BEFORE the unit moves and only when events are on (a dry run never does). **Found by checking all 62 reference battles, not one:** a move that stopped early (bogged down in a hazard) wrote the whole
  planned route; fixed by cutting the route where the move stopped (and writing none if the stop does not lie on it). **Proof nothing else changed:** all 62 reference LOGS identical; the 62 event files
  differ only by the added MOVE_PATH lines (3,542) and the version header (checked line by line against git); every MOVE_PATH ends at its MOVE's hex and MP (`check_events.py`, and over all 62 battles).
  Reference events re-saved with `check_rust_reference.py --update` (events only). **Not done:** wiring a drawn route into the play page (the owner's call, Section 4 waypoint known issue: his 2026-11-22
  ruling stands), jumps / stand-ups / charges (no route), the bot (P16).

- **2026-11-24 (Claude, session 36), EVENT RECORDS AND SEARCH, PART 2: THE REFERENCE LIST REBUILT BY EVENT COVERAGE; THE ANSWER KEY RETIRED. REVIEW PENDING (higher-level model).**
  **Measured:** `tools/event_coverage.py` played every one of the 91 reference battles and the 63 answer-key scenarios (`engine/fixtures`, seed 1, own bots) with events on. Before: 5 of the 33
  event types were in fewer than 3 battles (BUILDING_ENTER / BUILDING_LEAVE 1 battle, PHYS_DFA 1, TAG_DESIGNATE 1, HOMING_HIT none); a long set repeated the common ones thousands of times
  (INITIATIVE_ROLL 154 battles, MOVE 154, ATTACK 152...). **Chosen:** `tools/choose_reference_set.py` (greedy cover, cost = measured seconds): every event type in at least N = 3 battles (the owner's start value;
  counted in BATTLES, not events), plus the long full-length bot battles to guard against stalls and slow drift, plus three safeguards so a leaner list does not quietly stop testing code: every
  Hydra / CASPAR switch variant on a small scenario stays, every weapon the old set fired is still fired (`WEAPON:` keys), every piece of equipment, engine, gyro, cockpit, armor and myomer it fielded is
  still fielded (`GEAR:` keys: the `cov_` battles exist for these, and events alone do not show that a Taser, a capacitor, a turret or a partial wing was in the fight). **Purpose-built scenarios**
  (`tools/make_event_scenarios.py`, added to `scenarios.zip`, 8 battles): `ev_tag_homing_a/b/c` (a Patriot's TAG hits and a Legionnaire's homing Arrow IV lands: TAG_DESIGNATE, SPOT, HOMING_HIT),
  `hydra_both__ev_dfa_a/b` (Hydra on both teams of jump 'Mechs: a death from above, which only Hydra makes, about 1 battle in 50), `ev_building_a/b/c` (a Cataphract and a Black Hawk across the
  Military Base: BUILDING_ENTER / BUILDING_LEAVE). **Old count 91, new count 62** (54 of the old ones kept, 8 new). **Run time of `check_rust_reference.py`:** 86 s standalone / 98-120 s inside `run_checks.py --full` before (91 battles, 4 cores), 54 s / 72 s after
  (about 405 s of battle time before, 255 s after); `check_bridge_parity.py --quick` 128 s after (108-170 s before); `check_bridge_parity.py --quick` plays the same list. **Event types still uncovered: none** (every one is in at least 3 battles; the thinnest are TAG_DESIGNATE 4,
  BUILDING_ENTER / BUILDING_LEAVE / PHYS_DFA / HOMING_HIT / WATER_ENTER / HAZARD 3-5). Sub-cases never seen in any battle: a TAG aimed at the hex, a homing hit on a hex, a failed restart roll, a shutdown
  from anything but heat, area-effect as an attack family (and skids: the engine has no skid rule). **The check now reports each event type's count across the list and fails if any type
  drops to zero** (a NOTE below 3 battles); `check_events.py` tests that rule.
  **Switch-over:** `engine/reference/battles.txt` is the list (each line says why the battle is there); `check_rust_reference.py` plays only it (`--all --out DIR` plays the whole pool). Every new battle was saved with `--update`
  and replayed a second time identically (62 of 62; logs AND events). The two battles at the turn cap, `ref_Asymptote_vs_Asymptote_seed12345` and `hydra_nowait_red__hy_8v8_valley`, stay on purpose as stall
  guards (NOTE: turn cap, "a possible flaw", the owner). The long battles kept: `team_12v12_princess_v_gladiator`, `hy_12v12_valley` (12 v 12), `team_3way_mixed` (64 turns), `hy_4v4_lance_woods` (46),
  `caspar_blue__hy_4v4_heavy_hills`, `team_4v4_princess_v_gladiator`, the two cap battles. **Dropped from the old 91 (the event types each had, and which kept battles carry them now):**
  `caspar_red__hy_8v8_valley` (22 event types) now by hydra_red__hy_4v4_lance_woods (22)
  `cov_brawl_3` (21 event types) now by cov_supercharger_always (20), team_12v12_princess_v_gladiator (1)
  `cov_brawl_4` (21 event types) now by cov_supercharger_always (20), team_12v12_princess_v_gladiator (1)
  `cov_brawl_princess` (21 event types) now by caspar_blue__hy_4v4_heavy_hills (21)
  `cov_hills_desert` (15 event types) now by cov_supercharger_always (15)
  `cov_hvac_31` (17 event types) now by team_12v12_princess_v_gladiator (17)
  `cov_hvac_32` (17 event types) now by team_12v12_princess_v_gladiator (17)
  `cov_hvac_33` (17 event types) now by team_12v12_princess_v_gladiator (17)
  `cov_inferno_imp` (20 event types) now by hydra_both__ev_dfa_b (20)
  `cov_magma_board` (15 event types) now by team_12v12_princess_v_gladiator (15)
  `cov_magma_start` (14 event types) now by hydra_nowait_red__hy_8v8_valley (14)
  `cov_melee_spikes_lance` (14 event types) now by team_12v12_princess_v_gladiator (14)
  `cov_taser_31` (18 event types) now by hy_4v4_lance_woods (18)
  `cov_taser_32` (18 event types) now by hy_4v4_lance_woods (18)
  `cov_taser_33` (18 event types) now by hy_4v4_lance_woods (18)
  `cov_woods_smoke` (20 event types) now by hy_4v4_lance_woods (19), team_4v4_princess_v_gladiator (1)
  `hy_2v2_grass` (18 event types) now by team_12v12_princess_v_gladiator (18)
  `hy_4v4_heavy_hills` (18 event types) now by team_12v12_princess_v_gladiator (18)
  `hy_4v4_lance_grass` (20 event types) now by team_4v4_princess_v_gladiator (20)
  `hy_8v8_valley` (19 event types) now by team_12v12_princess_v_gladiator (19)
  `hy_duel_awesome_hills` (15 event types) now by team_12v12_princess_v_gladiator (15)
  `hy_duel_griffin` (17 event types) now by team_12v12_princess_v_gladiator (17)
  `hy_duel_hunchback_woods` (16 event types) now by hy_4v4_lance_woods (16)
  `hydra_first_blue__hy_8v8_valley` (21 event types) now by team_12v12_princess_v_gladiator (21)
  `hydra_red__hy_12v12_valley` (24 event types) now by team_4v4_princess_v_gladiator (23), hydra_nowait_red__hy_8v8_valley (1)
  `ref_Asymptote_vs_HeatGear_seed5` (15 event types) now by hy_4v4_lance_woods (15)
  `ref_Asymptote_vs_Synthetic_maxheat30_seed2` (16 event types) now by team_12v12_princess_v_gladiator (16)
  `ref_Atlas_AS7-K_vs_Archer_ARC-2R_seed2` (15 event types) now by team_12v12_princess_v_gladiator (15)
  `ref_Atlas_AS7-S2_vs_Kintaro_KTO-19_seed1` (17 event types) now by team_12v12_princess_v_gladiator (17)
  `ref_Black_Hawk_F_vs_Cataphract_CTF-3D_LargeLakes1_seed1` (15 event types) now by hy_4v4_lance_woods (15)
  `ref_Black_Hawk_F_vs_Cataphract_CTF-3D_MilitaryBase1_seed1` (17 event types) now by ev_building_b (16), team_12v12_princess_v_gladiator (1)
  `ref_Cataphract_CTF-3D_vs_Emperor_EMP-6D_seed1` (16 event types) now by team_12v12_princess_v_gladiator (16)
  `ref_Kintaro_KTO-19_vs_Atlas_AS7-K_seed2` (17 event types) now by team_12v12_princess_v_gladiator (17)
  `ref_Kontio_vs_Hammerhead_seed12345` (16 event types) now by team_12v12_princess_v_gladiator (16)
  `team_12v12_gladiator_v_gladiator` (19 event types) now by hydra_nowait_red__hy_8v8_valley (19)
  `team_4v4_gladiator_v_gladiator` (18 event types) now by team_12v12_princess_v_gladiator (18)
  `team_4v4_princess_v_princess` (19 event types) now by team_12v12_princess_v_gladiator (19)
  What the dropped ones leave thinner (bot set-ups, not events): Princess v Princess (`team_4v4_princess_v_princess`, `cov_brawl_princess`; Princess still plays `team_12v12_princess_v_gladiator` and `team_4v4_princess_v_gladiator`), Gladiator v Gladiator
  at 4 v 4 and 12 v 12 as their own battles (`hy_12v12_valley`, `hy_4v4_lance_woods` remain), the 3- and 4-way brawls (`cov_brawl_3`, `cov_brawl_4`; `team_3way_mixed` remains), Hydra on 12 v 12 (`hydra_red__hy_12v12_valley`; `hy_12v12_valley` plays the same
  map with Gladiator) and CASPAR on 8 v 8 (`caspar_red__hy_8v8_valley`). The weapon and gear coverage is unchanged by construction (the chooser's own check found no weapon or gear that only a dropped battle had).
  **The answer key is retired as a standard:** `engine/core/tests/stage6_battles.rs` removed (its `known_changes` list is in git history). `engine/answer_key.tar.xz` and `tools/unpack_answer_key.py` STAY: `cl1_setup`, `stage6_attach` and
  `cl2_history` (all in `run_checks.py`) read the unpacked units, boards and settings. CLAUDE.md, README.md, PROJECT_MAP Section 0 and `INTEGRATION__RUST_PORT.md` no longer call it the "exact match or not done" standard.
  **New standing rule (PROJECT_MAP Section 7):** every deliberate change that alters a saved battle gets a Change Record line naming the battles and the reason.

- **2026-11-24 (Claude, session 36), EVENT RECORDS AND SEARCH, PART 1. REVIEW PENDING (higher-level model).** The owner: "a way to search sets of battles for events"
  (a turn where a 'Mech took 4 engine hits in one phase; a 1v1 where both destroyed each other's gyro the same turn; and the replay tab must have it too).
  **The engine now writes EVENTS as data** (`engine/core/src/events.rs`, `Battle::ev(KIND)...emit(b)`; list version 1, 33 kinds, `INTEGRATION__EVENTS.md`): initiative rolls
  (tie re-rolls by round), moves / chosen moves / stand attempts / falls / water, building and hazard entries, the physical attacks, every ranged attack (family, number, roll,
  hit) and the HIT that lands (location, damage, attacker, weapon), TAG designation / spotting / indirect fire / homing hits, criticals by slot type, component destruction,
  ammo explosions with or without CASE, locations and units destroyed (cause), pilot hits, consciousness and restart rolls, shutdowns, heat each turn, target / move choices and hold-fire reasons.
  Written beside the log lines they match, from numbers the code already holds: **no dice, no decisions**; off unless asked (`btsim --events`), never in a dry run or a Hydra playout (cloning a
  battle drops them). Hooks: orchestrator (phase markers, initiative, moves, heat level), attack_resolution (attack, hold fire, target, homing, actor of a HIT), damage_resolution (HIT in
  `apply_damage`, CRIT, component, explosion, location), piloting_rolls (fall, stand, consciousness, pilot hits), physical / charge / dfa, tag / spotting, hazards, heat. **Skids are NOT recorded:
  the engine has no skid rule** (the owner's list named them). WATER / BUILDING enter-leave compare the two ends of a move only.
  **Proof it changes nothing:** `tests/check_rust_reference.py` (not `--update`) on the unchanged saved logs: 91 of 91 byte-identical; the check now plays every battle with events ON, so every run proves it
  (and `tests/check_events.py` compares a battle's results with events on and off); `check_bridge_parity.py --quick` 83 of 83.
  **Stored with each battle:** `btsim --events [--events-out FILE]`, in the `--stream` line; trial tools keep a gzip sidecar per batch (`trial_records/events/<records>/<batch>.events.jsonl.gz`, named in the
  records line's `"events"`; its header holds the exact `btsim` command), the reference battles `engine/reference/events/<name>.events.jsonl.gz` (compared by the reference check; saved with `--update`, logs unchanged),
  and every replay page carries its events. Old records have none and are skipped. **Size, 100 battles:** duels 0.30 MB gzipped (4.5 MB raw), 2v2 0.35, 4v4 0.77, 8v8 1.6 MB; recording costs 2-7% of run time.
  **Search:** one engine, `engine/lab/web/events_query.js` (kind and field filters, sequences with `$a.u` references, same turn / phase, group + count, `u_team`); `tools/search_events.py` runs it under node and prints battle,
  seed, turn, phase, the events and the exact `btsim --sims N --history N` replay command; the replay page has a **Search events** panel (prepared searches in `events_examples.json`, event type and filters, JSON) whose
  results jump the replay to that turn and phase (`tools/sync_events_query.py` keeps the page's copy current; the test fails when it is not). Tests: `tests/check_events.py`, added to `run_checks.py` at the engine level.
  Known limits are in INTEGRATION__EVENTS.md. Part 2 (coverage, a dense reference set, retiring the answer key) follows.

- **2026-11-24 (Claude, session 35), PUBLISHED: the public source (`publish_public.py --push`, main 47c7bc7..07d3ac4, 1056 commits, no private paths or
  personal emails) and the website (`publish_web_lab.py --push`, gh-pages), from private main 37e5e9b (PR 332). Checked live at
  logajam.github.io/battletech-combat-lab (the new play.js is served). The owner plays this browser version.**

- **2026-11-24 (Claude, session 35, work order), ENGINE PASS AND REPORTS. REVIEW PENDING (higher-level model).** The owner's work order (PROJECT_MAP Section 4).
  (1) Design-record audit (PLAYER_DECISIONS Section 25; 25 findings, nothing changed). (2) Engine pass, a person's units only unless said: an attack aimed at a
  hex takes the immobile -4 and ignores the target hex's terrain (p.64-66; TAG at a hex; every side); turning while prone (p.51, `BotSet::prone_turn`); dropping to the
  ground (p.51, `drop_prone`); voluntary shutdown and restart (p.105, player_choices `power_request` / `held_off`, heat.rs); ejection (TO:AR p.164-165, `eject`);
  the MegaMek movement audit (Section 4 engine-pass item 3). Ground targeting waits for the owner's scope call. (3) Reports: "[Resolve] A -> T: weapon" and
  "Slot roll: N on 1DM" lines (reference logs updated, each checked to differ only by the new lines; stage6 `known_changes` drops them); the play report
  attack by attack with damage boiled down, critical hits highlighted with their check roll, a "Dice details" option, phase headings, opening at the latest
  phase; Get Results (`results::battle_line` moved into the core; the Lab opens the played battle as a one-battle run); physical attacks in the per-weapon
  statistics (physical.rs `tally_physical`: punches, kicks, clubs, pushes, charges, DFAs; physical kills now counted). Tests: check_play.py (kit game:
  drop, prone turn, shutdown, eject), check_web_play.py (Get Results).

- **2026-11-24 (Claude, session 35, later), INITIATIVE DICE IN THE LOG; TAG'S NUMBER SPELLED OUT AND REPORTED BEFORE THE RANGED PHASE (bug B16). REFERENCE LOGS UPDATED. REVIEW PENDING (higher-level model).**
  The owner: "The dice rolls to determine initiative every turn should be shown"; "The roll needs to be in the report"; and, on the answer key, "The answer key is there to prevent
  unintended changes. Its not there to hold us back." (1) Every turn's Initiative line ends with the dice: "Initiative: Red lost the roll, moves first (rolled Red 7, Blue 7; tie
  re-rolled Red 3, Blue 6)." (`forces::initiative_order` keeps each round's throws in `Battle::initiative_throws`; `orchestrator::log_initiative`). (2) A TAG line's number carries
  its parts, as the ranged lines do (`attack_resolution::weapon_attack_parts`, read only and after the roll). (3) The play report gives TAG its own section, shown as soon as the TAG
  step ends (p.200: TAG is resolved before the Ranged Attack Phase). No dice or decision changed: all 91 reference logs were rewritten (`check_rust_reference.py --update`) and checked
  line by line to differ ONLY in those two kinds of line (2,246 Initiative lines, 1 TAG line). The answer-key test (`stage6_battles.rs`) takes the two additions back out (`known_changes`)
  and gives the same results as main, where 41 of its 63 battles already fail (PROJECT_MAP Section 4, "The answer key has drifted"). A title-bar version of the dice was tried and taken
  out (the owner: that spot is for whose turn it is). The fire-screen ideas for B6 / B7 / B8 were parked as a patch (the owner: hold onto them for comparison). Tests: `check_web_play.py`
  (each Initiative line carries the dice; a designation shows in the report, parts spelled out, before the fire step).

- **2026-11-24 (Claude, session 35), BATTLEROM BUG HUNT: five of the owner's play bugs fixed (Section 24 items 2, 10, 11 for TAG, 13, 15). REVIEW PENDING (higher-level model).** The owner: "Start the
  bug hunt. Nuke them from orbit authorized." (1) B15 + B10, "skip TAG ended my firing phase": a page bug, not TAG. After Fire! the page answers the engine's questions from the plan; the engine
  asks "another target?" only while another enemy can be a secondary target (`Screen::secondary` returns at once when none can), so with one enemy left the plan stayed open and answered that
  'Mech's next target question, a turn later, with "hold fire" by itself. The plan now records the number of the last question it answered and acts only on the next one; any other kind of
  question ends it (`play.js` `scriptLive`). Reproduced with the owner's case (one Raven RVN-3L v one Atlas, seed 5: Skip TAG on turn 4, then the page held fire on its own) and kept as
  `check_web_play.py` part 5 (fails on the old page: 1 auto-answer; passes now). (2) A2: standing up is planned with the move. While the stand_up question waits the page can ask
  "reach" / "path" for the moves after a first-try stand (2 MP, any facing free, Core p.51) and answers {stand, plan}; nothing is rolled until Move! is held, and x goes back to the
  prone choice (`play_session.rs` `Screen::stand_plan`, used as the movement question's preset only right after that unit stood). Turning in place: the 'Mech's own token covered its
  hex, so it could never be picked; a tap on the 'Mech now picks it, and with nothing chosen the turn arrows ring the 'Mech (any move). (3) B11: TAG left the person's ranged weapon list
  (Core p.200: its attack is its own step before the Ranged Attack Phase; the bots never fired it there, so no battle result changes). (4) B13: a long press on a unit opens its
  Inspector (friend or enemy; the owner's ruling of 2026-11-24) instead of the hex card, on the map and on the strip chips, and a press may wobble 10 px (it was cancelled at 2 px, so on a
  phone it never fired). Tests: `check_play.py` (a stand planned with a turn in place, no TAG row), `check_web_play.py` part 5. Found, not built: a 'Mech that stays prone may still turn
  at 1 MP a hexside (p.51); the engine gives it no move. Reference battles unchanged.

- **2026-11-24 (Claude), BATTLEROM PLAY UI: design session, docs and a sketch only (no engine or page code changed). REVIEW PENDING (higher-level model).** The owner's goal list recorded as PROJECT_MAP
  Section 0 items P1-P14 (custom units on the website, saved starting conditions, long-press play UI, alternate timelines, download upkeep and button, peer to peer, MegaMek bridge from the website,
  the BTTT raid with licence note, Elo tournaments with BV-blind ratings, one order format, tournament setup in the Lab, a joke "Pay Your Bills" button, community cross-links, isometric map view).
  New: `INTEGRATION__UI_DESIGN_NOTES.md`, `INTEGRATION__UI_DECISION_HOMES.md` (every player action with its home; MegaMek bridge section; plain-word homes), `reference_art/battlerom_ui/weapon_grid_sketch.html`.
  The owner's rulings that day: the data sheet leaves the screen and becomes the Inspector (long press); the weapon layout is a clear critical-table overlay with the target pinned in the centre column
  (DECISION_HOMES Section 10 item 2); Elo is BV-blind and every pairing swaps sides; BTTT has no licence (get the author's OK or re-implement; credit it). Alpha-2 is the current download and predates all work since 2026-11-14.

- **2026-11-22 (Claude, night), BATTLEROM: the owner's list of bugs and features recorded (docs only).** 28 items, none started (the owner: compute for the week is too low for more tasks);
  `INTEGRATION__PLAYER_DECISIONS.md` Section 24, pointer in PROJECT_MAP Section 4. REVIEW PENDING (higher-level model) for whoever builds them.

- **2026-11-22 (Claude, night, second round), BATTLEROM: fire screen with split fire, TN line items, spoiler-safe report, hazards. REVIEW PENDING (higher-level model).** The owner's play-through
  (PLAYER_DECISIONS Section 23). Engine: `next_secondary` on `RangedBot` / `BotSet` / `Controller` (a person's secondary targets, attack_resolution.rs, orchestrator.rs, human_bots.rs),
  `play_session.rs` `target_preview` / `target_query` / `decl_req_json` / `Screen::secondary`. Page: the fire screen, `tnCard`, the report queue (`feedLog` / `releaseLog`), `hazardList`, Place!,
  placards at a constant screen size. No change to bot battles (the reference battles are run before the merge). Tests: `check_play.py` (preview, secondary), `check_web_play.py` (fire screen, number
  card, report pop-up and spoiler rule, hold buttons).

- **2026-11-22 (Claude, late night), BATTLEROM: audit fixes (weapons first, real TNs, long-press Move!). REVIEW PENDING (higher-level model).** The owner's answers to the audit
  (PLAYER_DECISIONS Section 22). `play_session.rs`: `target_preview` (the `preview` query of the target question: weapon rows, and each enemy's number per weapon from a quiet dry
  declaration). `play.js` / `play.html`: weapons-first target step (panel, arcs and bands, enemy pills, arrows, Target!), centre and range line in the fire step, a number on every
  weapon row and the real to-hit parts, rear-armour pips, Report moved to the detail header, REC in the title bar, no Stay button (Move! held for 0.6 s; stay when nothing is
  planned). No change to a battle's results. Tests: `check_play.py` (preview), `check_web_play.py` (target step, tap ignored / hold commits, rear pips, header buttons).

- **2026-11-22 (Claude, night), BATTLEROM: waypoints. REVIEW PENDING (higher-level model).** The owner: a waypoint plan only has to fix the destination and the mode; the unit's
  own best-TMM route is fine, as a known issue. `play_session.rs`: `way_query` (the `way` query, served in the move-order and movement questions). `play.js`: waypoint planning
  (numbered markers, re-lit range, route line, undo one at a time). Tests: `check_play.py` (the query, an impossible hex refused), `check_web_play.py` (two waypoints planned and undone
  by taps). Known issue recorded in PROJECT_MAP Section 4; `INTEGRATION__PLAYER_DECISIONS.md` Section 21.

- **2026-11-22 (Claude, evening), BATTLEROM: weapon panel and detail sheet. REVIEW PENDING (higher-level model).** The owner: "Weapon panel and details."
  `play.js` / `play.html`: the floating weapon panel (grouping, assign, focus, mode / rate / capacitor / ammunition buttons, sort, Strike cycle, info-bar
  detail, Fire! in the action cluster) and the dock (tabs Plan, Weapons, Stats, Armor; three sizes; flick; armour silhouette with pips). `play_session.rs`:
  `weapons` per unit (sent once with the slot names) and `damage` / `rack` on weapon rows. Detail and what is not done: `INTEGRATION__PLAYER_DECISIONS.md` Section 20.

- **2026-11-22 (Claude, later), BATTLEROM: the owner's first impressions (browse units, deployment, shared map, turn arrows, mockup features). REVIEW PENDING (higher-level model).**
  `play_session.rs`: `MoveView` / `move_view` (the movement question's view, now for any unit), `reach` and `path` queries in the
  move-order question, a planned move carried by the `move_order` answer (`Screen::plan`, `ask_with`), `Controller::deploy` and
  the `deploy` question; `orchestrator.rs`: `with_move_context`, `start_battle_with` and `DeployHook` threaded through
  `deploy_teams` / `deploy_zones` / `place_in_turns` (bot battles pass a hook that says None: the 91 reference battles are
  unchanged); `human_bots.rs`: `HumanBots::deploy`. Pages: `boardart.js` (the shared map painter, taken out of `lab.js`'s map preview;
  also served by the Lab, shipped by `build_web_lab.py` / `publish_web_lab.py`, inlined by `make_lab_demo.py`), `play.js` / `play.html`
  (movement planning while choosing a unit, the deployment screen, the turn-arrow ring, enemy strip, placards, sprites, action cluster, first
  zoom). Tests: `check_play.py` (browse, plan, deploy), `check_web_play.py` (deploy, blocked turn arrow). What is still missing from the
  mockup: `INTEGRATION__PLAYER_DECISIONS.md` Section 19.

- **2026-11-22 (Claude), BATTLEROM IN THE BROWSER: a person can play in the web Lab. REVIEW PENDING (higher-level model).** The owner:
  "Getting the browser version built and pushed to the public website". `play_session.rs`: a battle now waits for the person through a
  `Link` trait (the desktop's `Game` implements it unchanged; `play_blocking` plays on the caller's stack), so the engine code is
  the same in both builds. `engine/wasm/src/lib.rs`: `PageLink` and the `play_run` call (the module still has no threads: the
  page's play worker blocks inside the call on an `Atomics.wait` and the page writes answers and queries into a shared buffer;
  `engine/wasm/web/playworker.js`). `engine.js` keeps the question / answer / query state the desktop server keeps, so `play.js` and
  `lab.js` use the same calls in both builds (`lab.js`: `play_check`, then the setup goes to the play page through localStorage).
  Cross-origin isolation (needed for shared memory) on a static host: `coi.js` + `coi-sw.js` (a service worker adds the two
  headers; one reload on first visit). `tools/build_web_lab.py` ships `play.html`, `play.js`, the new scripts; `tools/publish_web_lab.py`'s
  file list matches. New check `tests/check_web_play.py` (website group of `run_checks.py`): same player, same seed, desktop = browser
  (109 answers, same end); queries; refusals; service-worker isolation on a plain server; the real play page tapped through a whole
  battle. Bot battles are unchanged (reference battles). Details: `INTEGRATION__PLAYER_DECISIONS.md` Section 18.

- **2026-11-21 (Claude, evening), BATTLEROM SLICE, SECOND PASS: the rest of the player's decisions. REVIEW PENDING (higher-level
  model).** The owner: "Skip 5 and 7. Work on getting everything else working." Engine: `player_choices.rs` (what a person chose:
  munition, shots, ammo bin, unjam, capacitor charge, MASC / radical, coolant, sinks, Blue Shield; read first by the stubs, `ammo::take`,
  `heat::extra_cooling` / `choose_heat_sink_deactivation`, `fire_modes::Planner::decide`, only for units with an entry, so bot battles
  are unchanged); `ammo::auto_bin` (Center Torso, side torsos, arms, legs, head); new `BotSet` hooks `before_move`, `wants_stand_up`,
  `end_phase`, `choose_tag`, `move_pick_forecast` (defaults change nothing) with call sites in the turn loop; `tag::designation_units`
  takes a hook; `ams_off` also honours a person's off switch. `play_session.rs`: questions stand_up, boost, spot, tag, end_phase; the
  movement question carries charge / DFA stops with numbers; queries path, set, switches, equipment (`play_query`); weapon table with
  modes, rates, bins, charge, arcs, ranges, to-hit parts. Page: sheets for all of it, detail sheet, press-and-hold cards, range bands and
  arcs, looks and colour-blind mode. Found and fixed: the move order was asked during the engine's queue forecast. Checks: all 91
  reference battles match; `check_play.py` now also plays a full-kit game (MASC, TAG, coolant pods, AMS, a charge); a 6 v 3 game and a
  2 v 2 were played by tapping in a 390 x 800 browser with no page errors (`tests/play_page_kitchen_e2e.js`). Not done: see Section 17
  of `INTEGRATION__PLAYER_DECISIONS.md`.
- **2026-11-21 (Claude), BATTLEROM FIRST PLAYABLE SLICE: A PERSON PLAYS A TEAM IN THE COMBAT LAB. REVIEW PENDING (higher-level
  model).** The owner: "Time to start making it real ... a working model even if it has issues." Step 1 was an audit of every
  decision a player must make (`INTEGRATION__PLAYER_DECISIONS.md`, with the owner's answers). Built: `human_bots.rs` (a `BotSet` that
  hands a person's units' decisions to a controller, waits as long as needed, and keeps a decision list; the engine has no clock),
  `play_session.rs` (a game on its own thread; JSON questions for move order, move, target, weapons, physical attacks; answers
  checked and re-asked with an error when illegal; native only), `Scenario` unchanged except for the new `run_with` entry point,
  `history::unit_state` / `board` made public, Lab calls `play_start` / `play_poll` / `play_answer` (a Human team is refused by
  `run` and `estimate`), a Play button, and a new page `play.html` / `play.js` (SL-HIS Dark, phone first). The existing bots and
  every reference battle are untouched: `check_rust_reference` passes (91 battles), so does everything else `run_checks.py`
  picked (10 of 10, run before the play check was added; the website check skipped itself, no wasm32 target in this container).
  New checks: `core/tests/human_bots.rs`, `core/tests/play_session.rs`, `tests/check_play.py` (registered in `run_checks.py`);
  `tests/play_page_e2e.js` (a whole battle by tapping, not registered). Found and fixed on the way: the movement list offered a hex
  a friend stands on (two units ended in one hex and the engine stopped). Known gaps, in order: Section 16 of the audit file.
- **2026-11-21 (Claude), BATTLEROM PLAY SCREEN: DESIGN MOCKUP AND DESIGN RECORD (no engine or Lab change). REVIEW PENDING (higher-level
  model).** The owner asked how the website's Combat Lab could improve; the talk grew into a phone-first play screen for
  player-controlled forces ("BattleROM: Record, Observe, Meddle"). Built as an interactive mockup (16 versions, each checked in
  headless Chromium at phone, wide and landscape sizes; not tried on a real phone) and published as a private claude.ai Artifact;
  the source is now saved at `reference_art/battlerom_ui/battlerom_play_mockup.html` (private path) with a README, and the design
  is written down in `INTEGRATION__BATTLEROM_UI.md` (vocabulary, decisions, MegaMek facts read from its source and which parts are
  NOT verified, what the engine would have to supply, ideas for later, open questions). Looks: SL-HIS 7.2 Dark is the default
  (the owner), with Light, Win95, Modern, Terminal and Amber. Backlog item O1 in PROJECT_MAP Section 0. The owner also asked to leave the
  Gladiator walk-on deployment bug for later: it is in Section 4 (committed earlier today). Checks: art level only (files under
  `reference_art/` and `.md`).

- **2026-11-21 (Claude), PUBLISHED: THE UNIT BROWSER SIZE GRIP.** Public repo (`publish_public.py --push`), GitHub Pages
  (`publish_web_lab.py --push --skip-build`) and the Combat Lab artifact (version 11) now carry the docked Unit Browser's
  corner grip and draggable sides. The owner asked whether a square grip would suit better, with phones in mind (a question,
  not a request): a trial square version (18 px, 32 px on touch screens) worked on the desktop, but on a phone the grip
  did not change the list height, so phone sizing needs its own work before any switch. Not published; nothing changed.

- **2026-11-21 (Claude), COMBAT LAB: THE DOCKED UNIT BROWSER GETS A SIZE GRIP AND DRAGGABLE SIDES. REVIEW PENDING (higher-level
  model).** The owner: "The website seems to of lost its ability to adjust windows horizontally without moving them first ... My
  main example. Reset window sizes. The [Unit Browser] doesn't even have a size adjustment patch in the lower corner." Found:
  a docked Unit Browser could be sized only by the thin column grips (or by dragging it out to float, which gives the normal
  corner); its list carried the browser's own small resize handle inside the list. Now (`lab.js` `wireBrowserSize`,
  `onBrowserEdge`; `lab.css` `.browser-grip`): a visible striped grip in its bottom-right corner (sideways: the right team
  column gives or takes the width; down / up: the list's height), and its left and right edges drag sideways like the
  team windows' inner edges (double-click one to clear it). Kept in the layout (deskL / deskR / ubH); Reset layout clears
  them; hidden on narrow screens. The list's own resize handle is gone (the grip replaces it). Checked in Chromium (the
  grip, both edges, kept after a reload, cleared by Reset layout); the team windows' inner edges were checked at 950-1920 px
  and work. NOT CHECKED: Firefox (the owner's browser; no Firefox here) - the owner to try the team windows' inner edges there.

- **2026-11-21 (Claude), PUBLIC COPY AND WEBSITE UPDATED (Hydra second pass, the range fix); HYDRA'S TO-DO LIST WRITTEN. No code
  changes.** The owner: "update the public website, and make a note for yourself on the improvements hydra still needs." From
  main fc4a17d (after pull request 314; its code passed `run_checks.py --full`): `tools/publish_public.py --push` and
  `tools/publish_web_lab.py --push`; the served combatlab.wasm matches the build. The Combat Lab artifact
  (claude.ai/artifact/TxziRWUqF5gU96Bof16r3p) updated (version 10). The note: PROJECT_MAP Section 0 backlog "H. Hydra -
  still to improve" (H1-H6; H1, a value for a round of ammunition, first), repeated in `INTEGRATION__HYDRA.md` Section 8.

- **2026-11-21 (Claude), HYDRA AND THE NEW RULES, SECOND PASS: C3 IN THE LEDGER, INDIRECT FIRE IN THE MOVER; WEAPONS THAT
  CANNOT FIRE NO LONGER SET ANY BOT'S RANGE; ARROW IV CAN BE SPOTTED FOR. REVIEW PENDING (higher-level model).** The owner: "you
  didn't really think about how you would solve the 'how would i program the desired outcome'... Hydra is yours", then
  "Go ahead", and mid-way "If gladiator is pricing weapons that cant actually fire, please fix that too." The story and
  every number: `INTEGRATION__HYDRA.md` ("The new rules, second pass"). CODE: (1) `hydra.rs`: `Entry.net` / `Net`, `c3_gain`
  (C3_PRIOR_GAIN 4%, C3_PRIOR_WEIGHT 50, measured per unit in `plan_fire` through `c3::without`), `full_life_of`,
  `forecast_net` / `net_loss` (a Slave's bonus scaled by its Master's life left; `forecast_with` unchanged for a battle
  with no network), `prices_with` passes the networks; unit test `a_c3_master_is_priced_for_the_network_it_carries`.
  `indirect_exchange` (+ `spot_extra`, `best_spot_extra`) adds indirect fire both ways and the spotter's value to Hydra's
  exchange table. (2) `c3.rs`: `without`, `link`. (3) `move_select.rs`: `IndirectProfile`; `weapon_ranges` (so `max_range`,
  `closing_fallback` and Legate's reach) counts only weapons that can fire (empty launchers and jammed guns out), for every
  bot; `max_range_megamek` for Princess (MegaMek's `isReady`: jammed out, empty launchers in - before, she counted jammed
  guns, unlike MegaMek). (4) `spotting.rs`: `reaches_indirectly` (artillery reaches with a spotter under 18 hexes; it has no
  range brackets, so before no unit ever spotted for an Arrow IV carrier - Hydra's plan, and the STUB_SPOT "when_useful"
  policy). TRIED AND NOT KEPT: a Hydra-priced distant artillery aim (did worse: no value for a round of ammunition; Hydra
  keeps MegaMek's aim, comment in `fire_modes`). NEXT (HYDRA.md): a value for a round of ammunition.
  REFERENCE BATTLES: 26 of 91 re-recorded (`check_rust_reference.py --update`; every other check passed in `run_checks.py
  --full`). Each non-Hydra one first differs mid-battle (turns 6-44) beside a spent or jammed weapon (SRMs on their last shot,
  a Rotary AC unjamming, LRMs nearly empty, a destroyed arm): the range fix. caspar_blue heavy hills first differs at a
  Gladiator unit after weapon crits. Turn caps: still 2, but team_3way_mixed now ends (Blue, turn 64) and
  hydra_nowait_red 8v8 valley (Hydra's waiting switched off) now reaches the cap.

- **2026-11-21 (Claude), PUBLIC COPY AND PUBLIC WEBSITE UPDATED AGAIN (Hydra and the new rules). No code changes.** The owner:
  "update the public website again." From main d0b851d (after pull request 312): `tools/publish_public.py --push` (public main
  dc893a4..ee7004b) and `tools/publish_web_lab.py --push` (gh-pages, 14 files, 11.0 MB; the website checks had passed on this
  code in `run_checks.py --full`). Checked live: the served combatlab.wasm matches the build byte for byte. The Combat Lab
  website artifact (claude.ai/artifact/TxziRWUqF5gU96Bof16r3p) updated from the same build (version 9).

- **2026-11-21 (Claude), HYDRA AND THE NEW RULES: C3 IN ITS MOVEMENT, ITS OWN SPOTTING, DISTANT ARTILLERY. REVIEW PENDING
  (higher-level model).** The owner: "Update Hydra to incorporate the new rules." (1) C3: `c3::Partners` (a unit's network
  partners, where they stand) and `MoveEvaluator::with_c3`: per hex, the closest partner that would see the target gives the
  range modifier, for the mover's shots and the defender's; the figure rides in the evaluator's planner, memo and best-shot
  keys. Only Hydra's five evaluators call it, so Gladiator, Legate, Princess and every reference battle without Hydra are
  unchanged. (2) SPOTTING: `hydra::plan_spots` / `choose_spot` replace STUB_SPOT for Hydra (a priced team plan, built like
  the fire plan; `HydraState.spots`, emptied with the fire plan). (3) DISTANT ARTILLERY: `fire_modes` offers Hydra the
  distant shot through Princess's `princess_artillery::distant_aim` (was the "never" stub). Already covered before this:
  the fire plan's dry declarations see C3, the special rounds and Narc homing; N8's cover discount was Hydra's already.
  Left as is, with reasons in `INTEGRATION__HYDRA.md` ("The new rules"): AMS always on, no ammo conservation, no movement
  toward spotting positions. Trials (20 a setting, same seeds; HYDRA.md): every difference within noise, no crashes, speed
  unchanged. Docs: HYDRA.md, PROJECT_MAP Section 6 rows (spot / distant artillery) and REVIEW QUEUE, comments in
  `spotting.rs`, `stubs.rs`, `artillery.rs`.
  REFERENCE BATTLES: 8 Hydra ones re-recorded (`check_rust_reference.py --update`; the new Hydra spots in them, the old
  never did): hydra_red 12v12 valley Draw at the 100-turn cap -> Red in 49 turns (one capped battle fewer); hydra_first_blue
  8v8 Blue -> Red; hydra_noattention_blue 4v4 heavy Red -> Blue; hydra_nomoveorder_blue 8v8 Blue -> Red; the other four keep
  their winner (turns change). Every other check passed (`run_checks.py --full`; then 91 of 91 references match).

- **2026-11-21 (Claude), PUBLIC COPY AND PUBLIC WEBSITE UPDATED (N5, N6, N8-N10). No code changes.** The owner: "Next goal is
  to update the public facing website." From main 9ff2e7f (after pull request 310): `tools/publish_public.py --push` (961
  commits; no private paths, no non-public emails, files equal to private main; public main fcb349f..dc893a4) and
  `tools/publish_web_lab.py --push` (gh-pages, 14 files, 11.0 MB). Before pushing: `check_web_ui.py` and `check_web_lab.py` pass,
  and the browser build was opened in Chromium: Configure team shows Princess's 7 sliders and the C3 box, the unit window shows the
  ammo bins, no page errors. Checked live at logajam.github.io/battletech-combat-lab (the new lab.js is served). The Combat Lab
  website artifact (claude.ai/artifact/TxziRWUqF5gU96Bof16r3p) was updated from the same build (version 8). Lesson: build from
  the session branch at origin/main, never a stale local `main` (a first build here came from a `main` 40 commits behind and
  was thrown away).

- **2026-11-20 (Claude), SEMI-GUIDED LRMs (backlog N10, part). REVIEW PENDING (higher-level model).**
  Core p.193. An Inner Sphere LRM bin may be loaded with semi-guided missiles (`ammo::bin_choices`; Configure unit). Fired at a
  target with no TAG designation: -1 on the Cluster Hits Table. At a TAG-designated target, directly: no -1, +2 on the Cluster
  Hits Table, and the to-hit loses the line's partial cover modifier and up to 2 of the target hex's own terrain modifier
  (`electronics::control_for`, `semi_guided_relief`). NOT BUILT: semi-guided indirect fire's relief (it fires as plain), the
  "ignore partial cover" for leg hits (the engine settles cover per attack, not per weapon), whose TAG it is (any TAG
  designation counts). Checked: a Catapult CPLT-C1 with both bins semi-guided, 5 battles: 70 "semi-guided, no TAG: -1 cluster"
  lines (no TAG on the field); the TAG branch was not battle-tested. No reference battle changed.

- **2026-11-20 (Claude), AUTOCANNON MUNITIONS: ARMOR-PIERCING, PRECISION, CASELESS (backlog N10, part). REVIEW PENDING (higher-level model).**
  The owner: "you missed the other speciality ammo, like AP or homing artillery". Core pp.190-192. No unit file in the pack
  carries these rounds, so they come in through the per-bin choice (N5): `ammo::bin_choices` offers armor-piercing,
  precision and caseless for a standard or light autocannon, caseless for a rotary AC; the bin's shots follow the Ammunition
  Multiplier (x0.8 / x0.6 / x2, rounded down; `munition_multiplier`) and its explosion is recounted. An autocannon with such a
  bin is planned like the other special weapons (`fire_modes::has_special_ac_round`), its shot planned per munition. PRECISION:
  up to -2 of the target's movement modifier (`electronics::control_for`). ARMOR-PIERCING: a hit that damaged only armor makes
  a critical check at -3 (AC/2), -2 (AC/5), -1 (AC/10, AC/20); none against hardened armor (its "standard damage to standard
  armor" part is not built). CASELESS: a weapon with caseless bins fires only caseless (p.192); an attack roll of 2 misses,
  breaks the feed (the gun useless for the battle) and makes a critical check whose hits go to the gun - here an 8+ wrecks the
  whole gun (the book applies the hits slot by slot from the uppermost). Checked on a Hunchback HBK-4G (AC/20, both bins), 40
  battles each v a Griffin: shots 5 / 3 / 4 / 10 a bin; precision -2 on 276 shots, 11 armor-piercing checks, 11 broken caseless
  feeds; wins 12 / 11 / 10 / 12 of 40. No reference battle changed. LEFT (PROJECT_MAP N10): flak, the Arrow IV kinds, the missile
  munitions, the iNarc pods.

- **2026-11-20 (Claude), CHARGING AFTER A BACKWARD STEP (backlog N9, rules review G12). REVIEW PENDING (higher-level model).**
  The owner: "Fix charging. It will probably never come up, but accurate rules make for accurate games." Core p.78: a charge
  needs only the MP to enter the target's hex from an adjacent hex facing it - no straight line, no run; walking may go
  backward (p.46). The planner (`move_attacks::MoverIndex`) built its stops from forward-only paths; now it also adds the
  walking stops only a path with backward steps reaches. The movement table keeps the hexes since the last reversal (p.65)
  but not which way the path last moved, so such a stop is priced as a one-hex charge (fc 0 + the target's hex) - never more
  damage than the rules give; the engine's resolution counts the path actually walked. No reference battle changed (91 of
  91): the case needs terrain that blocks the way forward. Not separately tested beyond that (a board that forces it was not
  built).

- **2026-11-20 (Claude), LEG HITS LOST TO PARTIAL COVER IN THE BOTS' ESTIMATES (backlog N8, rules review G9). REVIEW PENDING (higher-level model).**
  The owner: "Add fixing the discount leg hits." The engine already stopped them (a leg hit on a target behind partial cover
  strikes the cover, Core p.66; F4); Gladiator's and Hydra's movement scoring still counted them. Now `move_eval` multiplies
  the expected damage dealt (received) by 1 - the leg share of the hit table the shot uses (`hit_location::leg_share`: 2d6
  over the table; a quad's arm results are front legs) when that line ends in partial cover (`PairInfo.cover`, from the LOS
  trace). Princess / CASPAR reuse the evaluator but keep MegaMek's estimate (MegaMek does not discount it): the first
  version changed a Princess v CASPAR battle, caught and fixed. Setting `MOVEMENT_COVER_LEGS` (on; off = the old scoring).
  The weapon choice was left: the discount scales every weapon of one attack alike. RESULTS: 27 reference battles
  re-recorded (`--update`), all with Gladiator or Hydra units on boards with hills, water or woods. A/B (20 battles, same
  seeds, off -> on): hy_4v4_heavy_hills 7-12-1 -> 9-11-0; hy_duel_awesome_hills 9-10-1 -> 9-10-1; cov_hills_desert Blue
  20 -> 20 (14.8 -> 12.0 turns); team_3way_mixed 13-3-4 -> 13-4-2 + 1 draw (24.1 -> 28.6 turns, 1 capped); Princess v
  CASPAR unchanged. WATCH: team_3way_mixed and hydra_red__hy_12v12_valley now reach the 100-turn cap in the reference set
  (Gladiator may hold back more against hull-down targets).

- **2026-11-20 (Claude), C3 NETWORKS (backlog N6). REVIEW PENDING (higher-level model).**
  The owner: "C3 Networks. I think we can wire this in. I think setting up the network will have to be part of that
  configuration window. Note that connecting to a network increases a units BV." New `engine/core/src/c3.rs`, Core pp.198-199,
  220: a networked 'Mech's range modifier is read at the distance of the closest linked member that can see the target
  (levels ignored; minimum / maximum range and everything else at its own distance; not for indirect fire, p.70); hostile
  ECM within 6 hexes (p.200) of the attacker, that member or its Master adds +1 per bracket C3 gained (Angel only for
  Boosted; an undegraded member at the same distance is used first); a unit with an active stealth system other than the
  Chameleon LPS is cut off; a lost Master breaks its links. SETUP: a FORCES entry's "c3": {"parent": "<side name>"} (C3
  Master / Slave) or {"net": "<name>"} (C3i, up to 6); `check_networks` at the battle start drops, with a log line, a link
  the rules do not allow (no C3, a parent without a Master, more than three under one Master, Masters and Slaves mixed under
  one, a third level). BATTLE VALUE: each member x (1 + 10% for two, +5% each more, at most 40%; +5% Boosted), in
  `battle_value` (so Princess's weights and the Lab follow). The attack log says "[C3] ... range read at N hexes". LAB: the
  Configure team window's C3 section lists the team's C3 units (from `unit_eval`'s new "c3"), each Master / Slave "links to"
  a Master, each C3i joins network A / B / C; the team's BV and each unit's show the increase; `runs.rs` passes the links.
  Checked: a C3 lance (Cyclops CP-11-C Master, Hatamoto-Chi HTM-28T, Centurion CN9-D5, Clint CLNT-5U Slaves; Gladiator) v
  Archer / Awesome / Griffin / Hunchback, 20 battles: 20-0 networked, 18-2 not; bad links dropped with their reasons; in the
  browser the network raises the team's BV 6605 -> 7927 (+20%, four units). No reference battle changed. NOT BUILT: the C3
  Master's TAG function (p.199), C3 Emergency Master and remote sensors (TO:AUE); the bots' movement estimates do not count C3.

- **2026-11-20 (Claude), CONFIGURE TEAM AND CONFIGURE UNIT: PER-TEAM BOT SETTINGS, AMMUNITION PER BIN (backlog N5). REVIEW PENDING (higher-level model).**
  The owner: "That edit unit stats button is going to have to go a layer deeper under a configure unit button." "Configure
  team as another option. Put the Princess/CASPAR control sliders in there plus any other options or switches a bot may
  have. That will let us remove those options from the options tab." ENGINE: (1) `TEAM_SETTINGS` = {team: {setting:
  value}} (`team_settings.rs`): the battle keeps a settings copy per team and swaps it in while that team's unit decides
  (every `GladiatorBots` choice for one unit, the End Phase heat-equipment review per unit, Legate's estimate per team), so
  the 85 places bots read a setting are unchanged. Checked: the same override given to both teams plays exactly as the
  global setting (Princess sliders; LEGATE, MOVEMENT_TWO_PLY, TRIAGE), one team's override plays differently; the 91
  reference battles unchanged. (2) A FORCES entry's "ammo" = {"<location>:<slot>": munition}: `ammo::bin_choices` (standard;
  Narc-capable for a standard LRM / SRM launcher, Core p.193; inferno for an SRM, p.192; homing for an Arrow IV, p.193) and
  `choose_bin_munition` at attach (a choice not allowed is a log line); a chosen bin is marked `munition_chosen` and the Narc
  force rule (N1) leaves it alone. LAB: `runs.rs` passes each team's "settings" (checked like the Options tab, now
  `check_option`) as TEAM_SETTINGS and each unit's "ammo"; `unit_eval` also answers the unit's bins and their choices
  (`describe::unit_bins`, server and website). PAGE (`lab.js`): a "Configure team" button per team (name, colour, bot and
  that bot's settings: Gladiator + Legate, Princess / CASPAR, Hydra; Princess's behaviour as 0-10 sliders) and a gear button
  per unit (gunnery, piloting, "Edit unit stats...", the ammunition of each bin); the Options tab's Bot features pane now
  points there, and a bot setting changed on the old tab moves to every team whose bot reads it. Checked in a browser
  (Playwright: the windows, the sliders, the setup sent; no page errors) and through the server (a run with team settings and
  an ammo choice plays; an unknown setting is refused in words). Checks: `run_checks.py --full`.

- **2026-11-20 (Claude), PRINCESS v0.50.07 REMOVED (backlog N4).** The owner: "I don't think we're ever going to use 50.07
  princess again. May as well remove it as an option." The Rust never translated it (the movement assert said so); what
  was left: the `PRINCESS_VERSION` setting (defaults, its description, the Options tab entry and its one-word menu in
  `make_options_registry.py`) and the "not modern" branches of `princess_fire` (`modern()`, the old heat limits, the
  crit / kill terms without the on-hit damage). Removed; `princess.rs` stays (it holds the pieces the modern ranker
  shares). Scenarios that still carry the setting (the reference battles, the answer key) are unaffected: it is no longer
  read. No battle changed (91 of 91).

- **2026-11-20 (Claude), PRINCESS AMS ON / OFF AND AMMO CONSERVATION (backlog N3). REVIEW PENDING (higher-level model).**
  The owner: "Need AMS on/off and ammo conservation for princess." From MegaMek main 3f9f2fd. AMS: `Princess.setAMSModes`, run in
  the End Phase with T16's heat-equipment manager (`bot_heat_equipment::set_ams_modes`); an AMS switched off is "ams:<item>"
  in `systems_off` (already saved with a state and carried by the bridge) and `ams::systems` leaves it out. A laser AMS goes
  off at 14+ heat (MegaMek MAX_OVERHEAT_AMS) and back on below; an ammo AMS may go off when it has no ammunition left
  (MegaMek tests the loaded bin against the WEAPON's original shots, which MegaMek only sets on ammunition: 0) on 2d6 >=
  12 - bravery adjusted by the unit's damage level (`damage_level`, MegaMek Mek.isDmgHeavy / Moderate / Light, with the
  switch's heavy-damage fall-through: +12), drawn from the battle's dice. One mode is carried from AMS to AMS as in MegaMek.
  Not ported: the missile-boat last-target term (no unit roles), manual AMS (no infantry). Checked by lowering the heat
  limit to 6 for one run (a Clan laser AMS went off at 10 heat and on at 0; then put back): at 14 Princess never got that
  hot in the test battles. AMMO CONSERVATION: `princess_fire::ammo_conservation` (MegaMek `calcAmmoConservation`) - a
  weapon goes into the plan she declares only if its hit chance beats the threshold (not in the guesses she prices moves
  with, as in MegaMek). 1 reference battle re-recorded: zone_4v4_princess_v_caspar_hills (CASPAR now holds one-shot rocket
  launchers needing 10). A/B against main with N2 (20 battles): zone Princess v CASPAR 13-7 -> 12-8; 4v4 Princess v
  Gladiator 13-7 -> 14-6; 3-way 13-3-4 -> 13-3-4. Bridge parity 83 of 83.

- **2026-11-20 (Claude), PRINCESS'S OWN SPOTTING AND DISTANT ARTILLERY (backlog N2). REVIEW PENDING (higher-level model).**
  The owner: "Isn't princess supposed to have her own code for spotting and artillery?"; "Princess needs its artillery code".
  From MegaMek main 3f9f2fd (`FireControl.getSpotAction`, Princess's fire turn, `ArtilleryTargetingControl`). SPOTTING: a new
  bot decision `choose_spot` (`RangedBot` / `BotSet`, default STUB_SPOT; a `bridge.rs` method, so the parity check sees it);
  Princess / CASPAR: `spotting::princess_spot` - she prices her own firing plan first (target + weapon choice, dry and quiet,
  as the bridge does); firing for >= 1.0 expected damage she spots only with a working command console (and then also
  fires); otherwise she spots the closest enemy she sees (a tie: `pick_number` from the battle's dice) and holds her trivial
  fire; with no plan, not while unjamming. RULE ADDED with it (Core p.203): a working Cockpit Command Console's second warrior
  spots with no Spotter Attacking modifier (`console_spots_free`; the spotter's own +1 and the +1 to the fire it spots for).
  DISTANT ARTILLERY: new `princess_artillery.rs` - when the engine offers Princess / CASPAR a distant shot (18+ hexes) she
  aims by MegaMek's rules (candidates: the target's hex led toward our BV-weighted centre for the 1-turn flight, and every hex
  within 2; value: blast damage x 1/(run MP+1) x (+1 enemy, -2 friend), a teammate's aimed hex x0.2; hold unless above 0
  and 2+ enemies within 2 hexes of the target) and the shot lands on the chosen hex (`artillery::announce`; `Battle::
  distant_aims`, keyed by both units' positions because she prices fire from every hex she weighs moving to - the first
  version reused an aim from a hypothetical position and fired at 16 hexes; fixed). Differences from MegaMek (module comment):
  no separate Targeting Phase over every enemy, ties keep the first. Gladiator / Hydra keep both stubs. RESULTS: 9 reference
  battles re-recorded (`--update`), all with Princess or CASPAR units: cov_brawl_princess, cov_pool_start,
  team_12v12_princess_v_gladiator, team_3way_mixed, team_4v4_princess_v_gladiator, zone_4v4_princess_v_caspar_hills,
  caspar_red__hy_duel_griffin, caspar_blue__hy_4v4_heavy_hills, caspar_red__hy_8v8_valley. A/B against `main` (same 20 seeds):
  4v4 Princess (Red) v Gladiator 14-6 -> 13-7; 12v12 Blue 20-0 -> 20-0; a Princess Arrow IV lance (Patriot, Legionnaire,
  Hermes II) v a Gladiator lance on the 32x17 valley 11-7-2 -> 9-9-2: no measurable change at 20 battles. Bridge parity
  83 of 83.

- **2026-11-20 (Claude), PYTHON ENGINE REMOVED; ITS ANSWERS FROZEN (backlog N11). REVIEW PENDING (higher-level model).**
  The owner: "I'm beginning to think we should dead code the python"; "delete is such a strong word... Github remembers". The last
  commit WITH the Python engine is `c9ec5fa` (branch `claude/sweet-edison-2vye0s`; `git checkout c9ec5fa -- mechsim pathfinder
  INTEGRATION__orchestrator.py ...` brings any of it back). DONE: (1) the answer key recorded one last time from the Python
  (`tools/port_fixtures.py`: 63 of 63 battles recorded and replayed identically in the Python; `port_stage1/2/3.py`) and frozen
  as `engine/answer_key.tar.xz` (6.3 MB; 738 MB unpacked: the 63 fixture battles without their replay records, `_units`,
  `_boards`, `_mtf`, stage1-3), unpacked into the git-ignored `engine/fixtures/` by the new `tools/unpack_answer_key.py`
  (`run_checks.py` runs it before the Rust checks). Checked: unpacked = the live recordings byte for byte; every Rust test that
  passed on `main` passes from the archive. (2) The settings' words: `engine/defaults/config_notes.json` (from the comments of
  `INTEGRATION__config.py`), read by `tools/make_options_registry.py`; the Options tab is unchanged. (3) DELETED (165 files):
  the Python engine (`INTEGRATION__*.py` but the art modules, `mechsim/*.py`, `pathfinder/`, `fastcore/`), its tests and
  15 reference logs (`reference_logs/`, `check_reference_logs.py`), the Python study tools (`ab_batches`, `baseline_battery`,
  `battery_stats` / `_summary`, `benchmark_turns`, `bot_agreement`, `legate_probe` (+ report), `peril_picture`,
  `pick_quality`, `probe_hooks`, `survey_maps`, `turn_inspector`), the port tools that ran the Python (`port_record`,
  `port_scenario(s)`, `port_fixtures`, `port_stage1-3`, `port_stat_check`, `port_tap`, `port_coverage`, `port_fuzz`,
  `test_port_record`), and the Rust tap tests (`tap_*.rs` + `tests/common`: function-level checks whose recordings only the
  Python could make; the 63 battles cover the same code). KEPT: `mechsim/equipment.json` / `equipment_bv.json` (the Rust reads
  them), `INTEGRATION__replay_viewer.html` (built into btsim), `tools/port_diff.py` (compares traces). (4) The art code
  (`INTEGRATION__tokens.py`, `_shell_items.py`, `tools/token_workbench.py`, the workbench bundle) reads the structure table from
  the new `INTEGRATION__structure_table.py` (copied from `mechsim/mech_state.py`); the four art tests pass. (5)
  `tools/hydra_scenarios.py` builds its scenarios with `btsim --setup --write-scenario`. (6) `run_checks.py`: no Python level,
  no `--python`, no `--bench`. (7) CLAUDE.md, README, PROJECT_MAP Section 0 rewritten for a Rust-only engine. FOUND: several
  Rust tests outside `run_checks` already fail against the Python's answers on `main` (the Rust has moved on since
  2026-11-11): PROJECT_MAP Section 4, "The Rust has moved away from the Python's frozen answers". Checks: `run_checks.py --full`.

- **2026-11-20 (Claude), NARC HOMING AMMO FOR THE FORCE (the owner's rule; backlog N1). REVIEW PENDING (higher-level model).**
  The owner: "if a team has Narc or iNarc with homing beacon ammo on its side, all standard LRM and SRM ammo in their force is
  replaced with Narc homing ammo. Ammo choice can be changed later." `ammo::narc_homing_for_force`, called first thing in
  `orchestrator::start_battle`: a team (or a side without a team) with a Narc / iNarc homing-pod bin has every bin of standard
  ammunition for a standard LRM or SRM launcher (IS or Clan; not Streak, Extended, Enhanced, Improved, MML, ATM, Artemis,
  inferno) switched to Narc-capable missiles (Core pp.188, 193), one log line a bin. Setting `NARC_HOMING_FOR_FORCE`: true in
  `engine/defaults/config.json` (the Lab, btsim --setup), a Rules switch on the Lab's Options tab (`options.json` regenerated);
  false in `INTEGRATION__config.py` because its settings go into the Python's fixtures and the frozen Python never applies the
  rule; a scenario without the setting (every reference battle) plays rules as written, so no reference log changed. Checked:
  `cov_apollo_narc_ecm` with Blue's Narc-capable SRM bin set back to standard: with the rule the SRM 4 fires with the +2 Narc
  cluster bonus (195 lines in 10 battles), without it none. LIMIT: in a live MegaMek game (the bridge) MegaMek's bins stay as
  the unit file says.

- **2026-11-20 (Claude), BV PARSING KEPT APART FROM THE UNITS: cl1_setup AND stage6_attach PASS AGAIN. REVIEW PENDING (higher-level model).**
  The BV work of the same day (commits f671dff, c0dc0ca, b8e5775) changed `mtf_parser.rs` for every unit, so the units the Rust built
  stopped matching the frozen Python's (42 of 63 fixtures in `cl1_setup` and `stage6_attach`): (1) a name not in the table was looked up
  again with the unit's tech-base prefix, so filler slots ("Endo Steel", "Ferro-Fibrous", "Reflective"...) became Equipment items; (2) the
  variable-size list gained chainsaw, dual saw, rock cutter, combine, buzzsaw, Beagle / Bloodhound probes, Null / Void Signature,
  Chameleon and RISC Hyper Laser (one item per run of lines, where the Python makes one per line) and LOST "TALONS"; (3) prototype
  weapons took MegaMek's extra slots (prototype improved jump jets one fewer). FIX: those three readings now happen only under
  `BvReading` (`mtf_parser.rs`). `parse_mtf` reads the file as the Python does (the engine's unit, unchanged from before the BV work)
  and reads it a second time the BV's way (`parse_mtf_for_bv`) into `Mech::bv_view` (slots, items, armored slots; not saved with a
  state, like the RISC kit flag); `battle_value.rs` reads `bv_view` when there is one (`bv_slots`). Measured: with the BV reading the
  Python's units instead, 224 units differ from MegaMek; with `bv_view`, 1 (as before). Nothing the fixtures record was rebuilt to hide
  a difference. LIMIT: a unit loaded from a units.json or a saved state (the reference battles, a Lab battle from settings) has no
  `bv_view`, so Princess's BV weighting reads its ordinary slots, which is what those battles did before this fix too (their units
  came from the Python's units.json); the reference logs are unchanged. ALSO: the Lab's cached unit list did not see code changes, so
  `check_bv_megamek.py` could pass on stale BVs (it did here before the fix: a fresh list showed 224 units off). The check now removes
  `lab_cache/units.json` first, and the cache signature is "list 8". NOT CHANGED: `mechsim/equipment.json`'s corrected slot counts are
  read by the Python too, so the fixtures (rebuilt from the Python) agree with them. Checks: `cl1_setup`, `stage6_attach`,
  `check_bv_megamek.py` (4,204 compared, 1 differs), `run_checks.py --full`.
- **2026-11-20 (Claude, session 32), T16 STEP 4: THE BOTCLIENT / PRINCESS AUDIT. REVIEW PENDING (higher-level model).**
  Every method of MegaMek's `BotClient.java` and `Princess.java` (commit `0cc7d65`) listed and matched to the clone: the table is in PROJECT_MAP
  Section 6, "Princess clone: audit". One change came out of it: Princess's move order cuts a stealthed unit's index to a third ("move stealthy
  units later", `calculateMoveIndex`), now in `forces::move_index` for Princess-family units with stealth armor or a Void Signature on (Gladiator and
  Hydra order unchanged). Buildable gaps found, not built: AMS on / off modes (`setAMSModes`), ammo conservation (`calcAmmoConservation`); forced
  withdrawal waits on the crippled rules. Rules the engine lacks, listed for the owner: evade, searchlight, Tactical Genius, split fire, targeting-computer
  aim at a mobile target, called shots. Validation (reference re-record, parity) waits as the owner said.

- **2026-11-20 (Claude, session 32), T16 STEPS 2 AND 3: PRINCESS'S RAC UNJAM RULE AND AIMED-SHOT CHOICE (WIRING; VALIDATION WAITS). REVIEW PENDING (higher-level model).**
  The owner (2026-11-20): all of T16 is wiring on this branch; validate after the engine work is done.
  STEP 2, RAC unjam (MegaMek `Princess.embellishPath` / `unjamRAC`, `PathRanker`, `Entity.canUnjamRAC`): a Princess-family unit with a jammed
  weapon (not prone, not shut down) may only Stand Still or Walk (`fire_modes::walk_only_for_unjam`, read by `move_options`), whether or not it
  then unjams; once the move is chosen (`princess_modern::rank`), `princess_declare_unjam` declares the unjam if the move is a Stand Still / Walk
  and its expected damage (firing + physical, the clone's stand-in for `getMaximumDamageEstimate`) is under 5. `declare_unjams` no longer runs
  `stub_unjam` for them; Gladiator and Hydra keep it. The attempt itself (Gunnery + 3 at the end of the Ranged phase) is unchanged.
  STEP 3, aimed shots (`Princess.calculateAimedShotLocation`, `setAttackAsAimedOrCalled`; `engine/core/src/bot_aimed_shots.rs`): Princess-family
  shooters pick the location themselves against an immobile target (arm with a big gun, right torso, left torso, center torso, legs; least armor wins;
  rear armor on a rear shot) instead of the one fixed `AIMED_SHOT_LOCATION`; no aim at a target in partial cover; a weapon fires unaimed if its
  number is over 12 (13 if it could destroy the location). Not in the engine, so not ported: aimed shots at a MOBILE target with a targeting
  computer, and called shots (for the owner in the audit table). "Big gun" = a non-missile weapon doing 10+ damage, standing in for MegaMek's
  `getDamage(5) >= 10`; when both arms carry one the right arm is ranked first (MegaMek's order comes from a set).
  Reference battles re-recorded (`--update`): `cov_pool_start` (Blue now aims at the Right Torso, not the fixed Center Torso) and `cov_brawl_princess`; the
  other 89 unchanged. `check_rust_reference.py --parity` (every battle through the bridge session) was run: only those two differed.
  NOT YET WIRED: the bridge's answers carry no unjam or aim fields, so the live-MegaMek side will need `UNJAM_RAC` and aimed-location actions.

- **2026-11-20 (Claude, session 32), T16 STEP 1: PRINCESS / CASPAR NOW RUN MEGAMEK'S HEAT-EQUIPMENT MANAGER. REVIEW PENDING (higher-level model).**
  Ported `BotHeatEquipmentManager` (run by `BotClient` in the End Phase) to `engine/core/src/bot_heat_equipment.rs`. Stealth armor: off when
  heat > 13 + randomInt(7), or when the BV-weighted enemy is close (average range <= 5 + randomInt(5)); a heat-activated TSM unit keeps it on
  while closing and drops it adjacent to an enemy. Chameleon / Null / Void Signature: off at 14+ heat, on again at 5 or less. Radical heat sink:
  on while heat >= 14 and the next failure target is <= 7, else off (replaces the `STUB_ESCALATING_USE` cycle for these units). Nova CEWS: not
  ported (no engine rule). New unit fields `heat_managed`, `systems_off`, `radical_on` (dumped only when `heat_managed`; added to the bridge's
  `UNIT_FIELDS`); `active_stealth` and `radical_planned` read them; new `BotSet::manage_heat_equipment` (also a `Recorder` / bridge line),
  called before `end_of_turn`. Princess-family units become managed at the first Movement Phase; Gladiator and Hydra units never do.
  CALL FOR THE OWNER / REVIEW: the two random draws use the BATTLE's dice (spec said the bot's own), only for a Princess-family unit carrying
  stealth armor, so battles without one keep their dice; a separate stream would need a new state field. Stealth armor still needs a working
  ECM suite to count (engine rule); every positioned enemy counts as "visible". Checks: 90 of 91 Rust reference battles unchanged; only
  `team_4v4_princess_v_princess` changed (Blue 4 carries stealth armor) and was re-recorded with `check_rust_reference.py --update`; bridge
  parity `--quick` passes. Two checks could not run in this container, both unrelated to the change: `cl1_setup` (needs `engine/fixtures`,
  absent here) and the website build (no `wasm32-unknown-unknown` target). Steps 2-4 of T16 are still to do; no A/B yet.

- **2026-11-20 (Claude, session 31), BATTLE VALUE MADE TO MATCH MEGAMEK: 27% OF UNITS WRONG BEFORE, 1.7% AFTER. REVIEW PENDING (higher-level model).**
  The owner: Mad Cat Mk IV A 2404, Archer C 2 2023, Shadow Cat T 1590 "do not match the results megamek gives". Method: unpacked MegaMek
  0.51.01.7 (an unchanged release, megamek_bridge/README.md), loaded every unit of data/meks.zip with its `MekFileParser` and took the BV and
  the calculation report from its `BVCalculator` (4,227 units); compared with the Lab's list. 1,134 units differed. The table is kept in
  `engine/reference/megamek_bv.tsv`; `tests/check_bv_megamek.py` (in run_checks) compares our BV with it and fails on a unit not in
  `megamek_bv_known_gaps.tsv` (71 left). The three units now give 2413, 2167, 1852 (MegaMek's). CAUSES FIXED (Rust `battle_value.rs`,
  `mtf_parser.rs`; the frozen Python is NOT changed and still has them): Armored Components (+5% per slot, gyro, system slots); Clan
  inherent CASE also for IS structure (the old test needed Clan structure); MASC / Supercharger count in the run MP (x2, both x2.5); shields
  take walk MP (and jump); Endo-Composite wrongly halved the structure; Commercial armor BAR 0.5; Blue Shield (armor, structure, per-location
  deductions); modular armor +10 a slot; Superheavy gyro read as Heavy-Duty; PPC capacitors: table names ("PPC", "Light PPC", "ISSNPPC") never
  matched so the capacitor BV was 0, and a capacitor and its PPC are explosive (-1, -2); MG arrays summed only standard MGs; the Null / Void
  Signature, Chameleon, Improved Jump Jet and Targeting Computer tests missed because canonical names carry spaces; Improved Heavy
  lasers, Rail Gun, RISC Hyper Laser, Fluid Gun ammo, fuel tanks explosive in MegaMek but not in our table (BV only: 12 names in
  `EXPLOSIVE_PER_MEGAMEK`); Magshot ammo not explosive; prototype and primitive weapons priced apart from the ordinary one
  (`PROTOTYPE_BV`, 17 rows); partial wing MP not counted in jump heat; radical heat sinks (+40% of sinks); Drone Operating System
  weapons x0.8; vibroblades priced with the weapons (heat 7 / 5 / 3). PARSING (changes play too): the equipment table gave multi-slot items
  1 slot, so each line became its own item and the BV counted them many times: Beagle / Bloodhound probes, chainsaw, dual saw, rock cutter,
  combine, buzzsaw, Null / Void Signature, Chameleon, RISC Hyper Laser are read as one item per run of lines; `mechsim/equipment.json`
  slots corrected for Long Tom (30, split across locations), Rail Gun, KinHER PPC, RISC Hyper Laser, Centurion, C3 remote sensor launcher,
  Clan Advanced SRMs, Improved AC/10; prototype weapons take MegaMek's extra slots; alias "PPCp" added. NOTE the shared JSON also
  changes the Python's reading of those items. `combatlab`'s cached unit list is rebuilt when the BV version in its signature changes
  (it showed stale BVs after a fix). `BV_TRACE=1|2` prints the calculation to stderr. Princess weights units by BV, so one reference log
  (`team_4v4_princess_v_princess`) changed and was updated (`check_rust_reference.py --update`); the other 90 are identical. STILL DIFFERENT
  (71, `megamek_bv_known_gaps.tsv`): RISC equipment, construction / industrial / mining 'Mechs, prototype rocket launchers, a second
  Thumper, MG array capacity (3 light MGs an array), Ram Plate, some heat-sink header oddities (Kraken-XR). TO CHECK for combat: the
  equipment table's `explosive` flag and slot counts differ from MegaMek in a few dozen items (list in this entry's method). Look at: the
  ordering of the weapon heat sort with vibroblades, and whether widening "one item per run of lines" ever merges two real weapons.
  SECOND PASS (same day, the owner: "the code based rules for those missing items should be in megamek's github"): each remaining cause
  was read from MegaMek's source (BVCalculator, MekBVCalculator, MiscType.getBV, Mek / BipedMek, MekFileParser.linkMGAs) and built: Ram
  Plate (+1 charge damage per torso with Spikes), Backhoe and Wrecking Ball (new table rows, BV 8), EW Equipment (BV 39, ECM + BAP) and the
  bridge layers (new BV rows, slot counts 4 / 2 / 4 / 12), Mining Drill 4, Heavy-Duty Pile Driver 8, Ram Plate 3, Talons 4 (split across the
  legs) and HarJel III 2 slots in the table, machine-gun arrays link the guns in the slots after them (up to 4: `linkMGAs`), a "Triple-
  Strength" myomer line counts as TSM (not "Industrial"), jump MP counts the jump jets in the slots (+ the partial wing's 1 / 2) not the
  header, hardened armor cuts MP only on a leg, the RISC heat sink override kit (header line) x1.01, an "Industrial Cockpit (AFC)" still
  takes the x0.9 (as MegaMek does). Result: 12 of 4,204 units differ (0.3%): Great Turtle (armored parts), Mad Cat U (torpedo ammo),
  Sarath, Hunchback Shakir (prototype pulse laser heat), UrbanKnight, Uni ATAE-70 (second Thumper), Kraken-XR (laser sink header), Atlas
  Jurn, Orion ON1-H (primitive), Hornet (ER small laser name), Tessen, Super Griffin (prototype improved jump jets). All 63 checks pass; the
  91 reference battles did not change this time.
  THIRD PASS (same day; the owner went through the last ones: "all of these can be solved by looking at the code megamek uses"): armored PPC
  with capacitor priced with it for one slot more (Great Turtle); the torpedo ammo name alias (Mad Cat U); laser / prototype double heat
  sinks in the slots are real sinks of their own kind, the header's count is what is left over (Kraken-XR 4 laser = 20, Super Griffin 5
  prototype doubles); a generic weapon name is read in the unit's tech base (Hornet's "ER Small Laser" is the IS one); prototype improved
  jump jets: one slot each, explosive, jump heat 2 x MP min 6 (MegaMek JUMP_PROTOTYPE_IMPROVED); the four IS prototype lasers' +3 / +3 / +3 /
  +2 heat adjustment; primitive AC/10 and Long Tom ammo BV; a Chain Drape takes a walking MP; one set of talons however many feet;
  HVAC cannons and the RISC laser pulse module explosive (-1). RESULT: 1 unit of 4,204 differs from MegaMek: Uni ATAE-70 (an illegal
  design: it has ONE Thumper, MegaMek reads two from the file; kept on the known-gaps list). All 63 checks pass.
- **2026-11-20 (Claude, session 31), COMBAT LAB TWEAKS: DROP-DOWN OPTIONS, ETA, CLOSE BUTTON, WINDOW GRIPS, UNIT STATISTICS (FRONT / REAR ARMOR, MOVEMENT, DISTANCES, CRITICAL SLOT SURVIVAL), MEGAMEK OPTIONS LIST. REVIEW PENDING (higher-level model).**
  The owner's round of minor tweaks. (1) OPTIONS: every typed-in setting that takes one of a few words is now a drop-down
  (`CHOICES` in `tools/make_options_registry.py` -> `choices` in `options.json` -> `optionRow` in lab.js; 26 settings: foe choice, home
  edge, the stubs, aimed-shot location, the movement search words...). Each menu lists only what the Rust ENGINE accepts (read from its
  match arms), so it never offers a crash: FOE_CHOICE, PERIL, MOVE_ORDER and PRINCESS_VERSION have one working value so far. (2) The blue
  progress bar's text has an ETA countdown (time so far / battles done x battles left). (3) Advanced search: the X was there but small;
  it is bigger (all dialogs), and a Close button sits under the filters. (4) WINDOW RESIZE: a docked team window now shows a grab strip
  on the edge that faces the Unit Browser (`.win.team::after`; `EDGE` 8 -> 10); checked headless (pull from the edge: 350 -> 428 px).
  The owner's wishlist 5 (resize in place) is therefore done, as far as a headless test can tell. (5) UNIT STATISTICS, engine side
  (statistics only; no rule or dice changes): `Tally.track` (battle.rs) per unit - hexes moved (straight-line, start to end of its
  move), distance to the nearest opponent and to its allies (taken when the Movement Phase is over), distance to its target (taken at
  declaration, `run_ranged_phase`); `SideStats.locations` is now [front, front max, structure, structure max, rear, rear max]; every
  critical slot's name and whether it still worked at the end (`crit_names` / `crit_alive`; a slot the game turned to DESTROYED is lost,
  so a location blown off loses all its slots). `runs.rs` sends them per battle and averages them (movement as a ratio of sums over
  the turns each counted in); lab.js shows front and rear armor in separate columns, a movement table, and an eye button ("Critical
  slot survival") that opens a critical diagram, every slot shaded green to red with its percentage. Old run files have no rear / track /
  crit data: they read as 0 / n/a. (6) `INTEGRATION__MEGAMEK_OPTIONS.md`: all 252 MegaMek game options (from its source) sorted Not needed
  (130) / Want (53) / Can implement (64) / Already built (5), and a pruning proposal for our own list (26 technical settings to hide, 27
  inactive ones, 19 tuning numbers into an advanced folder); NOTHING pruned yet: the owner's go-ahead is asked. Total Warfare: only 7 of its
  17 base chunks are in the library, no summary or index layer (see Section 0). Look at: the straight-line "hexes moved" (a path that
  bends counts short); the distance-to-target sample only covers turns the unit declared on someone.
- **2026-11-19 (Claude, session 30), DEPLOYMENT: UNITS ARE PLACED, NOT WALKED ON, AND PLACE IN TURNS, THE MEGAMEK WAY. REVIEW PENDING (higher-level model).**
  The owner (while the benchmark was running): "that formation logic is supposed to be standard kit... If you need to rebuild the
  reference battles to turn it on permanently do that too", then "using megamek's start of game. Players take turns putting their
  units on the board within the starting zone limits. Once all units are placed, the game actually starts", "when using megamek
  style deployment zones, need to do it megamek's way", "Fix deployment. Push those changes... as a bug patch". Found: Princess's and
  CASPAR's deployment (`princess_deploy.rs`, CASPAR's formation order and zone facing) ran ONLY for units placed in a Combat Lab
  deployment zone; every ordinary game walked its units on from the home edge, so the benchmark battery had never used it.
  BOOK DIFFERENCE, on the owner's order: Core p.37 walks each 'Mech onto the board in its Movement Phase, counting MP from the
  first full hex. The default is now PLACEMENT: before turn 1 each unit stands in a hex of its home-edge row (up to
  DEPLOYMENT_DEPTH in), then gets its full turn-1 move from there, so it starts about one hex ahead of a walk-on and with its
  facing chosen by its bot. Every bot is placed alike (Princess, CASPAR: MegaMek's logic; Gladiator, Hydra: the shared placement:
  hexes they can get out of toward the middle, spread, by dice, facing the middle). The rule-book walk-on is the switch
  `DEPLOYMENT_PLACED` = false (INTEGRATION__config.py OPTIONAL RULES, engine/defaults/config.json; a settings file without the key is
  placed). A unit with no free edge hex still walks on. MEGAMEK'S ORDER (MegaMek main: deployment turns come from the same
  initiative turn order as movement, via `TWGameManager.determineTurnOrder`; MegaMek also has a walk-on option,
  BASE_WALK_ON_DEPLOYMENT): the teams place one unit at a time, the deployment roll's LOSER first, each seeing the units already
  placed; a team with more units takes proportionally more turns (its units / the smallest team's; MegaMek's even-turn spread is
  not copied exactly). Zone deployment (`deploy_zones`) now takes the same turns, with a roll (logged "X places first") when two
  or more teams place; walk-on zones are unchanged. Code: `orchestrator::place_in_turns`, `place_unit`, `walk_on_edge`,
  `deploy_teams`, `deploy_zones`; the old princess_deploy note "this engine places a team at a time" is now out of date.
  ALSO FIXED: `deployment::facing_toward` chose a facing by the last bit of `atan2` when a hex sat exactly on a 60 degree line
  through the target, so the desktop and the browser (WebAssembly's maths library) could face a unit differently and play a
  different battle (`check_web_lab.py`: gladiator 2v2 battle 4, placed zones battle 4). The angle is rounded to a millionth of a
  degree; none of the 91 reference battles changed from that.
  RESULTS CHANGED: 48 of the 91 Rust reference battles (every home-edge one) re-recorded with `check_rust_reference.py --update`
  (the dice stream and the starts changed); the 43 fixed-hex and zone ones that did not use the home edge are unchanged except
  the placed-zone one. Three battles now reach the turn cap: the Asymptote mirror (known stall), and `hydra_noplayout_red` and
  `hydra_first_red` on `hy_4v4_lance_woods` (new; Hydra stalls on that board, to look at: backlog A1). Every benchmark result
  before this entry (1 v 1, 4 v 4, 12 v 12) was played with WALK-ON and is the baseline for the old rule.
  Checks: `run_checks.py --full` (reference, bridge parity, cargo tests, Lab server, website), `check_web_ui.py`, `check_web_lab.py
  --rebuild`; the fixtures for `cl1_setup` rebuilt with `tools/port_fixtures.py --no-replay` (they are git-ignored; the container had
  none); wasm32 target installed (`rustup target add wasm32-unknown-unknown`).

- **2026-11-19 (Claude, session 30), BENCHMARK BATTERY STAGE 3: TWELVE v TWELVE MIRROR ON GRASSLAND 1 TWICE (`tools/benchmark_bots.py 4v4 mixed12 --stitched`).
  REVIEW PENDING (higher-level model).** The owner: "Use grassland 1 twice." Board: two copies of Grassland 1 side by side (32 x 17;
  STITCH_MAPS, grid 2 x 1; a 16 x 34 stack was not played). Both sides the 12-'Mech mixed force of `tools/hydra_scenarios.py`
  (Atlas AS7-K, Awesome AWS-8Q, Archer ARC-2R, Hunchback HBK-4G, Griffin GRF-1N, Dervish DV-6M, Jenner JR7-D, Commando COM-2D,
  Locust LCT-1V, Catapult CPLT-C1, Cataphract CTF-3D, Kintaro KTO-19); 20 battles on each axis a pairing. 8 of 10 pairings
  played in `trial_records/benchmark_4v4_mixed12.jsonl` (the name is the 4 v 4 mode's; the roster is 12 v 12): all 10 pairings,
  400 battles. The owner paused the Hydra pairings ("skip hydra vs itself for now ... hydra is having an optimization pass in other
  threads"), then "The Hydra optimization is complete": main (pull requests 283-285, speed only) was merged in, `btsim` rebuilt,
  and Hydra v itself replayed plus the never-played Hydra v CASPAR. The replay is battle for battle IDENTICAL to the
  pre-optimization run (same winners and turns, N 13-7 S, W 9-11 E) and ran 2.1-2.6 times faster (382 s -> 182 s and 457 s ->
  177 s for the two 20-battle cells; part of that may be less CPU contention). Hydra v Gladiator and v Princess were played
  before the pass; the pass changes no results, so they stand. Hydra v CASPAR: 20-20.
  EDGE BIAS: nothing. Pooled over the four bots N v S 36-42 (p = 0.57), W v E 40-40 (p = 1.00). Per bot the leans disagree
  (Princess 6-13 S side but 13-7 W side; CASPAR 6-14 on W v E but 10-10 on N v S; Hydra 13-7 N). 20 battles a bot is too few
  to read, as in the 4 v 4 sets. Grassland 1 alone (the 4 v 4 watch item, W v E 50-29) shows nothing at 12 v 12.
  BOT SCORES (decided battles, 40 a pair): Hydra 26-14 over Gladiator and 24-16 over Princess; CASPAR 27-13 over Gladiator;
  Princess 25-15 over CASPAR; Gladiator 21-19 over Princess; Hydra v CASPAR 20-20. (CASPAR beating Gladiator and losing to Princess; at 4 v 4 CASPAR
  lost to both.) 12 v 12 cost: Gladiator v itself 170 s for 20 battles on this machine; Hydra about 13 s a battle before the speed-ups, about 9 s after.
  The run died twice when the session sat idle (the container restarted, background jobs lost; no results were lost: every
  20-battle run is saved as it ends and the tool resumes). Checks: no engine or test file changed; `run_checks.py` not run.

- **2026-11-19 (Claude, session 30), BENCHMARK BATTERY STAGE 2: FOUR v FOUR MIRRORS (`tools/benchmark_bots.py 4v4`).
  REVIEW PENDING (higher-level model).** The owner: "Go ahead and start the 4v4 sets." Both sides field the Hydra lance
  (Atlas AS7-K, Hunchback HBK-4G, Griffin GRF-1N, Jenner JR7-D), all website 'Mechs; the six maps of stage 1; every one of the
  10 pairings plays 20 battles on N v S and 20 on E v W per map (a cross pair splits them over both seatings): 2,400 battles,
  about 40 minutes, records in `trial_records/benchmark_4v4_lance4.jsonl` (with each team's start edge). The four same-bot
  pairings are the edge-bias test; `tools/benchmark_report.py` section 3 tabulates them.
  EDGE BIAS: pooled over the four bots, N v S 232-224 (p = 0.74) and W v E 252-220 (p = 0.15) over all maps. Per map and axis
  only ONE of twelve cells is under p = 0.05: Grassland 1, W v E 50-29 (p = 0.02; Caspar 15-5, Gladiator 14-6, Hydra 14-5, but
  Princess 7-13), about what chance gives from twelve looks, so call it "watch Grassland 1", not a bias. Nothing else: Desert
  Hills, Rolling Hills 1, Large Lakes 1, Military Base 1 and Scattered Woods are all between 0.18 and 1.00. Stage 1's many
  "significant" cells therefore came from the differing 'Mechs and the shared dice, not from the maps. 20 battles a cell is
  weak: only a lean past about 70/30 shows; a real study wants hundreds a cell (the owner: later).
  BOT SCORES (cross pairings, 4 v 4, all maps, 240 battles a pair, decided only): Hydra beat Gladiator 160-68, CASPAR 172-63
  and Princess 150-76; Gladiator beat CASPAR 129-108 and Princess 128-104; Princess beat CASPAR 131-106. So the order is Hydra,
  Gladiator, Princess, CASPAR, the reverse of 1 v 1 for the last two (CASPAR was level with Princess there). UNDECIDED BATTLES
  (turn cap 100): most on Military Base 1 (Hydra v itself 11 of 40, Hydra v Princess 11 of 40, Princess v itself 6) and Large Lakes 1 (up to 5 of 40);
  stalls worth a look (backlog A1, the stand-off).
  Checks: no engine or test file changed; `run_checks.py` not run.

- **2026-11-19 (Claude, session 30), BENCHMARK BATTERY STAGE 1: ONE-ON-ONE, FOUR BOTS (`tools/benchmark_bots.py`, `tools/benchmark_report.py`).
  REVIEW PENDING (higher-level model).** The owner: "Lets do a battery of bench marking tests", then "start the 1 on 1s". Plan agreed:
  1 v 1 (non-mirror, each bot flies each 'Mech half the time), then 4 v 4 mirrors on six maps (20 N-S + 20 E-W a pairing), then
  PAUSE and use the edge-bias data to choose the boards stitched for 12 v 12. Only website 'Mechs and boards (16x17, no bridges /
  fuel tanks / elevators, no unmodeled equipment). 4 bots (gladiator, princess modern, hydra, caspar) = 10 pairings (6 cross + 4
  self). Each pairing is 80 battles = 2 seatings x N-S / E-W x six maps (Grassland 1, Rolling Hills 1, Scattered Woods, Large
  Lakes 1, Military Base 1, Desert Hills). Six matchups x 800 = 4,800 battles, all played (about 80 s a matchup, 8 threads):
  Warhammer WHM-6R v Javelin JVN-10N, Hunchback HBK-4G v Griffin GRF-1N, Rifleman RFL-3N v Wolverine WVR-6R, Marauder MAD-3R v
  Catapult CPLT-C1, Awesome AWS-8Q v Jenner JR7-D, Thunderbolt TDR-5S v Shadow Hawk SHD-2H. Every battle is kept in
  `trial_records/benchmark_1v1_<matchup>.jsonl` WITH the edge each team started on (read from the battle's deployment log lines:
  the deployment roll, not the seat, decides who takes the edge). The tool plays only missing cells, so it resumes. Built with
  `btsim --setup` and an unpacked copy of data/meks.zip + maps.zip OUTSIDE the repo (`--data-root`). No engine code changed.
  RESULTS (cross pairings, all six matchups, wins - losses 1,440 battles a bot): Hydra 905-520, Gladiator
  851-573, CASPAR 559-870, Princess 538-890. Head to head over 480 battles a pair (the 'Mechs and seats cancel out): Hydra
  beat Gladiator 249-223 (ahead in five of six matchups, behind in Rifleman v Wolverine 37-40), Hydra beat CASPAR 327-149 and
  Princess 329-148, Gladiator beat CASPAR 307-170 and Princess 321-154, and CASPAR and Princess are level (CASPAR 240, Princess
  236). 54 battles of 4,800 had no winner (turn cap 100).
  BATTLE VALUE AS A PREDICTOR (same-bot pairings, 24 sets): the higher-BV 'Mech won more than half in 20 of 24; correlation of
  ln(BV ratio) with its win rate r = 0.53; its win rate averaged 71-75% against a BV share of 58%. BV is not bot-neutral: the
  Hunchback (BV 1041, one AC/20) beat the Griffin (BV 1272) 85-91% of the time under Princess and CASPAR but only 43-44% under
  Gladiator and Hydra, and Marauder v Catapult (BV 1399 v 1363) came out near 50% for every bot.
  EDGE BIAS, PRELIMINARY (1 v 1 'Mechs differ; the 4 v 4 mirrors are the test, and cells share dice across pairings, so the
  p-values are optimistic): pooled over all bots, S beat N on Desert Hills (239-152) and Scattered Woods (233-166); N beat S on
  Military Base (256-143); E beat W on Grassland 1 (226-168) and W beat E on Large Lakes 1 (242-151). Rolling Hills 1 shows none.
  Rerun `python tools/benchmark_report.py --bv-file LISTS.json` (LISTS.json: the Lab's `list_units` output) for the tables.
  Checks: no engine or test file changed; `run_checks.py` not run (docs and new tools only).

- **2026-11-20 (Claude, session 30), MERGE: SONNET'S T16 (MEGAMEK BOTS' BRAINS, STEPS 1-4) WITH THE FIRE-SUPPORT WORK.**
  The owner: "Make it so." Branch `claude/task-t16-specs-ecse6a` merged into the session branch. Conflicts: the aimed-shot
  choice (kept both: no aimed shot when firing indirectly, p.70; otherwise Princess / CASPAR pick the location by
  MegaMek's `calculateAimedShotLocation`, T16 step 3) and the REVIEW QUEUE (both lines kept). `team_4v4_princess_v_princess`
  re-recorded: T16 step 4 (stealthy units move later, MegaMek's `calculateMoveIndex`) changed its move order after the
  step-1 recording; Sonnet's branch alone plays it exactly as the merged code does. Checks: 91 of 91 Rust reference
  battles; `cl1_setup` and `stage6_attach` fail (42 fixtures, critical-slot listings) identically on `main` at 5385bb0
  without either change - they came with the Battle Value work of 2026-11-20 (a task to fix them is queued).

- **2026-11-20 (Claude, session 30), RULES: SPLIT FIRE (Core p.64, Multiple Targets; `engine/core/src/split_fire.rs`).
  REVIEW PENDING (higher-level model).** The owner: "split fire yes. Completeness and the wiring in place for when our bots
  expand their minds" (PROJECT_MAP Section 5). Rust only. BUILT: after its primary declaration a unit may declare on more
  targets, each a SECONDARY target: +1 to every attack on it, only the weapons not yet fired, the twist / flip already
  declared (held locked while the secondaries are declared, then put back), the weapon heat already committed counted in
  its heat budget. Refused (logged): a target with active stealth armor (pp.64, 202); a forward-arc target when the
  primary is not in the forward arc (the primary must be a forward-arc target if any is). Every `DeclaredAttack` now
  carries its target, so anti-missile fire and damage go to the right 'Mech (`run_ranged_phase`). Who splits fire:
  `stubs::stub_split_fire` (`STUB_SPLIT_FIRE`, default "never" - also MegaMek's behaviour for an ordinary 'Mech; Section
  6). `Battle::split_fire` (sent through the bridge) is cleared at the start AND end of each Ranged Attack Phase: the
  next turn's firing order is worked out before its phase, and a stale primary made its dry runs secondary attacks
  (found by the reference battles, fixed before commit). Not built: a dedicated gunnery officer's three primaries (no
  crew rules). RESULTS: none changed (91 of 91). Tested by hand with "spare_weapons" (+ STUB_SPOT "when_useful" and
  STUB_DISTANT_ARTILLERY "at_target"): secondary attacks, refusals and kept twists as above, battles run to the end.

- **2026-11-20 (Claude, session 30), RULES: DISTANT ARTILLERY AND AREA EFFECT ON EVERY UNIT (Core pp.182-183;
  `engine/core/src/artillery.rs`). REVIEW PENDING (higher-level model).** The owner: "Artillery has to be on board with what
  the units can use" (no Battlefield Support, no Assets; PROJECT_MAP Section 5). Rust only. BUILT: (1) DISTANT fire: an
  Arrow IV / Thumper / Sniper launcher may fire at a target 18 or more hexes away (no upper limit on a board: the TO:AR
  maximums are 8+ mapsheets); the shot is announced at the target's hex with its ammo and heat spent that turn and that
  turn's Target Number kept (Gunnery + 4, attacker movement and indirect modifiers; no range, target movement or
  immobile modifier), and lands in the NEXT turn's Ranged Attack Phase (`PendingStrike`, `Battle::pending_artillery`,
  sent through the bridge); a miss scatters its full Margin of Failure (a close shot half), held inside the launcher's
  firing arc as it was when it fired. Whether to fire one is `stubs::stub_distant_artillery` (`STUB_DISTANT_ARTILLERY`,
  default "never": the bots' artillery targeting is built elsewhere; Section 6). (2) AREA EFFECT ON EVERY UNIT: an
  Arrow IV / artillery shell now deals its full damage to every unit in the hex it lands in and its splash to every unit
  in the six hexes next to it, friend or foe (`artillery::area_strike`); before, only the targeted 'Mech could be hurt
  (a leftover of the 1 v 1 days). RESULTS CHANGED: `zone_4v4_princess_v_caspar_hills` only (a missed Arrow IV scattered
  into a hex with a 'Mech in it, which now takes the 20); re-recorded. Tested by hand with "at_target": distant shots
  announced, landing next turn, hits and scatters as above.

- **2026-11-20 (Claude, session 30), RULES: INDIRECT FIRE AND SPOTTING (Core p.70, p.62; `engine/core/src/spotting.rs`).
  REVIEW PENDING (higher-level model).** The owner: "Lets start with functionality that princess probably needs. Split fire,
  indirect fire, and artillery"; "Be sure to have stub markers for features Gladiator and Hydra don't know how to do or use
  yet" (PROJECT_MAP Section 5). Rust only. BUILT: with no line of sight, an attacker's LRM (every kind but the Streak LRM),
  MML, Thunderbolt, 'Mech mortar, Arrow IV / Thumper / Sniper and artillery-cannon weapons fire indirectly through a
  friendly spotter of that target: +1 indirect, the spotter's movement modifier, +1 if the spotter also attacks, terrain
  along the SPOTTER's line; no aimed shot, no Artemis bonus (`electronics::control_for`, ATM's too), partial cover
  ignored. The spotter takes +1 on its own attacks when it spots and fires. A TAG hit spots its target with no
  attacking penalty (`tag.rs`). With no spotter only mortars fire indirectly, as before (TO:AUE p.136); a spotted mortar
  now uses the standard rules. Spots are settled at the start of the Ranged Attack Phase (attacks here are rolled as
  each unit declares); the firer takes the spotter with the lowest modifier. Who spots: `stubs::stub_spot`
  (`STUB_SPOT`, default "never": the owner, "who told those units to spot? The logic for it is supposed to be being built
  elsewhere"; so only a TAG hit spots until the bots' own spotting logic is built; Section 6). Gladiator / Hydra reminder stub `indirect_unplanned`. Battle
  state: `Battle::spots`, `Battle::indirect_pairs` (sent through the bridge). LOG ONLY: an indirect attack no longer plans an aimed
  shot (p.70); the mortar in `cov_mortar_indirect` was never actually aimed (a cluster weapon can't be, p.70,
  `fire_modes::aimable`; the owner: "Mortar shouldn't be able to use an aimed shot because its a cluster weapon anyways"),
  only its declaration line named the planned aim; that line changed, nothing else.
  NOT BUILT (known gaps): Narc-equipped missiles firing indirectly at a Narc-pod target with no spotter (p.70 / p.62);
  semi-guided missiles with TAG; partial cover from water or a building kept for indirect fire; an MML firing its SRM
  rounds indirectly is not stopped.
  RESULTS: none changed (STUB_SPOT defaults to "never"; with "when_useful" 32 team battles changed, all from spots);
  `cov_mortar_indirect`'s declaration line re-recorded (`check_rust_reference.py --update`).

- **2026-11-20 (Claude, session 30), RESEARCH: CONTROLLED TEST OF FERRO-LAMELLOR ARMOR (`tools/feature_test.py ferrolam`).
  REVIEW PENDING (higher-level model).** The owner: "Ferro-lam is the fairest to test. Reactive and reflective are dependant on
  what their opponents are using, and we don't have some of the damage types reactive is used for active yet." The hardened
  set's 20 'Mechs with the armor type switched to Ferro-Lamellor(Clan), same points, v the same 10 opponents (3,200 battles,
  0 errors; `trial_records/2026-11-20_fair_duels_feature_ferrolam.jsonl`; the originals reused from the hardened set: same
  cells and seeds). Rule (Core p.202): each hit loses 1 point per 5 or fraction. RESULT: every 'Mech gained (+0.05 to +0.19 in
  score); mean +0.69 log-odds (an even fight about 67-33); all four bots alike (0.50 -> 0.60-0.65). Measured against the
  doubled-armor result (+1.07), ferro-lamellor is worth about x1.6 armor and hardened about x2.2 (net of its penalties). BV
  (armor factor 1.2; BV up 7.7%) predicts +0.18: about a quarter of its duel worth (hardened: about 60%).

- **2026-11-20 (Claude, session 30), RESEARCH: CONTROLLED TEST OF HARDENED ARMOR (`tools/feature_test.py`). REVIEW PENDING
  (higher-level model).** The owner's method ("Combatlab allows for the mech's stats to be edited. Could use that for controlled
  tests") and calls: free upgrades, hardened first, rules as written (Core p.202), fully chaotic dice. 20 standard-armor
  'Mechs (5 a weight class) as published / armor type switched to hardened (same points; the engine gives -1 run) / standard
  armor doubled, each v the same 10 opponents, 16 battles a pair: 9,600 battles, 0 errors
  (`trial_records/2026-11-20_fair_duels_feature_hardened.jsonl`). RESULT: hardened raised every one of the 20 (score +0.06 to
  +0.35; mean +1.18 in log-odds, i.e. an even fight becomes about 76-24); doubled standard armor +1.07. Hardened is worth a
  little MORE than double armor: the -2 on critical checks outweighs -1 run and +1 Piloting. Same for all four bots (score
  0.50 -> 0.70-0.75). Predictions for the same edits: the fitted formula with hardened counted x2 +1.18 (exact); the formula
  as fitted (no hardened knowledge) -0.22 (it sees only the lost MP); BV (fitted) +0.70, so BV prices hardened armor at about
  60% of its duel worth; the formula prices doubled armor at +1.40 (a little high). Light 'Mechs gain least (+0.06 to +0.21).

- **2026-11-20 (Claude, session 30), RESEARCH: THE ASYMPTOTE CHALLENGE (`duel_value.py challenge`). REVIEW PENDING (higher-level model).**
  The owner: "I personally expect the asymptote to break your model. Go ahead and fire up a batch of asymptote vs the top 10. 100
  battles each." Asymptote II (iJ Mpulse; tripod, rules level 4, hardened armor) v the engine-numbers formula's top 10, every
  model's prediction committed before the battles; then the owner: "hardened armor definitly counts for at least 2 per point of
  armor" (Core p.202), added as a dated addendum (armor x2) after the battles started, before any result was read. 1,000
  battles (`trial_records/2026-11-20_fair_duels_challenge_asymptote_ii_ij_mpulse.jsonl`; 96 balanced over bot x edge + 4 more,
  all four Gladiator by an oversight of `challenge_cells`, so Gladiator played 280 and each other bot 240). Asymptote scored
  0.79-0.95 against each (Gladiator 0.84, Princess 0.88, Hydra 0.89, CASPAR 0.92). Mean error: BV 0.257; engine numbers 0.580;
  + match-ups 0.477; BV + numbers 0.333; + match-ups 0.201; with the armor doubled 0.243 / 0.088 / 0.152 / 0.051. The fit, which
  saw no hardened armor, no tripods and no rules level 4, failed outside its data; armor counted as Core p.202 says fixes most
  of it. Next: count special armor (hardened, reactive, reflective, ferro-lamellor...) by the rule in the profile.

- **2026-11-20 (Claude, session 30), RESEARCH: THE DUEL VALUE SYSTEM, ROUND 2 (ENGINE NUMBERS, RANDOM BATTERY, MATCH-UP TERMS),
  AND A SNUB-NOSE PPC CAPACITOR CRASH FIXED. REVIEW PENDING (higher-level model).** The owner: "Lets go with your suggestion".
  NEW: `btsim profile --setup SETTINGS.json` prints each unit's engine numbers as JSON (armor/rear/structure per location, MP,
  dissipation, BV, and per weapon a 1-30 hex expected-damage curve: hit chance at the unit's gunnery x CASPAR's damage per hit,
  `caspar::profile_damage_per_hit`, now `pub`; a variable-damage weapon is priced at its bracket's damage). `tools/duel_value.py`:
  `battery` (3,000 random pairs from 1,754 Inner Sphere biped/quad 'Mechs of rules levels 1-2, 16 battles each over all four
  bots, maps and edges: 48,000 battles, `trial_records/2026-11-20_fair_duels_value_battery.jsonl`), `fit2` (ingredients from the
  engine profile: total and centre-torso hit points, sustained damage per range band with only the weapons the heat sinks can
  keep firing, alpha strike, ammo shortfall, MP, jump, tonnage, equipment flags, BV; eight match-up terms; logistic fit;
  `tools/duel_value_fit2.json`).
  RESULTS (mean error in A's score per pair; 16 battles a pair put the noise floor at about 0.07): on 595 random held-out pairs
  BV 0.152, the value system 0.125, plus match-ups 0.123, BV corrected by the numbers 0.119, plus match-ups 0.114; on 829 pairs
  with a 'Mech the fit never saw: 0.137 / 0.112 / 0.109 / 0.105 / 0.100. BV alone is too cautious (calibration slope 1.4);
  every fitted model is calibrated (1.00-1.08). Heaviest weights: hit points, short-range sustained damage, ammo shortfall
  (minus), alpha strike, targeting computer. Match-up terms help a little (long guns against a slow target, two fast 'Mechs
  cancel).
  ENGINE FIX (Rust only; the Python answer key is frozen): `capacitor::set_charged` unwrapped the PPC's single damage figure, so
  a 'Mech with a PPC capacitor on a Snub-Nose PPC (Huron Warrior HUR-WO-R5L, Hatchetman HCT-5DT) panicked at setup (160
  battles of the battery; kept in the records with their seeds and replayed). Core p.188: a charged capacitor adds 5 to the
  PPC's damage; TO:AUE p.148 allows it on a Snub-Nose PPC. The Snub-Nose's +5 is now added to its damage at the fired range
  (`capacitor::charge_bonus`, read in `fire_modes`). No reference battle has such a 'Mech.
  FOUND, NOT CHANGED: CASPAR's range curve (`caspar.rs`, the damage profile) skips every weapon with no single damage figure
  (Snub-Nose PPC, VSP lasers, Heavy Gauss); to check against MegaMek's DamageProfile (backlog).

- **2026-11-20 (Claude, session 30), RESEARCH: A DUEL VALUE SYSTEM, TESTED ON PAIRS THAT HAD NEVER FOUGHT (`tools/duel_value.py`).
  REVIEW PENDING (higher-level model).** The owner: "Care to take a stab and developing a value system for mechs and then use it to
  make predictions about pairs of mechs that haven't fought yet to gauge how accurate the system is?" Per 'Mech: armor +
  structure (the engine's count), walk / jump, heat-limited expected damage a turn at short / medium / long range (gunnery 4,
  equipment.json, missiles x 0.6), turns of ammo. Fitted (logistic, per battle) on the 78,800 intro fair-duel battles.
  Durability alone explains 83% of the duel ratings; BV 87%; the numbers 89%; numbers + BV 93%. Predictions for 80 never-fought
  pairs (40 with both 'Mechs rated, 40 with a TR:3050 'Mech the fit never saw) were committed (370203b) before the 12,800 test
  battles (160 a pair). Mean |predicted - actual score|: BV 0.164, numbers-only value 0.150 (not significantly better),
  BV corrected by the numbers 0.121 (95% interval of the gain over BV: 0.023 - 0.063; closer on 58 of 80 pairs), hp x damage
  ("Lanchester") 0.246, the battle ratings themselves 0.045 (rated pairs only). New 'Mechs were predicted about as well as rated
  ones. Every formula was too cautious (calibration slope 1.5 - 2.1), partly a flaw of the test: pairs were picked where the
  value model predicted 15 - 85%, which favours pairs it under-rated (next test: pick at random). Records:
  trial_records/2026-11-20_fair_duels_value_test.jsonl; predictions: tools/duel_value_predictions.json.

- **2026-11-20 (Claude, session 30), RULES FIX: A PRONE FOUR-LEGGED 'MECH WITH THREE OR FOUR LEGS GONE CANNOT FIRE. REVIEW PENDING
  (higher-level model).** Core p.238 (quad 'Mechs, Firing While Prone): a prone quad props on one leg to fire only with no more
  than two legs destroyed. `attack_resolution::prone_fire` let it prop on the last leg with three gone, and with all four gone
  indexed an empty list and crashed (found by the fair-duels confirmation: Jenner JR7-D v Scorpion SCP-1N, 3 battles of 480,
  three different bots). Now: more than two legs destroyed -> None (cannot fire while prone). Rust only; the frozen Python
  answer key keeps the old behaviour (it would crash the same way). The crashing battle replays to the end (Red, 35 turns).

- **2026-11-20 (Claude, session 30), RESEARCH: FAIR DUELS (`tools/fair_duels.py`). REVIEW PENDING (higher-level model).** The owner:
  "I'm looking for fights where the results are fair. 1 on 1 matches of 2 different units. Using the same bot for both sides.
  Sweep through maps, bots, Balance starting positions so that they get equal time from all starting edges. The goal is to find
  very different units that are somehow equivalent ... could be used to make an improved battle value system." Pool (his pick):
  the 314 Introductory-rules 'Mechs of the Lab catalog. All four bots in every stage (the owner reversed a Hydra-only idea: "we
  were looking for fairness across bots too"). One cell = pair x map (the 10 boards in data/, BigBlank included) x bot x edge,
  A on the edge and B opposite (DEPLOY_ZONES, placed), A Red on N / E and Blue on S / W. Stages and records (trial_records/):
  pilot (the 23 project 'Mechs, every pair, 160 battles each: 40,480); rating round 1 (each intro 'Mech v 10 random, 16 battles
  a pair: 24,880) and round 2 (v the 10 nearest in rating: 25,120), Bradley-Terry ratings overall and per bot; confirmation
  (60 near-equal pairs chosen for the most difference in tonnage, speed and armor, plus the pilot's 5: full sets x 3 with fresh
  dice, 480 battles a pair, 120 a bot: 31,200). FAIR = every bot within 0.5 +- 0.09 (two standard errors at 120). Results:
  14 pairs pass (10 of the 60, 4 of the pilot's 5); the list is in PROJECT_MAP Section 0 ("Fair duels"). Ratings v log(BV):
  correlation 0.93 (intro), 0.92 (pilot); the bots' ratings agree 0.92 - 0.97. 3 crashed battles (the quad rule above).
  Two restarts of the container stopped runs; both resumed with nothing lost, and round 2 now picks its pairs from finished
  rounds only (the SOP in CLAUDE.md, the owner: "That needs to be SOP").

- **2026-11-19 (Claude, session 30), SPEED: HYDRA'S ATTENTION SHARE REMEMBERED WITHIN A DECISION (12 v 12 ANOTHER ~45% FASTER).
  Battle results unchanged. REVIEW PENDING (higher-level model).** The owner: "Go for it." (the next step left by the entry
  below). `hydra::AttentionMemo`: one decision's store of `attention_damage` (enemy e on friend f), reused when both stand
  exactly as before (hex, facing, move mode, hexes moved, MP, movement heat, moved yet). The play-out poses at most three
  responders per spot, so most pairs repeat. What the estimate reads that a pose could change, traced: ECM, Artemis, Narc and
  stealth are each unit's own (`electronics::hostile_field`); line of sight and the movement tables are keyed by position;
  the one read of OTHER units' places is a push's worth (`physical.rs`, `domino::occupant`, the hex behind the target),
  possible only between adjacent units, so adjacent pairs are always worked out afresh. Cross-check switch:
  BTSIM_HYDRA_MEMO_CHECK=1 recomputes every reused figure and stops on any difference; clean on all nine Hydra match-ups
  (6 battles each, Hydra both sides) and through `run_checks.py --full`. One core, 2 battles of 12 v 12, Hydra v Hydra:
  98.8 s (start of the day) -> 62.8 s (turret checks) -> 34.4 s; output identical.

- **2026-11-19 (Claude, session 30), SPEED: THE TURRET CHECKS NO LONGER BUILD STRINGS (HYDRA ~35% FASTER). Battle results
  unchanged. REVIEW PENDING (higher-level model).** The owner: "What takes Hydra so long? And can we speed up?" A profile
  (callgrind, 3 turns of `hy_12v12_valley`, Hydra both sides) put 78% of the time in Hydra's attention share
  (`hydra::elsewhere_of`, which builds a `MoveEvaluator` for every enemy-friend pair, again for every play-out spot), and
  41% of ALL time in `arcs::mech_turrets` / `has_quad_turret` / `mech_turret_locked`: each slot name was copied, stripped
  and upper-cased (`norm`) on every call, inside every evaluator. New `arcs::norm_ends_with` gives the same answer without
  building a string (a non-ASCII name falls back to the old way; unit test `arcs::norm_tests` checks the two agree). One core,
  2 battles of 12 v 12 at the 100-turn cap: Hydra v Hydra 98.8 s -> 62.8 s, Gladiator v Gladiator 49.2 s -> 43.1 s; the
  battle output is identical. Next step left (not done, needs care to stay exact): reuse the attention share's evaluators
  across play-out spots; an enemy-friend pair's figure can depend on where other units stand (ECM, `electronics::control_for`),
  so a cache must key on those too.

- **2026-11-19 (Claude, session 30), COMBAT LAB: TEAM WINDOWS RESIZE SIDEWAYS BY THEIR OWN EDGE. Battle results unchanged. REVIEW PENDING
  (higher-level model).** The owner: "I was thinking more in terms of resizing the windows not adjust the columns." A docked team
  window's inner edge (the side facing the Unit Browser: right for the left column, left for the right) now drags it wider or
  narrower (`lab.js` `dockWidth`, cursor and a thicker edge in `lab.css`). The windows of a column stack in it, so they share its
  width: the edge moves the column, the same kept width as the column grips (`dragColumn`, now shared by both); double-click the
  edge or Reset layout to clear it. The bottom corner still sets the height. Floating windows already resized at the corner.
  Checked in a browser: left edge +120 px, right edge -100 px, corner +80 px down, kept after a reload, no page errors.

- **2026-11-19 (Claude, session 30), PUBLIC COPY AND PUBLIC WEBSITE UPDATED (CASPAR). No code changes.** The owner: "Time to update
  the public page for combatlab. Adding caspar to it was my main goal today." From main 046bd6e (after pull request 280):
  `tools/publish_public.py --push` (826 commits; no private paths, no non-public emails, files equal to private main) and
  `tools/publish_web_lab.py --push` (gh-pages, 14 files, 10.6 MB). Checked live at logajam.github.io/battletech-combat-lab:
  the team bot list is gladiator, princess, hydra, caspar, and the About box credits CASPAR. The Combat Lab website artifact
  (claude.ai/artifact/TxziRWUqF5gU96Bof16r3p) was updated from the same work (version 6). The public repo had to be attached
  to the session first (`add_repo`, push access) or the git proxy refuses the push.

- **2026-11-19 (Claude, session 30), BRIDGE: PHYSICAL TWISTS, PUSHES, CHARGES, DEATH FROM ABOVE; THE LAST ROUTE REFUSALS TRACED.
  REVIEW PENDING (higher-level model).** The owner: "whats the double punch problem? What about charges and dfas? And I hate
  unexplained things so lets see if we can trace it down." (MEGAMEK_BRIDGE 3e.) The double punch was wired; the fallback was
  ANY physical attack with a twist. Now: punches, kicks and pushes with our twist sent first when it is new (a PhysicalOption
  whose actions start with a TorsoTwistAction), charges (route + CHARGE step + target; Rust `path_steps` returns the route to
  the hex next to the target and "charge") and death from above (MegaMek's path finder, START_JUMP .. DFA), each checked with
  MegaMek's own to-hit. Refusals traced with a new per-step log (`explainRefusal`) and per-game bridge logs
  (`tools/megamek_bridge_games.py`): `destroy_slot_quietly` now counts leg actuators (a lost hip cost no MP in bridge games; only that path - a destroyed or breached location keeps its old effects, so our battles are unchanged);
  the bridge answers a prone 'Mech that cannot stand with turns on the ground (`orchestrator::turn_while_down_choice`, split
  out of `turn_while_down`, results unchanged); the view sets the declared twist and its turn lock (`arc_action`,
  `arc_action_locked`). Java: a prone 'Mech with 1 MP may try to stand (Core p.51). Charges seen in played games (to-hit 7); a charge from the stand-up hex now carries its free turn; a 'Mech that began its move prone plans without movement attacks in bridge games (MegaMek forbids them; the book does not). Our own battles unchanged.
- **2026-11-19 (Claude, session 30), LINE OF SIGHT: THE TRUE LINE (TIER 1 BUG). REVIEW PENDING (higher-level model).** The owner:
  "Oh thats funny. And needs to be fixed. Tier 1 bug." Found through the bridge ("weapons MegaMek ruled out of reach"): our
  line of sight sampled one point per hex step (`los::hex_line`, cube interpolation, from the Python), skipping hexes the
  centre-to-centre line clips and taking a line that CROSSES an edge at a sample point for one running ALONG it (Core p.56's
  border rule) - 0209 -> 0610 on Scattered Woods crosses heavy 0409 and light 0410 (3, blocked) but counted only one (2).
  Picture: https://claude.ai/artifact/NX5xeEwE4bWLFejikw4jwX. Now `los::hex_line` = `mm_line::los_steps`: MegaMek's trace
  (Coords.intervening) - every hex the line passes through; on an exact 30-degree line (whole degrees % 60 == 30, as
  MegaMek) the split list in threes, each pair the target's choice. Checked: all 14,641 lines of an 11 x 11 board and all
  1,698 split lines equal MegaMek 0.51.01.7's; unit test of both cases. `trace_los_path`'s "next to the attacker / target"
  test is now real adjacency (a clipped hex need not be next to either); `LOSResult.distance` is the hex distance. The
  water-line test (`water.rs`) uses the true line; jump paths and a death from above's last hex keep the sampled line
  (`hex_line_sampled`: they need hex-to-adjacent-hex steps). Speed: a shape cache keyed on (odd column, offset); the true line
  is about twice as fast per call as the old, with ~12% more hexes per line. RESULTS CHANGE: 84 of 91 reference battles,
  re-saved (`hydra_noattention_blue__hy_4v4_heavy_hills` now reaches the turn cap; `caspar_red__hy_8v8_valley` no longer).
  The Rust's LOS no longer matches the frozen Python. `--full` 5 of 5. MegaMek after: 8 games, 129 shots, none out of reach.
- **2026-11-19 (Claude, session 30), BRIDGE: STANDING UP, MEGAMEK'S GAME OPTIONS. REVIEW PENDING (higher-level model).** The owner:
  "Standing up should be a I/O issue. Command is stand up, turn to the facing you want as a separate step ... That turn should
  count as free. Bridge might need a step to see what game options megamek is using, and then conform to them." `bridge::
  path_steps` sends GET_UP + turns to the chosen facing (free in MegaMek after GET_UP) via `ranged_combat::path_to_with_start`;
  the start line carries MegaMek's options (`GameView.start`), `bridge::conform_to_megamek` follows the ones our engine has a
  switch for (FLOATING_CRITICALS now follows MegaMek's floating_crits, off by default) and reports the rest, kept in the game
  record (`BridgeLauncher`, "rules"); `btsim decide` answers the start with those notes. Our battles unchanged (--full 5/5).
- **2026-11-19 (Claude, session 30), WHY MEGAMEK REFUSED HYDRA'S ROUTES. REVIEW PENDING (higher-level model).** The owner:
  "What is hydra trying to do, and why is it being refused." Traced in MEGAMEK_BRIDGE 3e: our engine (FIGHT_TO_THE_DEATH off)
  wrote off a CASPAR 'Mech with a destroyed gyro that MegaMek kept in play, so Hydra routed through its hex and ignored it; and
  the bridge never applied the heat's MP / to-hit / TSM effects. FIXED in `bridge.rs`: a session started from MegaMek sets
  FIGHT_TO_THE_DEATH on; `apply_megamek_view` sets `heat_mp_penalty`, `heat_fire_modifier`, `tsm_active` from the heat;
  `choose_movement` with no enemy left answers Stand Still (it crashed). Our own battles unchanged (91 reference battles,
  bridge parity 83 of 83). MegaMek games after: v CASPAR 5 games, 0 fallbacks, Hydra 4-1; v Princess 5 games, 2 refusals
  (standing-up facing: Core lets a 'Mech that stands face anywhere free, MegaMek charges a turn - asked the owner; one Run
  unexplained).
- **2026-11-19 (Claude, session 30), HYDRA V CASPAR IN BOTH ENGINES; PRINCESS / CASPAR TIE-BREAK. REVIEW PENDING (higher-level model).**
  The owner: "Run a caspar vs Hydra game in both Megamek using the bridge and on our engine. We're looking to see if they act
  the same way." Findings in INTEGRATION__MEGAMEK_BRIDGE.md Section 3e: (1) the bridge duels started Blue in water, where
  MegaMek's bots get 2 paths a turn and never move (the old "standoffs"); `megamek_bridge/scenarios/hbk_duel_*.mms` now start
  Blue in 0915. (2) New `tools/megamek_decision_replay.py`: our clone asked for MegaMek's bot's move from the same state, 78
  decisions over 8 games. (3) FIXED in `princess_modern::rank` (Princess and CASPAR): MegaMek's RankedPath tie-break - equal
  rank goes to the path moving more hexes, then the one with more expected damage (it was already so at fd2edfb, the clone's
  version; the clone kept the first found): 71% -> 76% the same move. Results change: 9 reference battles updated (every
  Princess / CASPAR one with a tie), `caspar_red__hy_8v8_valley` now reaches the turn cap (was Blue in 27). Same seeds, 20
  battles: team_4v4_princess_v_gladiator Princess 10-10 -> 10-10, CASPAR 11-9 -> 12-8; hy_4v4_heavy_hills CASPAR 8-10-2 ->
  6-13-1. OPEN: MegaMek's estimate of a foe that has already moved (most remaining differences; Section 4); 64 of Hydra's
  ~220 moves in the MegaMek games refused by MegaMek ("would not take the route").
- **2026-11-19 (Claude, session 30), PRINCESS AND CASPAR DEPLOY AS MEGAMEK'S BOTS DO. REVIEW PENDING (higher-level model).**
  The owner: "If both are supposed to use it in megamek, it should be ported for both. Its the only way to get authentic results from
  our captured bots." New `engine/core/src/princess_deploy.rs`, used by `orchestrator::deploy_zones` for every Princess / CASPAR unit
  in a placed zone (Gladiator and Hydra keep the shared placement; walk-on and fixed hexes unchanged): BotClient.getStartingCoordsArray
  (the zone's free hexes shuffled; fitness = -|ideal height - level| (ideal from the average long range, MegaMek's ATM / MML ammo
  quirks included), - the expected damage of every weapon of each enemy within 17 hexes / 10, + each own weapon's best expected damage
  / 10 (BotClient.getDeployDamage on this engine's to-hit, the unit standing facing north as MegaMek's undeployed unit does), +1 woods
  of foliage 2+, - depth of water 2+, - building damage odds, -50 / -100 for no walking way to the far edge (BoardClusterTracker,
  per team) and + the reachable area when every hex is that bad; stable sort, Java's Double.compare), CASPAR's formation order (now
  the whole list, stable), Princess.rankDeploymentCoords (hazard groups over the front of the list, stopping past 20) and
  rankKernelAroundCoords (24 - hexes reachable with 3 MP, - hexes moved, + path hazards; a jumper from a jump start), and
  Princess.getDeploymentFacing (CASPAR: the enemy zones' middle, MegaMek's integer means). `attack_resolution::weapon_attack_tns`
  split out of `single_attack_tn` (results unchanged). Checks: hand count on flat ground (a 3-MP walker: score 6, as worked out),
  `--full` 5 of 5, a new reference battle `zone_4v4_princess_v_caspar_hills` (91). Not ported (nothing here has them): infantry,
  vehicle, ProtoMek and aerospace terms, C3, tow links, unit orders, bridge-top clusters. Feel check, 4v4 placed zones (Red north v
  Gladiator south), 20 battles a setting, old shared placement -> MegaMek's: Princess, Desert Hills 12-8 -> 16-4, Grassland 13-7 ->
  14-6; CASPAR, Desert Hills 13-6-1 -> 15-5, Grassland 13-7 -> 9-11 (general feel only; battles a few turns shorter).
- **2026-11-19 (Claude, session 30), CASPAR: TWO OF THE THREE LEFT-OVER DIFFERENCES CLOSED. REVIEW PENDING (higher-level model).** The owner: "I think we need to address
  those small differences." (1) THE WATER LINE: `caspar::same_side` now walks MegaMek's own hex line (`mm_intervening`: Coords.intervening
  with split = false, Coords.nextHex, IdealHex, ported as written on MegaMek's (column, row) coordinates). Two traps found by comparing
  with MegaMek 0.51.01.7's real Coords on every pair of an 11 x 11 board (14,641 lines, now all identical): Java's Math.round is exact
  (floor(x + 0.5) rounds 0.49999999999999994 up), and Java's Math.atan is fdlibm's, one bit off the system atan on the 30-degree lines
  (new Rust library `libm`, THIRD_PARTY_LICENSES.txt redone). A unit test keeps six of MegaMek's lines (`caspar::tests`), and
  run_checks.py now runs the engine's unit tests. (2) STOOD STILL IN BRIDGE GAMES: the state line carries "done" (MegaMek's isDone() in
  the Movement Phase, true for everyone after it; `GameView.state`, read by `bridge.rs`), so a unit that stood still counts as moved, as
  it does in our engine - for CASPAR's cover bonus, and for every bot that asks who has moved. The bridge jar builds against 0.51.01.7.
  Results: the 90 reference battles unchanged (no deep water on a line between friends in them), bridge parity 82 of 82.
  (3) DEPLOYMENT: the owner chose to port MegaMek's bot deployment for both bots (entry above).
- **2026-11-19 (Claude, session 30), CASPAR REVIEWED (REVIEW QUEUE s29-1 cleared).** The owner: "double check Sonnet's work for
  accuracy and completeness." Checked line by line against MegaMek main `0cc7d65` (`Caspar.java`, `MutualSupportPathRanker`,
  `FormationGeometry`, `SupportEnvelope`, `FormationSide`, `BankRegions`, `MutualSupportDeployment`, `EnemyDeploymentZone`,
  `DeploymentPlanner.deploymentFacing`, `BasicPathRanker`, `DamageProfile`). CORRECT as built: the formation penalty and its cap,
  the cover bonus (2 a friend, at most 2, only friends already moved, only with an enemy within 15), the closing tempo (gap to own peak
  range / max(run, jump) x 15 x aggression) with the defender's no-pull rule, the river charge (any water; a mover standing in water
  pays nothing), the formation radius and centre (offset-coordinate mean, same-side friends only), the deployment order (out of the
  band, then crowding) and the facing toward the enemy zones' middle; every "is it Princess?" check in the engine now takes CASPAR
  (the replay bots only replay the Python, which has no CASPAR). FIXED: (1) the range envelope counted weapons with no ammo left, and
  priced damage with the engine's own per-hit figure instead of MegaMek's profile: now a dry weapon is left out, a rack is the plain
  Cluster Hits Table average (no Artemis, a Streak like any rack) and an Ultra / Rotary AC is 2 / 6 shots through the table
  (`caspar::profile_damage_per_hit`); (2) NO REFERENCE BATTLE RAN CASPAR, so the "--full 5 of 5" only showed the other bots were
  untouched: four added (`caspar_red__hy_duel_griffin`, `caspar_blue__hy_4v4_heavy_hills`, `caspar_red__hy_8v8_valley`,
  `caspar_red__team_4v4_princess_v_gladiator`; a variant's team string "caspar:TEAM" = `--caspar`), 90 reference battles, all also
  under the bridge parity check. Left as documented simplifications (INTEGRATION__BOTS.md "CASPAR"): the water line test takes both
  hexes of an edge-run; deployment picks at random among the best-tied hexes (MegaMek scans ~20 for terrain); in a bridge game a friend
  that stood still is not "set" for the cover bonus. `tools/round_robin.py` lists caspar in its usage line. (3) `btsim decide` (the
  bridge's decision process) could not be told a team is CASPAR: the new reference battles failed the parity check ("COMPACT STATE
  MISSES bot"). Its start line now takes "caspar_teams" like "hydra_teams" (`bridge::Session::start`, `Scenario::bridge_start`); the
  Java side is unchanged (it plays our engine as Hydra; MegaMek's own CASPAR is already a MegaMek bot). `--full` 5 of 5 (82 of 82
  bridge checks). Feel check (general feel only): 4v4 Princess v Gladiator, 40 battles, Red 17-23 as Princess AND as CASPAR (mean
  turns 16.3 v 15.5: different battles, the same score by chance); `round_robin.py hy_4v4_heavy_hills --bots princess,caspar
  --battles 20`: CASPAR beats Princess 25-15 over both seatings, Princess v itself 10-10, CASPAR v itself 8-12.

---

**Older entries (2026-11-18 and before, the Python and Rust-translation era) are in `INTEGRATION__CHANGE_RECORD_TO_2026-11-18.md`.**
