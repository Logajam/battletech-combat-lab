//! C3 NETWORKS (backlog N6; the owner, 2026-11-20: "C3 Networks. I think we can wire this in. ... setting up the network will
//! have to be part of that configuration window. Note that connecting to a network increases a units BV."). Rust only.
//!
//! THE RULES (Core Rulebook):
//!   p.198 C3 COMPUTER: a networked 'Mech takes its RANGE MODIFIER from the distance between the target and the closest
//!     network member that can see it (levels ignored). Only the range modifier changes: minimum and maximum range, line of
//!     sight and everything else that reads the attacker's own distance stay as they are. Only units on the board count;
//!     a network needs its Master: when the Master is destroyed the network it runs is disabled. C3 does not help indirect
//!     fire (p.70). A unit belongs to one network.
//!   p.198 DESIGNATING: a Master controls one to three Slaves, or one to three Masters (never both): a lance network of up to
//!     4, and a company Master over up to three lance Masters, at most 12 'Mechs. Slaves may all be Masters instead.
//!   p.199 ECM: if the attacker, the closest member or that unit's Master stands within 6 hexes (p.200) of hostile ECM, an
//!     attack whose range bracket C3 improved by one (two) brackets takes +1 (+2); a network uses an undegraded member when
//!     it can; a Master in hostile ECM degrades all its Slaves. STEALTH: a unit with an active stealth system other than the
//!     Chameleon LPS is cut off from its network. C3 BOOSTED: only Angel ECM degrades it. C3i: no Master; up to six
//!     'Mechs, every one alike; for ECM every member counts as a Slave.
//!   p.220 BATTLE VALUE: each unit of a network costs +10% for a two-unit network, +5% for each unit beyond (at most +40%),
//!     and a Boosted member +5% more.
//! HOW IT RUNS HERE. The setup names each unit's link (a FORCES entry's "c3": {"parent": "<side name>"} for C3 Master /
//! Slave, {"net": "<name>"} for C3i; the Combat Lab's Configure team window writes them). A link the rules do not allow is
//! dropped with a log line when the battle starts (`check_networks`). An attack asks `best` for the closest member's
//! distance (attack_resolution's Adjuster turns it into the range change and the ECM penalty). NOT BUILT: the C3 Master's
//! TAG function (p.199), the C3 Emergency Master and the remote sensors (TO:AUE).
use crate::battle::{Battle, UnitId};
use crate::los::hex_distance;

/// Hostile ECM's effect radius (p.200).
pub const ECM_RADIUS: i64 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Master { boosted: bool },
    Slave { boosted: bool },
    C3i,
    /// Nova CEWS (Interstellar Operations): C3i rules, at most three units, only a hostile Nova's ECM degrades it.
    Nova,
}

fn norm(s: &str) -> String {
    s.to_uppercase().replace([' ', '-', '_'], "")
}

/// The working C3 a 'Mech carries (destroyed equipment drops out). A 'Mech with both a Master and a Slave uses the Master
/// when the setup gives it Slaves, else the Slave (p.198: one of them is designated at the start).
pub fn kind_of(b: &Battle, u: UnitId) -> Option<Kind> {
    let m = &b.units[u];
    // a squad of fewer than three troopers loses its C3 (TO:AUE p.110)
    if m.infantry().is_some() && crate::infantry::alive(m) < 3 {
        return None;
    }
    let dead = crate::electronics::dead(m);
    let mut master = None;
    let mut slave = None;
    let mut c3i = false;
    let mut em = false;
    for (id, e) in m.items.iter().enumerate() {
        if dead.contains(&id) {
            continue;
        }
        let n = norm(e.canonical.as_deref().unwrap_or(&e.name));
        if n.contains("C3I") || n.contains("IMPROVEDC3") {
            c3i = true;
        } else if n.contains("C3MASTER") || n.contains("C3COMPUTER[MASTER]") {
            master = Some(n.contains("BOOSTED"));
        } else if n.contains("C3EMERGENCYMASTER") {
            // TO:AUE p.110: duplicates a Slave until it takes over as Master (c3em.rs)
            slave = Some(false);
            em = true;
        } else if n.contains("C3SLAVE") || n.contains("C3BOOSTEDSYSTEMSLAVE") || n.contains("C3COMPUTER[SLAVE]") {
            slave = Some(n.contains("BOOSTED"));
        }
    }
    if c3i {
        return Some(Kind::C3i);
    }
    // a Nova CEWS is the unit's network when it is in a Nova network, or when it has no other C3
    if crate::equipment_systems::nova_in_use(m).is_some() && (m.c3_net.is_some() || (master.is_none() && slave.is_none())) {
        return Some(Kind::Nova);
    }
    if em && master.is_none() && crate::c3em::is_active(b, u) {
        return Some(Kind::Master { boosted: false });
    }
    let name = m.side_name.clone();
    let has_children = name.is_some() && b.units.iter().any(|o| o.team == m.team && o.c3_parent == name);
    match (master, slave) {
        (Some(bm), Some(_)) if has_children => Some(Kind::Master { boosted: bm }),
        (Some(bm), None) => Some(Kind::Master { boosted: bm }),
        (_, Some(bs)) => Some(Kind::Slave { boosted: bs }),
        _ => None,
    }
}

