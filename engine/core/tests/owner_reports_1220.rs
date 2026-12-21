//! Three rules reports of 2026-12-20 (the owner's play of a Thunder game):
//!  1. a picked ammunition bin that runs empty hands its pick to the next bin of the same kind of round, else the first bin of the next kind;
//!  2. a spotter that holds fire takes no Spotter Attacking +1 (Core p.70), so the friends firing through it do not pay it;
//!  3. a unit spotted the ordinary way does not make its hex a spotted hex for an Arrow IV (p.182); a unit hit by TAG does.
//! Input: the Arrow IV scenario of engine/reference/scenarios.zip (cov_arrow_tag).
use btsim_core::battle::Battle;
use btsim_core::dice::PcgDice;
use btsim_core::scenario::Scenario;
use btsim_core::spotting::{HexSpot, Spot};
use std::path::PathBuf;

fn arrow_battle(seed: u64) -> (Battle, usize, usize, usize) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(2000);
    let dir = std::env::temp_dir().join(format!("owner_reports_{}_{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "cov_arrow_tag/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let mut b = Scenario::load(&dir.join("cov_arrow_tag")).battle(Box::new(PcgDice::new(seed)));
    for u in 0..b.units.len() {
        for w in btsim_core::damage_resolution::get_weapons(&b.units[u]) {
            if btsim_core::weapon_profiles::is_arrow(&mut b, u, w) {
                let target = (0..b.units.len()).find(|t| *t != u && b.units[*t].team != b.units[u].team).unwrap();
                return (b, u, w, target);
            }
        }
    }
    panic!("no Arrow IV in the scenario");
}

#[test]
fn an_emptied_pick_passes_to_the_next_bin() {
    let (mut b, a, w, _t) = arrow_battle(31);
    let name = b.units[a].side_name.clone().unwrap_or_default();
    let bins = btsim_core::ammo::bins_for(&b.units[a], w);
    assert!(bins.len() >= 2, "the scenario's launcher has several bins: {bins:?}");
    let first = bins[0];
    // pick the first bin and leave it one shot
    b.units[a].items[first].shots_left = Some(1);
    b.player.unit_mut(&name).bin.insert(w, first);
    let mun = b.units[a].items[first].munition.clone();
    let (_note, _round) = btsim_core::ammo::take(&mut b, a, w, mun.as_deref(), None);
    assert_eq!(b.units[a].items[first].shots_left, Some(0), "the pick was spent");
    let key = |b: &Battle, i: usize| (b.units[a].items[i].munition.clone(), b.units[a].items[i].kind.clone());
    let live = btsim_core::ammo::bins_for(&b.units[a], w);
    let expect = live.iter().copied().find(|&i| key(&b, i) == key(&b, first)).or_else(|| live.first().copied());
    assert_eq!(b.player.unit(&name).and_then(|c| c.bin.get(&w)).copied(), expect, "the pick follows: the same kind of round first, else the first bin of the next kind");
    assert_ne!(expect, Some(first));
}

#[test]
fn a_spotter_that_holds_fire_takes_no_attacking_modifier() {
    let (mut b, a, _w, t) = arrow_battle(32);
    let spotter = (0..b.units.len()).find(|u| *u != a && *u != t && b.units[*u].team == b.units[a].team).unwrap_or(a);
    b.spots.push(Spot { spotter, target: t, fires: true, tag: false });
    b.hex_spots.push(HexSpot { spotter, hex: "0101".into(), fires: true, tag: false });
    assert_eq!(btsim_core::spotting::own_attack_modifier(&b, spotter), 1, "a spotter that is to fire pays the +1");
    btsim_core::attack_resolution::spotter_holds_fire(&mut b, spotter);
    assert!(b.spots.iter().all(|s| !s.fires) && b.hex_spots.iter().all(|s| !s.fires));
    assert_eq!(btsim_core::spotting::own_attack_modifier(&b, spotter), 0);
}

#[test]
fn a_spotted_unit_is_not_a_spotted_hex_but_a_tagged_one_is() {
    let (mut b, a, _w, t) = arrow_battle(33);
    let spotter = (0..b.units.len()).find(|u| *u != a && *u != t && b.units[*u].team == b.units[a].team).unwrap_or(a);
    // the spotter stands next to the target, so it sees the hex
    let hex = b.units[t].hex.clone().expect("the target is deployed");
    let c = btsim_core::hex_geometry::parse_hex_label(&hex).unwrap();
    let near = btsim_core::hex_geometry::FACING_DELTAS.iter().filter_map(|(dx, dy)| btsim_core::hex_geometry::hex_label(c.0 + dx, c.1 + dy).ok()).find(|l| b.board.hexes.contains_key(l)).unwrap();
    b.units[spotter].hex = Some(near);
    b.spots.clear();
    b.hex_spots.clear();
    b.spots.push(Spot { spotter, target: t, fires: false, tag: false });
    assert!(btsim_core::spotting::best_hex_spotter(&mut b, a, &hex).is_none(), "an ordinarily spotted unit does not make its hex spotted");
    b.spots.clear();
    b.spots.push(Spot { spotter, target: t, fires: false, tag: true });
    assert!(btsim_core::spotting::best_hex_spotter(&mut b, a, &hex).is_some(), "a unit hit by TAG does");
    b.spots.clear();
    b.hex_spots.push(HexSpot { spotter, hex: hex.clone(), fires: false, tag: false });
    assert!(btsim_core::spotting::best_hex_spotter(&mut b, a, &hex).is_some(), "and so does the hex spotted itself");
}

// The owner, 2026-12-21: a launcher with Standard / Homing / Standard / Homing bins, Standard chosen: when the first Standard bin runs dry the shot comes
// from the NEXT Standard bin and the grid names that one (it named the first live bin of any round, a Homing one). `ammo::bin_to_draw` is the choice `take` makes.
#[test]
fn the_bin_in_use_is_of_the_round_chosen() {
    let (mut b, a, w, _t) = arrow_battle(33);
    // two more bins like its first, one Homing: Standard, Homing, Standard, Homing in all
    let mut bins = btsim_core::ammo::bins_for(&b.units[a], w);
    assert!(bins.len() >= 2, "the scenario's launcher has bins: {bins:?}");
    for k in 0..2 {
        let copy = b.units[a].items[bins[k]].clone();
        let id = b.units[a].items.len();
        b.units[a].items.push(copy);
        let loc = b.units[a].crits.iter().find(|(_, sl)| sl.iter().any(|s| matches!(s, btsim_core::equipment::Slot::Item(x) if *x == bins[k]))).map(|(l, _)| l.clone()).unwrap();
        b.units[a].crits.get_mut(&loc).unwrap().push(btsim_core::equipment::Slot::Item(id));
    }
    bins = btsim_core::ammo::bins_for(&b.units[a], w);
    assert_eq!(bins.len(), 4, "{bins:?}");
    for (k, i) in bins.iter().enumerate() {
        b.units[a].items[*i].munition = Some(if k % 2 == 0 { "standard" } else { "homing" }.to_string());
        b.units[a].items[*i].shots_left = Some(1);
    }
    let std_bins: Vec<usize> = bins.iter().copied().enumerate().filter(|(k, _)| k % 2 == 0).map(|(_, i)| i).collect();
    let first = btsim_core::ammo::bin_to_draw(&b, a, w, Some("standard"), None).unwrap();
    assert!(std_bins.contains(&first));
    let (_n, round) = btsim_core::ammo::take(&mut b, a, w, Some("standard"), None);
    assert_eq!(round, "standard");
    assert_eq!(b.units[a].items[first].shots_left, Some(0), "take drew from the bin the helper named");
    let next = btsim_core::ammo::bin_to_draw(&b, a, w, Some("standard"), None).unwrap();
    assert!(std_bins.contains(&next) && next != first, "the next Standard bin, not a Homing one: {next} of {bins:?}");
}

// The owner, 2026-12-21: a critical hit on a torso rolls the block (1D6, upper 1-3 / lower 4-6) and then the slot (1D6), as the tabletop does, and the report shows both dice.
#[test]
fn a_torso_critical_is_rolled_as_block_then_slot_and_reported() {
    let (mut b, a, _w, _t) = arrow_battle(35);
    b.log.quiet = 0;
    let loc = "Center Torso";
    btsim_core::damage_resolution::resolve_critical(&mut b, a, loc, false, 1, 1);
    let line = b.log.lines.iter().find(|l| l.contains("slot roll") || l.contains("Criticals")).cloned().unwrap_or_default();
    let all = b.log.lines.join("\n");
    assert!(all.contains("1D6 ") && all.contains("slot roll"), "the report shows the dice: {all}");
    assert!(!all.contains("1D12") && !all.contains("one die over"), "{line}");
}

// The owner, 2026-12-21: the camera looks at the TARGETED hex, so a scattered shell's BLAST event names the hex it was aimed at ("a"); an unscattered one carries none.
#[test]
fn a_scattered_blast_names_the_hex_it_was_aimed_at() {
    let (mut b, a, _w, _t) = arrow_battle(36);
    b.events_on();
    b.log.quiet = 0;
    let from = btsim_core::hex_geometry::parse_hex_label(b.units[a].hex.as_deref().unwrap()).unwrap();
    let mut hexes = b.board.hexes.keys().filter_map(|l| btsim_core::hex_geometry::parse_hex_label(l).ok());
    let (aimed, landed) = (hexes.next().unwrap(), hexes.next().unwrap());
    b.blast_aim(aimed);
    btsim_core::artillery::area_strike(&mut b, from, landed, 5, 0, None);
    btsim_core::artillery::area_strike(&mut b, from, landed, 5, 0, None);
    let evs: Vec<_> = b.log.ev.list.iter().filter(|e| e.kind == "BLAST").map(|e| btsim_core::events::event_json(&b, e)).collect();
    assert_eq!(evs.len(), 2);
    assert_eq!(evs[0]["a"].as_str(), btsim_core::hex_geometry::hex_label(aimed.0, aimed.1).ok().as_deref(), "{:?}", evs[0]);
    assert!(evs[1].get("a").is_none(), "the aim is used once: {:?}", evs[1]);
}

// The owner, 2026-12-21: bots follow the same rule as people: a unit spotted by a PERSON's unit does not make its hex spotted for an Arrow IV, one spotted by a bot's does.
#[test]
fn a_bots_unit_spot_is_a_hex_spot_and_a_persons_is_not() {
    let (mut b, a, _w, t) = arrow_battle(37);
    let team = b.units[a].team.clone();
    let spotter = (0..b.units.len()).find(|u| *u != a && b.units[*u].team == team);
    let Some(sp) = spotter else { return };
    b.spots.push(Spot { spotter: sp, target: t, fires: false, tag: false });
    let name = b.units[sp].side_name.clone().unwrap_or_default();
    b.player.unit_mut(&name); // the spotter is a person's unit
    assert!(b.player.is_player(&name));
    assert!(!btsim_core::attack_resolution::hex_spotted_for_artillery(&mut b, a, t), "a unit a person spots is not a spotted hex");
    b.player.units.remove(&name);
    let sees = btsim_core::spotting::can_spot(&mut b, sp) && btsim_core::spotting::sight(&b, sp, t).is_some_and(|x| x.0);
    assert_eq!(btsim_core::attack_resolution::hex_spotted_for_artillery(&mut b, a, t), sees, "a bot's unit spot is a spot of its hex (when it sees it)");
}
