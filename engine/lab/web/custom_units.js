// custom_units.js - CUSTOM UNITS in the Lab page (the owner, 2026-12-01: "Phones need custom mechs").
// A custom unit is a unit file (.mtf) that is not in the unit pack. It is carried INSIDE the team entry (id "custom:<source>", the
// file's text in `mtf`, a `custom` mark), the same way an edited unit is (lab.js modifiedEntry): it is saved with the team, sent in
// the setup (so a saved run holds it) and sent to the other player online (lab_online.js trades the setup), so both browsers play the
// identical text. Nothing is written anywhere: it works in the website and on a phone.
// Sources: (A) .mtf files picked on the device (lab.js addFiles -> customFromText); (B) Mordel.net, through its published REST API
// (https://www.mordel.net/documentation.php?a=api&s=start): each player pastes their OWN API key, kept in this browser only and sent
// only to www.mordel.net (the API allows calls from any web page, so nothing passes through us); (C) MekBay (C1, custom units): the
// player's MekBay user id (a client-made UUID, the only thing MekBay checks) is sent over MekBay's own WebSocket (wss://mekbay.com/ws),
// the way MekBay's own page does it. Drake (MekBay's author) blessed this but cannot help (neutrality), so the protocol below comes from
// reading MekBay's public source (GPL-3.0-or-later; branch `next`: src/app/services/ws.service.ts, custom-unit-sync.service.ts,
// models/custom-design-policy.ts, utils/sha1.util.ts) and was first checked only against a scripted stand-in; the owner has since tried it on the real MekBay server (2026-12-19: "Yes, it works").
// Saved forces (C2, 2026-12-02): `listForces` / `getForce` (type "cbt" only); a force names its stock units by catalog UUID, which
// mekbay_units.json (tools/make_mekbay_units.py, from MekBay's public catalog) turns into names that are matched against the Lab's own
// unit list; its custom designs travel inside the force record (deflated JSON); a pilot is crew[0] ({g, p}, defaults 4 and 5).
// Mordel's limits: 120 points a minute per key, a unit list page or a unit file costs 1; a 429 answer says how long to wait.
// The API has no name search, so only the player's OWN units are listed (type=bm,im,cv,pm&owner=me, one or two pages) and searched here; searching all of
// Mordel.Net is switched off (the owner, 2026-12-02: input and token overload) and a single unit is added by its id or its web address instead.
// ACCOUNTS (the owner, 2026-12-02): Mordel.Net and MekBay are two sections, both active at once; both lists load by themselves when the page opens
// (at most once a day each; "Refresh now" per account) and appear in the Add units picker under its Source choice.
(() => {
  const MORDEL = "https://www.mordel.net/api/v1";
  const KEY = "battlerom.mordel.key";
  const KEY_MB = "battlerom.mekbay.id";
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  const el = (id) => document.getElementById(id);

  // ---- a small key/value store in IndexedDB (a few thousand list rows do not fit localStorage's 5 MB on a phone)
  // The store was "combatlab-custom" before the rename (2026-12-15): a new store copies the old one's rows once, then the old one is deleted.
  const copyOld = (db) => new Promise((res) => {
    const o = indexedDB.open("combatlab-custom");
    o.onupgradeneeded = () => { o.transaction.abort(); };   // no old store here: opening must not create one
    o.onerror = () => res();
    o.onsuccess = () => {
      const odb = o.result;
      if (!odb.objectStoreNames.contains("kv")) { odb.close(); return res(); }
      const rows = [], c = odb.transaction("kv").objectStore("kv").openCursor();
      c.onsuccess = () => { const cur = c.result; if (cur) { rows.push([cur.key, cur.value]); cur.continue(); return; }
        odb.close();
        const t = db.transaction("kv", "readwrite"), st = t.objectStore("kv");
        for (const [k, v] of rows) st.put(v, k);
        t.oncomplete = () => { indexedDB.deleteDatabase("combatlab-custom"); res(); }; t.onerror = () => res(); };
      c.onerror = () => { odb.close(); res(); };
    };
  });
  let dbP = null;
  const dbOpen = () => dbP || (dbP = new Promise((res, rej) => { let fresh = false; const r = indexedDB.open("battlerom-custom", 1);
    r.onupgradeneeded = () => { fresh = true; r.result.createObjectStore("kv"); };
    r.onsuccess = () => (fresh ? copyOld(r.result) : Promise.resolve()).then(() => res(r.result)); r.onerror = () => { dbP = null; rej(r.error); }; }));
  async function kvGet(k) {
    try { const db = await dbOpen(); return await new Promise((res) => { const q = db.transaction("kv").objectStore("kv").get(k); q.onsuccess = () => res(q.result); q.onerror = () => res(undefined); }); } catch (e) { return undefined; }
  }
  async function kvSet(k, v) {
    try { const db = await dbOpen(); await new Promise((res) => { const t = db.transaction("kv", "readwrite"); t.objectStore("kv").put(v, k); t.oncomplete = () => res(); t.onerror = () => res(); }); } catch (e) { /* no storage (private window): it works without the cache */ }
  }
  const getKey = (name = KEY) => { try { return localStorage.getItem(name) || ""; } catch (e) { return ""; } };
  const setKey = (v, name = KEY) => { try { v ? localStorage.setItem(name, v) : localStorage.removeItem(name); } catch (e) { /* kept for this visit only */ } };

  // ---- Mordel
  // one request; a 429 waits as told and tries again (a turned-away request costs nothing)
  async function mordelGet(path, key, asText) {
    for (let tries = 0; ; tries++) {
      let r;
      try { r = await fetch(MORDEL + path, { headers: { "X-API-Key": key } }); } catch (e) { throw new Error("Could not reach Mordel.Net (is the device online?)"); }
      if (r.status === 429 && tries < 30) { await sleep((Number(r.headers.get("Retry-After")) || 2) * 1000); continue; }
      if (!r.ok) {
        let m = `Mordel.Net answered ${r.status}`;
        try { m = (await r.json()).message || m; } catch (e) { /* not JSON */ }
        throw new Error(m);
      }
      return asText ? r.text() : r.json();
    }
  }
  // every unit's summary, a page of up to 1000 at a time; scope "mine" = the key owner's own units at every privacy level. All four types that Mordel.Net has:
  // BattleMechs and IndustrialMechs (.mtf files), combat vehicles and ProtoMechs (.blk files). Those two are always asked for and kept, and shown only with
  // Combined Arms on (`moUnits`), so that the page can say how many it leaves out (until 2026-12-23 it asked for 'Mechs alone and said nothing).
  const MORDEL_TYPES = { bm: "'Mech", im: "'Mech", cv: "vehicle", pm: "ProtoMech" };
  const MORDEL_FAMILY = { cv: "vehicle", pm: "proto" };
  async function mordelList(scope, key, progress) {      // scope is always "mine" now (see the header)
    let cursor = null; const out = [];
    do {
      const d = await mordelGet(`/units?type=${Object.keys(MORDEL_TYPES).join(",")}&limit=1000${scope === "mine" ? "&owner=me" : ""}${cursor ? `&cursor=${encodeURIComponent(cursor)}` : ""}`, key);
      for (const u of d.units) out.push({ t: u.unit_type_short, ...(MORDEL_FAMILY[u.unit_type_short] ? { family: MORDEL_FAMILY[u.unit_type_short], blk: true } : {}), id: u.id, name: u.name, tons: u.tons, bv: u.battle_value, by: u.designer, priv: u.privacy, canon: u.canon, upd: u.updated || u.created });
      cursor = d.next_cursor; progress(out.length);
    } while (cursor);
    return out;
  }
  // what is shown of the account: all of it with Combined Arms on, the 'Mechs alone with it off; and a list's units in words ("40 'Mechs, 17 vehicles")
  const moUnits = () => A.mordel.rows.filter((u) => !u.blk || lab.vehicles);
  function inWords(rows) {
    const n = {}; for (const u of rows) { const w = MORDEL_TYPES[u.t] || "unit"; n[w] = (n[w] || 0) + 1; }
    return Object.entries(n).map(([w, k]) => `${k} ${w}${k === 1 ? "" : "s"}`).join(", ") || "no units";
  }
  // a unit's file text, .mtf or .blk (cached by the unit's update time, so a unit is fetched once until its designer changes it)
  async function mordelFile(u, key) {
    const ck = `mordel:${u.t}:${u.id}:${u.upd}`;
    const hit = await kvGet(ck);
    if (typeof hit === "string") return hit;
    const text = await mordelGet(`/units/${u.t}/${u.id}/files/megamek`, key, true);
    await kvSet(ck, text);
    return text;
  }

  // ---- MekBay (custom units, C1)
  const MEKBAY_WS = "wss://mekbay.com/ws";
  const MEKBAY_PROTOCOL = 2;         // PROTOCOL_VERSION (ws.service.ts)
  const MEKBAY_FORCE_REV = 2;        // FORCE_PERSISTENCE_REVISION (ws.service.ts, branch next)
  const MEKBAY_ID_OK = /^[0-9a-zA-Z-]{10,40}$/;       // MekBay accepts a user id of 10 to 40 characters (userState.service.ts setUuid)
  const BIG = 2_000_000;             // refuse a design bigger than this (a unit file is a few KB)
  // one connection: every message carries sessionId and a fresh requestId, a reply is matched by its requestId (its `action` word is not
  // fixed by anything in the client), an {action:"error"} reply rejects, one request at least 40 ms after the last (MekBay's own pacing,
  // under the server's 60 messages a second). Opened only while a list is being fetched, then closed, so this page never keeps a second
  // session open on the player's account.
  function mekbayConnect(uuid) {
    return new Promise((resolve, reject) => {
      const sessionId = crypto.randomUUID(), waiting = new Map(); let ws, opened = false, last = 0;
      const refused = "Could not connect to MekBay. Check the device is online; if it is, MekBay's server may not accept connections from this site yet.";
      const dropAll = (m) => { for (const w of waiting.values()) w.reject(new Error(m)); waiting.clear(); };
      try { ws = new WebSocket(MEKBAY_WS); } catch (e) { reject(new Error(refused)); return; }
      const api = {
        async ask(payload) {
          const wait = Math.max(0, last + 40 - Date.now()); if (wait) await sleep(wait); last = Date.now();
          const requestId = crypto.randomUUID();
          return new Promise((res, rej) => {
            const t = setTimeout(() => { waiting.delete(requestId); rej(new Error("MekBay did not answer in time")); }, 15000);
            waiting.set(requestId, { resolve: (m) => { clearTimeout(t); res(m); }, reject: (x) => { clearTimeout(t); rej(x); } });
            ws.send(JSON.stringify({ ...payload, accountUuid: uuid, sessionId, requestId }));
          });
        },
        close() { try { ws.close(); } catch (e) { /* already closed */ } },
      };
      ws.onopen = () => {
        opened = true;
        // the same message MekBay's page sends first (ws.service.ts registerSession); appVersion / buildBranch / buildCommitNumber are build
        // numbers of MekBay's own page, which this page does not have: it says what it is
        ws.send(JSON.stringify({ action: "register", sessionId, requestId: crypto.randomUUID(), uuid, version: MEKBAY_PROTOCOL, forcePersistenceRevision: MEKBAY_FORCE_REV, appVersion: "battlerom", buildBranch: "next", buildCommitNumber: 0 }));
        resolve(api);
      };
      ws.onmessage = (e) => {
        let m; try { m = JSON.parse(e.data); } catch (x) { return; }
        const w = m && m.requestId && waiting.get(m.requestId);
        if (!w) return;                       // a push (userState, serverMessage...) or a reply to something else
        waiting.delete(m.requestId);
        if (m.action === "error") w.reject(Object.assign(new Error(m.message || "MekBay refused the request"), { code: m.code })); else w.resolve(m);
      };
      ws.onerror = () => { if (!opened) reject(new Error(refused)); };
      ws.onclose = () => { dropAll("The connection to MekBay closed"); if (!opened) reject(new Error(refused)); };
    });
  }
  // SHA-1 as base64url without padding: MekBay's `hash` of a design's source text (utils/sha1.util.ts)
  async function sha1Url(bytes) {
    const d = new Uint8Array(await crypto.subtle.digest("SHA-1", bytes));
    let b = ""; for (const x of d) b += String.fromCharCode(x);
    return btoa(b).replaceAll("+", "-").replaceAll("/", "_").replace(/=+$/, "");
  }
  // base64 (standard alphabet) of zlib-deflated bytes -> the bytes (the browser's "deflate" stream is the zlib format)
  async function inflateB64(data) {
    const bin = Uint8Array.from(atob(data), (c) => c.charCodeAt(0));
    // with a limit (paranoia check F3, 2026-12-13): the design is checked for size AFTER inflating, so a few KB of "zip bomb" must stop here
    const reader = new Blob([bin]).stream().pipeThrough(new DecompressionStream("deflate")).getReader(), parts = []; let n = 0;
    for (;;) {
      const { done, value } = await reader.read(); if (done) break;
      n += value.length; if (n > 16 * 1024 * 1024) { reader.cancel().catch(() => {}); throw new Error("a design is far too large to be real (over 16 MB inflated)"); }
      parts.push(value);
    }
    const out = new Uint8Array(n); let at = 0; for (const p of parts) { out.set(p, at); at += p.length; } return out;
  }
  // a design's `data`: base64 (standard alphabet) of zlib-deflated UTF-8 text (models/custom-design-policy.ts inflateText, pako). The
  // browser's own "deflate" stream is the zlib format. Checked against `hash`, as MekBay's own page does.
  async function mekbayDecode(d) {
    if (d.format !== "mtf" && d.format !== "blk") throw new Error(`a design of a kind that is not read here (${d.format})`);
    if (typeof d.data !== "string" || d.data.length > BIG) throw new Error("the design is missing or too large");
    const bytes = await inflateB64(d.data);
    if (bytes.length > BIG) throw new Error("the design is too large");
    if (await sha1Url(bytes) !== d.hash) throw new Error("it failed its integrity check");
    return new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(bytes);
  }
  const mtfField = (text, key) => ((text.match(new RegExp(`^${key}:(.*)$`, "im")) || [])[1] || "").trim();
  // (a design that is no 'Mech, `.blk`, is listed only with Combined Arms on: `mbUnits`)
  const mekbayRow = (m, text) => (UT.isBlk(text) ? ((f) => ({ t: "mb", id: m.uuid, ...f, blk: true, name: `${f.chassis} ${f.model}`.trim() || m.uuid, bv: null, by: m.owned ? "mine" : "subscribed", priv: "public", canon: false, upd: m.hash, text }))(UT.facts(text)) : { t: "mb", id: m.uuid, name: `${mtfField(text, "chassis")} ${mtfField(text, "model")}`.trim() || m.uuid, clanname: mtfField(text, "clanname"), chassis: mtfField(text, "chassis"), model: mtfField(text, "model"), tons: +mtfField(text, "mass") || null, bv: null,
    by: m.owned ? "mine" : "subscribed", priv: "public", canon: false, upd: m.hash, text });
  const mbUnits = () => A.mekbay.units.filter((u) => !u.blk || lab.vehicles);
  // the account's custom units: the list (owned and subscribed, not deleted), then the designs in batches of 20 (a reply may leave some in
  // `remaining`, which are asked for again), each cached by its hash. Returns the rows and what was left out and why.
  async function mekbayList(uuid, progress) {
    const c = await mekbayConnect(uuid);
    try {
      const manifest = []; let cursor = null;
      do {
        const r = await c.ask({ action: "listCustomUnits", ...(cursor ? { cursor } : {}) });
        manifest.push(...(r.units || [])); cursor = r.nextCursor || null; progress(`${manifest.length} units listed`);
      } while (cursor);
      const live = manifest.filter((m) => m && !m.deleted && (m.owned || m.subscribed) && m.hash);
      const rows = [], skipped = [], byUuid = new Map(live.map((m) => [m.uuid, m]));
      let todo = [];
      for (const m of live) { const hit = await kvGet(`mekbay:${m.uuid}:${m.hash}`); if (typeof hit === "string") rows.push(mekbayRow(m, hit)); else todo.push(m.uuid); }
      while (todo.length) {
        const batch = todo.slice(0, 20), rest = todo.slice(20);
        progress(`${rows.length + skipped.length} of ${live.length} designs`);
        const r = await c.ask({ action: "getCustomUnits", unitUuids: batch });
        const remaining = r.remaining || [];
        if (remaining.length >= batch.length) throw new Error("MekBay would not send these designs");
        for (const d of r.designs || []) {
          const m = byUuid.get(d.uuid) || { uuid: d.uuid, owned: d.owned, hash: d.hash };
          try { const text = await mekbayDecode(d); await kvSet(`mekbay:${m.uuid}:${m.hash}`, text); rows.push(mekbayRow(m, text)); }
          catch (e) { skipped.push(`${d.uuid}: ${e.message}`); }
        }
        (r.missing || []).forEach((u) => skipped.push(`${u}: MekBay no longer has it`));
        todo = [...remaining, ...rest];
      }
      return { rows, skipped };
    } finally { c.close(); }
  }

  // ---- MekBay saved forces (C2)
  // a compact id is the 16 bytes of a UUID as 22 base64url characters (models/runtime/compact-uuid.ts); a unit's `uuid` is the 22 characters
  const COMPACT22 = /^[A-Za-z0-9_-]{22}$/;
  function unpackUuid(c) {
    if (!COMPACT22.test(c)) return c;                              // already a full UUID
    const bin = atob(c.replace(/-/g, "+").replace(/_/g, "/") + "==");
    const h = Array.from(bin, (ch) => ch.charCodeAt(0).toString(16).padStart(2, "0")).join("");
    return `${h.slice(0, 8)}-${h.slice(8, 12)}-${h.slice(12, 16)}-${h.slice(16, 20)}-${h.slice(20)}`;
  }
  // MekBay's stock units (tools/make_mekbay_units.py; loaded the first time a force is read): UUID -> {name, tons, other: it is a LAM or QuadVee} for a 'Mech;
  // {id, suits, name: its old name, other} for a vehicle, infantry..., `id` being our unit that stands for it; {strange: "Aero"...} for what cannot play here
  let CATALOG = null;
  async function mekbayCatalog() {
    if (CATALOG) return CATALOG;
    const r = await fetch("mekbay_units.json");
    if (!r.ok) throw new Error("the table of MekBay's stock units (mekbay_units.json) could not be loaded");
    const d = await r.json();
    CATALOG = new Map([...d.units.map(([u, name, tons, other]) => [u, { name, tons, other: !!other }]), ...d.others.map(([u, id, suits, name]) => [u, { id, suits, name, other: true }]),
      ...d.strange.map(([u, name, strange]) => [u, { name, strange }])]);
    return CATALOG;
  }
  const STRANGE = { Aero: "aerospace units do not play in BattleROM", Building: "buildings are no units in BattleROM", "Handheld Weapon": "handheld weapons are no units in BattleROM" };
  // the Lab's own unit for a MekBay unit name: the name as the Lab shows it ("Chassis Model"), or with the Clan name in it, which MekBay writes ("Daishi (Dire
  // Wolf) A") and the Lab keeps apart; the weight when two units share a name
  const normName = (n) => n.toLowerCase().replace(/\s+/g, "");      // spaces do not count ("Ha Otoko -HR", our "Ha Otoko-HR")
  function labUnitByName(name, tons) {
    const hits = lab.units.filter((u) => u.ok !== false && (normName(u.name) === normName(name) || (u.clanname && normName(`${u.chassis} (${u.clanname}) ${u.model || ""}`) === normName(name))));
    return hits.length > 1 ? (hits.find((u) => u.tons === tons) || hits[0]) : hits[0];
  }
  // the account's saved Classic BattleTech forces (one page of 50 at a time, newest first); Alpha Strike forces are counted and left out
  async function mekbayForceList(uuid, progress) {
    const c = await mekbayConnect(uuid);
    try {
      const rows = []; let cursor = null, as = 0;
      do {
        const r = await c.ask({ action: "listForces", forcePersistenceRevision: MEKBAY_FORCE_REV, uuid, sortBy: "timestamp", pageSize: 50,
          ...(cursor ? { afterInstanceId: cursor.id, afterTimestamp: cursor.ts } : {}) });
        for (const f of r.data || []) {
          if (f.type !== "cbt") { as++; continue; }
          const n = (f.groups || []).reduce((k, g) => k + (g.units || []).length, 0);
          rows.push({ t: "force", id: f.instanceId, name: (f.name || "").trim() || `Unnamed force (${n} unit${n === 1 ? "" : "s"})`, tons: n, bv: f.bv == null ? null : f.bv,
            by: new Date(f.timestamp).toLocaleDateString(), priv: "public", canon: false, upd: f.timestamp });
        }
        cursor = r.nextCursor ? { id: r.nextCursor, ts: r.nextTimestamp } : null; progress(`${rows.length} forces`);
      } while (cursor);
      return { rows, as };
    } finally { c.close(); }
  }
  // one force -> team entries: stock units by name (skills from crew[0]), custom designs from the record itself; and what could not be
  async function mekbayForceUnits(c, uuid, force) {
    const r = await c.ask({ action: "getForce", forcePersistenceRevision: MEKBAY_FORCE_REV, uuid, instanceId: force.id, ownedOnly: false });
    const rec = r.data;
    if (!rec) throw new Error("MekBay no longer has this force");
    if (rec.type !== "cbt" || rec.version !== 2) throw new Error(rec.version === 2 ? "only Classic BattleTech forces can be loaded" : "this force is saved in MekBay's old format (version 1), which is not read yet");
    let designs = [];
    if (rec.customDesigns && rec.customDesigns.data) {
      if (rec.customDesigns.data.length > BIG) throw new Error("the force's custom designs are too large");
      designs = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(await inflateB64(rec.customDesigns.data)));
    }
    return { ...(await forceEntries(rec, designs, force.name)), name: rec.name };
  }
  // the units of a force record (or of a share link, `linkRecord`) -> team entries, and notes on what could not be brought
  async function forceEntries(rec, designs, title) {
    const cat = await mekbayCatalog();
    const entries = [], notes = [];
    // units that are not 'Mechs need Combined Arms: with it off the player is asked, and "no" brings the 'Mechs alone
    const strangers = (rec.units || []).filter((u) => (u.customDesign != null ? (designs[u.customDesign] || {}).format === "blk" : (cat.get(unpackUuid(u.uuid)) || {}).other)).length;
    if (strangers && !lab.vehicles && confirm(`${title} holds ${strangers} unit${strangers === 1 ? "" : "s"} that ${strangers === 1 ? "is" : "are"} not 'Mechs. Switch Combined Arms on (Options tab) and bring ${strangers === 1 ? "it" : "them"} too?`)) {
      if (!(await UT.turnOn())) notes.push("the combined arms units could not be loaded");
    }
    const OFF = "not a 'Mech, and Combined Arms is off";
    const skill = (v, d) => (Number.isFinite(v) ? Math.max(0, Math.min(8, v)) : d);
    for (const u of rec.units || []) {
      const id = unpackUuid(u.uuid), pilot = (u.crew || []).find(Boolean) || {}, g = skill(pilot.g, 4), p = skill(pilot.p, 5);
      let entry;
      if (u.customDesign != null) {
        const d = designs[u.customDesign];
        if (!d || d.uuid !== id || !["mtf", "blk"].includes(d.format) || typeof d.source !== "string") { notes.push(`${(rec.customDesigns.previews || [])[u.customDesign]?.[0] || id}: a custom design that is missing or of an unknown kind`); continue; }
        if (d.format === "blk" && !lab.vehicles) { notes.push(`${(rec.customDesigns.previews || [])[u.customDesign]?.[0] || id}: ${OFF}`); continue; }
        const cu = await customFromText(d.source, `MekBay ${id}`);
        if (cu.error) { notes.push(`${(rec.customDesigns.previews || [])[u.customDesign]?.[0] || id}: ${cu.error}`); continue; }
        entry = { ...cu.entry, gunnery: g, piloting: p };
        cu.warnings.slice(0, 2).forEach((w) => notes.push(`${entry.name}: the engine says "${w}"`));
      } else {
        const known = cat.get(id);
        if (!known) { notes.push(`${id}: a unit this table of MekBay's units does not have (it is newer than the table)`); continue; }
        const called = known.name || known.id.replace(/^.*\/|\.blk$/g, "");
        if (known.strange) { notes.push(`${called}: ${STRANGE[known.strange] || "not a unit BattleROM can play"}`); continue; }
        if (known.other && !lab.vehicles) { notes.push(`${called}: ${OFF}`); continue; }
        const lu = known.id ? lab.byId.get(known.id) : labUnitByName(known.name, known.tons);
        if (!lu || lu.ok === false) { notes.push(`${called}: ${lu ? lu.why : "not in BattleROM's unit list (part of its equipment is not built here yet, or the unit is newer than the list)"}`); continue; }
        entry = unitEntry(lu.id, g, p);
        if (known.suits && known.suits !== lu.men) entry.suits = known.suits;
        // another unit stands for it here: said, unless only the squad's size is gone from the name
        const plain = (n) => normName(n.replace(/\(?\bsq[dn]\s*\d\b\)?/gi, " "));
        if (known.name && known.id && plain(known.name) !== plain(lu.name)) notes.push(`${known.name}: plays as ${lu.name}`);
      }
      if (u.destroyed) notes.push(`${entry.name}: was marked destroyed in MekBay; added at full strength`);
      entries.push(entry);
    }
    return { entries, notes };
  }
  // A MEKBAY SHARE LINK (its Share button; utils/force-url.util.ts). A force that was never saved carries its units in the address: `units` = groups parted by "|",
  // each "name;formation~" (may be missing) and its units parted by ",", each uuid[:gunnery[:piloting]]; no account is needed for that. A saved force carries only
  // its number(s), `instance` ("enemy:" in front of an opponent's), which MekBay itself must be asked for. null = no such link
  function parseForceLink(text) {
    let q; try { const u = new URL(text.trim()); if (!/(^|\.)mekbay\.com$/i.test(u.hostname) && u.protocol !== "web+mekbay:") return null; q = u.searchParams; } catch (e) { return null; }
    const units = (q.get("units") || "").split("|").flatMap((g) => g.slice(g.indexOf("~") + 1).split(",")).filter((x) => x.trim()).map((x) => {
      const [uuid, g, p] = x.trim().split(":"); return { uuid, crew: [{ ...(g ? { g: parseInt(g, 10) } : {}), ...(p ? { p: parseInt(p, 10) } : {}) }] };
    });
    if (!units.length && q.get("shareUnit")) units.push({ uuid: q.get("shareUnit"), crew: [] });
    const ids = (q.get("instance") || "").split(",").map((x) => x.replace(/^enemy:/, "").trim()).filter(Boolean);
    return units.length || ids.length ? { as: q.get("gs") === "as", units, ids, name: q.get("name") || "The MekBay link" } : null;
  }

  // ---- a custom team entry from unit text; the engine reads it (unit_eval) for the BV and for what it did not understand
  window.customFromText = async function customFromText(text, src) {
    const r = await api("unit_eval", { text });
    const u = r && r.unit;
    if (!u || !u.ok) return { error: (u && u.why) || (r && r.error) || "the engine could not read this unit" };
    const name = (u.name || "").trim() || src;
    const id = `custom:${src}`;
    if (UT.isBlk(text)) { if (!lab.vehicles) return { error: "it is not a 'Mech, and Combined Arms is off" }; return { entry: { ...modifiedEntry(text, id, 4, 5, { bv: u.bv, custom: true, src }), ...(u.men != null ? { men: u.men, bvs: u.bvs } : {}), anti_mech: u.anti_mech }, warnings: u.warnings || [] }; }
    return { entry: { id, base: id, name, tons: u.tons, bv: u.bv, gunnery: 4, piloting: 5, mtf: text, custom: true, src }, warnings: u.warnings || [] };
  };

  // ---- the accounts: two sections, both active at once; their lists fill the Add units picker (Source choice)
  const DAY = 24 * 3600 * 1000;
  const A = { mordel: { rows: [], at: 0, busy: false, err: "", msg: "" }, mekbay: { units: [], forces: [], skipped: [], as: 0, at: 0, busy: false, err: "", msg: "" } };
  const S = { src: "all", sel: new Set(), busy: false };      // the picker's state: the Source chosen, and the rows ticked in it
  const keyMo = () => getKey(KEY), idMb = () => getKey(KEY_MB);
  const when = (t) => (!t ? "not loaded yet" : Date.now() - t < 120000 ? "updated just now" : `updated ${new Date(t).toLocaleDateString()}`);
  const KEY_OK = /^mn_[0-9a-f]{64}$/;
  const rowKey = (u) => `${u.t}:${u.id}`;
  // "All" (the owner, 2026-12-03: first option, above Library): every linked account's mechs, then the whole Library, in one list
  const libRows = () => (lab.units || []).filter((u) => u.ok).map((u) => ({ t: "lib", id: u.id, name: u.name, chassis: u.chassis, clanname: u.clanname, model: u.model, tons: u.tons, bv: u.bv, also: u.also, canon: true, priv: "public" }));
  // `pool`: every unit of the Source; `rowsOf`: those of the type chosen (lab_types.js). A Mordel.Net row is judged with what its file said, once read (`factsOf`)
  const pool = () => (S.src === "all" ? [...moUnits(), ...mbUnits(), ...libRows()] : S.src === "mordel" ? moUnits() : S.src === "mekbay-units" ? mbUnits() : S.src === "mekbay-forces" ? A.mekbay.forces : []);
  const known = (u) => (u.blk && u.kind === undefined && factsOf(u) ? { ...factsOf(u), ...u } : u);
  const rowsOf = () => (S.src === "mekbay-forces" ? pool() : pool().filter((u) => UT.shown(known(u))));
  // the units a Source has that only Combined Arms brings, in words ("" = none)
  function hiddenWords(src) {
    if (lab.vehicles) return "";
    const mo = src === "all" || src === "mordel" ? A.mordel.rows.filter((u) => u.blk) : [], mb = src === "all" || src === "mekbay-units" ? A.mekbay.units.filter((u) => u.blk).length : 0;
    return [mo.length ? `${inWords(mo)} from Mordel.Net` : "", mb ? `${mb} custom unit${mb === 1 ? "" : "s"} from MekBay` : ""].filter(Boolean).join(", ");
  }

  // a failed load is LOUD (the owner, 2026-12-04: "let the load fail loudly"): the page's alert line and the picker's status say which account and why,
  // not only the status line inside the accounts dialog (which is closed). It stays until a load works or Refresh is pressed.
  // TRUST BUT VERIFY (the owner, 2026-12-02; text written from the paranoia check, INTEGRATION__PARANOIA_FINDINGS_2026-12-13.md)
  el("cu-trust-btn").addEventListener("click", () => { const p = el("cu-trust"); p.hidden = !p.hidden; el("cu-trust-btn").setAttribute("aria-expanded", String(!p.hidden)); });
  const loud = (who, msg) => { const t = `${who} could not be loaded: ${msg} (Accounts: Refresh tries again.)`; el("run-error").textContent = t; el("cu-status").textContent = t; };
  const quiet = (who) => { const t = el("run-error").textContent; if (t.startsWith(who)) el("run-error").textContent = ""; };
  async function loadMordel(force) {
    const key = keyMo(), a = A.mordel;
    if (!key) { a.rows = []; a.at = 0; a.err = ""; changed(); return; }
    // (`all`: the list was asked for with the vehicles and ProtoMechs in it. One kept from before that is shown, and asked for again at once)
    const c = await kvGet("mordel-list:mine");
    const mine = c && c.rows && c.key === key, whole = mine && c.all;
    if (mine && !a.rows.length) { a.rows = c.rows; a.at = c.at; changed(); }
    if (a.busy) return;                                   // one load at a time
    // ONCE A DAY (the owner, 2026-12-04: "only update their unit lists once a day when the website is accessed ... no continuous checks"): the day
    // counts from the last ATTEMPT, a failed one too (a failed load used to be tried again at every visit); Refresh forces a new one
    const tried = await kvGet("mordel-try");
    if (window.LOG) window.LOG("load", `mordel force=${!!force} lastTry=${tried ? Math.round((Date.now() - tried.at) / 60000) + " min ago" : "never"} cached=${!!mine}`);
    if (!force && tried && tried.all && tried.key === key && Date.now() - tried.at < DAY) { if (tried.err && !a.err) { a.err = tried.err; loud("Mordel.Net", tried.err); changed(); } return; }
    if (!force && whole && Date.now() - c.at < DAY) return;
    await kvSet("mordel-try", { at: Date.now(), key, all: true });
    a.busy = true; a.err = ""; quiet("Mordel.Net"); changed();
    try {
      const rows = await mordelList("mine", key, (n) => { a.msg = `${n} units so far`; changed(); });
      a.rows = rows; a.at = Date.now(); await kvSet("mordel-list:mine", { at: a.at, rows, key, all: true });
    } catch (e) { a.err = e.message; loud("Mordel.Net", e.message); await kvSet("mordel-try", { at: Date.now(), key, all: true, err: e.message }); } finally { a.busy = false; a.msg = ""; changed(); }
  }
  async function loadMekbay(force) {
    const id = idMb(), a = A.mekbay;
    if (!id) { a.units = []; a.forces = []; a.skipped = []; a.as = 0; a.at = 0; a.err = ""; changed(); return; }
    const cu = await kvGet("mekbay-list"), cf = await kvGet("mekbay-forces");
    const haveU = cu && cu.rows && cu.id === id, haveF = cf && cf.rows && cf.id === id;
    if (haveU && !a.units.length) { a.units = cu.rows; a.skipped = cu.skipped || []; a.at = cu.at; }
    if (haveF && !a.forces.length) { a.forces = cf.rows; a.as = cf.as || 0; }
    changed();
    if (a.busy) return;                                   // one load at a time
    // once a day, counted from the last attempt, a failed one too (see loadMordel); Refresh forces a new one
    const tried = await kvGet("mekbay-try");
    if (window.LOG) window.LOG("load", `mekbay force=${!!force} lastTry=${tried ? Math.round((Date.now() - tried.at) / 60000) + " min ago" : "never"} cached=${haveU && haveF}`);
    if (!force && tried && tried.id === id && Date.now() - tried.at < DAY) { if (tried.err && !a.err) { a.err = tried.err; loud("MekBay", tried.err); changed(); } return; }
    if (!force && haveU && haveF && Date.now() - Math.min(cu.at, cf.at) < DAY) return;
    await kvSet("mekbay-try", { at: Date.now(), id });
    a.busy = true; a.err = ""; quiet("MekBay"); changed();
    try {
      const r = await mekbayList(id, (m) => { a.msg = m; changed(); });
      a.units = r.rows; a.skipped = r.skipped; a.at = Date.now(); await kvSet("mekbay-list", { at: a.at, rows: r.rows, skipped: r.skipped, id });
      a.msg = "reading saved forces"; changed();
      const f = await mekbayForceList(id, (m) => { a.msg = m; changed(); });
      a.forces = f.rows; a.as = f.as; await kvSet("mekbay-forces", { at: Date.now(), rows: f.rows, as: f.as, id });
    } catch (e) { a.err = e.message; loud("MekBay", e.message); await kvSet("mekbay-try", { at: Date.now(), id, err: e.message }); } finally { a.busy = false; a.msg = ""; changed(); }
  }

  // ---- what the dialog and the picker show
  function changed() {
    const mo = A.mordel, mb = A.mekbay;
    if (window.LOG) window.LOG("changed", `mordel busy=${mo.busy} rows=${mo.rows.length} | mekbay busy=${mb.busy} units=${mb.units.length} | ${mb.msg || mo.msg || ""}`);
    el("mo-status").textContent = !keyMo() ? "Not linked." : mo.busy ? `Linked. Loading your units (${mo.msg || "asking Mordel.Net"})...` : mo.err ? `Linked. ${mo.err}` : `Linked: ${inWords(moUnits())}, ${when(mo.at)}.`;
    el("mb-status").textContent = !idMb() ? "Not linked." : mb.busy ? `Linked. Checking MekBay (${mb.msg || "connecting"})...` : mb.err ? `Linked. ${mb.err}` : `Linked: ${mbUnits().length} custom ${lab.vehicles ? "units" : "mechs"} and ${mb.forces.length} saved forces, ${when(mb.at)}.`;
    el("mo-refresh").disabled = !keyMo() || mo.busy; el("mb-refresh").disabled = !idMb() || mb.busy;
    el("mo-forget").disabled = !keyMo(); el("mb-forget").disabled = !idMb();
    el("mo-add").disabled = !keyMo();
    el("cu-notes").textContent = [...mb.skipped, ...(mb.as ? [`${mb.as} Alpha Strike force${mb.as === 1 ? "" : "s"} left out (only Classic BattleTech is played here).`] : [])].join("\n");
    more();
    // the picker's Source choice: the Library, and each account that is linked
    const opts = [["library", "Library"]];
    if (keyMo() || idMb()) opts.unshift(["all", "All (Library and my accounts)"]);
    if (keyMo()) opts.push(["mordel", `Mordel.Net: my units (${moUnits().length})`]);
    if (idMb()) opts.push(["mekbay-units", `MekBay: my custom units (${mbUnits().length})`], ["mekbay-forces", `MekBay: my saved forces (${mb.forces.length})`]);
    const sel = el("ub-source");
    // `changed` runs on every progress tick of an account's load (about once a second): the Source list is rebuilt only when its text changed, and
    // never while it is open (a rebuild closes an open drop-down, so the player could not pick a source), and the list below keeps its scroll
    const html = opts.map(([v, t]) => `<option value="${v}">${t}</option>`).join("");
    if (html === S.optHtml) { if (S.src !== "library") draw(); return; }
    if (document.activeElement === sel) return;       // its blur runs `changed` again
    S.optHtml = html; sel.innerHTML = html;
    if (!opts.some(([v]) => v === S.src)) S.src = "library";   // "All" only exists while an account is linked
    sel.value = S.src; el("ub-source-wrap").hidden = opts.length < 2;
    showSource();
  }
  function showSource() {
    const lib = S.src === "library";
    UT.source(!lib && S.src !== "all"); more();
    el("ub-lib").hidden = !lib; el("cu-wrap").hidden = lib;
    el("cu-count").textContent = ""; el("cu-status").textContent = lib ? "" : el("cu-status").textContent;
    if (!lib) draw(); else if (lab.vehicles && lab.teams.length) drawBrowser();     // (the library's list may be another type's again)
    if (typeof drawAddTo === "function") drawAddTo();
  }
  // ---- what the engine reads from a linked unit's file, for the advanced search (kept by the file's update stamp, so a changed design is read again)
  const FACTS = new Map(), factsKey = (u) => `facts:${rowKey(u)}:${u.upd}`;
  const factsOf = (u) => FACTS.get(factsKey(u));
  let factsBusy = false, factsQueue = [];
  function wantFacts(rows) {
    factsQueue = rows;
    if (!factsBusy && rows.length) readFacts();
  }
  async function readFacts() {
    factsBusy = true; let n = 0;
    try {
      while (factsQueue.length) {
        const u = factsQueue.shift(), k = factsKey(u);
        if (FACTS.has(k)) continue;
        el("cu-status").textContent = `Reading ${factsQueue.length + 1} linked designs for the search...`;
        let f = await kvGet(k);
        if (!f) {
          try {
            const text = u.text || await mordelFile(u, keyMo());
            const r = await api("unit_eval", { text });
            f = r && r.unit && r.unit.ok ? r.unit : { bad: true };
            delete f.name; delete f.tons; delete f.bv; delete f.id; delete f.source;     // the list's own name, tons and BV stand
            await kvSet(k, f);
          } catch (e) { f = { bad: true }; }
        }
        FACTS.set(k, f);
        if (++n % 10 === 0) { draw(); }
      }
    } finally {
      // clear only its own "Reading..." line: a message written meanwhile ("2 units added", a load error) stays (it was wiped when the read ended after an Add; check_web_custom, 2026-12-16)
      factsBusy = false; if (/^Reading \d+ linked designs/.test(el("cu-status").textContent)) el("cu-status").textContent = ""; draw();
    }
  }
  const rowParts = (u) => {
    if (u.t === "force") return { unit: u.name, model: "" };
    const f = u.chassis ? u : (factsOf(u) || {});
    return f.chassis ? { unit: f.chassis, model: f.model || "" } : { unit: u.name, model: "" };
  };
  function draw() {
    if (S.src === "library") return;
    UT.drawBar();
    const forces = S.src === "mekbay-forces", all = rowsOf();
    const words = nameWords(el("ub-name").value), cls = el("ub-class").value;
    ["Type", forces ? "Force" : "Unit", forces ? "" : "Model", forces ? "Units" : "Tons", "BV", forces ? "Saved" : "By"].forEach((t, i) => { el("cu-list").tHead.rows[0].cells[i + 1].textContent = t; });
    el("cu-list").tHead.rows[0].cells[0].innerHTML = EYE;
    // the ADVANCED SEARCH applies here too (the owner, 2026-12-07: "the custom units just sit on top of the filtered list"): a Library row is tested as the unit it is,
    // a linked unit with what the list knows of it (name, tons, BV); a filter on anything it has no data for turns it away
    // a linked unit is tested with what the engine read from its file (facts: equipment, armor, tech...), which fills in a moment after the list
    // (the owner, 2026-12-09: a search for equipment found none of his own units); until then it is turned away by any filter on those
    const advOk = (u) => forces || (typeof passes === "function" && passes(u.t === "lib" ? (lab.byId.get(u.id) || { ...u, ok: true }) : { ...(factsOf(u) || {}), ...u, ok: true }));
    const named = all.filter((u) => nameHit(u, words) !== null && (!cls || forces || classOf(u.tons) === cls));
    const hit = named.filter(advOk);
    // files to read: for the advanced search, and for a vehicle's Moves as and Kind, which Mordel.Net's list does not give
    if (!forces) wantFacts([...(typeof advNeedsFacts === "function" && advNeedsFacts() ? named.filter((u) => u.t !== "lib" && !factsOf(u)) : []),
      ...(UT.needsRead() ? pool().filter((u) => !factsOf(u) && UT.unread(u) && nameHit(u, words) !== null) : [])]);
    const shown = hit.slice(0, 200), body = el("cu-list").tBodies[0];
    const wrap = el("cu-wrap"), top = wrap.scrollTop;      // the list keeps its place when it is redrawn (a load's progress, a row picked)
    // the same rows as the last draw (a load's progress tick changes only the status line): leave the table alone, so it can be scrolled
    const sig = [S.src, forces, [...S.sel].join(","), shown.map(rowKey).join("|")].join("#");
    const same = sig === S.drawSig && body.rows.length === shown.length; S.drawSig = sig;
    if (!same) {
    body.innerHTML = "";
    for (const u of shown) {
      const tr = document.createElement("tr");
      tr.className = S.sel.has(rowKey(u)) ? "picked" : "";
      tr.innerHTML = `<td class="eye"></td><td></td><td></td><td></td><td></td><td></td><td></td>`;
      tr.cells[1].textContent = u.t === "force" ? "FORCE" : u.t === "im" ? "IM" : { vehicle: "VEH", infantry: "INF", armor: "BA", proto: "PM" }[UT.family(u)] || "BM";
      // unit and model in their own columns, as the library list has them (the owner, 2026-12-15): known from the list (library, MekBay) or from
      // the unit's file once the engine has read it (a Mordel.Net unit); until then the whole name stands in the unit column
      { const parts = rowParts(u), tag = u.priv !== "public" ? ` (${u.priv.replace("_", "-")})` : "";
        const cell = (c, text) => { const sp = document.createElement("span"); sp.className = "nm"; sp.textContent = text; tr.cells[c].title = text; tr.cells[c].appendChild(sp); };
        cell(2, parts.unit + (parts.model ? "" : tag)); if (parts.model) cell(3, parts.model + tag);
        const was = wasNote(u, words); if (was) { const sm = document.createElement("small"); sm.textContent = ` ${was}`; (tr.cells[3].firstChild || tr.cells[2].firstChild).appendChild(sm); } }
      tr.cells[4].textContent = u.tons; tr.cells[5].textContent = u.bv == null ? "" : u.bv; tr.cells[6].textContent = u.canon ? "Official" : u.by;
      // the same ways of working as the library list (the owner, 2026-12-07): an eye previews the unit's sheet, a long press does too, a double click
      // (a double tap on a touch screen) adds the unit
      if (u.t !== "force") { tr.cells[0].innerHTML = `<span class="eyebtn" data-eye title="Open this unit's sheet">${EYE}</span>`; tr.cells[0].firstChild.addEventListener("click", (e) => { e.stopPropagation(); previewRow(u); }); }
      tr.addEventListener("click", () => { const k = rowKey(u); S.sel.has(k) ? S.sel.delete(k) : S.sel.add(k); draw(); drawAddTo(); });
      let added = 0, tapAt = 0, tapX = 0, tapY = 0;
      const addThis = () => { if (S.busy || Date.now() - added < 800) return; added = Date.now(); S.sel = new Set([rowKey(u)]); addSelected(); };
      tr.addEventListener("dblclick", addThis);
      tr.addEventListener("pointerup", (e) => {
        if (e.pointerType === "mouse" || e.target.closest("[data-eye]")) return;
        const now = Date.now(), near = Math.hypot(e.clientX - tapX, e.clientY - tapY) < 24;
        if (now - tapAt < 400 && near) { tapAt = 0; addThis(); } else { tapAt = now; tapX = e.clientX; tapY = e.clientY; }
      });
      if (u.t !== "force") onLongPress(tr, () => previewRow(u), "Double-tap a unit to add it; press and hold to see its sheet.");
      body.appendChild(tr);
    }
    wrap.scrollTop = top;
    }
    el("cu-count").textContent = all.length ? `${hit.length} of ${all.length} ${forces ? "forces" : "units"}${hit.length > shown.length ? ` (first ${shown.length} shown: type more of the name)` : ""}` : (forces ? "No saved forces." : pool().length ? `0 of ${pool().length} units` : "Nothing loaded for this source yet.");
  }
  // the line and the button for the units that only Combined Arms brings: over the picker's list (under it a phone would not show it) and in the accounts window
  function more() {
    for (const [id, src] of [["cu-more", S.src], ["cu-more2", "all"]]) { const w = hiddenWords(src), box = el(id); box.hidden = !w; box.firstElementChild.textContent = `Not shown, because Combined Arms is off: ${w}.`; }
  }

  // ---- adding rows to the team the picker is open for
  const note = (t) => { el("cu-status").textContent = t; };
  async function addForces(picks) {
    const id = idMb(), team = lab.teams[lab.addTo];
    const notes = []; let added = 0, c = null;
    try {
      note("Connecting to MekBay...");
      c = await mekbayConnect(id);
      for (const f of picks) {
        note(`Reading force ${f.name}...`);
        try {
          const r = await mekbayForceUnits(c, id, f);
          if (window.LOG) window.LOG("ADD", `linked unit(s) into ${team.name}`); team.units.push(...r.entries); added += r.entries.length;
          r.notes.forEach((n) => notes.push(`${f.name}: ${n}`));
        } catch (e) { notes.push(`${f.name}: ${e.message}`); }
      }
    } catch (e) { notes.push(e.message); } finally { if (c) c.close(); }
    return { added, notes };
  }
  async function addLink() {
    const team = lab.teams[lab.addTo], l = parseForceLink(el("mb-one").value), say = (t) => { el("cu-notes").textContent = t; };
    if (!team || S.busy) return;
    if (!l) { say("That is not a MekBay force link: in MekBay press Share on a force and copy the address (https://mekbay.com/?...)."); return; }
    if (l.as && l.units.length) { say("That is an Alpha Strike force; only Classic BattleTech is played here."); return; }
    if (l.ids.length && !idMb()) { say("That link names a force saved at MekBay, which only MekBay can open: link your MekBay user id above first. (A link to a force that was not saved holds its units itself and needs no id.)"); if (!l.units.length) return; }
    S.busy = true; el("mb-add").disabled = true; say("Reading the force...");
    let added = 0; const notes = [];
    try {
      if (l.units.length) { const r = await forceEntries({ units: l.units }, [], l.name); if (window.LOG) window.LOG("ADD", `linked unit(s) into ${team.name}`); team.units.push(...r.entries); added += r.entries.length; notes.push(...r.notes); }
      if (l.ids.length && idMb()) { const r = await addForces(l.ids.map((id) => ({ id, name: l.ids.length > 1 ? `Force ${l.ids.indexOf(id) + 1}` : "The force" }))); added += r.added; notes.push(...r.notes); }
      if (added) el("mb-one").value = "";
    } catch (e) { notes.push(e.message); } finally { S.busy = false; el("mb-add").disabled = false; }
    save(); drawTeams(); drawAddTo();
    say([`${added} unit${added === 1 ? "" : "s"} added to ${team.name}.`, ...notes].join("\n"));
  }
  async function addRows(picks, key) {
    const team = lab.teams[lab.addTo]; const notes = []; let added = 0;
    for (let i = 0; i < picks.length; i++) {
      const u = picks[i];
      note(`Fetching ${i + 1} of ${picks.length}: ${u.name}...`);
      let text;
      try { text = u.text || await mordelFile(u, key); } catch (e) { notes.push(`${u.name}: ${e.message}`); continue; }
      const c = await customFromText(text, u.t === "mb" ? `MekBay ${u.id}` : `Mordel ${u.t} ${u.id}`);
      if (c.error) { notes.push(`${u.name}: ${c.error}`); continue; }
      if (window.LOG) window.LOG("ADD", `linked unit(s) into ${team.name}`); team.units.push(c.entry); added++;
      c.warnings.slice(0, 4).forEach((w) => notes.push(`${u.name}: the engine says "${w}"`));
      if (c.entry.bv != null && u.bv && Math.abs(c.entry.bv - u.bv) > Math.max(5, u.bv * 0.02)) notes.push(`${u.name}: Battle Value here is ${c.entry.bv}, Mordel.Net shows ${u.bv} (equipment or rules the engine reads differently)`);
    }
    return { added, notes };
  }
  // the sheet of a unit in this list: a Library row is a stock unit; a linked unit's file is fetched first
  async function previewRow(u) {
    if (u.t === "lib") { openSheet(u.id, null, null); return; }
    note(`Fetching ${u.name}...`);
    try { const text = u.text || await mordelFile(u, keyMo()); note(""); openSheet(u.name, null, null, text); } catch (e) { note(`${u.name}: ${e.message}`); }
  }
  async function addSelected() {
    const team = lab.teams[lab.addTo]; if (!team || S.busy) return;
    const picks = pool().filter((u) => S.sel.has(rowKey(u)));      // ticked rows count whatever the filters show now
    S.busy = true;
    let r;
    try {
      const lib = picks.filter((u) => u.t === "lib"), rest = picks.filter((u) => u.t !== "lib");
      r = S.src === "mekbay-forces" ? await addForces(picks) : await addRows(rest, keyMo());
      if (lib.length) { addUnits(team, lib.map((u) => u.id)); r.added += lib.length; }     // Library rows of the "All" list: ordinary stock units
    } finally { S.busy = false; }
    save(); drawTeams(); draw(); drawAddTo();
    note(`${r.added} unit${r.added === 1 ? "" : "s"} added to ${team.name}.${r.notes.length ? " Notes: " + r.notes.join(" | ") : ""}`);
  }
  // ONE Mordel unit by its id or its web address (https://mordel.net/tro.php?a=vt&ut=bm&id=100355): one request, no search (the owner, 2026-12-02)
  function parseMordelUnit(text) {
    const t = text.trim();
    if (/^\d+$/.test(t)) return { ut: "bm", id: t };
    try { const u = new URL(t); if (/(^|\.)mordel\.net$/i.test(u.hostname)) { const ut = (u.searchParams.get("ut") || "bm").toLowerCase(), id = u.searchParams.get("id"); if (/^[a-z]{2}$/.test(ut) && /^\d+$/.test(id || "")) return { ut, id }; } } catch (e) { /* not an address */ }
    return null;
  }
  async function addOne() {
    const team = lab.teams[lab.addTo], p = parseMordelUnit(el("mo-one").value);
    if (!team) return;
    if (!p) { el("cu-notes").textContent = "That is not a Mordel.Net unit id or address (a number, or an address with ut= and id=)."; return; }
    if (!MORDEL_TYPES[p.ut]) { el("cu-notes").textContent = `Mordel.Net has no unit type "${p.ut}" (bm, im, cv or pm).`; return; }
    if (MORDEL_FAMILY[p.ut] && !lab.vehicles && !(confirm(`That is a ${MORDEL_TYPES[p.ut]}, not a 'Mech. Switch Combined Arms on (Options tab) and add it?`) && await UT.turnOn())) { el("cu-notes").textContent = "Not added: Combined Arms is off."; return; }
    el("mo-add").disabled = true; el("cu-notes").textContent = "Fetching the unit from Mordel.Net...";
    try {
      const text = await mordelGet(`/units/${p.ut}/${p.id}/files/megamek`, keyMo(), true);
      const c = await customFromText(text, `Mordel ${p.ut} ${p.id}`);
      if (c.error) { el("cu-notes").textContent = c.error; return; }
      if (window.LOG) window.LOG("ADD", `linked unit(s) into ${team.name}`); team.units.push(c.entry); save(); drawTeams();
      el("mo-one").value = "";
      el("cu-notes").textContent = `${c.entry.name} added to ${team.name}.` + c.warnings.slice(0, 4).map((w) => `\nthe engine says "${w}"`).join("");
    } catch (e) { el("cu-notes").textContent = e.message; } finally { el("mo-add").disabled = !keyMo(); }
  }

  function wire() {
    const open = el("cu-open");
    if (!open) return;
    open.addEventListener("click", () => { el("custom").hidden = false; changed(); });
    el("cu-close").addEventListener("click", () => { el("custom").hidden = true; });
    el("cu-files").addEventListener("click", () => el("ub-fileinput").click());
    // Mordel.Net
    el("mo-link").addEventListener("click", () => {
      const k = el("mo-key").value.trim();
      if (!KEY_OK.test(k)) { el("mo-status").textContent = "That is not a Mordel API key: it starts with mn_ and has 64 letters and digits."; return; }
      setKey(k, KEY); el("mo-key").value = ""; loadMordel(true);
    });
    el("mo-refresh").addEventListener("click", () => loadMordel(true));
    el("mo-forget").addEventListener("click", () => { setKey("", KEY); el("mo-key").value = ""; A.mordel.rows = []; A.mordel.at = 0; A.mordel.err = ""; changed(); el("cu-notes").textContent = "The key is forgotten here (replace it on Mordel.Net to cancel it there)."; });
    el("mo-add").addEventListener("click", addOne);
    el("mo-one").addEventListener("keydown", (e) => { if (e.key === "Enter") addOne(); });
    // MekBay
    el("mb-link").addEventListener("click", () => {
      const k = el("mb-id").value.trim();
      if (!MEKBAY_ID_OK.test(k)) { el("mb-status").textContent = "That is not a MekBay user id (10 to 40 letters, digits and dashes)."; return; }
      setKey(k, KEY_MB); el("mb-id").value = ""; loadMekbay(true);
    });
    el("mb-refresh").addEventListener("click", () => loadMekbay(true));
    el("mb-add").addEventListener("click", addLink);
    el("mb-one").addEventListener("keydown", (e) => { if (e.key === "Enter") addLink(); });
    el("mb-forget").addEventListener("click", () => { setKey("", KEY_MB); el("mb-id").value = ""; Object.assign(A.mekbay, { units: [], forces: [], skipped: [], as: 0, at: 0, err: "" }); changed(); el("cu-notes").textContent = "The user id is forgotten here."; });
    for (const id of ["cu-more", "cu-more2"]) el(id).querySelector("button").addEventListener("click", () => UT.turnOn());
    // the picker
    el("ub-source").addEventListener("change", () => { S.src = el("ub-source").value; S.sel.clear(); showSource(); });
    el("ub-source").addEventListener("blur", () => changed());       // a rebuild held back while the list was open
    el("ub-name").addEventListener("input", draw);
    el("ub-class").addEventListener("change", draw);
    window.CU = { weaponNames: () => [...FACTS.values()].flatMap((f) => (f.weapons || []).map((w) => w[0])), redraw: draw, refresh: changed, active: () => S.src !== "library", forces: () => S.src === "mekbay-forces", pool: () => pool().map(known), untick: () => S.sel.clear(), count: () => S.sel.size, addSelected, clear: () => { S.sel.clear(); draw(); } };
    changed();
    // BOTH accounts load by themselves when the page opens, at most once a day each (the saved list is shown at once); not in the demo
    if (!window.LAB_DEMO) { loadMordel(false); loadMekbay(false); }
  }
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", wire); else wire();
})();
