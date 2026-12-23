// Translated from mechsim/hit_location.py (session 22).
//! Facing / hit-location resolution (the Total Warfare tables).

use crate::battle::{Battle, UnitId};

pub const HIT_TABLE_FRONT_REAR: [(i64, &str); 11] = [
    (2, "Center Torso"), (3, "Right Arm"), (4, "Right Arm"), (5, "Right Leg"), (6, "Right Torso"), (7, "Center Torso"),
    (8, "Left Torso"), (9, "Left Leg"), (10, "Left Arm"), (11, "Left Arm"), (12, "Head"),
];
pub const HIT_TABLE_LEFT_SIDE: [(i64, &str); 11] = [
    (2, "Left Torso"), (3, "Left Leg"), (4, "Left Arm"), (5, "Left Arm"), (6, "Left Leg"), (7, "Left Torso"),
    (8, "Center Torso"), (9, "Right Torso"), (10, "Right Arm"), (11, "Right Leg"), (12, "Head"),
];
pub const HIT_TABLE_RIGHT_SIDE: [(i64, &str); 11] = [
    (2, "Right Torso"), (3, "Right Leg"), (4, "Right Arm"), (5, "Right Arm"), (6, "Right Leg"), (7, "Right Torso"),
    (8, "Center Torso"), (9, "Left Torso"), (10, "Left Arm"), (11, "Left Leg"), (12, "Head"),
];

pub fn table_for(facing: &str) -> &'static [(i64, &'static str); 11] {
    match facing {
        "left" => &HIT_TABLE_LEFT_SIDE,
        "right" => &HIT_TABLE_RIGHT_SIDE,
        "front" | "rear" => &HIT_TABLE_FRONT_REAR,
        other => panic!("no 'Mech hit location column for the side {:?}", other),
    }
}