fn unit_named(b: &Battle, team: &Option<String>, name: &str) -> Option<UnitId> {
    (0..b.units.len()).find(|&o| b.units[o].team == *team && b.units[o].side_name.as_deref() == Some(name))
}

/// How many working C3 Master computers a unit carries (a company Master often carries two: one for its company, one for its own lance).
pub fn master_computers(b: &Battle, u: UnitId) -> u32 {
    let m = &b.units[u];
    let dead = crate::electronics::dead(m);
    m.items.iter().enumerate().filter(|(id, _)| !dead.contains(id)).filter(|(_, e)| {
        let n = norm(e.canonical.as_deref().unwrap_or(&e.name));
        !n.contains("C3I") && !n.contains("EMERGENCY") && (n.contains("C3MASTER") || n.contains("C3COMPUTER[MASTER]"))
    }).count() as u32
}

/// THE C3 TREE RULES, on bare data (p.198-199; the Combat Lab's network editor asks the same question). `is_master[u]`: the unit
/// acts as a Master (it carries one and has children, or no Slave); `computers[u]`: the Master computers it carries; `parent[u]`:
/// the unit that controls it. Returns each link the rules refuse (unit, reason) and clears it from `parent`, in unit order.
///   * a Master controls one to three Slaves OR one to three Masters, never both - unless it carries two Master computers, one
///     for each job (the company Master that also runs its own lance: Core diagrams "MM"). Each spare computer is one more lance of
///     its own (the owner, 2026-12-09: a ghost lance leader for each spare Master): a unit with k computers holds up to 3(k-1) Slaves and
///     2k+1 Masters (3-(k-1) lance Masters of the company plus 3 leaf Masters in each of its own lances);
///   * a company has two levels, except that a lance's Slaves may ALL be replaced by Masters ("All-C3 Master Network"): such a
///     Master is a leaf, one level below its lance Master, and has no units of its own;
///   * a network never holds more than 12 'Mechs.
pub fn illegal_links(is_master: &[bool], computers: &[u32], parent: &mut [Option<usize>]) -> Vec<(usize, String)> {
    let n = parent.len();
    let mut out = Vec::new();
    let depth_above = |parent: &[Option<usize>], mut x: usize| {
        let mut d = 0;
        while let Some(p) = parent[x] {
            d += 1;
            x = p;
            if d > n {
                break;
            }
        }
        d
    };
    for u in 0..n {
        let Some(p) = parent[u] else { continue };
        let kids: Vec<usize> = (0..n).filter(|&o| parent[o] == Some(p)).collect();
        let rank = kids.iter().position(|&o| o == u).unwrap_or(0);
        let masters_before = kids[..rank].iter().filter(|&&o| is_master[o]).count();
        let slaves_before = rank - masters_before;
        let mixed = kids[..rank].iter().any(|&o| is_master[o] != is_master[u]);
        let has_kids = (0..n).any(|o| parent[o] == Some(u));
        let why = if p == u {
            Some("a unit cannot link to itself".to_string())
        } else if !is_master[p] {
            Some("it carries no C3 Master".to_string())
        } else if computers[p] >= 2 && (if is_master[u] { masters_before >= 2 * computers[p] as usize + 1 } else { slaves_before >= 3 * (computers[p] as usize - 1) }) || computers[p] < 2 && rank >= 3 {
            Some("it already controls three units".to_string())
        } else if computers[p] < 2 && mixed {
            Some("a Master cannot control Masters and Slaves at once".to_string())
        } else if is_master[u] && depth_above(parent, p) >= 1 && (has_kids || depth_above(parent, p) >= 2) {
            Some("a company network has only two levels (a lance may be all Masters, but those have no units of their own)".to_string())
        } else {
            // the whole tree, counting this unit once
            let mut top = p;
            while let Some(q) = parent[top] {
                top = q;
                if top == u {
                    break;
                }
            }
            let mut seen = vec![top];
            let mut i = 0;
            while i < seen.len() {
                for o in 0..n {
                    if parent[o] == Some(seen[i]) && o <= u && !seen.contains(&o) {
                        seen.push(o);
                    }
                }
                i += 1;
            }
            if top == u { Some("a link loop".to_string()) } else if seen.len() > 12 { Some("a C3 network holds at most 12 'Mechs".to_string()) } else { None }
        };
        if let Some(w) = why {
            parent[u] = None;
            out.push((u, w));
        }
    }
    out
}

