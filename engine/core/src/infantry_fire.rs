//! Infantry in a fire fight (TW pp.214-219): how a platoon or a squad of battle armor fires, and what weapons, blasts and blows do to one.
//!
//! A platoon's volley rolls the Cluster Hits Table for the troopers who hit, and their damage lands in 2-point groups. Battle armor makes one attack a
//! weapon, every trooper who hits doing the weapon's own damage. Against a conventional platoon damage is counted in troopers, by the kind of weapon
//! (TW pp.216-217) and doubled in the open; against battle armor every group strikes another trooper at random and what is over is lost.

use crate::attack_resolution::{self as ar, DeclaredAttack};
use crate::battle::{Battle, UnitId};
use crate::damage_resolution::{cluster_hits_count, CLUSTER_SHOTS};
use crate::equipment::ItemId;
use crate::fasthash::HashSet;
use crate::fire_modes::{self, ShotPlan};
use crate::infantry::{self, Fire, Gun, Special};
use crate::mech_state::{DamageType, Mech};
use crate::tn_parts::{put, Parts};

/// Damage points of a volley that share one hit location (TW p.215), and of a long-range missile's group.
const VOLLEY_GROUP: i64 = 2;
const LRM_GROUP: i64 = 5;
/// A kick or a death from above at infantry is this much harder (TW p.144).
pub const KICK_AT_INFANTRY: i64 = 3;

pub fn gun(m: &Mech, w: ItemId) -> Option<&Gun> {
    match m.kind_data.as_deref()? {
        crate::unit_kind::KindData::Infantry(d) => d.gun(w),
        crate::unit_kind::KindData::Vehicle(v) => v.small_arms.iter().find(|g| g.item == w),
        crate::unit_kind::KindData::Proto(_) => None,
    }
}

// ---- may it fire, and at what number ------------------------------------------------------------------------------------
/// Why this infantry unit makes no attack this turn, or None.
pub fn silent(m: &Mech) -> Option<&'static str> {
    if crate::carriers::of(m).is_some() {
        return Some("it is aboard its carrier, TW p.224");
    }
    if crate::anti_mech::host_of(m).is_some() {
        return Some("it clings to another unit, TW p.220");
    }
    if crate::anti_mech::thrown_now(m) {
        return Some("it was thrown off or got off its carrier this turn, TW pp.222, 224");
    }
    (infantry::moves_or_fires(m) && (m.move_fc > 0 || m.mp_spent > 0)).then_some("its heavy weapons are set down or carried, not both in one turn: it moved, TW p.213")
}

/// A bot's platoon that moves or fires, not both (TW p.213): it stays put while it can hit an enemy from where it is.
pub fn stands_to_fire(b: &mut Battle, u: UnitId) -> Option<(crate::ranged_combat::Pick, String)> {
    let m = &b.units[u];
    let served = infantry::serves_pieces(m) && !crate::anti_mech::thrown_now(m) && crate::carriers::of(m).is_none();
    if !(infantry::moves_or_fires(m) || served) || m.hex.is_none() {
        return None;
    }
    let (hex, facing) = (m.hex.clone()?, m.facing.clone());
    let here = crate::hex_geometry::parse_hex_label(&hex).ok()?;
    let stay = |facing: String, mode: &str, mp: i64| crate::ranged_combat::Pick { hex: hex.clone(), facing, mode: mode.to_string(), fc: 0, mp_spent: mp, charge: false, dfa: false, route: None, entry: None, stand: None, on: None };
    let mut turn: Option<(i64, String, UnitId)> = None;
    for e in crate::forces::enemies_of(b, u) {
        let Some(there) = crate::forces::hex_xy(b, e) else { continue };
        let far = crate::los::hex_distance(here, there);
        if !crate::los::trace_los_path(here, there, &b.board, ar::los_height(&b.units[u]), ar::los_height(&b.units[e])).is_ok_and(|t| t.result.los) {
            continue;
        }
        let m = &b.units[u];
        let d = m.infantry()?;
        if infantry::moves_or_fires(m) && d.guns.iter().any(|g| matches!(range_mod(m, g.item, far), Some(Some(_)))) {
            return Some((stay(facing, "Stand Still", 0), format!("stays to fire at {}: its weapons are set down or carried, not both (TW p.213)", b.units[e].name_of())));
        }
        if far == 0 {
            continue;
        }
        let arcs = crate::arcs::arcs_between(here, there);
        let now = crate::hex_geometry::compass_to_facing(&facing).ok()?;
        let feeds = crate::ammo::unavailable_weapons(m);
        for p in d.pieces.iter().filter(|p| infantry::manned(m, p.item) && !feeds.contains(&p.item)) {
            if m.items[p.item].weapon_range.as_ref().is_none_or(|r| far > r.long) {
                continue;
            }
            if !p.artillery || arcs[now as usize] == crate::arcs::FORWARD {
                return Some((stay(facing, "Stand Still", 0), format!("stays to fire its field guns at {}: they do not move and fire in one turn (TO:AUE p.123)", b.units[e].name_of())));
            }
            // one hexside a turn is all its 1 MP turns the piece
            let side = |n: i64| (n - now).rem_euclid(6).min((now - n).rem_euclid(6));
            let to = (0..6).filter(|f| arcs[*f as usize] == crate::arcs::FORWARD).min_by_key(|f| side(*f))?;
            if turn.as_ref().is_none_or(|t| side(to) < t.0) {
                let step = if (to - now).rem_euclid(6) <= 3 { 1 } else { -1 };
                turn = Some((side(to), crate::hex_geometry::facing_to_compass((now + step).rem_euclid(6)).ok()?.to_string(), e));
            }
        }
    }
    let (_, to, e) = turn?;
    Some((stay(to, "Walk", 1), format!("turns its piece toward {} (TO:AUE p.123)", b.units[e].name_of())))
}

/// Of a declaration with field guns and the men's own weapons in it, the half worth less is dropped (TO:AUE p.123); None: it had only one of them.
pub fn one_crew(m: &Mech, weapons: &mut Vec<ItemId>, worth: &mut dyn FnMut(ItemId) -> f64) -> Option<&'static str> {
    let d = m.infantry()?;
    let once = |w: &ItemId| d.gun(*w).is_some_and(|g| g.special.alone());
    if let Some(w) = weapons.iter().copied().find(once) {
        // disposable weapons or everything else (TO:AUE p.116)
        let rest: f64 = weapons.iter().filter(|w| !once(w)).map(|w| worth(*w)).sum();
        if weapons.len() > 1 && worth(w) > rest {
            *weapons = vec![w];
            return Some("own weapons");
        } else if weapons.len() > 1 {
            weapons.retain(|w| !once(w));
            let more = one_crew(m, weapons, worth);
            return more.or(Some("disposable weapons"));
        }
    }
    let (guns, own): (Vec<ItemId>, Vec<ItemId>) = weapons.iter().partition(|w| d.gun(**w).is_none());
    if guns.is_empty() || own.is_empty() {
        return None;
    }
    let mut sum = |of: &[ItemId]| -> f64 { of.iter().map(|w| worth(*w)).sum() };
    if sum(&guns) >= sum(&own) {
        *weapons = guns;
        Some("own weapons")
    } else {
        *weapons = own;
        Some("field guns")
    }
}

/// The field guns, which do not fire into their own hex (TO:AUE p.123).
pub fn barred_here(m: &Mech) -> Vec<ItemId> {
    m.infantry().map_or(Vec::new(), |d| d.pieces.iter().map(|p| p.item).collect())
}

