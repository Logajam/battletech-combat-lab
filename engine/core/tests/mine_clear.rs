//! Clearing minefields by a blast (Core p.156; the owner, 2026-12-12): each controller in the struck hex rolls 2D6 separately, any 5+ removes every
//! minefield there; only the struck hex is touched. Input: the Arrow IV unit of the `cov_arrow_tag` scenario (engine/reference/scenarios.zip).
use btsim_core::battle::Battle;
use btsim_core::dice::PcgDice;
use btsim_core::hex_munitions::Minefield;
use btsim_core::scenario::Scenario;
use std::path::PathBuf;

fn battle(seed: u64) -> Battle {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!("mine_clear_{}_{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "cov_arrow_tag/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    Scenario::load(&dir.join("cov_arrow_tag")).battle(Box::new(PcgDice::new(seed)))
}

#[test]
fn a_blast_clears_every_minefield_in_its_hex_only_when_a_controller_rolls_5_plus() {
    let (mut cleared, mut stayed) = (0, 0);
    for seed in 1..60u64 {
        let mut b = battle(seed);
        let mut keys: Vec<String> = b.board.hexes.keys().cloned().collect();
        keys.sort();
        let (here, there) = (keys[0].clone(), keys[1].clone());
        for (hex, owner) in [(&here, "Red"), (&here, "Blue"), (&there, "Red")] {
            b.minefields.push(Minefield { hex: hex.clone(), owner: owner.to_string(), clusters: 3, kind: "conventional".into(), armed: 0 });
        }
        btsim_core::hex_munitions::clear_by_blast(&mut b, &here);
        assert!(b.minefields.iter().any(|m| m.hex == there), "the neighbouring hex is never touched");
        let left = b.minefields.iter().filter(|m| m.hex == here).count();
        assert!(left == 0 || left == 2, "all of a hex's minefields go together, or none do: {}", left);
        if left == 0 { cleared += 1 } else { stayed += 1 }
    }
    assert!(cleared > 0 && stayed > 0, "two 2D6 rolls of 5+ mostly clear it, now and then both miss ({} cleared, {} stayed)", cleared, stayed);
}