/// The battle start: every link the rules do not allow is dropped, with the reason in the log (p.198).
pub fn check_networks(b: &mut Battle) {
    let n = b.units.len();
    // a link must name a unit of its own team that can hold it; the tree rules then run on the resolved links
    let mut parent: Vec<Option<usize>> = vec![None; n];
    for u in 0..n {
        let name = b.units[u].side_name.clone().unwrap_or_default();
        let Some(pname) = b.units[u].c3_parent.clone() else { continue };
        let why = match (kind_of(b, u), unit_named(b, &b.units[u].team.clone(), &pname)) {
            (None, _) | (Some(Kind::C3i), _) => Some("it carries no C3 Master or Slave".to_string()),
            (_, None) => Some(format!("there is no {} on its team", pname)),
            (_, Some(p)) => {
                parent[u] = Some(p);
                None
            }
        };
        if let Some(why) = why {
            b.log(format!("  [C3] {}: link to {} dropped - {} (p.198).", name, pname, why));
            b.units[u].c3_parent = None;
        }
    }
    let is_master: Vec<bool> = (0..n).map(|u| matches!(kind_of(b, u), Some(Kind::Master { .. }))).collect();
    let computers: Vec<u32> = (0..n).map(|u| master_computers(b, u)).collect();
    for (u, why) in illegal_links(&is_master, &computers, &mut parent) {
        let name = b.units[u].side_name.clone().unwrap_or_default();
        let pname = b.units[u].c3_parent.clone().unwrap_or_default();
        b.log(format!("  [C3] {}: link to {} dropped - {} (p.198).", name, pname, why));
        b.units[u].c3_parent = None;
    }
    for u in 0..n {
        let name = b.units[u].side_name.clone().unwrap_or_default();
        if b.units[u].c3_net.is_some() && !matches!(kind_of(b, u), Some(Kind::C3i) | Some(Kind::Nova)) {
            b.log(format!("  [C3] {}: C3i network dropped - it carries no C3i computer or Nova CEWS (p.199).", name));
            b.units[u].c3_net = None;
        }
    }
    // a C3i network holds at most six (p.199): the seventh and later are left out
    let mut counts: Vec<(Option<String>, String, usize)> = Vec::new();
    for u in 0..b.units.len() {
        let Some(net) = b.units[u].c3_net.clone() else { continue };
        let team = b.units[u].team.clone();
        let n = match counts.iter_mut().find(|(t, x, _)| *t == team && *x == net) {
            Some(c) => {
                c.2 += 1;
                c.2
            }
            None => {
                counts.push((team, net, 1));
                1
            }
        };
        let limit = if kind_of(b, u) == Some(Kind::Nova) { 3 } else { 6 };
        if n > limit {
            let name = b.units[u].side_name.clone().unwrap_or_default();
            b.log(format!("  [C3] {}: left out of C3i network {} - a C3i network holds six (p.199).", name, b.units[u].c3_net.clone().unwrap()));
            b.units[u].c3_net = None;
        }
    }
}