/// Pop-up mines go only under a 'Mech or a vehicle on the ground, in the suits' own hex (TW p.229).
pub fn mines_barred(b: &Battle, u: UnitId, target: UnitId) -> Vec<ItemId> {
    let (m, t) = (&b.units[u], &b.units[target]);
    let Some(d) = m.infantry() else { return Vec::new() };
    if m.hex == t.hex && t.infantry().is_none() && t.proto().is_none() && t.airborne().is_none() {
        return Vec::new();
    }
    d.guns.iter().filter(|g| g.special == Special::PopUp).map(|g| g.item).collect()
}

/// What a pop-up mine's number lacks against the unit's other weapons: it is 8, not the Gunnery Skill, and the suits' movement does not count; the
/// target's movement and the terrain do, as for any shot (TW p.229).
pub fn mine_number(m: &Mech, w: ItemId) -> i64 {
    if gun(m, w).is_some_and(|g| g.special == Special::PopUp) { 8 - m.gunnery - crate::combat::amm_of(m, &m.move_mode) } else { 0 }
}

pub fn is_bomb(m: &Mech, w: ItemId) -> bool {
    gun(m, w).is_some_and(|g| g.special == Special::Bomb)
}

/// A bomb rack drops with the Gunnery Skill and nothing else (TW p.228); None: not one.
pub fn flat_number(m: &Mech, w: ItemId) -> Option<i64> {
    is_bomb(m, w).then_some(m.gunnery)
}

/// Bomb racks need the squad in the air over the target's hex, exactly one level above the ground (TW p.228): the height a person picks when moving
/// it (types_choice.rs "Level").
pub fn bombs_barred(b: &Battle, u: UnitId, target: UnitId) -> Vec<ItemId> {
    let m = &b.units[u];
    let Some(d) = m.infantry() else { return Vec::new() };
    let ground = m.hex.as_deref().and_then(|h| b.board.hexes.get(h)).map_or(0, |h| h.level);
    let over = m.hex == b.units[target].hex && d.craft.filter(|c| !c.water).and_then(|c| c.aloft()) == Some(ground + 1);
    if over { Vec::new() } else { d.guns.iter().filter(|g| g.special == Special::Bomb).map(|g| g.item).collect() }
}

/// Everything on the ground in `impact` and the six hexes around it, but the squad itself.
fn under_the_bombs(b: &Battle, u: UnitId, impact: (i64, i64)) -> impl Iterator<Item = UnitId> + '_ {
    (0..b.units.len()).filter(move |&x| x != u && !b.units[x].destroyed && !b.units[x].aloft() && crate::forces::hex_xy(b, x).is_some_and(|xy| crate::los::hex_distance(impact, xy) <= 1))
}

/// The drop, hit or miss: cluster bombs of 2 a trooper on the hex and its six neighbours; a miss scatters one hex (TW pp.228, 246).
pub fn drop_bomb(b: &mut Battle, u: UnitId, w: ItemId, hit: bool) {
    let n = gun(&b.units[u], w).map_or(0, |g| if g.salvo > 0 { g.salvo } else { infantry::firing(&b.units[u], g) });
    let Some(mut at) = b.units[u].hex.clone() else { return };
    let name = b.units[u].side_name.clone().unwrap_or_default();
    if !hit {
        let die = b.pick_number(6);
        match crate::movement_attacks::neighbour(&at, die - 1) {
            Some(x) if b.board.hexes.contains_key(&x) => at = x,
            _ => {
                b.log(format!("    {}'s bombs miss and fall off the map (TW p.228).", name));
                return;
            }
        }
        b.log(format!("    {}'s bombs miss: 1D6 {}, they scatter to {} (TW p.228).", name, die, at));
    }
    b.log(format!("    {}'s bombs burst in {}: {} damage to everything there and in the hexes around it (TW pp.228, 246).", name, at, 2 * n));
    let Ok(xy) = crate::hex_geometry::parse_hex_label(&at) else { return };
    if b.board.interiors {
        for l in crate::hex_munitions::hex_and_ring(b, xy) {
            crate::buildings::strike(b, u, &l, 2 * n);
        }
    }
    crate::hex_munitions::clear_by_blast(b, &at);
    for t in under_the_bombs(b, u, xy).collect::<Vec<_>>() {
        // front or back, by a die (TW p.246)
        let side = if b.pick_number(6) <= 3 { "front" } else { "rear" };
        ar::resolve_area(b, t, 2 * n, side, ar::Cover::No);
    }
}

/// The compact Narcs of battle armor.
pub fn pods(m: &Mech) -> Vec<ItemId> {
    m.infantry().map_or(Vec::new(), |d| d.tools.iter().filter(|t| t.shots.is_some()).map(|t| t.item).collect())
}

/// Weapons of a platoon with field guns that may not fire at this hex after what it has fired already this phase: guns or own weapons, not both, and all
/// the guns within one arc of 120 degrees, the forward arc of some facing (TO:AUE p.123).
pub fn barred(b: &Battle, u: UnitId, hex: &str) -> Vec<ItemId> {
    let m = &b.units[u];
    // a platoon makes one attack a turn (TW p.215); only field guns may be fired one by one
    if let Some(d) = m.infantry().filter(|d| !d.suits) {
        if crate::split_fire::state_of(b, u).is_some_and(|s| s.used.iter().any(|w| d.gun(*w).is_some())) {
            return m.items.iter().enumerate().map(|x| x.0).collect();
        }
    }
    let Some(d) = m.infantry().filter(|d| !d.pieces.is_empty()) else { return Vec::new() };
    let guns = barred_here(m);
    // (the roof and the floors of a building are one hex)
    if m.hex.as_deref().is_some_and(|h| h == hex || crate::hybrid_buildings::on(b) && crate::hex_geometry::ground_label(h) == crate::hex_geometry::ground_label(hex)) {
        return guns;
    }
    let Some(s) = crate::split_fire::state_of(b, u) else { return Vec::new() };
    if s.used.iter().any(|w| d.gun(*w).is_some()) {
        return guns;
    }
    if !s.used.iter().any(|w| guns.contains(w)) {
        return Vec::new();
    }
    let mut out: Vec<ItemId> = d.guns.iter().map(|g| g.item).collect();
    let first = match &s.primary {
        crate::split_fire::Aim::Unit(t) => b.units[*t].hex.clone(),
        crate::split_fire::Aim::Hex(h) => Some(h.clone()),
    };
    let at = |h: &str| crate::hex_geometry::parse_hex_label(h).ok();
    if let (Some(me), Some(one), Some(two)) = (m.hex.as_deref().and_then(at), first.as_deref().and_then(at), at(hex)) {
        let (x, y) = (crate::arcs::arcs_between(me, one), crate::arcs::arcs_between(me, two));
        if !(0..6).any(|f| x[f] == crate::arcs::FORWARD && y[f] == crate::arcs::FORWARD) {
            out.extend(guns);
        }
    }
    out
}

pub fn condition_parts(b: &Battle, u: UnitId) -> Parts {
    let mut p: Parts = Vec::new();
    put(&mut p, "haywire pod", if crate::electronics::haywire_on(&b.units[u]) { 1 } else { 0 });
    put(&mut p, "taser feedback", i64::from(b.units[u].infantry().is_some_and(|d| d.feedback.is_some())));
    put(&mut p, "pheromones", i64::from(b.units[u].infantry().is_some_and(|d| d.has("impaired"))));
    p
}

