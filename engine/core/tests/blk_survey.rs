//! A survey of MegaMek's own vehicle files, run by hand (they are not in this repo):
//!     BLK_DIR=/path/to/mm-data/data/mekfiles cargo test --profile checks --test blk_survey -- --ignored --nocapture
//! It prints how many tracked files load and every one that does not, with the reason.
use std::path::Path;

fn walk(dir: &Path, f: &mut dyn FnMut(&Path)) {
    let mut names: Vec<_> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
    names.sort();
    for p in names {
        if p.is_dir() {
            walk(&p, f);
        } else if p.extension().is_some_and(|e| e == "blk") {
            f(&p);
        }
    }
}

#[test]
#[ignore]
fn survey() {
    let dir = std::env::var("BLK_DIR").expect("BLK_DIR");
    let motive = std::env::var("BLK_MOTIVE").unwrap_or("Tracked".into());
    let db = btsim_core::equipment::EquipmentDb::shared();
    let (mut good, mut bad, mut special) = (0, Vec::new(), std::collections::BTreeMap::<String, usize>::new());
    walk(Path::new(&dir), &mut |p| {
        let t = String::from_utf8_lossy(&std::fs::read(p).unwrap()).to_string();
        let mut lines = t.lines().map(|l| l.trim());
        if !lines.any(|l| l == "<motion_type>") || !lines.next().is_some_and(|l| l.eq_ignore_ascii_case(&motive)) || !t.contains("Tank\n") && !t.contains("Tank\r") {
            return;
        }
        let mut out = String::new();
        let name = p.file_stem().unwrap().to_string_lossy().to_string();
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| btsim_core::unit_kind::parse_unit(db, &t, &mut out))) {
            Ok(Ok(m)) => {
                good += 1;
                assert!(m.vehicle().is_some());
                for l in out.lines().filter(|l| l.starts_with("  - ") || l.starts_with("NOTE: no") || l.contains("unrecognized") || l.contains("not found")) {
                    *special.entry(l.to_string()).or_default() += 1;
                }
            }
            Ok(Err(e)) => bad.push((e, name)),
            Err(_) => bad.push(("PANIC".into(), name)),
        }
    });
    bad.sort();
    println!("{} load, {} do not", good, bad.len());
    for (e, n) in &bad {
        println!("{} | {}", e, n);
    }
    println!("--- notes");
    for (l, n) in &special {
        println!("{:4} {}", n, l);
    }
}
