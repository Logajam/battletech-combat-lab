//! The to-hit number in its parts (Daniel, 2026-12-10: "do not show modifier titles that are not present ... and do show every separate
//! item. Follow the GATOR format"): Core p.63, G.A.T.O.R. = Gunnery, Attacker movement, Target movement, Other, Range.
//!
//! The engine adds the number up as a few lumps (the line of sight's total, the firing conditions' total, the weapon's own change);
//! a PERSON'S screen wants each item by name, so these helpers name them. They only describe: the number itself still comes from
//! the old sums, and every list ends with a leftover line when the names did not add up to it, so the table can never disagree
//! with the number (a test pins the leftover at nothing for the common cases).
//!
//! A list is `(label, value)` pairs in GATOR order; a part that is nothing is never put in.

use crate::los::{LOSTrace, WOODS_FEATURES};
use crate::battle::{Battle, UnitId};

pub type Parts = Vec<(String, i64)>;

/// Add `v` as `label` unless it is nothing.
pub fn put(p: &mut Parts, label: &str, v: i64) {
    if v != 0 {
        p.push((label.to_string(), v));
    }
}

/// The line of sight's modifier in its items (Core p.66, p.68): woods and smoke on the line, planted fields, the woods and smoke in the
/// target's own hex, and the partial cover (left out when `with_cover` is false: the caller shows it itself).
pub fn los_parts(trace: &LOSTrace, b: &Battle, with_cover: bool) -> Parts {
    let mut p: Parts = Vec::new();
    let (mut woods, mut fields, mut smoke) = (0i64, 0i64, 0i64);
    let (mut t_woods, mut t_smoke, mut t_building, mut cover) = (0i64, 0i64, 0i64, 0i64);
    for st in &trace.steps {
        if st.is_endpoint && st.index > 0 {
            t_woods += st.woods_contrib - st.smoke_contrib;
            t_smoke += st.smoke_contrib;
            t_building += st.building_contrib;
            cover += st.partial_cover;
        } else if st.index > 0 {
            let on_fields = b.board.info_xy(st.hex.0, st.hex.1).is_some_and(|i| i.features.has("planted_fields") && !WOODS_FEATURES.iter().any(|f| i.features.has(f)));
            let own = st.woods_contrib - st.smoke_contrib;
            if on_fields { fields += own } else { woods += own }
            smoke += st.smoke_contrib;
        }
    }
    put(&mut p, "woods on the line", woods);
    put(&mut p, "planted fields on the line", fields);
    put(&mut p, "smoke on the line", smoke);
    put(&mut p, "woods in the target's hex", t_woods);
    put(&mut p, "smoke in the target's hex", t_smoke);
    put(&mut p, "target is inside a building", t_building);
    if with_cover {
        put(&mut p, "partial cover", cover);
    }
    // whatever the walk added that the names above did not (a fields point is only counted once per two hexes)
    let named: i64 = p.iter().map(|x| x.1).sum::<i64>() + if with_cover { 0 } else { cover };
    let rest = trace.result.modifier - named;
    put(&mut p, "other terrain", rest);
    p
}

/// The firing conditions' items for one attacker (the same four as `attack_resolution::firing_conditions` adds up).
pub fn condition_parts(b: &mut Battle, a: UnitId) -> Parts {
    let mut p: Parts = Vec::new();
    put(&mut p, "damaged sensors", crate::attack_resolution::sensor_modifier(&b.units[a]).unwrap_or(0));
    put(&mut p, "firing while prone", crate::attack_resolution::prone_fire(b, a).map_or(0, |x| x.0));
    put(&mut p, "tripod gunner out", crate::mech_state::tripod_gunner_modifier(&b.units[a]));
    put(&mut p, "haywire pod", if crate::electronics::haywire_on(&b.units[a]) { 1 } else { 0 });
    p
}

/// Close a list: when its items do not add up to `total`, add the difference as one line so nothing is hidden.
pub fn close(mut p: Parts, total: i64, label: &str) -> Parts {
    let rest = total - p.iter().map(|x| x.1).sum::<i64>();
    put(&mut p, label, rest);
    p
}

/// The G.A.T.O.R. letter of an item (Core p.63): G gunnery, A attacker movement, T target movement, R range, O everything else.
pub fn letter(label: &str) -> &'static str {
    if label == "gunnery skill" || label == "piloting skill" {
        "G"
    } else if ["you stood still", "you walked", "you ran", "you jumped"].iter().any(|m| label == *m) || label.starts_with("you moved") {
        "A"
    } else if label == "target's movement" || label == "a hex is an immobile target" {
        "T"
    } else if label.ends_with(" range") && !label.contains("stealth") && !label.contains("C3") || label == "inside the weapon's minimum range" {
        "R"
    } else {
        "O"
    }
}

/// JSON for the page: `[[label, value, letter], ...]`, put in GATOR order (the letters in order, each keeping its own order).
pub fn json(p: &Parts) -> serde_json::Value {
    let mut v: Vec<(&'static str, &String, i64)> = p.iter().map(|(l, n)| (letter(l), l, *n)).collect();
    let rank = |c: &str| "GATOR".find(c).unwrap_or(9);
    v.sort_by_key(|x| rank(x.0)); // stable: items of one letter keep the order they were added in
    serde_json::Value::Array(v.into_iter().map(|(c, l, n)| serde_json::json!([l, n, c])).collect())
}

/// The list as one line of the combat log, in G.A.T.O.R. order: `G gunnery skill 4 + A you ran 2 + T target's movement 1 + R medium range 2`.
/// (The page's report shows it as it comes.)
pub fn text(p: &Parts) -> String {
    let mut v: Vec<(&'static str, &String, i64)> = p.iter().map(|(l, n)| (letter(l), l, *n)).collect();
    let rank = |c: &str| "GATOR".find(c).unwrap_or(9);
    v.sort_by_key(|x| rank(x.0));
    v.iter().map(|(c, l, n)| format!("{} {} {}", c, l, n)).collect::<Vec<_>>().join(" + ")
}
