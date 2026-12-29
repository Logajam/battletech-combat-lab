//! A unit or a map is named by a plain name inside the data folder (`scenario::plain_name`), and a map that was sent is read whole before it is used
//! (`board_parser::check_sent_map`). The page's side of both: tests/check_online_safe.mjs.
use btsim_core::board_parser::check_sent_map;
use btsim_core::scenario::{plain_name, Scenario, SetupPaths};
use serde_json::json;
use std::path::Path;

fn root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

#[test]
fn a_name_is_never_a_path() {
    for good in ["Atlas AS7-K.mtf", "meks/3039u/Archer ARC-2K.mtf", "maps/A B/16x17 X.board", "Kontio (2).mtf", "a..b.mtf", "console.mtf", "comet.mtf"] {
        assert!(plain_name(good), "{}", good);
    }
    for bad in ["", "/etc/hostname", "../x.mtf", "a/../x.mtf", "a/..", "./x.mtf", "a//b.mtf", "C:\\x.mtf", "C:x.mtf", "\\\\host\\share\\x.mtf", "//host/x.mtf", "NUL", "nul.mtf", "a/COM1.board", "LPT9.x", "x.mtf.", "x.mtf ", "x\0y",
        "x.mtf:stream", "a\\b.mtf"] {
        assert!(!plain_name(bad), "{:?}", bad);
    }
}

/// The engine's own reading is fenced too, whatever setting a name came in by; btsim (not fenced) still takes full paths.
#[test]
fn a_fenced_setup_reads_nothing_outside() {
    let outside = std::env::temp_dir().join(format!("names_inside_{}.board", std::process::id()));
    std::fs::copy(root().join("data/16x17_Grassland_1.board"), &outside).unwrap();
    let forces = json!([{"team": "A", "mtf": "Atlas AS7-K.mtf"}, {"team": "B", "mtf": "Atlas AS7-K.mtf"}]);
    let settings = json!({"FORCES": forces, "DEPLOYMENT": "home_edge", "DEFAULT_BOARD_PATH": outside.to_string_lossy()});
    let mut paths = SetupPaths::at(root());
    assert!(Scenario::from_settings(&settings, &paths).is_ok());
    paths.fenced = true;
    assert!(Scenario::from_settings(&settings, &paths).err().unwrap().contains("bad name"));
    // a text a setup brought with it is read from memory by the name it is held under
    let text = std::fs::read_to_string(&outside).unwrap();
    std::fs::remove_file(&outside).unwrap();
    paths.held.lock().unwrap().insert("_modified/1.board".into(), text);
    assert!(Scenario::from_settings(&json!({"FORCES": forces, "DEPLOYMENT": "home_edge", "DEFAULT_BOARD_PATH": "_modified/1.board"}), &paths).is_ok());
}

#[test]
fn a_map_that_was_sent_is_read_whole() {
    let map = std::fs::read_to_string(root().join("data/16x17_Grassland_1.board")).unwrap();
    assert_eq!(check_sent_map(&map), Ok(()));
    for (what, text) in [
        ("empty", String::new()),
        ("not a map", "hello".into()),
        ("huge", map.replace("size 16 17", "size 99999999 99999999")),
        ("no hexes", "size 0 0\nend\n".into()),
        ("a hex left out", map.replacen("hex 0101", "# hex 0101", 1)),
        ("a hex too many", map.replace("size 16 17", "size 16 16")),
        ("2 MB", format!("{}{}", map, "#".repeat(2_000_000))),
    ] {
        assert!(check_sent_map(&text).is_err(), "{}", what);
    }
}
