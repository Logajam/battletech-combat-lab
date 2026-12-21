//! Hex labels past 99 columns or rows (stress test CR-STRESS-1, 2026-12-21; the owner: "I want my 16x16 board").
//! A label is "CCRR" while column and row are both under 100, else both padded to the wider width ("CCCRRR").
use btsim_core::board_parser::{parse_board_file, stitch_boards};
use btsim_core::hex_geometry::{hex_label, label_of, parse_hex_label, split_label};

#[test]
fn labels_round_trip_at_every_width() {
    assert_eq!(label_of(5, 7), "0507"); // the old four-digit labels are unchanged
    assert_eq!(label_of(99, 99), "9999");
    assert_eq!(label_of(100, 5), "100005");
    assert_eq!(label_of(48, 510), "048510");
    assert_eq!(label_of(256, 272), "256272");
    assert_eq!(label_of(1000, 3), "10000003");
    for (c, r) in [(1, 1), (99, 99), (100, 1), (1, 100), (150, 272), (999, 999), (1000, 1000)] {
        let l = label_of(c, r);
        assert_eq!(split_label(&l), Some((c, r)), "{}", l);
        let (x, y) = parse_hex_label(&l).unwrap();
        assert_eq!(hex_label(x, y).unwrap(), l);
    }
    assert_eq!(split_label("123"), None);
    assert_eq!(split_label("12a4"), None);
}

#[test]
fn stitched_board_past_99_has_every_hex_under_its_own_label() {
    let sheet = std::fs::read_to_string("../../data/16x17_Grassland_1.board").unwrap();
    let files: Vec<(String, String)> = (0..16 * 16).map(|_| ("sheet".to_string(), sheet.clone())).collect();
    let b = stitch_boards(&files, 16, 16, &mut String::new()).unwrap();
    assert_eq!((b.width, b.height), (256, 272));
    assert_eq!(b.hexes.len(), 256 * 272);
    assert!(b.hexes.contains_key("256272") && b.hexes.contains_key("0101") && b.hexes.contains_key("100005"));
    // every key is a label the engine would write for its own coordinates
    for k in b.hexes.keys() {
        let (c, r) = split_label(k).unwrap();
        assert_eq!(&label_of(c, r), k);
    }
    let one = parse_board_file("sheet", &sheet, &mut String::new()).unwrap();
    assert_eq!(one.hexes.len(), 16 * 17);
}
