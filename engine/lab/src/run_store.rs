//! A batch's battles, kept small (the owner, 2026-12-22: "someone who starts a 100,000 run actually finishes it this week").
//!
//! A battle's line (core/src/results.rs `battle_line`) is about 8 KB of JSON, and held as parsed JSON several times that: a browser ran out of
//! memory between 20,000 and 30,000 battles. The lines of one run say the same things in the same order (names, locations, slots), so:
//!   - `Store` keeps every line PACKED and whole: the names once for the run, each value in about a byte. `get` gives back the same JSON, in the
//!     same key order, so nothing the Results page or a saved file shows is lost.
//!   - `Tally` counts a filter's battles as they are read, each battle once: an answer while a batch runs costs only the battles since the last.
//!   - `piece` / `add_piece` hand a stretch of battles over as text that stands alone: what a big saved file holds, and what the page puts in the
//!     browser's storage while a run is being played (engine/wasm/web/kept_runs.js).
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashMap};

// ------------------------------------------------------------------------------------------------ packing
// One value = one tag byte, then what the tag says. Whole numbers and whole decimals ("12.0") under 120 are the tag byte alone.
const NULL: u8 = 0;
const FALSE: u8 = 1;
const TRUE: u8 = 2;
const WHOLE: u8 = 3; // a whole number, 0 or more
const MINUS: u8 = 4; // a whole number below 0: its size
const DECIMAL: u8 = 5; // any other decimal: its 8 bytes
const EVEN: u8 = 6; // a decimal that is a whole number, 0 or more
const TEXT: u8 = 7; // a text of the run's list
const SEED: u8 = 8; // a text that is a plain whole number: its 8 bytes (every battle's seed is a new one)
const BITS: u8 = 9; // a text of 0s and 1s (the critical slots)
const OBJECT: u8 = 10; // an object: which key list of the run's, then its values
const LIST: u8 = 11; // a list: how many, then its values
const SMALL_WHOLE: u8 = 16;
const SMALL_EVEN: u8 = 136;
const SMALL: u64 = 120;
const DEEPEST: usize = 24; // a line is 6 deep; a damaged or made-up file must not run the stack out

fn put(out: &mut Vec<u8>, mut n: u64) {
    while n >= 0x80 {
        out.push(n as u8 | 0x80);
        n >>= 7;
    }
    out.push(n as u8);
}

/// Reads packed bytes; None as soon as they make no sense (a damaged file), never a panic.
struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn byte(&mut self) -> Option<u8> {
        let b = *self.data.get(self.at)?;
        self.at += 1;
        Some(b)
    }
    fn number(&mut self) -> Option<u64> {
        let mut n = 0u64;
        for shift in (0..64).step_by(7) {
            let b = self.byte()?;
            n |= ((b & 0x7f) as u64) << shift;
            if b < 0x80 {
                return Some(n);
            }
        }
        None
    }
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.at.checked_add(n)?;
        let s = self.data.get(self.at..end)?;
        self.at = end;
        Some(s)
    }
    fn eight(&mut self) -> Option<[u8; 8]> {
        self.take(8)?.try_into().ok()
    }
}

/// The battles of a run, packed, in the order they came.
#[derive(Default)]
pub struct Store {
    keys: Vec<Vec<String>>,
    key_ids: HashMap<Vec<u8>, u64>,
    texts: Vec<String>,
    text_ids: HashMap<String, u64>,
    lines: Vec<(u64, Box<[u8]>)>, // (battle number, its packed line)
}

impl Store {
    pub fn len(&self) -> usize {
        self.lines.len()
    }

    pub fn add(&mut self, line: &Value) {
        let mut out = Vec::with_capacity(1024);
        self.pack(line, &mut out);
        self.lines.push((line["sim"].as_u64().unwrap_or(0), out.into_boxed_slice()));
    }

