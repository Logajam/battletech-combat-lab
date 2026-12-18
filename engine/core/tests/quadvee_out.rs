//! QuadVees are left out for now (the owner, 2026-12-18: "Lets leave quadvee's out for the moment"). They loaded as `quadvee` and played as
//! plain quads with no way to change mode, so the loader refuses the file the way it refuses a LAM; the unit lists are built from the
//! units that load (`ok`), so none shows in a picker. A plain quad still loads.
use std::path::PathBuf;

use btsim_core::equipment::EquipmentDb;
use btsim_core::mtf_parser::parse_mtf;

fn text_of(unit: &str) -> String {
    let zip = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/meks.zip");
    let out = std::process::Command::new("unzip").args(["-p", zip.to_str().unwrap(), unit]).output().unwrap();
    assert!(out.status.success(), "{unit} is not in the pack");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn a_quadvee_file_is_refused_with_its_reason() {
    for unit in ["meks/QuadVees/Arion.mtf", "meks/QuadVees/Boreas A.mtf"] {
        let mut log = String::new();
        let err = parse_mtf(EquipmentDb::shared(), &text_of(unit), &mut log).err().unwrap_or_else(|| panic!("{unit} loaded"));
        assert!(err.contains("QuadVee"), "{unit}: the refusal names QuadVees: {err}");
    }
}

#[test]
fn a_plain_quad_still_loads() {
    let mut log = String::new();
    let m = parse_mtf(EquipmentDb::shared(), &text_of("meks/3039u/Scorpion SCP-1N.mtf"), &mut log).unwrap();
    assert_eq!(m.mech_type, "quad");
}