/// The units of `u`'s configured network (whatever their state): the tree its C3 links make, or its C3i network.
pub fn configured_network(b: &Battle, u: UnitId) -> Vec<UnitId> {
    let team = &b.units[u].team;
    if let Some(net) = &b.units[u].c3_net {
        return (0..b.units.len()).filter(|&o| b.units[o].team == *team && b.units[o].c3_net.as_ref() == Some(net)).collect();
    }
    // the top of the tree, then everything under it
    let mut top = u;
    for _ in 0..3 {
        match b.units[top].c3_parent.as_deref().and_then(|p| unit_named(b, team, p)) {
            Some(p) => top = p,
            None => break,
        }
    }
    let mut out = vec![top];
    let mut i = 0;
    while i < out.len() {
        let name = b.units[out[i]].side_name.clone();
        for o in 0..b.units.len() {
            if b.units[o].team == *team && b.units[o].c3_parent.is_some() && b.units[o].c3_parent == name && !out.contains(&o) {
                out.push(o);
            }
        }
        i += 1;
    }
    if out.len() < 2 { vec![u] } else { out }
}

/// The battle-value increase of `u`'s network (p.220): +10% for two units, +5% for each more, at most +40%; +5% more
/// for a Boosted member. 0 for a unit in no network.
pub fn bv_increase(b: &Battle, u: UnitId) -> f64 {
    nova_bv_increase(b, u).max(network_bv_increase(b, u))
}

/// NOVA CEWS BATTLE VALUE (the owner, 2026-12-09): a unit carrying a Nova gets +5% for each Nova unit on its team, at most +35%, and
/// needs no network for it (unlike every other C3). Counts the unit itself; two or more are needed. Where it also sits in a C3 network, the larger bonus
/// applies (an assumption: the owner has not said whether they add).
pub fn nova_bv_increase(b: &Battle, u: UnitId) -> f64 {
    let has = |o: UnitId| b.units[o].items.iter().any(crate::equipment_systems::is_nova);
    if !has(u) {
        return 0.0;
    }
    let novas = (0..b.units.len()).filter(|&o| b.units[o].team == b.units[u].team && has(o)).count();
    nova_bv_pct(novas)
}

/// +5% for each Nova unit on the team, at most +35%; a lone Nova earns nothing (the owner, 2026-12-09: "Need 2+").
pub fn nova_bv_pct(novas: usize) -> f64 {
    if novas < 2 {
        return 0.0;
    }
    (0.05 * novas as f64).min(0.35)
}

fn network_bv_increase(b: &Battle, u: UnitId) -> f64 {
    let n = configured_network(b, u).len();
    if n < 2 {
        return 0.0;
    }
    let mut pct = (0.10 + 0.05 * (n as f64 - 2.0)).min(0.40);
    if matches!(kind_of(b, u), Some(Kind::Master { boosted: true }) | Some(Kind::Slave { boosted: true })) {
        pct += 0.05;
    }
    pct
}

fn xy(b: &Battle, u: UnitId) -> Option<(i64, i64)> {
    b.units[u].hex.as_deref().and_then(|h| crate::hex_geometry::parse_hex_label(h).ok())
}

/// Can this unit take part in its network now? On the board, standing, powered, its C3 working, not cut off by stealth.
fn live(b: &mut Battle, u: UnitId) -> bool {
    if b.units[u].hex.is_none() || b.units[u].shutdown || b.is_destroyed(u) || kind_of(b, u).is_none() {
        return false;
    }
    // a Nova CEWS works with a Null Signature System or Chameleon LPS "normally" (paste); other C3 is cut off by stealth (p.199)
    kind_of(b, u) == Some(Kind::Nova) || !crate::equipment_systems::active_stealth(&b.units[u]).iter().any(|k| *k != "chameleon")
}