    fn pack(&mut self, v: &Value, out: &mut Vec<u8>) {
        match v {
            Value::Null => out.push(NULL),
            Value::Bool(b) => out.push(if *b { TRUE } else { FALSE }),
            Value::Number(n) => {
                if let Some(u) = n.as_u64() {
                    if u < SMALL { out.push(SMALL_WHOLE + u as u8) } else { out.push(WHOLE); put(out, u) }
                } else if let Some(i) = n.as_i64() {
                    out.push(MINUS);
                    put(out, i.unsigned_abs());
                } else {
                    let f = n.as_f64().unwrap_or(0.0);
                    if f.is_sign_positive() && f < 9e15 && f.fract() == 0.0 {
                        if f < SMALL as f64 { out.push(SMALL_EVEN + f as u8) } else { out.push(EVEN); put(out, f as u64) }
                    } else {
                        out.push(DECIMAL);
                        out.extend(f.to_le_bytes());
                    }
                }
            }
            Value::String(s) => {
                if !s.is_empty() && s.bytes().all(|b| b == b'0' || b == b'1') {
                    out.push(BITS);
                    put(out, s.len() as u64);
                    out.extend(s.as_bytes().chunks(8).map(|c| c.iter().enumerate().fold(0u8, |a, (i, b)| a | ((b - b'0') << i))));
                } else if let Some(n) = s.parse::<u64>().ok().filter(|n| n.to_string() == *s) {
                    out.push(SEED);
                    out.extend(n.to_le_bytes());
                } else {
                    out.push(TEXT);
                    let id = match self.text_ids.get(s) {
                        Some(id) => *id,
                        None => {
                            self.texts.push(s.clone());
                            self.text_ids.insert(s.clone(), self.texts.len() as u64 - 1);
                            self.texts.len() as u64 - 1
                        }
                    };
                    put(out, id);
                }
            }
            Value::Array(a) => {
                out.push(LIST);
                put(out, a.len() as u64);
                a.iter().for_each(|x| self.pack(x, out));
            }
            Value::Object(o) => {
                out.push(OBJECT);
                let mut name = Vec::new();
                for k in o.keys() {
                    put(&mut name, k.len() as u64);
                    name.extend(k.as_bytes());
                }
                let id = match self.key_ids.get(&name) {
                    Some(id) => *id,
                    None => {
                        self.keys.push(o.keys().cloned().collect());
                        self.key_ids.insert(name, self.keys.len() as u64 - 1);
                        self.keys.len() as u64 - 1
                    }
                };
                put(out, id);
                o.values().for_each(|x| self.pack(x, out));
            }
        }
    }

    /// Line I (by order of arrival), exactly as it was added.
    pub fn get(&self, i: usize) -> Value {
        self.lines.get(i).and_then(|(_, l)| unpack(&self.keys, &self.texts, &mut Reader { data: l, at: 0 }, 0)).unwrap_or(Value::Null)
    }

    /// (battle number, order of arrival) of every line, by battle number.
    pub fn in_order(&self) -> Vec<(u64, usize)> {
        let mut v: Vec<(u64, usize)> = self.lines.iter().enumerate().map(|(i, (sim, _))| (*sim, i)).collect();
        v.sort_unstable();
        v
    }

    /// These lines as one text-safe object that needs nothing else to be read back (`add_piece`).
    pub fn piece(&self, which: impl Iterator<Item = usize>) -> Value {
        let mut alone = Store::default();
        which.filter(|i| *i < self.len()).for_each(|i| alone.add(&self.get(i)));
        let mut data = Vec::new();
        for (_, l) in &alone.lines {
            put(&mut data, l.len() as u64);
            data.extend(&l[..]);
        }
        json!({"battles": alone.len(), "keys": alone.keys, "texts": alone.texts, "data": to_base64(&data)})
    }

    /// The lines of a `piece` added to these; nothing is added when any of it cannot be read.
    pub fn add_piece(&mut self, piece: &Value) -> Result<usize, String> {
        let bad = || "part of this run cannot be read (the file is damaged or cut short)".to_string();
        let texts: Vec<String> = serde_json::from_value(piece["texts"].clone()).map_err(|_| bad())?;
        let keys: Vec<Vec<String>> = serde_json::from_value(piece["keys"].clone()).map_err(|_| bad())?;
        let data = piece["data"].as_str().and_then(from_base64).ok_or_else(bad)?;
        let mut r = Reader { data: &data, at: 0 };
        let mut lines = Vec::new();
        while r.at < data.len() {
            let n = r.number().ok_or_else(bad)? as usize;
            let mut one = Reader { data: r.take(n).ok_or_else(bad)?, at: 0 };
            let line = unpack(&keys, &texts, &mut one, 0).filter(|l| l["sim"].is_u64()).ok_or_else(bad)?;
            lines.push(line);
        }
        if piece["battles"].as_u64() != Some(lines.len() as u64) {
            return Err(bad());
        }
        lines.iter().for_each(|l| self.add(l));
        Ok(lines.len())
    }
}

