//! Any form of anti-missile system wipes out the whole missile attack when the Cluster Hits result falls below 2 (Core p.206; the owner,
//! 2026-12-19: "Any form of AMS should be wiping out the attack if the cluster roll goes below 2"). The paths that roll (standard attack,
//! saturation at a hex) already tested `raw + modifier < 2`; the swarm paths use a fixed result (12 less 4 a system) and clamped it UP to 2,
//! so a third system (AMS + APDS + chaff) still let missiles through. `ams::fixed_result` is the one place that now decides it.
use btsim_core::ams::fixed_result;

#[test]
fn a_fixed_anti_missile_result_below_2_destroys_every_missile() {
    assert_eq!(fixed_result(1), Some(8));
    assert_eq!(fixed_result(2), Some(4));
    assert_eq!(fixed_result(3), None, "12 - 12 = 0 is below 2: nothing connects");
    assert_eq!(fixed_result(4), None);
}
