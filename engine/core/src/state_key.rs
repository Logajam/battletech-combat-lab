//! NUMBERS FOR WORDS. The tables that remember what has been scored were looked up by text: the hex "0512", the facing "NE", the mode "Walk",
//! the side "front". A number is quicker to look up and compare (the owner, 2026-12-22: "1 2 3 and 4", of the standard speed tricks). Only the
//! keys of tables change; the battle's own state keeps its words.

/// A short number (14 bits) for one of the engine's fixed words: its length, first and last letters. That tells apart every word of one kind
/// (facings, modes, sides, water states: the test below), which is all a key needs; it is not for free text.
#[inline]
pub fn word(s: &str) -> u64 {
    let b = s.as_bytes();
    match (b.first(), b.last()) {
        (Some(f), Some(l)) => (b.len() as u64 & 15) << 10 | (*f as u64 & 31) << 5 | (*l as u64 & 31),
        _ => 0,
    }
}

/// A hex's name, at most eight characters (`hex_geometry::label_of`), packed byte by byte.
#[inline]
pub fn pack_label(label: &str) -> u64 {
    assert!(label.len() <= 8, "hex label {:?} is longer than eight digits", label);
    label.bytes().fold(0u64, |acc, c| (acc << 8) | c as u64)
}

/// A state a unit could end its move in, as two numbers: the hex; the facing, mode, hexes moved forward and MP spent (18 bits each for the last two).
pub type StateNo = (u64, u64);

#[inline]
fn how(facing: &str, mode: &str, fc: i64, mp_spent: i64) -> u64 {
    word(facing) << 50 | word(mode) << 36 | bits(fc, 18) << 18 | bits(mp_spent, 18)
}

/// The low `n` bits of `v`: values within +-2^(n-1) stay distinct.
#[inline]
pub fn bits(v: i64, n: u32) -> u64 {
    debug_assert!((-(1i64 << (n - 1))..1i64 << (n - 1)).contains(&v), "{} does not fit {} bits", v, n);
    v as u64 & ((1 << n) - 1)
}

#[inline]
pub fn state_no(hex: &str, facing: &str, mode: &str, fc: i64, mp_spent: i64) -> StateNo {
    (pack_label(hex), how(facing, mode, fc, mp_spent))
}

/// The same for a reachable state given by coordinates (`move_options::StateKey`).
#[inline]
pub fn state_no_xy(s: &crate::move_options::StateKey) -> StateNo {
    ((s.0 as u32 as u64) << 32 | s.1 as u32 as u64, (s.2 as u64) << 50 | word(s.4) << 36 | bits(s.3, 18) << 18 | bits(s.5, 18))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_word_has_its_own_number() {
        use crate::water::{GROUND, PARTIAL, SUBMERGED, WADING};
        for kind in [&["N", "NE", "SE", "S", "SW", "NW"][..], &["Stand Still", "Walk", "Run", "Jump"], &["front", "left", "right", "rear"], &[GROUND, PARTIAL, SUBMERGED, WADING]] {
            let numbers: std::collections::HashSet<u64> = kind.iter().map(|w| word(w)).collect();
            assert_eq!(numbers.len(), kind.len(), "two of {:?} share a number", kind);
            assert!(numbers.iter().all(|n| *n < 1 << 14));
        }
    }

    #[test]
    fn different_states_have_different_numbers() {
        let mut seen = std::collections::HashSet::new();
        for hex in ["0101", "0110", "1001", "10001"] {
            for f in 0..6 {
                for mode in ["Stand Still", "Walk", "Run", "Jump"] {
                    for fc in [0, 1, 20] {
                        for mp in [0, 1, 20] {
                            assert!(seen.insert(state_no(hex, crate::hex_geometry::facing_to_compass(f).unwrap(), mode, fc, mp)));
                        }
                    }
                }
            }
        }
        let n = |x, y, f| state_no_xy(&(x, y, f, 1, "Run", 1));
        assert!(n(-1, 0, 0) != n(0, -1, 0) && n(1, 2, 3) != n(2, 1, 3) && n(1, 2, 3) != n(1, 2, 4));
    }
}
