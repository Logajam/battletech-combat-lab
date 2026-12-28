# Keepers: features that must not quietly disappear

The owner (2026-12-08): "My problem for the moment is features that seem to disappear. For example there was a point where I could target the
ground with TAG. Then we updated the code for artillery and suddenly an older discontinued method that did not let me target the ground was
reinstated. ... Do you have a method to avoid mutation like that?" This file is that method. Nothing here is rulebook text.

## How it works

- A **keeper** is one thing the owner asked for, in his words, pinned by a test that plays it the way a person meets it. The test's code is
  fingerprinted. `tests/check_keepers.py` (run by `tests/run_checks.py` on EVERY change, docs included; about a second) fails when a keeper's
  test is missing, is not in the suite that runs, or has changed since it was stamped.
- A **tombstone** is a method the owner replaced. Its old name, file or wording is listed, and the check fails if it comes back.
- **The rule for every session:** a failing keeper is a question for the owner (was the feature lost by mistake, or has he changed his mind?),
  never a test to loosen, delete or re-stamp on your own. To change what a keeper promises, ask the owner, change the test, then
  `python tests/check_keepers.py --stamp K<n> --owner "<date>: <his words>"` (his words go into the keeper's history). To retire a keeper,
  move it to "Retired keepers" with his words. A keeper never skips itself: a missing setup makes it FAIL.
- **When a keeper is written:** when the owner confirms a built thing works (it leaves the PLAY TEST LIST, `INTEGRATION__BACKLOG.md` Section 8),
  or gives a design call that is built (Section 5 decisions, his words in the Change Record). New keepers: add the entry with
  `- Fingerprint: new`, then `python tests/check_keepers.py --stamp K<n>`.
- **When a method is replaced:** add a tombstone, and a comment at the place in the code ("replaced <date>, the owner: ...; tombstone T<n>").
- Test lines: `rust <file>::<fn>` (a `#[test]` in an engine test file) or `web <file>::K<n>` (the lines of a website check between
  `KEEPER K<n> begin` and `KEEPER K<n> end`). New end-to-end keepers go in `engine/core/tests/keepers.rs`.

## Keepers

### K1 - TAG can designate an empty hex
- The owner (2026-12-07): artillery of any type, artillery cannons or Thunder ammo on the team make any hex worth a TAG; LRM 15/20s make a
  mined hex worth one. Lost once already: the TAG step was skipped when no enemy could be tagged (fixed twice on 2026-12-07).
- Promise: with an Arrow IV on the team and NO enemy to TAG, a person is still asked the TAG question, may pick an empty hex, the roll is
  made, a hit spots and designates the hex, and a homing round finds it. On the page: a tap on a listed hex picks it, a second tap puts it away.
- Test: rust engine/core/tests/keepers.rs::keeper_k1_a_person_tags_an_empty_hex
- Test: web tests/check_web_hexfire.py::K1
- Fingerprint: 5df41793c5a6
- Status: confirmed by the owner, 2026-12-24 ("Those all work too")

### K2 - Artillery does not target units
- The owner (2026-12-03): "Artillery usually can't target units ... normal targeting of units is not permitted."
- Promise: an Arrow IV offers no shot at a unit; the one exception is a homing round at a unit a friendly TAG designated (the bots' shortcut).
- Test: rust engine/core/tests/keepers.rs::keeper_k2_artillery_does_not_target_units
- Fingerprint: 4bca12be0e3c
- Status: built

### K3 - An Arrow IV at 18+ hexes is a distant shot that lands next turn
- The owner (2026-12-03; confirmed working 2026-12-07): the 18+ hex shot at a hex (Core p.182), with any round.
- Promise: the shot is allowed, announced, does not land the turn it is fired, and lands the next turn.
- Test: rust engine/core/tests/keepers.rs::keeper_k3_an_arrow_iv_at_18_hexes_lands_next_turn
- Fingerprint: 24f440de19af
- Status: confirmed by the owner

### K4 - A homing round's target is found when it ARRIVES; none: it fails
- The owner (2026-12-06): "lets get homing ammo working correctly"; his payload idea: the 8-hex search happens when the round arrives; no
  TAG-designated target: it fails and nothing happens.
- Test: rust engine/core/tests/homing_hex.rs::a_homing_round_with_no_tagged_target_fails_and_nothing_happens
- Test: rust engine/core/tests/homing_hex.rs::a_designated_target_more_than_eight_hexes_from_the_hex_is_not_found
- Fingerprint: 6f7bbe78c059
- Status: confirmed by the owner, 2026-12-24 ("Those all work too")

### K5 - The player assigns each homing round to a TAG-designated target
- The owner (2026-12-06): "the question format is an appropriate way to give players agency": one question per round, every designated
  target listed (hexes too); a single target is assigned without asking.
- Test: rust engine/core/tests/homing_hex.rs::with_several_designated_targets_the_pick_chooses_which_one_the_round_goes_to
- Test: rust engine/core/tests/homing_hex.rs::a_single_designated_target_is_assigned_without_a_question
- Test: web tests/check_web_hexfire.py::K5
- Fingerprint: bdbac7219638
- Status: confirmed by the owner, 2026-12-24 ("Those all work too")

### K6 - Homing may go to a hex nobody sees (option HOMING_BLIND_FIRE, on by default)
- The owner (2026-12-06, item 7): homing rounds may be fired at a hex the firer cannot see, with no spotter; a standard round still needs one.
- Test: rust engine/core/tests/homing_hex.rs::homing_may_go_to_a_hex_nobody_sees_and_a_standard_round_may_not
- Fingerprint: 10033516d708
- Status: built

### K7 - Firing at a hex is part of the fire phase, not a separate question
- The owner (2026-12-03, P20): "Firing at a hex is not a unique and separate action. It happens during the firing phase."
- Test: rust engine/core/tests/hex_attack.rs::a_shot_at_the_ground_spends_heat_and_does_nothing
- Test: web tests/check_web_hexfire.py::K7
- Fingerprint: 1a7c1db2b935
- Status: built

### K8 - Spotting is an action of the fire phase, offered only when a friend can use it
- The owner (2026-12-03): "We're nixing that method. Way too cumbersome." Spotting is a special action; "No chooser. When a spot button is
  pressed the target you have selected now becomes spotted. Push it again to unspot."
- Test: rust engine/core/tests/hex_attack.rs::the_spotting_action_needs_a_friend_who_can_use_it
- Fingerprint: 77cb8f356c24
- Status: built

### K9 - Every C3 master, plain or Boosted, works as a TAG
- The owner (2026-12-09): "C3 masters of any variety include the same functionality of a TAG allowing them to spot or TAG targets.  There are only 2 types of C3 master,  C3 Master and Boosted C3 Master." Add the tag functionality.
- Test: rust engine/core/tests/c3_master_tag.rs::every_c3_master_works_as_a_tag_and_nothing_else_does
- Fingerprint: ca5fa8dd8f9b
- Status: built
- Re-stamped (pending -> ca5fa8dd8f9b): the owner, 2026-12-09: C3 masters of any variety include the same functionality of a TAG allowing them to spot or TAG targets

### K10 - Report a problem is on the front page, in the Viewer and in the game's Menu
- The owner (2026-12-11): "Report a problem button disappeared when we changed the front page look. It needs to come back. Preferably with as
  much automation of data collection as we can manage to put into the github issue report." Lost once already: the 2026-12-02 front page
  moved it from the status bar into the Menu, and no check pinned it.
- Promise: a Report a problem button on the front page's info line and in the Viewer's bar, and Menu > Game > Report a problem on the play
  page; each opens a new GitHub issue (Logajam/battletech-combat-lab) with the build, browser, screen, game mode, recent errors and the
  battle's seed filled in, short enough for GitHub's address limit, and nothing personal (no names, account keys or join codes).
- Test: web tests/check_web_ui.py::K10
- Fingerprint: e0e91cb2730c
- Status: built; on the PLAY TEST LIST

### K11 - A person may twist the torso or flip the arms just before firing TAG
- The owner (2026-12-12): "P34 is just a build. We should also add a "twist arrow" for flipping arms." Core p.53 lets a TAG designator twist or
  flip just before it fires the TAG, and that twist or flip then stands for the rest of the turn.
- Promise: a person's TAG step offers the twists and the arm flip their unit may make (twist arrows plus the arm-flip arrow), with each
  stance's targets and empty hexes; the chosen twist or flip is logged, stands for the fire phase (no other twist or flip that turn), and a
  unit with flipped arms shows FLIP by it on the map. Bots do not twist before TAG, so their battles stay as they were.
- Changed (the owner, 2026-12-12, CR-TWIST): the arm-flip arrow is now a straight arrow pointing to the unit's rear, not the curved one ("some
  sort of weird arrow indicating turningness ... should be removed"; he asked for "the arrow pointed to the rear" and the FLIP flag when it is
  pushed). The promise is the same; its tests did not change.
- Test: rust engine/core/tests/keepers.rs::keeper_k11_a_person_twists_before_tag
- Test: web tests/check_web_hexfire.py::K11
- Fingerprint: 3ab320b61376
- Status: built; on the PLAY TEST LIST
- Re-stamped (6cfcee744832 -> 3ab320b61376): the owner, 2026-12-17: "Also update the keeper to unblock that."

### K12 - Duke stays MakaMek's bot: no physical attacks, aggressiveness 0.5 by default
- The owner (2026-12-19): "Creator names it Duke. Give it configuration toggles like princess. Default .5 works." and "Lets keep it code
  compliant with the original as much as possible. So no physical attacks."
- Promise: a team driven by Duke plays a whole battle with Duke's own movement notes, fires, and never makes a physical attack; its
  settings default to MakaMek's values (aggressiveness 0.5, heat limit 5, ammo thrift 3, rear-arc caution and flank bonus on).
- Test: rust engine/core/tests/duke.rs::a_duke_team_plays_a_whole_battle_with_its_own_notes_and_no_physical_attack
- Test: rust engine/core/tests/duke.rs::settings_default_to_makameks_values
- Fingerprint: 24437e860c76
- Status: built

### K13 - The artillery blast's animation and sound are locked
- The owner (2026-12-21): "The artillery animation effect and sound is good. Lock it in."
- Promise: the three explosion sounds (big, ripple, mine), the blast's drawing and its timings are exactly as approved; the camera's focus on the targeted hex
  (2026-12-21) is outside the lock.
- Test: web tests/check_web_watch.py::K13
- Fingerprint: ba95e2196b4e
- Status: built; approved by the owner

### K14 - The Arrow IV on the map: range lines, the camera on the targeted hex, the target marker
- The owner (2026-12-21): "artillery needs its 6 hex minimum range and its 17 hex near range marked on the map when selected"; the camera should
  "focus on the hex that was targeted rather than the explosion itself"; of the target icon, "I'd leave it up until the attack lands".
- Confirmed working by the owner, 2026-12-24: "They also work."
- Promise: a selected Arrow IV shows its minimum and near range lines; when a shell lands the playback camera looks at the hex it was aimed
  at; a player's own target marker stays on the map until that shell's explosion plays. (The explosion's look and sound are keeper K13.)
- Test: web tests/check_web_hexfire.py::K14
- Test: web tests/check_web_watch.py::K14
- Test: rust engine/core/tests/owner_reports_1220.rs::a_scattered_blast_names_the_hex_it_was_aimed_at
- Fingerprint: adcc734b4b92
- Status: confirmed

### K15 - The weapons grid names the ammunition bin that will be drawn from
- The owner (2026-12-21): bins Standard / Homing / Standard / Homing, Standard chosen, the first Standard bin empty: the grid named the wrong bin.
- Confirmed working by the owner, 2026-12-24: "Those all work too".
- Promise: the bin shown as in use is one of the round chosen (the next live Standard bin), the same one the shot is drawn from.
- Test: rust engine/core/tests/owner_reports_1220.rs::the_bin_in_use_is_of_the_round_chosen
- Fingerprint: b4b34382bad1
- Status: confirmed

### K16 - A crashed game is never lost
- The owner (2026-12-24): a crashed game must be able to be saved and sent in as a bug report, with the report recommended by itself.
- Promise: an engine crash is kept in the saved game and the report card opens with the game file; a crashed battle's Replay plays that battle.
- Test: web tests/check_web_play.py::K16
- Fingerprint: 173261b2fdc4
- Status: built

### K17 - A finished game can be saved and gone back into
- The owner (2026-12-24): "even a finished game should be saveable. if only to be able to open it again so you can meddle."
- Promise: a finished game saves to a file, and opening it gives the game over again with its questions there to go back to.
- Test: web tests/check_web_play.py::K17
- Fingerprint: 6688682201b8
- Status: built

### K18 - Vehicles move without sound
- The owner (2026-12-24): "movement sound needs to be turned off for vehicles.  Vehicles do not stomp."
- Promise: a vehicle's move (and a QuadVee's in vehicle form) plays no step, facing tick or jump sound; a 'Mech's move still does.
- Test: web tests/check_web_watch.py::K18
- Fingerprint: 13eadcd7ad0d
- Status: built

### K19 - Building classes look different, and a falling building is seen falling
- The owner (2026-12-24): "show off the different tiers of buildings" and "how do we animate a building collapse?"; of what was built, "Looks good enough."
- Promise: the six Core building classes are each drawn their own way on the 3D board; a building that comes down is seen sinking into its hex with dust.
- Test: web tests/check_web_tabletop.py::K19
- Fingerprint: 0f7193a76186
- Status: approved by the owner

### K20 - A Rotary autocannon is "RAC 5"
- The owner (2026-12-24): 'I would just call it a "RAC 5" regardless of available space for words. Rotary AC5 would also be accepted'.
- Promise: the pages' short name is RAC 2 / RAC 5 at every width, never "Rot AC".
- Test: web tests/check_web_play.py::K20
- Fingerprint: 8313a23f5815
- Status: built

### K21 - The turn limit ends in a barrage, which counts for nothing
- The owner (2026-12-25): "When watching or playing a game that exceeds the turn limit, trigger a board wipe event in the last end phase." "Blasts are played in a random order. The players get to watch everything get destroyed." "no more then 7 seconds". "This only applies to live games, and the damage and destruction is never counted for stats in the results tab."
- The owner (2026-12-25, later): "go from team 1's starting side to team 2's starting side using curtain fire. Just a wave of explosions that go across the map with buildings falling behind them." (replaces the random order: T4)
- Promise: a played or watched game ending on the turn limit is destroyed on screen in under 7 seconds; its result and records are what they were before the barrage.
- Test: web tests/check_web_play.py::K21
- Fingerprint: 771161fc9aee
- Status: built

### K22 - A road is drawn only where it connects
- The owner (2026-12-25): "The hexes are drawing every exit to pavement for a road. Lets only draw roads if the road connects to another matching exit on a road."
- Promise: a road on the flat map or the 3D board reaches a side only if the neighbour's road leaves by the matching side (at the map's edge, by a listed exit). Pavement alone never draws one.
- Test: web tests/check_web_play.py::K22
- Fingerprint: d3e0bdcb5ae7
- Status: built