/// The members of `u`'s network that are linked to it now (a Slave or lance cut off from a lost Master drops out).
pub fn active_network(b: &mut Battle, u: UnitId) -> Vec<UnitId> {
    if !live(b, u) {
        return vec![u];
    }
    let all = configured_network(b, u);
    if all.len() < 2 {
        return vec![u];
    }
    if b.units[u].c3_net.is_some() {
        return all.into_iter().filter(|&o| o == u || live(b, o)).collect();
    }
    // the links that work: both ends live; then everything joined to u by working links
    let team = b.units[u].team.clone();
    let mut linked = vec![u];
    let mut i = 0;
    while i < linked.len() {
        let x = linked[i];
        for o in all.clone() {
            if linked.contains(&o) || !live(b, o) {
                continue;
            }
            let up = b.units[x].c3_parent.as_deref().and_then(|p| unit_named(b, &team, p)) == Some(o);
            let down = b.units[o].c3_parent.as_deref().and_then(|p| unit_named(b, &team, p)) == Some(x);
            if up || down {
                linked.push(o);
            }
        }
        i += 1;
    }
    linked
}

/// Is this unit within the radius of ECM hostile to it (p.200)? `boosted`: only Angel ECM counts (p.199).
fn in_hostile_ecm(b: &mut Battle, u: UnitId, boosted: bool) -> bool {
    // an iNarc ECM pod on the unit puts it in a hostile field (Core p.193); it is no Angel ECM
    if !boosted && (0..b.units.len()).any(|e| e != u && b.units[e].team != b.units[u].team && crate::electronics::ecm_pod_hostile_to(b, e, u)) {
        return true;
    }
    let Some(at) = xy(b, u) else { return false };
    let team = b.units[u].team.clone();
    in_hostile_ecm_at(b, &team, at, boosted)
}

/// Is the hex `at` within the radius of ECM hostile to `team` (p.200)?
fn in_hostile_ecm_at(b: &mut Battle, team: &Option<String>, at: (i64, i64), boosted: bool) -> bool {
    for e in 0..b.units.len() {
        if b.units[e].team == *team || b.is_destroyed(e) {
            continue;
        }
        let field = if boosted { crate::electronics::angel_field(&b.units[e]) } else { crate::electronics::hostile_field(&b.units[e]) };
        if field && xy(b, e).is_some_and(|p| hex_distance(p, at) <= crate::electronics::field_radius(&b.units[e])) {
            return true;
        }
    }
    false
}

/// Is this unit within the radius of a hostile unit's working Nova CEWS? Only that degrades a Nova link (paste).
fn in_hostile_nova(b: &mut Battle, u: UnitId) -> bool {
    let Some(at) = xy(b, u) else { return false };
    let team = b.units[u].team.clone();
    (0..b.units.len()).any(|e| {
        b.units[e].team != team && !b.is_destroyed(e) && crate::equipment_systems::nova_in_use(&b.units[e]).is_some() && xy(b, e).is_some_and(|p| hex_distance(p, at) <= crate::equipment_systems::NOVA_RANGE)
    })
}

/// Is this member's network link degraded by hostile ECM (it, or its Master, in the radius; p.199)?
fn degraded(b: &mut Battle, u: UnitId) -> bool {
    if kind_of(b, u) == Some(Kind::Nova) {
        return in_hostile_nova(b, u);
    }
    let boosted = matches!(kind_of(b, u), Some(Kind::Master { boosted: true }) | Some(Kind::Slave { boosted: true }));
    if in_hostile_ecm(b, u, boosted) {
        return true;
    }
    // a Slave, or a Master controlled by a company Master (only those directly connected to it, p.199)
    if matches!(kind_of(b, u), Some(Kind::Slave { .. }) | Some(Kind::Master { .. })) {
        let team = b.units[u].team.clone();
        if let Some(m) = b.units[u].c3_parent.as_deref().and_then(|p| unit_named(b, &team, p)) {
            let mb = matches!(kind_of(b, m), Some(Kind::Master { boosted: true }));
            return in_hostile_ecm(b, m, mb);
        }
    }
    false
}

/// A unit's network partners as a movement estimate uses them (Hydra, 2026-11-21): where each partner stands, its line
/// of sight height, and whether its link is degraded, plus whether the unit's own link is. The estimate asks about hexes
/// the unit or its target might stand in, so the members are taken once and the lines traced per hex (`distance_to`).
/// Partners that have not moved yet are taken where they stand (an estimate, as the rest of the move scoring is).
pub struct Partners {
    members: Vec<((i64, i64), crate::los::Height, bool)>,
    own_degraded: bool,
}