fn unpack(keys: &[Vec<String>], texts: &[String], r: &mut Reader, deep: usize) -> Option<Value> {
    if deep > DEEPEST {
        return None;
    }
    Some(match r.byte()? {
        NULL => Value::Null,
        FALSE => json!(false),
        TRUE => json!(true),
        WHOLE => json!(r.number()?),
        MINUS => json!((r.number()? as i64).wrapping_neg()),
        DECIMAL => json!(f64::from_le_bytes(r.eight()?)),
        EVEN => json!(r.number()? as f64),
        TEXT => json!(texts.get(r.number()? as usize)?),
        SEED => json!(u64::from_le_bytes(r.eight()?).to_string()),
        BITS => {
            let n = r.number()? as usize;
            let bits = r.take(n.div_ceil(8))?;
            Value::String((0..n).map(|i| if bits[i / 8] >> (i % 8) & 1 == 1 { '1' } else { '0' }).collect())
        }
        LIST => {
            let n = r.number()? as usize;
            let mut a = Vec::with_capacity(n.min(64));
            for _ in 0..n {
                a.push(unpack(keys, texts, r, deep + 1)?);
            }
            Value::Array(a)
        }
        OBJECT => {
            let names = keys.get(r.number()? as usize)?;
            let mut o = Map::with_capacity(names.len());
            for k in names {
                o.insert(k.clone(), unpack(keys, texts, r, deep + 1)?);
            }
            Value::Object(o)
        }
        b if b >= SMALL_EVEN => json!((b - SMALL_EVEN) as f64),
        b if b >= SMALL_WHOLE => json!((b - SMALL_WHOLE) as u64),
        _ => return None,
    })
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn to_base64(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            out.push(if i <= c.len() { B64[(n >> (18 - 6 * i)) as usize & 63] as char } else { '=' });
        }
    }
    out
}

fn from_base64(text: &str) -> Option<Vec<u8>> {
    let text = text.trim_end_matches('=').as_bytes();
    let mut out = Vec::with_capacity(text.len() / 4 * 3 + 2);
    for c in text.chunks(4) {
        let mut n = 0u32;
        for i in 0..4 {
            let v = match c.get(i).copied() {
                None => 0,
                Some(b @ b'A'..=b'Z') => b - b'A',
                Some(b @ b'a'..=b'z') => b - b'a' + 26,
                Some(b @ b'0'..=b'9') => b - b'0' + 52,
                Some(b'+') => 62,
                Some(b'/') => 63,
                Some(_) => return None,
            };
            n = n << 6 | v as u32;
        }
        if c.len() == 1 {
            return None;
        }
        out.extend(&n.to_be_bytes()[1..c.len()]);
    }
    Some(out)
}

// ------------------------------------------------------------------------------------------------ counting
#[derive(Default, Clone)]
struct TeamSums {
    wins: u64,
    damage: f64,
    units_lost: f64,
    left: f64,
    full: f64,
    armor: [f64; 2],
    structure: [f64; 2],
    attacks: f64,
    hits: f64,
    strength: [u64; 10],
}

/// A row of the "by map" / "by start" tables.
struct Row {
    key: Value,
    battles: u64,
    draws: u64,
    wins: Vec<u64>,
    first: u64, // its lowest battle number: equal rows stay in the order they were played
}

#[derive(Default)]
struct UnitSums {
    name: Value,
    battles: u64,
    destroyed: u64,
    causes: BTreeMap<String, u64>,
    armor: [f64; 2],
    structure: [f64; 2],
    kills: f64,
    alive: f64,
    locs: Vec<(String, [f64; 6])>,
    track: [f64; 8],
    crits: Vec<(String, Vec<String>, Vec<u64>)>, // location, its slots' names, how often each still worked
    weapons: Vec<(String, [f64; 4])>,
}