### K23 - The barrage's ruins stay
- The owner (2026-12-25): "Buildings should stay dead in the battle over phase."
- Promise: after the barrage no building stands again on any later redraw of the finished battle.
- Test: web tests/check_web_play.py::K23
- Fingerprint: f877034b4954
- Status: built

### K24 - Online players are not turned away for different unit lists; the host's options are borrowed
- The owner (2026-12-28): "If one side picks a unit the other does not have on file, it needs to get a temporary copy of that unit which is not added
  to their unit list." / "The host picks the Options, the joiner temporarily uses those options when they connect."
- Promise: two pages with different unit lists and options connect; the joiner gets the host's units without them entering their unit list, plays the
  host's options, both play the same battle, and after leaving the joiner has their own options and team back.
- Test: web tests/check_web_online.py::K24
- Fingerprint: 39328b230845
- Status: built

## Tombstones

### T4 - A barrage whose blasts fall in random order
- Replaced 2026-12-25 (the owner): "random artillery board wipe doesn't work." Curtain fire from team 1's side to team 2's (K21).

### T1 - The Mech / Hex toggle button in the TAG step
- Replaced 2026-12-07 (the owner): the TAG step follows the fire phase's tap cycle (first tap the unit, the next tap its hex), and empty hexes
  are tapped directly.
- Never again: `data-act="tagaim"` in engine/lab/web
- Never again: `case "tagaim"` in engine/lab/web

### T2 - The separate "fire at a hex?" question
- Replaced 2026-12-03 (the owner, P20): a hex is an ordinary target of the fire phase (`hex_attack.rs`).
- Never again: file engine/core/src/hex_fire.rs
- Never again: `HANDLERS.hex_fire` in engine/lab/web
- Never again: `"kind": "hex_fire"` in engine/core/src

### T3 - The spotting question and its chooser
- Replaced 2026-12-03 (the owner): "We're nixing that method. Way too cumbersome." and "No chooser." Spots are set by the Spot toggle while a
  unit is asked its target.
- Never again: `HANDLERS.spot =` in engine/lab/web
- Never again: `data-act="spot-hex"` in engine/lab/web
- Never again: `json!({"kind": "spot"` in engine/core/src

## Retired keepers

(none yet: a keeper moves here only with the owner's word, quoted)