impl Partners {
    /// `u`'s partners now; None when it is in no working network.
    pub fn of(b: &mut Battle, u: UnitId) -> Option<Partners> {
        // the same cheap test as `best`: most units are in no network
        if b.units[u].c3_parent.is_none() && b.units[u].c3_net.is_none() {
            let name = b.units[u].side_name.as_deref();
            if name.is_none() || !b.units.iter().any(|o| o.c3_parent.as_deref() == name && o.team == b.units[u].team) {
                return None;
            }
        }
        let net = active_network(b, u);
        let mut members = Vec::new();
        for m in net {
            if m == u {
                continue;
            }
            let Some(p) = xy(b, m) else { continue };
            let h = crate::attack_resolution::los_height(&b.units[m]);
            let deg = degraded(b, m);
            members.push((p, h, deg));
        }
        if members.is_empty() {
            return None;
        }
        let own_degraded = degraded(b, u);
        Some(Partners { members, own_degraded })
    }

    /// The closest partner's distance to a target standing at `t` (height `th`) among those that would see it, and
    /// whether the link used is degraded: the figure `best` gives an actual attack. The range-modifier rule itself
    /// (only a better bracket counts, p.198) is applied by the Adjuster, as for a real attack.
    pub fn distance_to(&self, b: &Battle, t: (i64, i64), th: crate::los::Height) -> Option<(i64, bool)> {
        let mut found: Option<(i64, bool)> = None;
        for &(p, ph, deg) in &self.members {
            if p == t {
                continue;
            }
            let d = hex_distance(p, t);
            if found.is_some_and(|(fd, fdeg)| d > fd || (d == fd && (!fdeg || deg))) {
                continue;
            }
            if !crate::move_eval::pair_info(b, p, t, ph, th).is_some_and(|i| i.los.los) {
                continue;
            }
            found = Some((d, deg));
        }
        found.map(|(d, deg)| (d, deg || self.own_degraded))
    }
}