/// The entry of LIST called NAME, added at the end when it is new. HINT = where it stood last time (the lines keep their order).
fn entry<'a, T>(list: &'a mut Vec<(String, T)>, hint: usize, name: &str, new: impl FnOnce() -> T) -> &'a mut T {
    let i = if list.get(hint).is_some_and(|(n, _)| n == name) { hint } else {
        list.iter().position(|(n, _)| n == name).unwrap_or_else(|| {
            list.push((name.to_string(), new()));
            list.len() - 1
        })
    };
    &mut list[i].1
}

fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}

fn add_list<const N: usize>(sums: &mut [f64; N], v: &Value) {
    sums.iter_mut().enumerate().for_each(|(i, s)| *s += num(&v[i]));
}

/// Everything the Results page says about the battles that match one filter, counted a battle at a time.
pub struct Tally {
    pub filter: Value,
    pub read: usize, // the store's lines looked at so far
    sims: Vec<(u64, usize)>, // the matching battles: (number, order of arrival)
    sorted: bool,
    names: Vec<String>,
    teams: Vec<TeamSums>,
    draws: u64,
    capped: u64,
    turns: f64,
    seconds: f64,
    lengths: BTreeMap<u64, u64>, // turns -> battles
    maps: Vec<Row>,
    starts: Vec<Row>,
    units: Vec<(String, UnitSums)>,
}

impl Tally {
    pub fn new(filter: Value, teams: Vec<String>) -> Tally {
        Tally { filter, read: 0, sims: Vec::new(), sorted: true, teams: vec![TeamSums::default(); teams.len()], names: teams, draws: 0, capped: 0, turns: 0.0, seconds: 0.0,
            lengths: BTreeMap::new(), maps: Vec::new(), starts: Vec::new(), units: Vec::new() }
    }

    pub fn battles(&self) -> usize {
        self.sims.len()
    }

    /// The matching battles by number.
    pub fn sims(&mut self) -> &[(u64, usize)] {
        if !self.sorted {
            self.sims.sort_unstable();
            self.sorted = true;
        }
        &self.sims
    }

    /// Reads the store's lines not read yet, as long as GO_ON says so (it is asked before each). True = all are read.
    pub fn catch_up(&mut self, store: &Store, mut go_on: impl FnMut() -> bool) -> bool {
        while self.read < store.len() {
            if !go_on() {
                return false;
            }
            let line = store.get(self.read);
            if super::matches(&line, &self.filter) {
                self.count(&line, self.read);
            }
            self.read += 1;
        }
        true
    }