/// `attack_resolution::firing_conditions` for infantry: (to-hit modifier, weapons that cannot fire, the note), or None.
pub fn conditions(b: &Battle, u: UnitId) -> Option<(i64, HashSet<ItemId>, String)> {
    let m = &b.units[u];
    if silent(m).is_some() {
        return None;
    }
    let d = m.infantry()?;
    let mut out: HashSet<ItemId> = d.guns.iter().filter(|g| g.shots.is_some_and(|n| n <= 0) || infantry::firing(m, g) == 0).map(|g| g.item).collect();
    // no disposable weapons under water (TO:AUE p.153)
    out.extend(d.guns.iter().filter(|g| g.special == Special::Once && d.craft.is_some_and(|c| c.depth().is_some_and(|x| x > 0))).map(|g| g.item));
    out.extend(d.tools.iter().filter(|t| !infantry::tool_works(m, t)).map(|t| t.item));
    // clearing mines takes the place of its weapon attack (TO:AUE p.153)
    if clearing(b, u) {
        out.extend(d.guns.iter().map(|g| g.item));
        out.extend(d.pieces.iter().map(|p| p.item));
    }
    // field guns fire only where they have stood all turn, and only with their crew (TO:AUE p.123)
    let moved = m.move_fc > 0 || m.mp_spent > 0;
    out.extend(d.pieces.iter().filter(|p| moved || !infantry::manned(m, p.item)).map(|p| p.item));
    let parts = condition_parts(b, u);
    let note = parts.iter().map(|(l, n)| format!("{} {:+}", l, n)).collect::<Vec<_>>().join(", ");
    Some((parts.iter().map(|x| x.1).sum(), out, note))
}

/// `weapon_selection::range_bracket` for an infantry weapon; None when it is not one.
pub fn bracket(m: &Mech, w: ItemId, distance: i64) -> Option<Option<&'static str>> {
    let g = gun(m, w)?;
    let wr = m.items[w].weapon_range.as_ref()?;
    // battle armor fires into its own hex at range 1 (TW p.218); a volley there is as close as it gets
    let distance = reached(m, distance);
    let d = match g.fire {
        Fire::Volley { reach, touch, .. } => {
            infantry::volley_range(reach, touch, distance)?;
            distance
        }
        Fire::Suit { .. } => distance.max(1),
    };
    Some(if d <= wr.short { Some("short") } else if d <= wr.medium { Some("medium") } else if d <= wr.long { Some("long") } else { None })
}

/// A platoon's weapons reach half as far under water (TO:AUE p.153): every hex counts for two.
fn reached(m: &Mech, distance: i64) -> i64 {
    if m.infantry().is_some_and(|d| d.craft.is_some_and(|c| c.half && c.depth().is_some_and(|x| x > 0))) { 2 * distance } else { distance }
}

/// `weapon_selection::weapon_range_mod` for an infantry weapon; the outer None: it is not one, the inner: out of range.
pub fn range_mod(m: &Mech, w: ItemId, distance: i64) -> Option<Option<i64>> {
    let g = gun(m, w)?;
    let distance = reached(m, distance);
    Some(match g.fire {
        Fire::Volley { reach, touch, .. } => infantry::volley_range(reach, touch, distance),
        Fire::Suit { .. } => {
            let wr = m.items[w].weapon_range.as_ref()?;
            let d = distance.max(1);
            let band = if d <= wr.short { crate::combat::RANGE_MOD_SHORT } else if d <= wr.medium { crate::combat::RANGE_MOD_MEDIUM } else if d <= wr.long { crate::combat::RANGE_MOD_LONG } else { return Some(None) };
            Some(band + crate::weapon_selection::min_range_penalty(wr.min.unwrap_or(0), d))
        }
    })
}

/// The weapon's own to-hit modifier; None when it is no infantry weapon.
pub fn own_modifier(m: &Mech, w: ItemId, bracket: Option<&str>) -> Option<i64> {
    let g = gun(m, w)?;
    Some(if g.vsp { crate::weapon_rules::vsp_modifier(bracket) } else { g.tn })
}

