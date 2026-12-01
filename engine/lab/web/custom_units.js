// custom_units.js - CUSTOM UNITS in the Lab page (Daniel, 2026-12-01: "Phones need custom mechs").
// A custom unit is a unit file (.mtf) that is not in the unit pack. It is carried INSIDE the team entry (id "custom:<source>", the
// file's text in `mtf`, a `custom` mark), the same way an edited unit is (lab.js modifiedEntry): it is saved with the team, sent in
// the setup (so a saved run holds it) and sent to the other player online (lab_online.js trades the setup), so both browsers play the
// identical text. Nothing is written anywhere: it works in the website and on a phone.
// Sources: (A) .mtf files picked on the device (lab.js addFiles -> customFromText); (B) Mordel.net, through its published REST API
// (https://www.mordel.net/documentation.php?a=api&s=start): each player pastes their OWN API key, kept in this browser only and sent
// only to www.mordel.net (the API allows calls from any web page, so nothing passes through us); (C) MekBay waits for the MegaMek
// team's answer (PROJECT_MAP P-custom).
// Mordel's limits: 120 points a minute per key, a unit list page or a unit file costs 1; a 429 answer says how long to wait.
// The API has no name search, so the list of mechs is fetched once (type=bm,im; "mine" adds owner=me) and searched here.
(() => {
  const MORDEL = "https://www.mordel.net/api/v1";
  const KEY = "combatlab.mordel.key";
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
  const getKey = () => { try { return localStorage.getItem(KEY) || ""; } catch (e) { return ""; } };
  const setKey = (v) => { try { v ? localStorage.setItem(KEY, v) : localStorage.removeItem(KEY); } catch (e) { /* kept for this visit only */ } };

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
  const keyOf = () => (el("cu-key").value.trim() || getKey());
  const rowKey = (u) => `${u.t}:${u.id}`;

  function draw() {
    const words = el("cu-search").value.toLowerCase().split(/\s+/).filter(Boolean);
    const tons = el("cu-tons").value;
    const hit = S.rows.filter((u) => words.every((w) => u.name.toLowerCase().includes(w)) && (!tons || u.tons === +tons));
    const shown = hit.slice(0, 200);
    const body = el("cu-list").tBodies[0];
    body.innerHTML = "";
    for (const u of shown) {
      const tr = document.createElement("tr");
      tr.className = S.sel.has(rowKey(u)) ? "picked" : "";
      tr.innerHTML = `<td></td><td></td><td></td><td></td><td></td>`;
      tr.cells[0].textContent = u.t === "im" ? "IM" : "BM";
      tr.cells[1].textContent = u.name + (u.priv !== "public" ? ` (${u.priv.replace("_", "-")})` : "");
      tr.cells[2].textContent = u.tons;
      tr.cells[3].textContent = u.bv;
      tr.cells[4].textContent = u.canon ? "Official" : u.by;
      tr.addEventListener("click", () => { const k = rowKey(u); S.sel.has(k) ? S.sel.delete(k) : S.sel.add(k); draw(); });
      body.appendChild(tr);
    }
    el("cu-count").textContent = S.rows.length ? `${hit.length} of ${S.rows.length} mechs${hit.length > shown.length ? ` (first ${shown.length} shown: type more of the name)` : ""}` : "";
    el("cu-add").textContent = `Add selected (${S.sel.size}) to ${(lab.teams[lab.addTo] || {}).name || "the team"}`;
    el("cu-add").disabled = S.busy || !S.sel.size;
  }

  async function loadList(refresh) {
    const key = keyOf();
    if (!key) { note("Paste your Mordel API key first (Mordel.Net: your profile, then API Key)."); return; }
    if (!/^mn_[0-9a-f]{64}$/.test(key)) { note("That is not a Mordel API key: it starts with mn_ and has 64 letters and digits after it."); return; }
    S.scope = el("cu-scope").value;
    const ck = `mordel-list:${S.scope}`;
    if (!refresh) { const c = await kvGet(ck); if (c && c.rows) { S.rows = c.rows; S.sel.clear(); note(`${c.rows.length} mechs from the saved list (${new Date(c.at).toLocaleDateString()}). Refresh list to update.`); draw(); return; } }
    S.busy = true; draw();
    try {
      note("Asking Mordel.Net...");
      S.rows = await mordelList(S.scope, key, (n) => note(`Loading the list: ${n} mechs...`));
      await kvSet(ck, { at: Date.now(), rows: S.rows });
      setKey(key); el("cu-key").value = "";
      note(`${S.rows.length} mechs. Click names to select, then Add.`);
    } catch (e) { note(e.message); } finally { S.busy = false; S.sel.clear(); draw(); }
  }

  async function addSelected() {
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
        try { text = await mordelFile(u, key); } catch (e) { notes.push(`${u.name}: ${e.message}`); continue; }
        const c = await customFromText(text, `Mordel ${u.t} ${u.id}`);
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
    open.addEventListener("click", () => { el("custom").hidden = false; if (getKey()) el("cu-key").placeholder = "(a key is saved in this browser)"; draw(); });
    el("cu-close").addEventListener("click", () => { el("custom").hidden = true; });
    el("cu-load").addEventListener("click", () => loadList(false));
    el("cu-refresh").addEventListener("click", () => loadList(true));
    el("cu-forget").addEventListener("click", () => { setKey(""); el("cu-key").value = ""; el("cu-key").placeholder = "mn_..."; note("The key is forgotten (the saved list stays; replace the key on Mordel.Net to cancel it there)."); });
    el("cu-search").addEventListener("input", draw);
    el("cu-tons").addEventListener("change", draw);
    el("cu-add").addEventListener("click", addSelected);
    el("cu-files").addEventListener("click", () => el("ub-fileinput").click());
    el("cu-clear").addEventListener("click", () => { S.sel.clear(); draw(); });
  }
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", wire); else wire();
})();