    fn count(&mut self, l: &Value, at: usize) {
        let sim = l["sim"].as_u64().unwrap_or(0);
        self.sorted &= self.sims.last().is_none_or(|(s, _)| *s <= sim);
        self.sims.push((sim, at));
        let winner = l["winner"].as_str().unwrap_or("");
        let won = self.names.iter().position(|t| t == winner);
        for (i, t) in self.names.iter().enumerate() {
            let (x, s) = (&l["teams"][t], &mut self.teams[i]);
            let (left, full) = (num(&x["final_hp"]), num(&x["max_hp"]));
            s.damage += num(&x["damage_dealt"]);
            s.units_lost += num(&x["units_lost"]);
            s.left += left;
            s.full += full;
            add_list(&mut s.armor, &x["armor"]);
            add_list(&mut s.structure, &x["structure"]);
            s.attacks += num(&x["attacks"]);
            s.hits += num(&x["hits"]);
            if won == Some(i) {
                s.wins += 1;
                if full > 0.0 {
                    s.strength[((left / full * 10.0).floor().max(0.0) as usize).min(9)] += 1;
                }
            }
        }
        self.draws += (winner == "Draw") as u64;
        self.capped += (l["capped"] == true) as u64;
        self.turns += num(&l["turns"]);
        self.seconds += num(&l["seconds"]);
        *self.lengths.entry(l["turns"].as_u64().unwrap_or(0).max(1)).or_insert(0) += 1;
        let teams = self.names.len();
        let add = |rows: &mut Vec<Row>, key: &Value| {
            let i = rows.iter().position(|r| r.key == *key).unwrap_or_else(|| {
                rows.push(Row { key: key.clone(), battles: 0, draws: 0, wins: vec![0; teams], first: sim });
                rows.len() - 1
            });
            let r = &mut rows[i];
            r.battles += 1;
            r.first = r.first.min(sim);
            match won {
                Some(w) => r.wins[w] += 1,
                None => r.draws += 1,
            }
        };
        if l["board"].is_string() {
            add(&mut self.maps, &l["board"]);
        }
        if l["zones"].as_object().is_some_and(|z| !z.is_empty()) {
            add(&mut self.starts, &l["zones"]);
        }
        for (i, (label, u)) in l["units"].as_object().into_iter().flatten().enumerate() {
            let s = entry(&mut self.units, i, label, || UnitSums { name: u["name"].clone(), ..Default::default() });
            s.battles += 1;
            if u["destroyed"] == true {
                s.destroyed += 1;
                let cause = u["cause"].as_str().unwrap_or("unknown");
                match s.causes.get_mut(cause) {
                    Some(n) => *n += 1,
                    None => { s.causes.insert(cause.to_string(), 1); }
                }
            }
            add_list(&mut s.armor, &u["armor"]);
            add_list(&mut s.structure, &u["structure"]);
            s.kills += num(&u["kills"]);
            s.alive += num(&u["alive"]);
            add_list(&mut s.track, &u["track"]);
            for (i, (loc, v)) in u["locs"].as_object().into_iter().flatten().enumerate() {
                add_list(entry(&mut s.locs, i, loc, || [0.0; 6]), v);
            }
            // every weapon any of the battles used: a punch or a kick is on a battle's list only when it was thrown (the list was the FIRST battle's until 2026-12-22)
            for (i, (w, v)) in u["weapons"].as_object().into_iter().flatten().enumerate() {
                add_list(entry(&mut s.weapons, i, w, || [0.0; 4]), v);
            }
            for (i, (loc, v)) in u["crits"].as_object().into_iter().flatten().enumerate() {
                let k = if s.crits.get(i).is_some_and(|c| c.0 == *loc) { i } else {
                    s.crits.iter().position(|c| c.0 == *loc).unwrap_or_else(|| {
                        let names: Vec<String> = v["names"].as_str().unwrap_or("").split('|').map(String::from).collect();
                        s.crits.push((loc.clone(), names.clone(), vec![0; names.len()]));
                        s.crits.len() - 1
                    })
                };
                let alive = v["alive"].as_str().unwrap_or("").as_bytes();
                s.crits[k].2.iter_mut().zip(alive).for_each(|(n, a)| *n += (*a == b'1') as u64);
            }
        }
    }

    /// Wins, losses, damage, units lost... over these battles.
    pub fn summary(&self, max_turns: &Value) -> Value {
        let n = self.battles().max(1) as f64;
        let teams: Map<String, Value> = self.names.iter().zip(&self.teams).map(|(t, s)| {
            (t.clone(), json!({"wins": s.wins, "win_rate": s.wins as f64 / n, "mean_damage_dealt": s.damage / n, "mean_units_lost": s.units_lost / n, "mean_hp_left": s.left / n, "max_hp": s.full / n,
                "hit_rate": if s.attacks > 0.0 { s.hits / s.attacks } else { 0.0 },
                "mean_armor_left": s.armor[0] / n, "max_armor": s.armor[1] / n, "mean_structure_left": s.structure[0] / n, "max_structure": s.structure[1] / n}))
        }).collect();
        json!({"battles": self.battles(), "teams": teams, "draws": self.draws, "hit_turn_cap": self.capped, "max_turns": max_turns, "mean_turns": self.turns / n, "mean_battle_seconds": self.seconds / n})
    }

