// custom_units.js - CUSTOM UNITS in the Lab page (Daniel, 2026-12-01: "Phones need custom mechs").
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
// models/custom-design-policy.ts, utils/sha1.util.ts) and is checked here only against a scripted stand-in until tried on the real server.
// Saved forces (C2, 2026-12-02): `listForces` / `getForce` (type "cbt" only); a force names its stock units by catalog UUID, which
// mekbay_units.json (tools/make_mekbay_units.py, from MekBay's public catalog) turns into names that are matched against the Lab's own
// unit list; its custom designs travel inside the force record (deflated JSON); a pilot is crew[0] ({g, p}, defaults 4 and 5).
// Mordel's limits: 120 points a minute per key, a unit list page or a unit file costs 1; a 429 answer says how long to wait.
// The API has no name search, so the list of mechs is fetched once (type=bm,im; "mine" adds owner=me) and searched here.
(() => {
  const MORDEL = "https://www.mordel.net/api/v1";
  const KEY = "combatlab.mordel.key";
  const KEY_MB = "combatlab.mekbay.id";
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  const el = (id) => document.getElementById(id);

  // ---- a small key/value store in IndexedDB (a few thousand list rows do not fit localStorage's 5 MB on a phone)
  const dbOpen = () => new Promise((res, rej) => { const r = indexedDB.open("combatlab-custom", 1); r.onupgradeneeded = () => r.result.createObjectStore("kv"); r.onsuccess = () => res(r.result); r.onerror = () => rej(r.error); });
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
  // every mechs' summary (BattleMechs and IndustrialMechs), a page of up to 1000 at a time; scope "mine" = the key owner's own units
  // at every privacy level. Combat vehicles and ProtoMechs come as .blk files, which the engine does not play yet.
  async function mordelList(scope, key, progress) {
    let cursor = null; const out = [];
    do {
      const d = await mordelGet(`/units?type=bm,im&limit=1000${scope === "mine" ? "&owner=me" : ""}${cursor ? `&cursor=${encodeURIComponent(cursor)}` : ""}`, key);
      for (const u of d.units) out.push({ t: u.unit_type_short, id: u.id, name: u.name, tons: u.tons, bv: u.battle_value, by: u.designer, priv: u.privacy, canon: u.canon, upd: u.updated || u.created });
      cursor = d.next_cursor; progress(out.length);
    } while (cursor);
    return out;
  }
  // a unit's .mtf text (cached by the unit's update time, so a unit is fetched once until its designer changes it)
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
        ws.send(JSON.stringify({ action: "register", sessionId, requestId: crypto.randomUUID(), uuid, version: MEKBAY_PROTOCOL, forcePersistenceRevision: MEKBAY_FORCE_REV, appVersion: "combat-lab", buildBranch: "next", buildCommitNumber: 0 }));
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
    return new Uint8Array(await new Response(new Blob([bin]).stream().pipeThrough(new DecompressionStream("deflate"))).arrayBuffer());
  }
  // a design's `data`: base64 (standard alphabet) of zlib-deflated UTF-8 text (models/custom-design-policy.ts inflateText, pako). The
  // browser's own "deflate" stream is the zlib format. Checked against `hash`, as MekBay's own page does.
  async function mekbayDecode(d) {
    if (d.format !== "mtf") throw new Error("a vehicle or ProtoMech design (.blk) is not played yet");
    if (typeof d.data !== "string" || d.data.length > BIG) throw new Error("the design is missing or too large");
    const bytes = await inflateB64(d.data);
    if (bytes.length > BIG) throw new Error("the design is too large");
    if (await sha1Url(bytes) !== d.hash) throw new Error("it failed its integrity check");
    return new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(bytes);
  }
  const mtfField = (text, key) => ((text.match(new RegExp(`^${key}:(.*)$`, "im")) || [])[1] || "").trim();
  const mekbayRow = (m, text) => ({ t: "mb", id: m.uuid, name: `${mtfField(text, "chassis")} ${mtfField(text, "model")}`.trim() || m.uuid, tons: +mtfField(text, "mass") || null, bv: null,
    by: m.owned ? "mine" : "subscribed", priv: "public", canon: false, upd: m.hash, text });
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
  // MekBay's stock units: UUID -> {name, tons} (a table made from MekBay's public catalog; loaded the first time a force is read)
  let CATALOG = null;
  async function mekbayCatalog() {
    if (CATALOG) return CATALOG;
    const r = await fetch("mekbay_units.json");
    if (!r.ok) throw new Error("the table of MekBay's stock units (mekbay_units.json) could not be loaded");
    const d = await r.json();
    CATALOG = new Map(d.units.map(([u, name, tons]) => [u, { name, tons }]));
    return CATALOG;
  }
  // the Lab's own unit for a MekBay unit name: the name as the Lab shows it ("Chassis Model"), the weight when two units share a name
  const normName = (n) => n.toLowerCase().replace(/\s+/g, " ").trim();
  function labUnitByName(name, tons) {
    const hits = lab.units.filter((u) => u.ok !== false && normName(u.name) === normName(name));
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
    const cat = await mekbayCatalog();
    const entries = [], notes = [];
    const skill = (v, d) => (Number.isFinite(v) ? Math.max(0, Math.min(8, v)) : d);
    for (const u of rec.units || []) {
      const id = unpackUuid(u.uuid), pilot = (u.crew || []).find(Boolean) || {}, g = skill(pilot.g, 4), p = skill(pilot.p, 5);
      let entry;
      if (u.customDesign != null) {
        const d = designs[u.customDesign];
        if (!d || d.uuid !== id || d.format !== "mtf" || typeof d.source !== "string") { notes.push(`${(rec.customDesigns.previews || [])[u.customDesign]?.[0] || id}: a custom design that is missing or not a 'Mech`); continue; }
        const cu = await customFromText(d.source, `MekBay ${id}`);
        if (cu.error) { notes.push(`${(rec.customDesigns.previews || [])[u.customDesign]?.[0] || id}: ${cu.error}`); continue; }
        entry = { ...cu.entry, gunnery: g, piloting: p };
        cu.warnings.slice(0, 2).forEach((w) => notes.push(`${entry.name}: the engine says "${w}"`));
      } else {
        const known = cat.get(id);
        if (!known) { notes.push(`${id}: a unit this table of MekBay's units does not have (a vehicle, or newer than the table)`); continue; }
        const lu = labUnitByName(known.name, known.tons);
        if (!lu) { notes.push(`${known.name}: not in the Combat Lab's unit list`); continue; }
        entry = unitEntry(lu.id, g, p);
      }
      if (u.destroyed) notes.push(`${entry.name}: was marked destroyed in MekBay; added at full strength`);
      entries.push(entry);
    }
    return { entries, notes, name: rec.name };
  }

  // ---- a custom team entry from unit text; the engine reads it (unit_eval) for the BV and for what it did not understand
  window.customFromText = async function customFromText(text, src) {
    const r = await api("unit_eval", { text });
    const u = r && r.unit;
    if (!u || !u.ok) return { error: (u && u.why) || (r && r.error) || "the engine could not read this unit" };
    const name = (u.name || "").trim() || src;
    const id = `custom:${src}`;
    return { entry: { id, base: id, name, tons: u.tons, bv: u.bv, gunnery: 4, piloting: 5, mtf: text, custom: true, src }, warnings: u.warnings || [] };
  };

  // ---- the dialog
  const S = { scope: "mine", rows: [], sel: new Set(), busy: false };
  const note = (t) => { el("cu-status").textContent = t; };
  const mekbay = () => el("cu-scope").value.startsWith("mekbay");
  const keyOf = () => (el("cu-key").value.trim() || getKey(mekbay() ? KEY_MB : KEY));
  const rowKey = (u) => `${u.t}:${u.id}`;

  function draw() {
    const words = el("cu-search").value.toLowerCase().split(/\s+/).filter(Boolean);
    const forces = el("cu-scope").value === "mekbay-forces", tons = forces ? "" : el("cu-tons").value;
    ["Type", "Name", forces ? "Units" : "Tons", "BV", forces ? "Saved" : "By"].forEach((t, i) => { el("cu-list").tHead.rows[0].cells[i].textContent = t; });
    const hit = S.rows.filter((u) => words.every((w) => u.name.toLowerCase().includes(w)) && (!tons || u.tons === +tons));
    const shown = hit.slice(0, 200);
    const body = el("cu-list").tBodies[0];
    body.innerHTML = "";
    for (const u of shown) {
      const tr = document.createElement("tr");
      tr.className = S.sel.has(rowKey(u)) ? "picked" : "";
      tr.innerHTML = `<td></td><td></td><td></td><td></td><td></td>`;
      tr.cells[0].textContent = u.t === "force" ? "FORCE" : u.t === "im" ? "IM" : "BM";   // (MekBay units are shown as BM too)
      tr.cells[1].textContent = u.name + (u.priv !== "public" ? ` (${u.priv.replace("_", "-")})` : "");
      tr.cells[2].textContent = u.tons;
      tr.cells[3].textContent = u.bv == null ? "" : u.bv;
      tr.cells[4].textContent = u.canon ? "Official" : u.by;
      tr.addEventListener("click", () => { const k = rowKey(u); S.sel.has(k) ? S.sel.delete(k) : S.sel.add(k); draw(); });
      body.appendChild(tr);
    }
    el("cu-count").textContent = S.rows.length ? `${hit.length} of ${S.rows.length} ${forces ? "forces" : "mechs"}${hit.length > shown.length ? ` (first ${shown.length} shown: type more of the name)` : ""}` : "";
    el("cu-add").textContent = `Add selected (${S.sel.size}) to ${(lab.teams[lab.addTo] || {}).name || "the team"}`;
    el("cu-add").disabled = S.busy || !S.sel.size;
  }

  async function loadList(refresh) {
    const key = keyOf(), mb = mekbay();
    if (!key) { note(mb ? "Type your MekBay user id first." : "Paste your Mordel API key first (Mordel.Net: your profile, then API Key)."); return; }
    if (mb ? !MEKBAY_ID_OK.test(key) : !/^mn_[0-9a-f]{64}$/.test(key)) { note(mb ? "That is not a MekBay user id (10 to 40 letters, digits and dashes)." : "That is not a Mordel API key: it starts with mn_ and has 64 letters and digits after it."); return; }
    S.scope = el("cu-scope").value;
    const ck = mb ? "mekbay-list" : `mordel-list:${S.scope}`, forces = S.scope === "mekbay-forces";
    el("cu-notes").textContent = "";
    if (!refresh && !forces) { const c = await kvGet(ck); if (c && c.rows && (!mb || c.id === key)) { S.rows = c.rows; S.sel.clear(); note(`${c.rows.length} mechs from the saved list (${new Date(c.at).toLocaleDateString()}). Refresh list to update.`); draw(); return; } }
    S.busy = true; draw();
    try {
      if (forces) {
        note("Connecting to MekBay...");
        const r = await mekbayForceList(key, (m) => note(`MekBay: ${m}...`));
        S.rows = r.rows;
        el("cu-notes").textContent = r.as ? `${r.as} Alpha Strike force${r.as === 1 ? "" : "s"} left out (only Classic BattleTech is played here).` : "";
        note(`${S.rows.length} saved forces. Click one, then Add: its units go on the team with their pilots' skills.`);
      } else if (mb) {
        note("Connecting to MekBay...");
        const r = await mekbayList(key, (m) => note(`MekBay: ${m}...`));
        S.rows = r.rows;
        await kvSet(ck, { at: Date.now(), rows: S.rows, id: key });
        el("cu-notes").textContent = r.skipped.join("\n");
        note(`${S.rows.length} custom mechs.${r.skipped.length ? ` ${r.skipped.length} left out (see below).` : ""} Click names to select, then Add.`);
      } else {
        note("Asking Mordel.Net...");
        S.rows = await mordelList(S.scope, key, (n) => note(`Loading the list: ${n} mechs...`));
        await kvSet(ck, { at: Date.now(), rows: S.rows });
        note(`${S.rows.length} mechs. Click names to select, then Add.`);
      }
      setKey(key, mb ? KEY_MB : KEY); el("cu-key").value = "";
    } catch (e) { note(e.message); } finally { S.busy = false; S.sel.clear(); draw(); }
  }

  async function addForces() {
    const key = keyOf(), team = lab.teams[lab.addTo];
    if (!team) return;
    const picks = S.rows.filter((u) => S.sel.has(rowKey(u)));
    S.busy = true; draw();
    const notes = []; let added = 0, c = null;
    try {
      note("Connecting to MekBay...");
      c = await mekbayConnect(key);
      for (const f of picks) {
        note(`Reading force ${f.name}...`);
        try {
          const r = await mekbayForceUnits(c, key, f);
          team.units.push(...r.entries); added += r.entries.length; S.sel.delete(rowKey(f));
          r.notes.forEach((n) => notes.push(`${f.name}: ${n}`));
        } catch (e) { notes.push(`${f.name}: ${e.message}`); }
      }
    } catch (e) { notes.push(e.message); } finally { if (c) c.close(); S.busy = false; }
    save(); drawTeams(); draw();
    note(`${added} unit${added === 1 ? "" : "s"} added to ${team.name}.${notes.length ? " See the notes below." : ""}`);
    el("cu-notes").textContent = notes.join("\n");
  }

  async function addSelected() {
    if (el("cu-scope").value === "mekbay-forces") return addForces();
    const key = keyOf(), team = lab.teams[lab.addTo];
    if (!team) return;
    const picks = S.rows.filter((u) => S.sel.has(rowKey(u)));
    S.busy = true; draw();
    const notes = []; let added = 0;
    try {
      for (let i = 0; i < picks.length; i++) {
        const u = picks[i];
        note(`Fetching ${i + 1} of ${picks.length}: ${u.name}...`);
        let text;
        try { text = u.text || await mordelFile(u, key); } catch (e) { notes.push(`${u.name}: ${e.message}`); continue; }
        const c = await customFromText(text, u.t === "mb" ? `MekBay ${u.id}` : `Mordel ${u.t} ${u.id}`);
        if (c.error) { notes.push(`${u.name}: ${c.error}`); continue; }
        team.units.push(c.entry); added++; S.sel.delete(rowKey(u));
        c.warnings.slice(0, 4).forEach((w) => notes.push(`${u.name}: the engine says "${w}"`));
        if (c.entry.bv != null && u.bv && Math.abs(c.entry.bv - u.bv) > Math.max(5, u.bv * 0.02)) notes.push(`${u.name}: Battle Value here is ${c.entry.bv}, Mordel.Net shows ${u.bv} (equipment or rules the engine reads differently).`);
      }
    } finally { S.busy = false; }
    save(); drawTeams(); draw();
    note(`${added} added to ${team.name}.${notes.length ? " See the notes below." : ""}`);
    el("cu-notes").textContent = notes.join("\n");
  }

  function wire() {
    const open = el("cu-open");
    if (!open) return;
    open.addEventListener("click", () => { el("custom").hidden = false; if (getKey(mekbay() ? KEY_MB : KEY)) el("cu-key").placeholder = "(saved in this browser)"; draw(); });
    el("cu-close").addEventListener("click", () => { el("custom").hidden = true; });
    el("cu-load").addEventListener("click", () => loadList(false));
    el("cu-refresh").addEventListener("click", () => loadList(true));
    el("cu-forget").addEventListener("click", () => {
      const mb = mekbay(); setKey("", mb ? KEY_MB : KEY); el("cu-key").value = ""; el("cu-key").placeholder = mb ? "your MekBay user id" : "mn_...";
      note(mb ? "The user id is forgotten (the saved list stays on this device)." : "The key is forgotten (the saved list stays; replace the key on Mordel.Net to cancel it there).");
    });
    el("cu-scope").addEventListener("change", () => {
      const mb = mekbay();
      el("cu-keylabel").textContent = mb ? "MekBay id" : "Key";
      el("cu-key").placeholder = getKey(mb ? KEY_MB : KEY) ? "(saved in this browser)" : (mb ? "your MekBay user id" : "mn_...");
      el("cu-mbwarn").hidden = !mb; S.rows = []; S.sel.clear(); el("cu-notes").textContent = ""; note(""); draw();
    });
    el("cu-search").addEventListener("input", draw);
    el("cu-tons").addEventListener("change", draw);
    el("cu-add").addEventListener("click", addSelected);
    el("cu-files").addEventListener("click", () => el("ub-fileinput").click());
    el("cu-clear").addEventListener("click", () => { S.sel.clear(); draw(); });
  }
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", wire); else wire();
})();