/// What the target's hiding gear adds by range (short, medium, long). Stealth armor of every kind is lost on conventional infantry (TW p.215).
pub fn stealth(b: &Battle, attacker: UnitId, target: UnitId) -> [(&'static str, i64); 3] {
    if b.units[attacker].is_platoon() {
        return [("short", 0), ("medium", 0), ("long", 0)];
    }
    match b.units[target].infantry() {
        Some(d) => [("short", d.hiding.range[0]), ("medium", d.hiding.range[1]), ("long", d.hiding.range[2])],
        None => crate::equipment_systems::range_stealth_bonus(&b.units[target]),
    }
}

/// Mimetic armor and camouflage: the modifier for having moved this little (TW p.228; TO:AUE p.130), against everybody.
pub fn camouflage(m: &Mech, hexes: i64) -> i64 {
    m.infantry().map_or(0, |d| usize::try_from(hexes).ok().and_then(|i| d.hiding.still.get(i)).copied().unwrap_or(0))
}

/// The +1 against battle armor counts only for attackers that are not infantry (TW p.219); it stands in the target's movement number.
pub fn size_relief(b: &Battle, attacker: UnitId, target: UnitId) -> i64 {
    -i64::from(b.units[target].is_suits() && b.units[attacker].infantry().is_some())
}

// ---- firing ----------------------------------------------------------------------------------------------------------
/// Marks the shot and remembers how many troopers fired: losses of the same phase do not thin a volley that is already on its way.
pub fn fire(b: &mut Battle, u: UnitId, w: ItemId) -> String {
    let mut n = gun(&b.units[u], w).map_or(0, |g| infantry::firing(&b.units[u], g));
    // one trooper fires a taser; `salvo` keeps which, and that suit has none left (TO:AUE p.158)
    let shocker = gun(&b.units[u], w).filter(|g| g.special == Special::Taser).and_then(|g| g.carriers.iter().copied().find(|t| infantry::suit_alive(&b.units[u], *t)));
    if let Some(t) = shocker {
        n = t as i64;
    }
    // pop-up mines: as many as the player sends (TW p.229), else all that can go
    let mines = gun(&b.units[u], w).filter(|g| g.special == Special::PopUp).map(|g| {
        let most = infantry::mines_ready(&b.units[u], g);
        b.units[u].side_name.as_ref().and_then(|n| b.player.unit(n)).and_then(|c| c.shots.get(&w)).copied().map_or(most, |k| k.min(most))
    });
    let Some(d) = b.units[u].infantry_mut() else { return String::new() };
    let Some(g) = d.guns.iter_mut().find(|g| g.item == w) else { return String::new() };
    g.salvo = n;
    if let Some(t) = shocker {
        g.carriers.retain(|c| *c != t);
        g.shots = Some(g.carriers.len() as i64);
        return format!("trooper {} firing, {} tasers left", t, g.carriers.len());
    }
    if let (Some(k), Some(s)) = (mines, g.shots.as_mut()) {
        g.salvo = k;
        *s -= k;
        return format!("{} mines up, {} left", k, s);
    }
    match g.shots.as_mut() {
        Some(s) => {
            *s -= 1;
            format!("{} firing, {} shots left", n, s)
        }
        None => format!("{} firing", n),
    }
}

/// How many of `shots` hit: one roll on the Cluster Hits Table, or several on the fewest columns that make up the number (TW p.218). A single shot hits.
fn cluster(b: &mut Battle, shots: i64, modifier: i64, engaged: bool) -> (i64, String) {
    let (mut left, mut hits, mut said) = (shots, 0, Vec::new());
    while left > 0 {
        let col = if left <= 30 { left } else { *CLUSTER_SHOTS.iter().filter(|c| **c <= left && left % **c == 0).max().filter(|c| **c > 15).unwrap_or(&30) };
        left -= col;
        if col == 1 && !engaged {
            hits += 1;
            continue;
        }
        let raw = b.roll_2d6();
        let got = if engaged && raw + modifier < 2 { 0 } else { cluster_hits_count(b, col, (raw + modifier).clamp(2, 12)).unwrap() };
        said.push(format!("cluster roll {}{} on the {}-column", raw, if modifier != 0 { format!(" {:+}", modifier) } else { String::new() }, col));
        hits += got;
    }
    (hits, if said.is_empty() { "a single shot".to_string() } else { said.join(", ") })
}

fn expected_cluster(b: &Battle, shots: i64) -> f64 {
    if shots <= 1 {
        return shots as f64;
    }
    if shots > 30 {
        return expected_cluster(b, 30) * shots as f64 / 30.0;
    }
    crate::expected_damage::expected_cluster_hits(b, shots, 0).unwrap_or(0.0)
}

/// What a taser's hit is worth to a bot: its point of damage, and now and then a unit shut down or shaken.
const TASER_WORTH: f64 = 3.0;

/// Expected damage of a hit with this weapon now, for the bots; None when it is no infantry weapon.
pub fn expected_damage(b: &Battle, u: UnitId, w: ItemId) -> Option<f64> {
    let m = &b.units[u];
    let g = gun(m, w)?;
    let n = infantry::firing(m, g);
    Some(match g.fire {
        Fire::Volley { per, .. } => if g.weak { 0.0 } else { (per * expected_cluster(b, n)).round() },
        Fire::Suit { .. } if m.items[w].name.starts_with("Tube Artillery") => (3 * n) as f64,
        Fire::Suit { .. } if g.special == Special::Taser => if n > 0 { TASER_WORTH } else { 0.0 },
        Fire::Suit { .. } if g.special == Special::Bomb => {
            // worth dropping only when it catches more enemies than friends
            let xy = crate::forces::hex_xy(b, u)?;
            let net: i64 = under_the_bombs(b, u, xy).map(|x| if b.units[x].team == m.team { -1 } else { 1 }).sum();
            (2 * n * net.max(0)) as f64
        }
        Fire::Suit { each, rack } => each as f64 * expected_cluster(b, n * rack.max(1)),
    })
}

/// An infantry unit's hit (TW pp.215, 218).
pub fn volley(b: &mut Battle, attacker: UnitId, target: UnitId, attack: &DeclaredAttack) {
    let w = attack.weapon;
    let g = gun(&b.units[attacker], w).expect("an infantry weapon").clone();
    let name = b.units[attacker].items[w].name.clone();
    let kind = ar::damage_type_for(b, attacker, w);
    let platoon = b.units[target].is_platoon();
    let n = g.salvo;
    if n < 1 {
        b.log(format!("    {} hit, but nobody is left who fired it.", name));
        return;
    }
    match g.fire {
        Fire::Volley { per, .. } => {
            let (hits, how) = cluster(b, n, 0, false);
            let close = b.units[attacker].infantry().is_some_and(|d| d.myomer) && crate::hex_share::together(b, attacker, target);
            let per = if close { per + 0.14 } else { per }; // triple-strength implants (IO p.81)
            let per = per + b.units[attacker].infantry().filter(|_| crate::hex_share::together(b, attacker, target)).map_or(0.0, |d| d.limbs()); // prosthetic weapons (IO p.84)
            let mut damage = (per * hits as f64).round() as i64;
            if b.units[attacker].infantry().is_none() {
                b.log(format!("    {} hit: one infantry weapon for {} (TW p.215).", name, damage));
            } else {
                b.log(format!("    {} hit: {} -> {} of {} troopers hit for {} (TW p.215).", name, how, hits, n, damage));
            }
            if g.weak && !platoon {
                b.log("      Such weapons only hurt conventional infantry: no damage (TW p.215).");
                return;
            }
            // riding beasts bite, butt and trample what is in their own hex, at their own level (TO:AUE pp.106-108)
            let beast = b.units[attacker].infantry().and_then(|d| d.beast).filter(|x| x.points + x.dice > 0 && crate::hex_share::together(b, attacker, target) && b.units[attacker].airborne() == b.units[target].airborne());
            if let Some(x) = beast {
                let more = if platoon { dice(b, x.dice) } else { x.points };
                b.log(format!("      The {}s add {}{} (TO:AUE p.108).", x.name.to_lowercase(), if platoon { format!("{}D6: ", x.dice) } else { String::new() }, more));
                damage += more;
            }
            if platoon {
                let walls = crate::hybrid_buildings::between(b, target);
                if let Some(w) = walls {
                    damage = crate::hybrid_buildings::through(damage as f64, w.share);
                    b.log(format!("      {} gets through the walls.", damage));
                }
                if g.against == "burst" && walls.is_none_or(|w| w.from_inside) {
                    let die = b.pick_number(6);
                    b.log(format!("      Burst fire on infantry: 1D6 {} more (TW p.215).", die));
                    damage += die;
                }
                let lost = numbed(b, target, damage as f64, g.flame || burns(&name));
                cull(b, target, lost, Count::Points, kind, "infantry fire");
            } else {
                ar::apply_groups(b, target, damage, VOLLEY_GROUP, kind, &attack.side, attack.cover, "");
            }
        }
        Fire::Suit { .. } if g.special == Special::Taser => {
            b.log(format!("    {} hit: trooper {}'s taser (TO:AUE pp.157-158).", name, n));
            if platoon {
                cull(b, target, 1.0, Count::Flat, kind, "a taser kills one trooper");
            } else {
                ar::resolve_hit(b, target, 1, kind, &attack.side, "", false, attack.cover, false);
                let turn = b.units[attacker].turn_number;
                crate::advanced_weapons::taser_hit(b, attacker, target, turn);
            }
            crate::advanced_weapons::taser_feedback(b, attacker, n as usize);
        }
        Fire::Suit { .. } if g.special == Special::Bomb => drop_bomb(b, attacker, attack.weapon, true),
        Fire::Suit { each, .. } if g.special == Special::PopUp => {
            let (hits, how) = cluster(b, n, 0, false);
            let loc = if b.units[target].vehicle().is_some() { "Front" } else { "Center Torso" };
            b.log(format!("    {} hit: {} -> {} of {} mines go off under the {} for {} each (TW p.229).", name, how, hits, n, loc, each));
            for _ in 0..hits {
                if b.is_destroyed(target) || b.units[target].locations[loc].destroyed {
                    break;
                }
                crate::damage_resolution::apply_damage(b, target, loc, crate::pyfmt::Num::I(each), "armor", kind);
                // each mine also rolls for a critical hit, whatever its damage did
                if !b.is_destroyed(target) && !b.units[target].locations[loc].destroyed {
                    crate::damage_resolution::check_critical(b, target, loc, false, 0);
                }
            }
        }
        Fire::Suit { each, rack: 0 } => {
            let (hits, how) = cluster(b, n, 0, false);
            b.log(format!("    {} hit: {} -> {} of {} suits hit for {} each (TW p.218).", name, how, hits, n, each));
            if platoon {
                let (against, each, hits) = behind_walls(b, target, g.against.clone(), each, hits);
                let (killed, count, said) = on_troopers(b, &against, each, hits);
                let killed = numbed(b, target, killed, g.flame || burns(&name));
                cull(b, target, killed, count, kind, &said);
                return;
            }
            for i in 1..=hits {
                ar::resolve_hit(b, target, each, kind, &attack.side, &format!("Hit {}/{}: ", i, hits), false, attack.cover, g.flame);
            }
        }
        Fire::Suit { each, rack } => {
            if platoon {
                let whole = n * rack * each;
                b.log(format!("    {} hit: {} {}, {} damage at most (TW p.216).", name, n * rack, if g.special == Special::Lbx { "pellets" } else { "missiles" }, whole));
                let (against, whole, _) = behind_walls(b, target, if g.special == Special::Lbx { "cluster" } else { "missile" }.to_string(), whole, 1);
                let (killed, count, said) = on_troopers(b, &against, whole, 1);
                cull(b, target, killed, count, kind, &said);
                return;
            }
            let engaged = [attack.ams, attack.apds].into_iter().flatten().count() as i64 + i64::from(attack.screen != 0);
            let (hits, how) = cluster(b, n * rack, engaged * crate::ams::CLUSTER_MODIFIER + g.spread, engaged > 0);
            b.log(format!("    {} hit: {}{} -> {} of {} {} connect ({} dmg).", name, how, if engaged > 0 { " (anti-missile fire)" } else { "" }, hits, n * rack, if g.special == Special::Lbx { "pellets" } else { "missiles" }, hits * each));
            ar::apply_groups(b, target, hits * each, if each > 1 { each } else { LRM_GROUP }, kind, &attack.side, attack.cover, "");
        }
    }
}

// ---- being hit: conventional infantry --------------------------------------------------------------------------------
/// How a number of losses was reached: that decides what a mechanized platoon makes of it (TW p.217).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Count {
    /// troopers killed by a weapon that is no infantry's and no burst-fire weapon: twice as many of a mechanized platoon
    Troopers,
    /// points of infantry or burst fire: a mechanized trooper takes two
    Points,
    /// counted already, whatever the ground and the platoon (infernos, TW p.142)
    Flat,
}

