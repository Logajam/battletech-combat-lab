// Translated from pathfinder/hex_geometry.py (commit f574c5b..., session 22).
//! Doubled-coordinate hex grid, facing, and BT hex-label conversion. Nothing here knows about terrain.

use crate::pyfmt::{py_floordiv, py_mod, py_repr_str, py_strip};

/// Doubled-coordinate movement vector for each of the 6 facings (0 = N, clockwise).
pub const FACING_DELTAS: [(i64, i64); 6] = [(0, 2), (1, 1), (1, -1), (0, -2), (-1, -1), (-1, 1)];

/// Compass label of each facing.
pub const COMPASS_BY_FACING: [&str; 6] = ["N", "NE", "SE", "S", "SW", "NW"];

/// Internal x is 0-indexed; x odd <-> BT column is even.
pub const ODD_INTERNAL_X_IS_SHIFTED: bool = true;

/// (x, y, facing) - Python's `State`.
pub type State = (i64, i64, i64);

/// INSIDE A BUILDING IS A PLACE OF ITS OWN (buildings.rs; Core p.132: a building hex's roof and its inside count as two hexes for
/// stacking). The place under the roof of hex "0810" is written "0810i", and its coordinates are the hex's with this much added to x:
/// even (the column keeps its parity) and far past any board. Whatever asks about geometry (distance, direction, lines, the next hex)
/// takes the shift off first (`ground`); whatever asks WHERE A UNIT STANDS keeps it. Only a battle with CORE_BUILDINGS on has such places.
pub const INSIDE_X: i64 = 1 << 20;
/// What a label ends in when it names the inside of a building.
pub const INSIDE_MARK: char = 'i';

/// The hex a place is in: the same coordinates, or a building's inside with the shift taken off.
#[inline]
pub fn ground(h: (i64, i64)) -> (i64, i64) {
    if h.0 >= INSIDE_X { (h.0 - INSIDE_X, h.1) } else { h }
}

#[inline]
pub fn is_inside(h: (i64, i64)) -> bool {
    h.0 >= INSIDE_X
}

/// The place inside the building of hex `h`.
#[inline]
pub fn inside(h: (i64, i64)) -> (i64, i64) {
    let g = ground(h);
    (g.0 + INSIDE_X, g.1)
}

/// "0810i" -> "0810"; any other label as it is.
#[inline]
pub fn ground_label(label: &str) -> &str {
    label.strip_suffix(INSIDE_MARK).unwrap_or(label)
}

#[inline]
pub fn is_inside_label(label: &str) -> bool {
    label.ends_with(INSIDE_MARK)
}

pub fn inside_label(label: &str) -> String {
    format!("{}{}", ground_label(label), INSIDE_MARK)
}

pub fn row_parity_offset(x: i64) -> i64 {
    let is_shifted = if ODD_INTERNAL_X_IS_SHIFTED { py_mod(x, 2) == 1 } else { py_mod(x, 2) == 0 };
    if is_shifted {
        -1
    } else {
        0
    }
}

/// Internal doubled coords -> BT-style 'CCRR' hex label. Err = Python's ValueError message.
pub fn hex_label(x: i64, y: i64) -> Result<String, String> {
    if x >= INSIDE_X {
        return hex_label(x - INSIDE_X, y).map(|l| inside_label(&l));
    }
    let offset = row_parity_offset(x);
    if py_mod(y - offset, 2) != 0 {
        return Err(format!(
            "({}, {}) is not a valid hex center under the current offset convention (ODD_INTERNAL_X_IS_SHIFTED={}) \u{2014} check for a coordinate bug.",
            x,
            y,
            if ODD_INTERNAL_X_IS_SHIFTED { "True" } else { "False" }
        ));
    }
    let col = x + 1;
    let row = 1 - py_floordiv(y - offset, 2);
    if col < 1 || row < 1 {
        return Err(format!("({}, {}) maps to non-positive col/row ({}, {})", x, y, col, row));
    }
    if col < 100 && row < 100 {
        // the usual case, written without the formatter (this is called millions of times a battle)
        let d = |n: i64| (b'0' + n as u8) as char;
        let mut out = String::with_capacity(4);
        out.push(d(col / 10));
        out.push(d(col % 10));
        out.push(d(row / 10));
        out.push(d(row % 10));
        return Ok(out);
    }
    Ok(label_of(col, row))
}

/// The label of column `col`, row `row` (both from 1): "CCRR" while both are under 100, otherwise both padded to the width
/// of the larger ("CCCRRR" up to 999, then eight digits). A pure function of the coordinates, so a board of any size needs
/// no label width of its own; the length tells `split_label` where the column ends. Stress test CR-STRESS-1, 2026-12-21:
/// stitched boards past 99 hexes crashed deployment until labels could grow.
pub fn label_of(col: i64, row: i64) -> String {
    let n = col.max(row).to_string().len().max(2);
    format!("{:0n$}{:0n$}", col, row, n = n)
}

/// (column, row) of a label written by `label_of`; None if it is not an even number of digits, at least four. A building's inside ("0810i")
/// is in the same column and row as its hex.
pub fn split_label(label: &str) -> Option<(i64, i64)> {
    let label = ground_label(label);
    let n = label.len();
    if n < 4 || n % 2 != 0 || !label.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Some((label[..n / 2].parse().ok()?, label[n / 2..].parse().ok()?))
}

/// (column, row) of the hex at doubled coordinates, None where `hex_label` would be an error.
pub fn col_row(x: i64, y: i64) -> Option<(i64, i64)> {
    let (x, y) = ground((x, y));
    col_row_of(x, y)
}

/// `col_row` for coordinates known to be a hex's own (no mark for the inside of a building on them).
#[inline]
pub fn col_row_of(x: i64, y: i64) -> Option<(i64, i64)> {
    let offset = row_parity_offset(x);
    if py_mod(y - offset, 2) != 0 {
        return None;
    }
    let col = x + 1;
    let row = 1 - py_floordiv(y - offset, 2);
    if col < 1 || row < 1 {
        return None;
    }
    Some((col, row))
}

/// BT-style 'CCRR' hex label -> internal doubled coords (x, y).
pub fn parse_hex_label(label: &str) -> Result<(i64, i64), String> {
    let label = py_strip(label);
    let (col, row) = match split_label(label) {
        Some(cr) => cr,
        None => return Err(format!("Expected a 4-digit 'CCRR' hex label, got {}", py_repr_str(label))),
    };
    let x = col - 1;
    let offset = row_parity_offset(x);
    let y = 2 * (1 - row) + offset;
    Ok(if is_inside_label(label) { (x + INSIDE_X, y) } else { (x, y) })
}

pub fn facing_to_compass(facing: i64) -> Result<&'static str, String> {
    if !(0..=5).contains(&facing) {
        return Err(format!("facing must be 0-5, got {}", facing));
    }
    Ok(COMPASS_BY_FACING[facing as usize])
}

pub fn compass_to_facing(compass: &str) -> Result<i64, String> {
    let c = py_strip(compass).to_uppercase();
    match COMPASS_BY_FACING.iter().position(|n| *n == c) {
        Some(i) => Ok(i as i64),
        None => Err(format!(
            "compass must be one of ['N', 'NE', 'NW', 'S', 'SE', 'SW'], got {}",
            py_repr_str(&c)
        )),
    }
}

/// 'CCRR' + compass string -> internal (x, y, facing) State.
pub fn state_from_label(hex_label_str: &str, compass: &str) -> Result<State, String> {
    let (x, y) = parse_hex_label(hex_label_str)?;
    Ok((x, y, compass_to_facing(compass)?))
}