thread_local! {
    /// `without`'s switch: while set, `best` offers nothing (the attack is priced as if no network existed)
    static IGNORED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Runs `f` as if no C3 network existed (`best` offers nothing meanwhile). For pricing what a network adds to a shot:
/// Hydra measures its networked units' shots with and without (hydra.rs, the ledger's network bonus).
pub fn without<T>(f: impl FnOnce() -> T) -> T {
    IGNORED.with(|c| c.set(true));
    let out = f();
    IGNORED.with(|c| c.set(false));
    out
}

/// A unit's place in a working network, for Hydra's Forecast (hydra.rs): (the network's id, the unit it depends on).
/// The id is the lowest unit id in its working network. The unit depended on is a Slave's Master (p.198: when the
/// Master is lost, its Slaves drop out); a Master and a C3i member depend on no single unit, only on keeping at least
/// one partner. None: the unit is in no working network now.
pub fn link(b: &mut Battle, u: UnitId) -> Option<(UnitId, Option<UnitId>)> {
    if b.units[u].c3_parent.is_none() && b.units[u].c3_net.is_none() {
        let name = b.units[u].side_name.as_deref();
        if name.is_none() || !b.units.iter().any(|o| o.c3_parent.as_deref() == name && o.team == b.units[u].team) {
            return None;
        }
    }
    let net = active_network(b, u);
    if net.len() < 2 {
        return None;
    }
    let id = *net.iter().min().unwrap();
    let anchor = match kind_of(b, u) {
        Some(Kind::Slave { .. }) => {
            let team = b.units[u].team.clone();
            b.units[u].c3_parent.clone().and_then(|p| unit_named(b, &team, &p)).filter(|m| net.contains(m))
        }
        _ => None,
    };
    Some((id, anchor))
}

/// What C3 offers `attacker` against `target` now: the closest distance from a linked member that can see the target,
/// and whether that member's (or the attacker's) link is degraded by hostile ECM. None: no network, or no member closer
/// than the attacker itself. Among members at the same distance one that is not degraded is used.
pub fn best(b: &mut Battle, attacker: UnitId, target: UnitId) -> Option<(i64, bool)> {
    if IGNORED.with(|c| c.get()) {
        return None;
    }
    // the common case first, cheaply: a unit nobody linked into a network (speed: this is asked for every attack priced)
    if b.units[attacker].c3_parent.is_none() && b.units[attacker].c3_net.is_none() {
        let name = b.units[attacker].side_name.as_deref();
        let sensor = b.chaff.sensors.iter().any(|s| s.master == attacker);
        if !sensor && (name.is_none() || !b.units.iter().any(|o| o.c3_parent.as_deref() == name && o.team == b.units[attacker].team)) {
            return None;
        }
    }
    let net = active_network(b, attacker);
    // the working remote sensors of the network (c3rs.rs): stationary Slaves
    let sensors = if b.chaff.sensors.is_empty() { Vec::new() } else { crate::c3rs::working_for(b, &net, b.units[attacker].turn_number) };
    if net.len() < 2 && sensors.is_empty() {
        return None;
    }
    let t = xy(b, target)?;
    let own = hex_distance(xy(b, attacker)?, t);
    let mut found: Option<(i64, bool)> = None;
    for s in &sensors {
        let Ok(p) = crate::hex_geometry::parse_hex_label(&s.hex) else { continue };
        let d = hex_distance(p, t);
        if d >= own {
            continue;
        }
        let th = crate::attack_resolution::los_height(&b.units[target]);
        if !crate::move_eval::pair_info(b, p, t, crate::los::mech_height(true, false), th).is_some_and(|i| i.los.los) {
            continue;
        }
        let mboost = matches!(kind_of(b, s.master), Some(Kind::Master { boosted: true }));
        let team = b.units[attacker].team.clone();
        let deg = in_hostile_ecm_at(b, &team, p, mboost) || degraded(b, s.master);
        if found.is_none_or(|(fd, fdeg)| d < fd || (d == fd && fdeg && !deg)) {
            found = Some((d, deg));
        }
    }
    for m in net {
        if m == attacker {
            continue;
        }
        let Some(p) = xy(b, m) else { continue };
        let d = hex_distance(p, t);
        if d >= own {
            continue;
        }
        let Some((true, _)) = crate::spotting::sight(b, m, target) else { continue };
        let deg = degraded(b, m);
        if found.is_none_or(|(fd, fdeg)| d < fd || (d == fd && fdeg && !deg)) {
            found = Some((d, deg));
        }
    }
    let attacker_degraded = degraded(b, attacker);
    found.map(|(d, deg)| (d, deg || attacker_degraded))
}

/// The network lines the play map draws (the owner, 2026-12-09: lines between the units of a network, as MegaMek draws them): for each unit, the
/// units it is linked to that have a higher index (each pair once), as `[[other, kind, working]]` with kind "c3" (a Master / Slave link),
/// "c3i" or "nova". A link WORKS while both ends are on the board, powered, not destroyed (`gone[u]`) and not cut off by stealth (`live`);
/// ECM is not drawn (it degrades a shot, not the link). Units in no network have an empty list.
pub fn map_links(b: &Battle, gone: &[bool]) -> Vec<Vec<(UnitId, &'static str, bool)>> {
    let n = b.units.len();
    let up = |u: UnitId| b.units[u].hex.is_some() && !b.units[u].shutdown && !gone[u] && kind_of(b, u).is_some()
        && (kind_of(b, u) == Some(Kind::Nova) || !crate::equipment_systems::active_stealth(&b.units[u]).iter().any(|k| *k != "chameleon"));
    let mut out: Vec<Vec<(UnitId, &'static str, bool)>> = vec![Vec::new(); n];
    let mut add = |a: UnitId, c: UnitId, kind: &'static str| {
        let (lo, hi) = (a.min(c), a.max(c));
        if !out[lo].iter().any(|x| x.0 == hi) { out[lo].push((hi, kind, up(a) && up(c))); }
    };
    for u in 0..n {
        let team = b.units[u].team.clone();
        if let Some(p) = b.units[u].c3_parent.as_deref().and_then(|p| unit_named(b, &team, p)) {
            if p != u { add(u, p, "c3"); }
        }
        if let Some(net) = &b.units[u].c3_net {
            for o in (u + 1)..n {
                if b.units[o].team == team && b.units[o].c3_net.as_ref() == Some(net) {
                    add(u, o, if kind_of(b, u) == Some(Kind::Nova) { "nova" } else { "c3i" });
                }
            }
        }
    }
    out
}