/// Is the platoon in the open: in ground that gives no to-hit modifier (TW p.216)?
fn in_the_open(b: &Battle, u: UnitId) -> bool {
    if b.units[u].airborne().is_some() {
        return true; // nothing covers it up there
    }
    if crate::hybrid_buildings::sheltered(b, u) {
        return false;
    }
    !crate::carriers::aboard(b, u) && b.units[u].hex.as_deref().and_then(|h| crate::hex_geometry::parse_hex_label(h).ok()).is_some_and(|xy| crate::los::target_hex_modifier(xy, &b.board).is_ok_and(|n| n == 0))
}

fn dice(b: &mut Battle, n: i64) -> i64 {
    (0..n).map(|_| b.pick_number(6)).sum()
}

/// (losses, how they count, the words for the log) of `shots` hits of a weapon of this class doing `damage` each (TW pp.216-217).
fn on_troopers(b: &mut Battle, against: &str, damage: i64, shots: i64) -> (f64, Count, String) {
    let part = |d: f64, more: i64| ((damage as f64 / d).ceil() as i64 + more) * shots;
    let times = if shots > 1 { format!("{} x ", shots) } else { String::new() };
    match against {
        "direct" => (part(10.0, 0) as f64, Count::Troopers, format!("{}{} damage / 10", times, damage)),
        "cluster" => (part(10.0, 1) as f64, Count::Troopers, format!("{}{} damage / 10 + 1", times, damage)),
        "pulse" => (part(10.0, 2) as f64, Count::Troopers, format!("{}{} damage / 10 + 2", times, damage)),
        "missile" => (part(5.0, 0) as f64, Count::Troopers, format!("{}{} damage / 5", times, damage)),
        "h" => {
            let n: i64 = (0..shots).map(|_| (b.pick_number(6) + 1) / 2).sum();
            (n as f64, Count::Points, format!("burst fire, {} x half of 1D6 = {}", shots, n))
        }
        "plasma" => {
            // as the big rifle does it, with a die of its own (MegaMek, Compute.directBlowInfantryDamage)
            let got = dice(b, shots);
            ((damage * shots + got) as f64, Count::Points, format!("plasma, {} x {} + {}D6 = {}", shots, damage, shots, damage * shots + got))
        }
        n => {
            let d = n.parse::<i64>().unwrap_or_else(|_| panic!("an unknown weapon class against infantry: {:?}", n));
            let got = dice(b, d * shots);
            (got as f64, Count::Points, format!("burst fire, {}D6 = {}", d * shots, got))
        }
    }
}

fn expected_on_troopers(against: &str, damage: f64, shots: f64) -> (f64, Count) {
    let part = |d: f64, more: f64| ((damage / d).ceil() + more) * shots;
    match against {
        "direct" => (part(10.0, 0.0), Count::Troopers),
        "cluster" => (part(10.0, 1.0), Count::Troopers),
        "pulse" => (part(10.0, 2.0), Count::Troopers),
        "missile" => (part(5.0, 0.0), Count::Troopers),
        "h" => (2.0 * shots, Count::Points),
        "plasma" => ((damage + 3.5) * shots, Count::Points),
        n => (3.5 * n.parse::<f64>().unwrap_or(0.0) * shots, Count::Points),
    }
}

/// Pain shunts halve what fire does: flamers, plasma and Firedrakes (IO p.77; TO:AR p.171 lists them).
fn numbed(b: &mut Battle, u: UnitId, n: f64, fire: bool) -> f64 {
    if !fire || !b.units[u].infantry().is_some_and(|d| d.shunt) {
        return n;
    }
    b.log(format!("      Pain shunts: half of {}, rounded down (IO p.77).", n));
    (n / 2.0).floor()
}

fn burns(name: &str) -> bool {
    let n = name.to_uppercase();
    ["FLAMER", "PLASMA", "FIREDRAKE"].iter().any(|k| n.contains(k))
}

/// Strikes the losses off a platoon: twice as many in the open, divided by its armor kit, and what its vehicles make of them (TW pp.216-217; TO:AUE p.129).
pub fn cull(b: &mut Battle, u: UnitId, n: f64, count: Count, kind: DamageType, why: &str) {
    let open = count != Count::Flat && in_the_open(b, u);
    let d = b.units[u].infantry().expect("a platoon");
    let (divisor, mechanized, dented) = (if count == Count::Flat { 1.0 } else { d.divisor }, d.mechanized.is_some() && count != Count::Flat, d.dented);
    let mut lost = if open { 2.0 * n } else { n };
    lost = (lost / divisor).ceil();
    let mut said = why.to_string();
    if open {
        said += ", x2 in the open";
    }
    if divisor != 1.0 {
        said += &format!(", / {} for its armor", divisor);
    }
    let mut lost = lost as i64;
    if mechanized && count == Count::Troopers {
        lost *= 2;
        said += ", x2 mechanized";
    } else if mechanized {
        let points = lost + i64::from(dented);
        lost = points / 2;
        b.units[u].infantry_mut().unwrap().dented = points % 2 == 1;
        said += ", two a mechanized trooper";
    }
    b.log(format!("      {}: {} (TW pp.215-217).", b.units[u].name_of(), said));
    infantry::lose(b, u, lost, kind);
}

/// A blow of `damage` that struck its carrier (TW p.194): what a direct-fire weapon does to a platoon, its armor counted; nobody is in the open there.
pub fn blow_inside(b: &mut Battle, u: UnitId, damage: i64, kind: DamageType) {
    let divisor = b.units[u].infantry().expect("a platoon").divisor;
    cull(b, u, ((damage as f64 / 10.0).ceil() / divisor).ceil(), Count::Flat, kind, &format!("{} damage / 10", damage));
}