/// The row of a 2D6 roll. A roll the table does not have is an error, never a quiet Center Torso (spec G2).
fn lookup(table: &[(i64, &'static str); 11], roll: i64) -> &'static str {
    table.iter().find(|(r, _)| *r == roll).map(|(_, l)| *l).unwrap_or_else(|| panic!("no 'Mech hit location for a roll of {}", roll))
}

/// The 'Mech tables are for 'Mechs: another kind of unit reaching them is an error that names it (spec G2).
fn assert_mech_table(m: &crate::mech_state::Mech) {
    match m.kind() {
        crate::unit_kind::UnitKind::BattleMech => {}
        crate::unit_kind::UnitKind::Vehicle | crate::unit_kind::UnitKind::Infantry | crate::unit_kind::UnitKind::Proto => panic!("{} is no 'Mech: the 'Mech hit location table was asked for it", m.side_name.as_deref().unwrap_or(&m.chassis)),
    }
}

fn tripod_subroll(facing: &str, sub: i64) -> &'static str {
    match facing {
        "right" => match sub {
            0..=2 => "Right Leg",
            3 | 4 => "Center Leg",
            5 => "Left Leg",
            _ => panic!("KeyError: {}", sub),
        },
        "left" => match sub {
            2 => "Right Leg",
            3 | 4 => "Center Leg",
            5..=7 => "Left Leg",
            _ => panic!("KeyError: {}", sub),
        },
        _ => match sub {
            1 | 2 => "Right Leg",
            3 | 4 => "Center Leg",
            5 | 6 => "Left Leg",
            _ => panic!("KeyError: {}", sub),
        },
    }
}

fn resolve_hit_location_once(b: &mut Battle, u: UnitId, loc_roll: i64, facing: &str) -> String {
    assert_mech_table(&b.units[u]);
    let table = table_for(facing);
    let mut loc = lookup(table, loc_roll).to_string();
    let mech_type = b.units[u].mech_type.clone();
    if mech_type == "tripod" && (loc == "Left Leg" || loc == "Right Leg") {
        let base_roll = b.pick_number(6);
        let sub_roll = match facing {
            "right" => base_roll - 1,
            "left" => base_roll + 1,
            _ => base_roll,
        };
        loc = tripod_subroll(facing, sub_roll).to_string();
        b.log(format!("  Tripod leg sub-roll ({}): base {} -> {} -> {}", facing, base_roll, sub_roll, loc));
    } else if (mech_type == "quad" || mech_type == "quadvee") && matches!(loc.as_str(), "Left Arm" | "Right Arm" | "Left Leg" | "Right Leg") {
        loc = match loc.as_str() {
            "Left Arm" => "Front Left Leg",
            "Right Arm" => "Front Right Leg",
            "Left Leg" => "Rear Left Leg",
            _ => "Rear Right Leg",
        }
        .to_string();
    }
    loc
}

pub fn head_gone_torso_cockpit(b: &Battle, u: UnitId) -> bool {
    let m = &b.units[u];
    m.locations.get("Head").is_some_and(|h| h.destroyed) && m.cockpit_type.as_deref().unwrap_or("").to_uppercase().contains("TORSO")
}

/// The location a 2D6 hit-location roll strikes (a torso-mounted cockpit's destroyed head: re-rolled, p.203).
pub fn resolve_hit_location(b: &mut Battle, u: UnitId, loc_roll: i64, facing: &str) -> String {
    let mut loc = resolve_hit_location_once(b, u, loc_roll, facing);
    while loc == "Head" && head_gone_torso_cockpit(b, u) {
        let roll = b.roll_2d6();
        b.log(format!("  Head already destroyed (torso-mounted cockpit) - re-rolled {}.", roll));
        loc = resolve_hit_location_once(b, u, roll, facing);
    }
    loc
}

/// One hit-location lookup with no dice: the table row, quad leg names translated (a bot's lookahead uses it).
pub fn once_pure(b: &Battle, u: UnitId, loc_roll: i64, facing: &str) -> &'static str {
    assert_mech_table(&b.units[u]);
    let loc = lookup(table_for(facing), loc_roll);
    let t = &b.units[u].mech_type;
    if (t == "quad" || t == "quadvee") && matches!(loc, "Left Arm" | "Right Arm" | "Left Leg" | "Right Leg") {
        return match loc {
            "Left Arm" => "Front Left Leg",
            "Right Arm" => "Front Right Leg",
            "Left Leg" => "Rear Left Leg",
            _ => "Rear Right Leg",
        };
    }
    loc
}


/// The share of hits from `facing` that land on a leg (2d6 over the hit location table; a quad's arms are its front legs;
/// a tripod's leg results stay legs). Behind partial cover such a hit strikes the cover and does no damage (Core p.66):
/// the bots' expected damage keeps only the rest (backlog N8, rules review G9). The floating critical's re-roll is not
/// counted (a 2 is 1 in 36).
pub fn leg_share(m: &crate::mech_state::Mech, facing: &str) -> f64 {
    if !m.can_have_partial_cover() {
        return 0.0;
    }
    // Speed (2026-12-17 profile: 332k calls and 0.7% of a 4 v 4 Hydra battle, each one scanning the table for "Leg" with a
    // substring search): the answer depends only on (quad or not, which of the three tables), so each of the six is worked out
    // once, by the same sum in the same order, and read back.
    static SHARES: std::sync::OnceLock<[f64; 6]> = std::sync::OnceLock::new();
    let quad = m.mech_type == "quad" || m.mech_type == "quadvee";
    let shares = SHARES.get_or_init(|| {
        let mut out = [0.0; 6];
        for (q, quad) in [false, true].into_iter().enumerate() {
            for (t, facing) in ["left", "right", "front"].into_iter().enumerate() {
                out[q * 3 + t] = table_for(facing)
                    .iter()
                    .filter(|(_, loc)| loc.contains("Leg") || (quad && loc.contains("Arm")))
                    .map(|(roll, _)| (6 - (roll - 7).abs()) as f64 / 36.0)
                    .sum();
            }
        }
        out
    });
    let t = match facing {
        "left" => 0,
        "right" => 1,
        _ => 2,
    };
    shares[usize::from(quad) * 3 + t]
}