    /// What a win rate hides (the owner, 2026-12-22): the same battles split by map and by where the teams started, and how close they were.
    /// {"by_map": [{"map", "battles", "draws", "wins": {team: n}}], "by_start": the same with "start" = {team: zone label} (left out for battles
    /// with no zones recorded), "strength": {team: [10 counts]} = the battles that team WON by the armor + structure it had left (0-10% ... 90-100%
    /// of its start), "turns": {"width": w, "counts": [...]} = battles by length (1..=w turns, w+1..=2w, ...)}. Rows: most battles first.
    pub fn breakdown(&self) -> Value {
        let rows = |rows: &[Row], kind: &str| {
            let mut r: Vec<&Row> = rows.iter().collect();
            r.sort_by_key(|r| (std::cmp::Reverse(r.battles), r.first));
            r.iter().map(|r| json!({kind: r.key, "battles": r.battles, "draws": r.draws,
                "wins": self.names.iter().cloned().zip(r.wins.iter().map(|w| json!(w))).collect::<Map<_, _>>()})).collect::<Vec<_>>()
        };
        let longest = self.lengths.keys().next_back().copied().unwrap_or(1);
        let width = [1u64, 2, 5, 10, 20, 50, 100].into_iter().find(|w| longest.div_ceil(*w) <= 12).unwrap_or_else(|| longest.div_ceil(12));
        let mut counts = vec![0u64; longest.div_ceil(width) as usize];
        self.lengths.iter().for_each(|(turns, n)| counts[((turns - 1) / width) as usize] += n);
        json!({"by_map": rows(&self.maps, "map"), "by_start": rows(&self.starts, "start"),
            "strength": self.names.iter().cloned().zip(self.teams.iter().map(|t| json!(t.strength))).collect::<Map<_, _>>(),
            "turns": {"width": width, "counts": counts}})
    }

    /// Every cause of death seen, with how many units died of it: [[cause, count], ...] most common first (the finder's list).
    pub fn causes(&self) -> Value {
        let mut c: BTreeMap<&str, u64> = BTreeMap::new();
        for (_, u) in &self.units {
            u.causes.iter().for_each(|(k, n)| *c.entry(k).or_insert(0) += n);
        }
        let mut v: Vec<(&str, u64)> = c.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        json!(v)
    }

    /// {unit label: its name}
    pub fn unit_names(&self) -> Value {
        Value::Object(self.units.iter().map(|(k, u)| (k.clone(), u.name.clone())).collect())
    }