/// A 'Mech's or vehicle's weapon hits a conventional platoon: no cluster roll, no location. True when that was all.
pub fn on_platoon(b: &mut Battle, attacker: UnitId, target: UnitId, attack: &DeclaredAttack, plan: &ShotPlan) {
    let w = attack.weapon;
    let name = b.units[attacker].items[w].name.clone();
    let kind = ar::damage_type_for(b, attacker, w);
    if fire_modes::is_inferno(plan) {
        let col = fire_modes::column(b, attacker, w, plan).unwrap_or(1);
        let modifier = fire_modes::cluster_modifier(b, attacker, w, plan);
        let (hits, how) = cluster(b, col, modifier, false);
        b.log(format!("    {} infernos hit: {} -> {} missiles, 3 troopers each (TW p.142).", name, how, hits));
        let hits = crate::hybrid_buildings::between(b, target).map_or(hits, |w| crate::hybrid_buildings::through(hits as f64, w.share));
        cull(b, target, 3.0 * hits as f64, Count::Flat, DamageType::Hazard, "infernos");
        return;
    }
    let cn = crate::weapon_rules::canonical_name(b, attacker, w);
    if cn.contains("TASER") {
        b.log(format!("    {} hit (TO:AUE p.157).", name));
        cull(b, target, 1.0, Count::Flat, kind, "a taser kills one trooper");
        return;
    }
    if cn.contains("PLASMACANNON") || cn.contains("PLASMARIFLE") {
        // its own damage against infantry, not cut down by its type (TW pp.139-140)
        let (own, d) = if cn.contains("RIFLE") { (b.units[attacker].items[w].damage_per_shot.unwrap_or(0), 2) } else { (0, 3) };
        let rolled = dice(b, d);
        b.log(format!("    {} hit: {}{}D6 ({}) on infantry (TW pp.139-140).", name, if own > 0 { format!("{} + ", own) } else { String::new() }, d, rolled));
        let got = crate::hybrid_buildings::between(b, target).map_or(own + rolled, |w| crate::hybrid_buildings::through((own + rolled) as f64, w.share));
        let lost = numbed(b, target, got as f64, true);
        cull(b, target, lost, Count::Points, kind, "plasma");
        return;
    }
    let per = fire_modes::damage_per(b, attacker, w, plan).unwrap_or(0);
    let col = fire_modes::column(b, attacker, w, plan);
    if per == 0 {
        b.log(format!("    {} hit - no damage to infantry.", name));
        return;
    }
    let (against, damage, shots) = class_of(b, attacker, w, per, col);
    b.log(format!("    {} hit for {}.", name, damage * shots));
    let (against, damage, shots) = behind_walls(b, target, against, damage, shots);
    let (killed, count, said) = on_troopers(b, &against, damage, shots);
    let killed = numbed(b, target, killed, burns(&name));
    cull(b, target, killed, count, kind, &said);
}

/// (class, damage, hits) of an attack on a platoon once the walls of its building have taken their part (hybrid_buildings.rs): from outside a burst-fire
/// weapon does its ordinary damage and no dice (TW p.172); inside, battle armor's keeps all of them (the owner, 2026-12-23: "Full damage, still a +2 to hit").
fn behind_walls(b: &mut Battle, target: UnitId, against: String, damage: i64, shots: i64) -> (String, i64, i64) {
    let Some(w) = crate::hybrid_buildings::between(b, target) else { return (against, damage, shots) };
    let burst = bursts(&against);
    if burst && w.from_inside {
        return (against, damage, shots);
    }
    let got = crate::hybrid_buildings::through((damage * shots) as f64, w.share);
    b.log(format!("      {} of {} gets through the walls.", got, damage * shots));
    (if burst { "direct".to_string() } else { against }, got, 1)
}

/// (class, damage, hits) of a big weapon against conventional infantry: a machine gun array's guns all hit and roll their own dice (TW p.137).
fn class_of(b: &mut Battle, attacker: UnitId, w: ItemId, per: i64, col: Option<i64>) -> (String, i64, i64) {
    let array = crate::weapon_profiles::is_mga(b, attacker, w);
    let item = &b.units[attacker].items[w];
    class_by(&item.name, item.damage_type.as_deref() == Some("Missile"), per, col, array)
}

fn class_by(name: &str, missile: bool, per: i64, col: Option<i64>, array: bool) -> (String, i64, i64) {
    let class = infantry::against(name).to_string();
    if class == "h" || class.parse::<i64>().is_ok() {
        return (class, per, if array { col.unwrap_or(1) } else { 1 });
    }
    let whole = per * col.unwrap_or(1);
    let class = if missile { "missile".to_string() } else if col.is_some() { "cluster".to_string() } else if class == "cluster" { "direct".to_string() } else { class };
    (class, whole, 1)
}

// ---- being hit: any infantry ------------------------------------------------------------------------------------------
/// One hit, group or blow of `damage` on an infantry unit: `attack_resolution::resolve_hit`. Returns the location.
pub fn struck(b: &mut Battle, u: UnitId, damage: i64, kind: DamageType, tag: &str, heat: bool) -> Option<String> {
    if damage <= 0 || b.is_destroyed(u) {
        return None;
    }
    if !b.units[u].is_platoon() && crate::hybrid_buildings::held_up(b, u, damage, kind) {
        return Some(infantry::suit_name(1)); // (dealt out when the whole attack is in, hybrid_buildings.rs)
    }
    if b.units[u].is_platoon() {
        cull(b, u, (damage as f64 / 10.0).ceil(), Count::Troopers, kind, &format!("{} damage / 10", damage));
        return Some(infantry::PLATOON.to_string());
    }
    let t = victim(b, u)?;
    let d = b.units[u].infantry().unwrap();
    let points = if heat && d.fireproof { damage / 2 } else { damage };
    b.log(format!("      {}trooper {} of {} is hit (TW p.219){}.", tag, t, b.units[u].name_of(), if points != damage { ", its fire-resistant armor halves it" } else { "" }));
    infantry::hurt_suit(b, u, t, points, kind);
    Some(infantry::suit_name(t))
}

/// A ProtoMech's frenzy and a prone 'Mech's thrashing at a platoon: a trooper a point (TW pp.187, 216; the table of p.216 leaves thrashing out).
pub fn frenzied(b: &mut Battle, u: UnitId, damage: i64, what: &str) {
    cull(b, u, damage as f64, Count::Points, DamageType::Physical, &format!("{} damage of a {}", damage, what));
}

/// Takes a suit out for the rest of the battle: this one if it still lives, or any.
pub fn suit_out(b: &mut Battle, u: UnitId, which: Option<usize>) {
    let t = match which {
        Some(t) => Some(t).filter(|t| infantry::suit_alive(&b.units[u], *t)),
        None => victim(b, u),
    };
    if let Some(t) = t {
        infantry::hurt_suit(b, u, t, 1000, DamageType::Hazard);
    }
}

/// A trooper alive and not struck by this attack yet, at random; once all have been, anybody alive.
fn victim(b: &mut Battle, u: UnitId) -> Option<usize> {
    let d = b.units[u].infantry()?;
    let up: Vec<usize> = (1..=d.strength as usize).filter(|t| infantry::suit_alive(&b.units[u], *t)).collect();
    let mut pool: Vec<usize> = up.iter().copied().filter(|t| !d.struck.contains(t)).collect();
    if pool.is_empty() {
        b.units[u].infantry_mut().unwrap().struck.clear();
        pool = up;
    }
    if pool.is_empty() {
        return None;
    }
    let t = if pool.len() == 1 { pool[0] } else { pool[b.pick_number(pool.len() as i64) as usize - 1] };
    b.units[u].infantry_mut().unwrap().struck.push(t);
    Some(t)
}

