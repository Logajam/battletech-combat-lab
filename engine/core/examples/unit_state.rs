//! What the engine makes of each unit file, for finding files that play the same (`tools/unit_twins.py`):
//!     cargo run --profile checks --example unit_state -- FOLDER > states.jsonl
//! One line of JSON a file: `[path, state, the engine's notes]`, or `[path, null, why it is refused]`.
use btsim_core::{equipment::EquipmentDb, unit_kind};
use std::path::Path;

fn walk(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).expect("a folder of unit files").flatten() {
        let p = e.path();
        if p.is_dir() { walk(&p, out) } else if p.extension().is_some_and(|x| x == "blk") { out.push(p) }
    }
}

fn main() {
    let folder = std::env::args().nth(1).expect("a folder of unit files");
    let db = EquipmentDb::shared();
    let mut files = Vec::new();
    walk(Path::new(&folder), &mut files);
    files.sort();
    std::panic::set_hook(Box::new(|_| {}));
    for p in files {
        let text = String::from_utf8_lossy(&std::fs::read(&p).unwrap()).to_string();
        let name = p.strip_prefix(&folder).unwrap().display().to_string();
        let read = std::panic::catch_unwind(|| {
            let mut notes = String::new();
            let mut m = unit_kind::parse_unit(db, &text, &mut notes)?;
            m.assign_addresses();
            Ok::<_, String>((m.to_json(&|u| u.to_string()), notes))
        });
        let line = match read {
            Ok(Ok((state, notes))) => serde_json::json!([name, state, notes]),
            Ok(Err(why)) => serde_json::json!([name, null, why]),
            Err(_) => serde_json::json!([name, null, "the engine could not read it"]),
        };
        println!("{}", line);
    }
}
