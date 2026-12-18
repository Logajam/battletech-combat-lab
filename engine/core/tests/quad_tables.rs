//! Core rules audit F-12 (2026-12-18, Core p.239): the quad 'Mech Kick and Punch Location Tables, rear legs included.
//! Cause: the biped tables were reused with each arm turned into a front leg, so a side hit never reached a rear leg and a rear hit struck front legs.
use btsim_core::physical::{quad_kick_location, quad_punch_location};

fn row(f: impl Fn(i64) -> &'static str, dice: &[i64]) -> Vec<&'static str> {
    dice.iter().map(|d| f(*d)).collect()
}

#[test]
fn kick_table_left_right_front_rear() {
    assert_eq!(row(|d| quad_kick_location("left", d), &[1, 3, 4, 6]), ["Front Left Leg", "Front Left Leg", "Rear Left Leg", "Rear Left Leg"]);
    assert_eq!(row(|d| quad_kick_location("right", d), &[1, 3, 4, 6]), ["Front Right Leg", "Front Right Leg", "Rear Right Leg", "Rear Right Leg"]);
    assert_eq!(row(|d| quad_kick_location("front", d), &[1, 3, 4, 6]), ["Front Right Leg", "Front Right Leg", "Front Left Leg", "Front Left Leg"]);
    assert_eq!(row(|d| quad_kick_location("rear", d), &[1, 3, 4, 6]), ["Rear Right Leg", "Rear Right Leg", "Rear Left Leg", "Rear Left Leg"]);
}

#[test]
fn punch_table_left_side_reaches_both_left_legs() {
    assert_eq!(row(|d| quad_punch_location("left", d), &[1, 2, 3, 4, 5, 6]), ["Left Torso", "Left Torso", "Center Torso", "Front Left Leg", "Rear Left Leg", "Head"]);
}

#[test]
fn punch_table_right_side_reaches_both_right_legs() {
    assert_eq!(row(|d| quad_punch_location("right", d), &[1, 2, 3, 4, 5, 6]), ["Right Torso", "Right Torso", "Center Torso", "Front Right Leg", "Rear Right Leg", "Head"]);
}

#[test]
fn punch_table_front_and_rear_use_the_legs_of_the_attacked_end() {
    assert_eq!(row(|d| quad_punch_location("front", d), &[1, 2, 3, 4, 5, 6]), ["Front Right Leg", "Right Torso", "Center Torso", "Left Torso", "Front Left Leg", "Head"]);
    assert_eq!(row(|d| quad_punch_location("rear", d), &[1, 2, 3, 4, 5, 6]), ["Rear Right Leg", "Right Torso", "Center Torso", "Left Torso", "Rear Left Leg", "Head"]);
}