/// A new attack begins: its groups may strike anybody again.
pub fn new_attack(b: &mut Battle, u: UnitId) {
    if let Some(d) = b.units[u].infantry_mut() {
        d.struck.clear();
    }
    crate::proto::new_attack(b, u);
}

/// A blast of `damage`: a platoon loses two troopers a point, battle armor takes it on every trooper (TW pp.216, 219).
pub fn blast(b: &mut Battle, u: UnitId, damage: i64) {
    let walls = b.buildings.walls.take(); // (no wall keeps out a blast, hybrid_buildings.rs)
    blast_on(b, u, damage);
    b.buildings.walls = walls;
}

fn blast_on(b: &mut Battle, u: UnitId, damage: i64) {
    if b.units[u].is_platoon() && crate::hybrid_buildings::sheltered(b, u) {
        // "Give it all to them.  But not doubled." (the owner, 2026-12-23)
        let divisor = b.units[u].infantry().unwrap().divisor;
        b.log(format!("      {}: {} area-effect damage inside a building, a trooper a point{}.", b.units[u].name_of(), damage, if divisor != 1.0 { format!(", / {} for its armor", divisor) } else { String::new() }));
        infantry::lose(b, u, (damage as f64 / divisor).ceil() as i64, DamageType::AreaEffect);
        return;
    }
    if b.units[u].is_platoon() {
        cull(b, u, 2.0 * damage as f64, Count::Troopers, DamageType::AreaEffect, &format!("{} area-effect damage x 2", damage));
        return;
    }
    for t in 1..=b.units[u].infantry().unwrap().strength as usize {
        if infantry::suit_alive(&b.units[u], t) {
            infantry::hurt_suit(b, u, t, damage, DamageType::AreaEffect);
        }
    }
}

/// Inferno missiles on battle armor: every third of the turn kills a trooper, unless the armor resists fire (TW p.142).
pub fn infernos_on_suits(b: &mut Battle, u: UnitId, missiles: i64) {
    let d = b.units[u].infantry_mut().expect("battle armor");
    if d.fireproof {
        b.log("      Its armor resists fire: the infernos do nothing (TW p.228).");
        return;
    }
    let before = d.burning / 3;
    d.burning += missiles;
    let killed = d.burning / 3 - before;
    b.log(format!("      {} inferno missiles: {} trooper{} killed (one for every third missile of the turn, TW p.142).", missiles, killed, if killed == 1 { "" } else { "s" }));
    for _ in 0..killed {
        let Some(t) = victim(b, u) else { return };
        infantry::hurt_suit(b, u, t, 1000, DamageType::Hazard);
    }
}

/// Minesweeping engineers in a hex with another side's mines, and told to clear them (they are, unless a person says not).
fn clearing(b: &Battle, u: UnitId) -> bool {
    let m = &b.units[u];
    let told_not = m.side_name.as_ref().and_then(|n| b.player.unit(n)).and_then(|c| c.sweep) == Some(false);
    !told_not && m.infantry().is_some_and(|d| d.has("sweeper")) && b.minefields.iter().any(|f| Some(f.hex.as_str()) == m.hex.as_deref() && f.clusters > 0 && m.team.as_deref() != Some(f.owner.as_str()))
}

/// The gear that acts at the end of the attacks: the mine clearing (9+ clears, 3 or less sets the field off: TO:AUE p.153), the gas effusers against
/// enemy platoons in the hex (IO pp.79-80) and the suicide implants a person fires (IO p.83).
fn specialists(b: &mut Battle, u: UnitId) {
    if b.is_destroyed(u) || silent(&b.units[u]).is_some() {
        return;
    }
    let Some(d) = b.units[u].infantry() else { return };
    if d.gear.is_empty() {
        return;
    }
    let (pheromone, toxin, suicide) = (d.has("pheromone"), d.has("toxin"), d.has("suicide"));
    let name = b.units[u].name_of();
    let Some(hex) = b.units[u].hex.clone() else { return };
    if clearing(b, u) {
        let team = b.units[u].team.clone();
        let fields: Vec<usize> = (0..b.minefields.len()).filter(|&i| b.minefields[i].hex == hex && team.as_deref() != Some(b.minefields[i].owner.as_str()) && b.minefields[i].clusters > 0).collect();
        for i in fields.into_iter().rev() {
            let roll = b.roll_2d6();
            let said = if roll >= 9 { "cleared" } else if roll <= 3 { "it goes off" } else { "it stays" };
            b.log(format!("  [End] {} works on the minefield at {}: needs 9, rolled {} - {} (TO:AUE p.153).", name, hex, roll, said));
            if roll >= 9 {
                b.minefields.remove(i);
            } else if roll <= 3 {
                crate::hex_munitions::set_off(b, u, i);
            }
        }
    }
    let near: Vec<UnitId> = (0..b.units.len()).filter(|&v| v != u && b.units[v].team != b.units[u].team && !b.is_destroyed(v) && b.units[v].is_platoon() && crate::hex_share::together(b, u, v)).collect();
    for v in near {
        if pheromone && !b.units[v].infantry().is_some_and(|d| d.has("impaired")) {
            let (roll, need) = (b.roll_2d6(), b.units[u].gunnery);
            b.log(format!("  [End] {}'s pheromones reach {}: needs {}, rolled {} (IO p.80).", name, b.units[v].name_of(), need, roll));
            if roll >= need {
                b.units[v].infantry_mut().unwrap().gear.push("impaired".into());
                b.log(format!("      {} is impaired: +1 on all it does from here on.", b.units[v].name_of()));
            }
        }
        if toxin {
            let (roll, need) = (b.roll_2d6(), b.units[u].gunnery);
            let damage = (0.25 * alive(b, u) as f64).round();
            b.log(format!("  [End] {}'s toxin reaches {}: needs {}, rolled {} (IO p.80).", name, b.units[v].name_of(), need, roll));
            if roll >= need && damage >= 1.0 {
                cull(b, v, damage, Count::Points, DamageType::AreaEffect, "toxin");
            }
        }
    }
    if suicide && b.units[u].side_name.as_ref().and_then(|n| b.player.unit(n)).and_then(|c| c.implants) == Some(true) {
        let n = alive(b, u);
        let damage = (0.57 * n as f64).round() as i64;
        b.log(format!("  [End] {} fires its suicide implants: {} troopers, {} area-effect damage to everything in the hex (IO p.83).", name, n, damage));
        let others: Vec<UnitId> = (0..b.units.len()).filter(|&v| v != u && !b.is_destroyed(v) && b.units[v].hex.as_deref() == Some(hex.as_str()) && !b.units[v].aloft()).collect();
        cull(b, u, n as f64, Count::Troopers, DamageType::AreaEffect, "suicide implants");
        for v in others {
            ar::resolve_area(b, v, damage, "front", ar::Cover::No);
        }
    }
}

fn alive(b: &Battle, u: UnitId) -> i64 {
    infantry::alive(&b.units[u])
}