    /// Per unit, over these battles (the Results page's expandable unit folders): how often it survived, the percentage
    /// breakdown of how it died, the armor and structure left (and as a share of the start), per location, kills, and per
    /// weapon the damage a turn, accuracy and how often it was used. Returns {team: {unit label: {...}}}.
    pub fn unit_stats(&self, teams_of: &HashMap<String, String>) -> Value {
        let mut out = Map::new();
        for (label, u) in &self.units {
            let n = u.battles.max(1) as f64;
            // armor = FRONT armor; rear apart (the owner, 2026-11-20); rows from older run files have no rear (0)
            let locs: Map<String, Value> = u.locs.iter().map(|(l, m)| (l.clone(), json!({"armor": m[0] / n, "armor_max": m[1] / n, "structure": m[2] / n, "structure_max": m[3] / n, "rear": m[4] / n, "rear_max": m[5] / n}))).collect();
            // movement and spacing: the mean per turn it counted over (a ratio of sums, so a unit that died early is not diluted)
            let per = |i: usize| if u.track[i + 1] > 0.0 { json!(u.track[i] / u.track[i + 1]) } else { Value::Null };
            let track = json!({"hexes_moved": per(0), "nearest_enemy": per(2), "target": per(4), "allies": per(6)});
            // critical slots: the share of battles each slot was still working at the end
            let crits: Map<String, Value> = u.crits.iter().map(|(l, names, alive)| (l.clone(), json!({"names": names, "survival": alive.iter().map(|a| *a as f64 / n).collect::<Vec<_>>()}))).collect();
            let a_turn = |x: f64| if u.alive > 0.0 { x / u.alive } else { 0.0 };
            let weapons: Map<String, Value> = u.weapons.iter().map(|(w, [fired, hits, damage, turns])| (w.clone(), json!({"fired_per_battle": fired / n, "accuracy": if *fired > 0.0 { hits / fired } else { 0.0 },
                "damage_per_turn": a_turn(*damage), "damage_per_battle": damage / n, "utilization": a_turn(*turns)}))).collect();
            let team = teams_of.get(label).cloned().unwrap_or_else(|| label.clone());
            let folder = out.entry(team).or_insert_with(|| json!({}));
            folder[label] = json!({"name": u.name, "battles": u.battles, "survived": u.battles - u.destroyed,
                "causes": u.causes, "armor_left": u.armor[0] / n, "armor_max": u.armor[1] / n, "structure_left": u.structure[0] / n, "structure_max": u.structure[1] / n, "kills": u.kills / n,
                "turns_alive": u.alive / n, "locations": locs, "weapons": weapons, "track": track, "crits": crits});
        }
        Value::Object(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(sim: u64) -> Value {
        json!({"sim": sim, "seed": (u64::MAX - sim * 977).to_string(), "winner": if sim % 3 == 0 { "Draw" } else { "Red \"1\"" }, "turns": sim % 40, "seconds": 0.1 * sim as f64, "capped": sim % 3 == 0,
            "odd": [0.0, -0.0, 119, 119.0, 120, 120.0, -1, -1.5, i64::MIN, u64::MAX, 1e300, 9e15, 0.1, "", "0", "1", "00", "0110", "01101001110", "12", "012", "é", null, true, [], {}, [[]]],
            "units": {"Red 1": {"cause": if sim % 2 == 0 { json!(null) } else { json!(format!("cause {}", sim % 5)) }, "weapons": if sim % 4 == 0 { json!({"kick": [1, 1, 5.0, 1]}) } else { json!({}) }}}})
    }

    #[test]
    fn a_packed_line_comes_back_exactly_and_small() {
        let mut s = Store::default();
        (1..=300).for_each(|i| s.add(&line(i)));
        for i in 0..300 {
            assert_eq!(s.get(i).to_string(), line(i as u64 + 1).to_string());
        }
        assert!(s.lines.iter().map(|l| l.1.len()).sum::<usize>() < 300 * 170);
    }

    #[test]
    fn a_piece_stands_alone_and_a_damaged_one_is_refused_whole() {
        let mut s = Store::default();
        (1..=50).for_each(|i| s.add(&line(i)));
        let piece: Value = serde_json::from_str(&s.piece(10..30).to_string()).unwrap();
        let mut t = Store::default();
        t.add(&line(99));
        assert_eq!(t.add_piece(&piece), Ok(20));
        assert_eq!(t.get(1).to_string(), line(11).to_string());
        assert_eq!(t.in_order()[0], (11, 1));
        let data = piece["data"].as_str().unwrap().to_string();
        // every way of cutting it short, and a byte changed at many places: an error or other values, never a panic, and never half of it
        for k in (0..data.len()).step_by(7) {
            for d in [data[..k].to_string(), format!("{}{}{}", &data[..k], if &data[k..k + 1] == "_" { "A" } else { "_" }, &data[k + 1..]), format!("{}{}{}", &data[..k], if &data[k..k + 1] == "/" { "A" } else { "/" }, &data[k + 1..])] {
                let (mut p, mut u) = (piece.clone(), Store::default());
                p["data"] = json!(d);
                match u.add_piece(&p) { Ok(n) => assert_eq!((n, u.len()), (20, 20)), Err(_) => assert_eq!(u.len(), 0) }
            }
        }
        assert!(Store::default().add_piece(&json!({})).is_err());
    }

    #[test]
    fn base64_is_the_usual_one() {
        for (a, b) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg==")] {
            assert_eq!(to_base64(a.as_bytes()), b);
            assert_eq!(from_base64(b).unwrap(), a.as_bytes());
        }
        assert!(from_base64("A").is_none() && from_base64("A_==").is_none());
    }

    #[test]
    fn a_weapon_first_used_in_a_later_battle_is_counted() {
        let mut s = Store::default();
        (1..=4).for_each(|i| s.add(&line(i)));
        let mut t = Tally::new(json!({}), vec!["Red \"1\"".into()]);
        let mut turns = 0;
        assert!(!t.catch_up(&s, || { turns += 1; turns <= 2 }), "it stops when told to");
        assert_eq!(t.read, 2);
        assert!(t.catch_up(&s, || true));
        assert_eq!(t.unit_stats(&HashMap::new())["Red 1"]["Red 1"]["weapons"]["kick"]["fired_per_battle"], json!(0.25));
    }
}
