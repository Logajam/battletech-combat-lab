//! Partial Wing (Core p.204): each critical hit cuts its jump and heat bonuses by 1 (to 0); the bonus MP makes no jump heat.
use btsim_core::heat::movement_heat;
use btsim_core::mech_state::{compute_heat_dissipation, compute_jump_mp, partial_wing_heat_bonus, partial_wing_jump_bonus, Mech};

fn winged(mass: i64) -> Mech {
    let mut m = Mech::new("BipedMech");
    m.mass = Some(mass);
    m.base_jump_mp = 4;
    m.partial_wing_active = true;
    m.base_heat_sinks = 10;
    m.heat_sink_type = "Single".to_string();
    m
}

#[test]
fn each_hit_cuts_both_bonuses_by_one() {
    let mut m = winged(40); // light: +2 jump, +3 heat
    assert_eq!((partial_wing_jump_bonus(&m), partial_wing_heat_bonus(&m)), (2, 3));
    assert_eq!(compute_jump_mp(&m), 6);
    assert_eq!(compute_heat_dissipation(&m), 13);
    m.partial_wing_hits = 1;
    assert_eq!((partial_wing_jump_bonus(&m), partial_wing_heat_bonus(&m)), (1, 2));
    assert_eq!(compute_jump_mp(&m), 5);
    assert_eq!(compute_heat_dissipation(&m), 12);
    m.partial_wing_hits = 5; // never below 0
    assert_eq!((partial_wing_jump_bonus(&m), partial_wing_heat_bonus(&m)), (0, 0));
    assert_eq!(compute_jump_mp(&m), 4);
    assert_eq!(compute_heat_dissipation(&m), 10);
}

#[test]
fn a_heavy_wing_has_one_jump_point_to_lose() {
    let mut m = winged(70);
    assert_eq!(partial_wing_jump_bonus(&m), 1);
    m.partial_wing_hits = 1;
    assert_eq!((partial_wing_jump_bonus(&m), partial_wing_heat_bonus(&m)), (0, 2));
}

#[test]
fn the_bonus_mp_makes_no_jump_heat() {
    let mut m = winged(40);
    assert_eq!(movement_heat(&m, "Jump", 6), 4, "6 hexes less the wing's 2 = 4 heat");
    assert_eq!(movement_heat(&m, "Jump", 3), 3, "the minimum still holds");
    m.partial_wing_hits = 2;
    assert_eq!(movement_heat(&m, "Jump", 6), 6, "a dead wing takes nothing off");
}
