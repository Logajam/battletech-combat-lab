// A targeting computer's aimed shot at a MOBILE 'Mech (Core pp.200-201; soon plan Batch 2 item 1, the owner 2026-12-12): +3, never at the head;
// at an immobile target the target's -4 stands (the head, +3 net, is the old rule).
use btsim_core::attack_resolution::{aimed_tn_adjust, AIMED_HEAD_ADJUST, AIMED_MOBILE_ADJUST};

#[test]
fn an_aimed_shot_at_a_mobile_target_is_plus_three_and_at_an_immobile_one_changes_nothing_but_the_head() {
    assert_eq!(aimed_tn_adjust("Center Torso", 0, false), AIMED_MOBILE_ADJUST);
    assert_eq!(AIMED_MOBILE_ADJUST, 3);
    assert_eq!(aimed_tn_adjust("Center Torso", 0, true), 0, "the immobile target's own -4 stands");
    assert_eq!(aimed_tn_adjust("Head", 0, true), AIMED_HEAD_ADJUST, "an aimed head shot at an immobile target is +3 net");
    assert_eq!(aimed_tn_adjust("Right Arm", 1, false), AIMED_MOBILE_ADJUST - 1, "partial cover is cancelled by the aimed shot");
}
