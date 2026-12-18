//! Core rules audit F-5 (2026-12-18, p.116): the damage of an accidental fall from above is tons/10 x (levels fallen - the target's height), min 1.
//! Cause: the code took the target's height as its levels minus 1 (1 standing, 0 prone) when the book's heights are 2 standing and 1 prone (p.57).
use btsim_core::domino::fall_from_above_damage;

#[test]
fn the_levels_fallen_less_the_targets_height_is_the_multiplier() {
    // 55 tons -> 6 a level
    assert_eq!(fall_from_above_damage(55, 4, 2), 12, "standing target: 4 - 2 = 2 levels");
    assert_eq!(fall_from_above_damage(55, 4, 1), 18, "prone target: 4 - 1 = 3 levels");
}

#[test]
fn never_less_than_one_level_of_damage() {
    assert_eq!(fall_from_above_damage(50, 2, 2), 5);
    assert_eq!(fall_from_above_damage(50, 2, 3), 5, "a superheavy standing target (3 levels) still takes the minimum");
}
