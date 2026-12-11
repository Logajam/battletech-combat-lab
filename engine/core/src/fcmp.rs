//! Comparing two scores (code review S6). `a.partial_cmp(&b).unwrap()` stopped the battle if a score was ever NaN (a 0/0 in a
//! bot score). `fcmp` gives exactly the same order for ordinary numbers, -0.0 and +0.0 included (they stay equal, unlike
//! `total_cmp`), so results do not change. A NaN sorts after every number, as princess_deploy already does, and the first
//! one is reported once on stderr so its cause can be found.
use std::cmp::Ordering;
use std::sync::atomic::{AtomicBool, Ordering as Atomic};

static REPORTED: AtomicBool = AtomicBool::new(false);

pub fn fcmp(a: f64, b: f64) -> Ordering {
    match a.partial_cmp(&b) {
        Some(o) => o,
        None => {
            if !REPORTED.swap(true, Atomic::Relaxed) {
                eprintln!("btsim: a bot score was not a number (NaN); it was sorted last. Please report the seed.");
            }
            match (a.is_nan(), b.is_nan()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                _ => Ordering::Less,
            }
        }
    }
}