/// The turn ends.
pub fn end_turn(b: &mut Battle, u: UnitId) {
    specialists(b, u);
    let turn = b.units[u].turn_number;
    infantry::end_packs(b, u);
    if b.units[u].infantry().and_then(|d| d.feedback).is_some_and(|t| turn >= t) {
        b.units[u].infantry_mut().unwrap().feedback = None;
        b.log(format!("  [End] {}: its taser's feedback ends.", b.units[u].name_of()));
    }
    if let Some(d) = b.units[u].infantry_mut() {
        d.burning = 0;
        d.struck.clear();
    }
}

/// Infantry thrown into a hex two or more levels lower (TW p.151): dice for every two levels, or part of two.
pub fn drop_down(b: &mut Battle, u: UnitId, levels: i64) {
    if levels < 2 {
        return;
    }
    let twos = (levels + 1) / 2;
    let d = b.units[u].infantry().expect("infantry");
    if d.suits {
        b.log(format!("    {} falls {} levels: {} damage to every trooper (TW p.151).", b.units[u].name_of(), levels, twos));
        blast(b, u, twos);
        return;
    }
    let n = if d.mechanized.is_some() || b.units[u].base_jump_mp > 0 { 1 } else if d.motorized { 2 } else { 3 };
    let hurt = dice(b, n * twos);
    b.log(format!("    {} falls {} levels: {}D6 = {} (TW p.151).", b.units[u].name_of(), levels, n * twos, hurt));
    infantry::lose(b, u, hurt, DamageType::Impact);
}

/// What a blow of `damage` is worth to a bot, as a share of that damage (`worth`).
pub fn blow_worth(b: &Battle, target: UnitId, damage: f64) -> f64 {
    let d = b.units[target].infantry().expect("a platoon");
    let n = (damage / 10.0).ceil() * if in_the_open(b, target) { 2.0 } else { 1.0 } / d.divisor * if d.mechanized.is_some() { 2.0 } else { 1.0 };
    if damage > 0.0 { n.min(infantry::alive(&b.units[target]) as f64) / damage } else { 1.0 }
}

// ---- what the bots make of it ------------------------------------------------------------------------------------------
/// What a unit of infantry has left to lose, in the coin of `worth`: troopers, or the suits' armor and the men in them.
pub fn life(m: &Mech) -> f64 {
    m.locations.values().filter(|l| !l.destroyed).map(|l| l.armor.f() + l.structure.f()).sum()
}

/// How much more or less than its expected damage a hit with this weapon takes from an infantry target; 1 for any other target.
pub fn worth(b: &Battle, attacker: UnitId, w: ItemId, target: UnitId) -> f64 {
    // (HYBRID_BUILDINGS: the walls round it take their part, though not of a blast)
    let share = crate::hybrid_buildings::walls(b, attacker, target).filter(|_| !area(&b.units[attacker].items[w].name));
    worth_through(b, attacker, w, target, share.is_some_and(|s| !s.1)) * share.map_or(1.0, |s| s.0)
}

/// An artillery cannon, by its name (`weapon_profiles::is_art_cannon`).
fn area(name: &str) -> bool {
    let n: String = name.to_uppercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    n.ends_with("CANNON") && ["THUMPER", "SNIPER", "LONGTOM"].iter().any(|k| n.contains(k))
}

fn worth_through(b: &Battle, attacker: UnitId, w: ItemId, target: UnitId, from_outside: bool) -> f64 {
    let Some(d) = b.units[target].infantry() else { return 1.0 };
    let (suits, divisor, mechanized) = (d.suits, d.divisor, d.mechanized.is_some());
    let usual = crate::expected_damage::expected_damage_per_hit(b, attacker, w, 0).map_or(0.0, |n| n.f());
    if usual <= 0.0 {
        return 1.0;
    }
    if suits {
        // more than one trooper can take is lost
        let all = infantry::alive(&b.units[target]).max(1) as f64;
        let each = life(&b.units[target]) / all;
        let one = match gun(&b.units[attacker], w).map(|g| &g.fire) {
            Some(Fire::Volley { .. }) => VOLLEY_GROUP as f64,
            Some(Fire::Suit { each, .. }) => *each as f64,
            None => if crate::weapon_rules::is_cluster(b, attacker, w) { 5.0_f64.min(usual) } else { usual },
        };
        return (one.min(each) / one).min(1.0);
    }
    let own = gun(&b.units[attacker], w).cloned();
    let (killed, count) = match &own {
        Some(Gun { fire: Fire::Volley { per, .. }, against, .. }) => {
            let n = infantry::firing(&b.units[attacker], own.as_ref().unwrap());
            (per * expected_cluster(b, n) + if against == "burst" && !from_outside { 3.5 } else { 0.0 }, Count::Points)
        }
        Some(Gun { fire: Fire::Suit { each, rack: 0 }, against, .. }) => {
            let n = infantry::firing(&b.units[attacker], own.as_ref().unwrap());
            expected_on_troopers(plain(against, from_outside), *each as f64, expected_cluster(b, n))
        }
        Some(Gun { special: Special::Taser, .. }) => (1.0, Count::Flat),
        Some(Gun { fire: Fire::Suit { each, rack }, .. }) => expected_on_troopers("missile", (each * rack * infantry::firing(&b.units[attacker], own.as_ref().unwrap())) as f64, 1.0),
        None => {
            let item = &b.units[attacker].items[w];
            let col = if crate::weapon_rules::is_cluster(b, attacker, w) { item.rack_size } else { None };
            let (class, damage, shots) = class_by(&item.name, item.damage_type.as_deref() == Some("Missile"), item.damage_per_shot.unwrap_or(0), col, item.name.contains("Array"));
            expected_on_troopers(plain(&class, from_outside), damage as f64, shots as f64)
        }
    };
    let mut n = killed * if in_the_open(b, target) { 2.0 } else { 1.0 } / divisor;
    if mechanized {
        n *= if count == Count::Troopers { 2.0 } else { 0.5 };
    }
    n.min(infantry::alive(&b.units[target]) as f64) / usual
}

/// A burst-fire weapon does its ordinary damage through a building's wall (`behind_walls`).
fn plain(against: &str, from_outside: bool) -> &str {
    if from_outside && bursts(against) { "direct" } else { against }
}

/// Is this class of weapon one that rolls dice against infantry?
fn bursts(against: &str) -> bool {
    !matches!(against, "direct" | "cluster" | "pulse" | "missile" | "plasma")
}

/// What an infantry weapon does to a building it hits: every trooper's shot strikes it, as every missile of a rack does ("Let them hit.  We'll just follow
/// core rules cluster damage.", the owner, 2026-12-23). None for any other weapon.
pub fn on_a_building(b: &Battle, u: UnitId, w: ItemId) -> Option<i64> {
    let g = gun(&b.units[u], w)?;
    let n = infantry::firing(&b.units[u], g);
    Some(match &g.fire {
        Fire::Volley { per, .. } => (per * n as f64 + 0.5).floor() as i64,
        Fire::Suit { each, rack } => each * n * (*rack).max(1),
    })
}

/// (chance, location) of a hit: any living suit alike, or the platoon.
pub fn spread(m: &Mech) -> Vec<(f64, &'static str)> {
    const SUITS: [&str; 6] = ["Trooper 1", "Trooper 2", "Trooper 3", "Trooper 4", "Trooper 5", "Trooper 6"];
    if m.is_platoon() {
        return vec![(1.0, infantry::PLATOON)];
    }
    let up: Vec<&'static str> = SUITS.into_iter().filter(|s| m.locations.get(*s).is_some_and(|l| !l.destroyed)).collect();
    up.iter().map(|s| (1.0 / up.len() as f64, *s)).collect()
}
