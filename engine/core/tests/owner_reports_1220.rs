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
