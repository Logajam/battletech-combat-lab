// BATTLEROM page, part 3 of 7: Options page, Configure team / unit. The parts: see the top of lab.js.
// ---------------------------------------------------------------- OPTIONS page (CL15)
async function loadOptions() {
  try {
    const r = await fetch("options.json");
    lab.registry = r.ok ? await r.json() : [];
  } catch (e) { lab.registry = []; }          // the canned demo has no options.json: the tab then shows only the run settings
  // a saved choice for a setting that no longer exists (or is locked to its one value) is dropped
  for (const k of Object.keys(lab.options)) if (!lab.registry.some((o) => o.key === k && o.active && !o.locked)) delete lab.options[k];
  // a bot setting changed on the old Options tab moves to every team whose bot reads it (N5)
  for (const k of Object.keys(lab.options)) {
    const o = lab.registry.find((x) => x.key === k);
    if (!o || !isBotOption(o)) continue;
    lab.teams.forEach((t) => { if ((BOT_FOLDERS[t.bot] || []).includes(o.folder)) { t.settings = t.settings || {}; if (!(k in t.settings)) t.settings[k] = lab.options[k]; } });
    delete lab.options[k];
  }
  UT.sync(); save(); drawTeams();
  drawOptions();
}

// Where an option row reads and writes its value: the Options tab's own changes (lab.options), or a team's own bot settings
// (the Configure team window, N5: t.settings, sent as that team's TEAM_SETTINGS).
const OPTIONS_STORE = { values: () => lab.options, changed: () => { if (!UT.mayChange()) { lab.options.VEHICLES = true; setTimeout(drawOptions, 0); } save(); UT.sync(); optionCounts(); } };
const optValue = (o, store = OPTIONS_STORE) => (o.key in store.values() ? store.values()[o.key] : o.default);

const isParent = (o) => lab.registry.some((x) => (x.needs || []).includes(o.key));

function optionRow(o, store = OPTIONS_STORE) {
  const vals = store.values();
  const row = document.createElement("div");
  const id = `opt-${store === OPTIONS_STORE ? "" : "t-"}${o.key}`;
  // live = can be changed here. A LOCKED setting (o.locked = why) is shown greyed out like an inactive one: the engine reads it,
  // but it has only one working value for now (Daniel, 2026-12-03: passive buildings, "not really a choice")
  // an option that only means something with another one on (o.needs: any of these) is greyed out until one is
  const parents = lab.registry.filter((x) => (o.needs || []).includes(x.key)), waits = parents.length > 0 && !parents.some((x) => optValue(x, store));
  const live = o.active && !o.locked && !waits;
  row.className = "opt" + (live ? "" : " inactive");
  row.dataset.search = `${o.key} ${o.label} ${o.text} ${o.folder}`.toLowerCase();
  const val = optValue(o, store);
  let control;
  if (o.kind === "bool") control = `<input type="checkbox" id="${id}" ${val ? "checked" : ""} ${live ? "" : "disabled"}>`;
  else if (o.kind === "int" || o.kind === "number") control = `<input type="number" id="${id}" step="${o.kind === "int" ? 1 : "any"}" value="${val}" ${live ? "" : "disabled"}>`;
  else if (o.choices) {          // a few known words: a menu, never a typed guess (Daniel, 2026-11-20)
    const cur = JSON.stringify(val ?? null);
    const known = o.choices.some((c) => JSON.stringify(c[0]) === cur);
    control = `<select id="${id}" ${live ? "" : "disabled"}>${known ? "" : `<option value="${esc(cur)}" selected>${esc(String(val))} (not in the list)</option>`}${o.choices.map((c) => `<option value="${esc(JSON.stringify(c[0]))}"${JSON.stringify(c[0]) === cur ? " selected" : ""}>${esc(c[1])}</option>`).join("")}</select>`;
  } else control = `<input type="text" id="${id}" value="${esc(o.kind === "json" ? JSON.stringify(val) : val ?? "")}" ${live ? "" : "disabled"} ${o.default === null ? "placeholder=\"set in the engine\"" : ""}>`;
  row.innerHTML = `<div class="opt-main"><label for="${id}" title="${esc(o.key)}">${esc(o.label)}</label>${control}
      ${live ? "" : waits ? `<span class="tag off">needs ${esc(parents.map((x) => x.label).join(" or "))}</span>` : o.locked ? `<span class="tag off" title="${esc(o.locked)}">only choice for now</span>` : `<span class="tag off">not active yet</span>`}<span class="tag chg" ${o.key in vals ? "" : "hidden"}>changed</span>
      <button class="btn small" data-reset ${o.key in vals ? "" : "hidden"} title="Back to ${esc(JSON.stringify(o.default))}">Reset</button></div>
    ${o.short ? `<p class="note desc" title="${esc(o.text)}">${esc(o.short)}</p>` : ""}`;
  if (!live) return row;
  const input = row.querySelector("input, select");
  const changed = () => {
    const on = o.key in vals;
    row.classList.toggle("changed", on);
    row.querySelector(".tag.chg").hidden = !on; row.querySelector("[data-reset]").hidden = !on;
    store.changed();
  };
  input.addEventListener("change", () => {
    let v;
    if (o.kind === "bool") v = input.checked;
    else if (o.kind === "int" || o.kind === "number") { v = o.kind === "int" ? Math.round(+input.value) : +input.value; if (input.value === "" || Number.isNaN(v)) { input.classList.add("bad"); return; } }
    else if (o.kind === "json") { try { v = JSON.parse(input.value); } catch (e) { input.classList.add("bad"); setStatus(`${o.label}: that is not valid JSON`); return; } }
    else if (o.choices) v = JSON.parse(input.value);
    else v = input.value;
    input.classList.remove("bad");
    // turning one of a pair on turns the other off (o.excludes; the owner, 2026-12-22, the two building options)
    const other = v === true && lab.registry.find((x) => x.key === o.excludes);
    if (other) { if (other.default) vals[other.key] = false; else delete vals[other.key]; }
    if (other || isParent(o)) setTimeout(drawOptions, 0);
    if (JSON.stringify(v) === JSON.stringify(o.default)) delete vals[o.key]; else vals[o.key] = v;
    changed();
  });
  row.querySelector("[data-reset]").addEventListener("click", () => {
    delete vals[o.key];
    if (o.kind === "bool") input.checked = !!o.default; else input.value = o.choices ? JSON.stringify(o.default ?? null) : o.kind === "json" ? JSON.stringify(o.default) : o.default;
    input.classList.remove("bad"); changed(); if (isParent(o)) drawOptions();
  });
  if (o.key in vals) row.classList.add("changed");
  return row;
}

// ---------------------------------------------------------------- Configure team / Configure unit (N5, Daniel 2026-11-20)
// "That edit unit stats button is going to have to go a layer deeper under a configure unit button." "Configure team as another
// option. Put the Princess/CASPAR control sliders in there plus any other options or switches a bot may have. That will let us
// remove those options from the options tab." Each team keeps its own bot settings (t.settings); a unit its ammunition per bin
// (u.ammo = {"<location>:<slot>": munition}). The engine reads them as TEAM_SETTINGS and a FORCES entry's "ammo".
const BOT_FOLDERS = { gladiator: ["Gladiator", "Legate"], princess: ["Princess"], caspar: ["Princess"], hydra: ["Hydra"], bttt: [], duke: ["Duke"] };
// a commander's name for the team window (the owner, 2026-12-23: "instead of bot change it to commander"; the list and its order come from the
// engine's `info`: Human, then runs.rs BOTS): BTTT is an acronym (a re-implementation of the computer opponent of BTTT: BattleTech TableTop, bttt.rs)
const botLabel = (b) => (b === "bttt" ? "BTTT" : b[0].toUpperCase() + b.slice(1));
const isBotOption = (o) => o.top === "Bot features";
// Princess's behaviour sliders (MegaMek's 0-10 scales) and Duke's (MakaMek's bot, duke.rs), shown as sliders rather than a line of JSON
const SLIDER_LABELS = { fall_shame: "Piloting caution (fall shame)", bravery: "Bravery", hyper_aggression: "Aggression", self_preservation: "Self-preservation",
  mutual_support: "Herding (mutual support)", anti_crowding: "Anti-crowding", facing_enemies: "Facing enemies",
  aggressiveness: "Aggressiveness", heat_limit: "Heat limit", ammo_thrift: "Ammo thrift" };
const SLIDER_SETTINGS = new Set(["PRINCESS_BEHAVIOR", "DUKE_BEHAVIOR"]);
function behaviourSliders(o, store) {
  const row = document.createElement("div");
  row.className = "opt sliders";
  const vals = store.values();
  const cur = () => ({ ...o.default, ...(vals[o.key] || {}) });
  row.innerHTML = `<div class="opt-main"><span class="label">${esc(o.label)}</span><button class="btn small" data-reset title="Back to the defaults">Reset</button></div>
    ${Object.keys(o.default).map((k) => `<label class="slider"><span>${esc(SLIDER_LABELS[k] || k)}</span><input type="range" min="0" max="10" step="1" data-k="${k}" value="${cur()[k]}"><output>${cur()[k]}</output></label>`).join("")}
    ${o.short ? `<p class="note desc" title="${esc(o.text)}">${esc(o.short)}</p>` : ""}`;
  row.querySelectorAll("input[type=range]").forEach((r) => r.addEventListener("input", () => {
    const v = { ...cur(), [r.dataset.k]: +r.value };
    r.nextElementSibling.textContent = r.value;
    if (JSON.stringify(v) === JSON.stringify(o.default)) delete vals[o.key]; else vals[o.key] = v;
    store.changed();
  }));
  row.querySelector("[data-reset]").addEventListener("click", () => {
    delete vals[o.key];
    row.querySelectorAll("input[type=range]").forEach((r) => { r.value = o.default[r.dataset.k]; r.nextElementSibling.textContent = r.value; });
    store.changed();
  });
  return row;
}

// a small window of the same kind as the unit sheet (title bar, close box, dragged by its title)
function openDialog(title, cls) {
  const d = document.createElement("div");
  d.className = `dialog ${cls}`; d.setAttribute("role", "dialog");
  d.innerHTML = `<div class="titlebar"><span class="box" aria-hidden="true"></span><span class="name">${esc(title)}</span><button class="closebox" aria-label="Close">&times;</button></div><div class="dialog-body"></div>`;
  const n = document.querySelectorAll(`.dialog.${cls}`).length;
  d.style.left = `${60 + (n % 8) * 28}px`; d.style.top = `${80 + (n % 8) * 28}px`;
  $("app").appendChild(d);
  wireDialogMove(d, d.querySelector(".titlebar"));
  d.querySelector(".closebox").addEventListener("click", () => d.remove());
  wireRaise(d); raiseWindow(d);
  return d;
}

function openTeamConfig(ti) {
  const t = lab.teams[ti];
  document.querySelectorAll(`.dialog.teamcfg[data-team="${ti}"]`).forEach((x) => x.remove());
  const d = openDialog(`Configure team ${ti + 1}`, "teamcfg");
  d.dataset.team = ti;
  const body = d.querySelector(".dialog-body");
  const draw = () => {
    t.settings = t.settings || {};
    const bots = lab.info.bots.map((b) => `<option value="${b}"${b === t.bot ? " selected" : ""}>${botLabel(b)}</option>`).join("");
    body.innerHTML = `<div class="team-head">
        <label>Name <input type="text" data-f="name" value="${esc(t.name)}" maxlength="24"></label>
        <label>Colour <input type="color" data-f="colour" value="${t.colour}"></label>
        <label>Commander <select data-f="bot">${bots}</select></label></div>
      <p class="note">This team's own commander settings: they leave every other team as it is. A setting not changed here plays at its default.</p>
      <details class="folder" open><summary>C3 network</summary><div class="teamcfg-c3"><p class="note">Looking for C3 equipment...</p></div></details>
      <div class="teamcfg-opts"></div>`;
    const box = body.querySelector(".teamcfg-opts");
    const store = { values: () => t.settings, changed: () => { save(); drawTeams(); } };
    UT.teamRows(t, body);
    const folders = BOT_FOLDERS[t.bot] || [];
    for (const f of folders) {
      const items = (lab.registry || []).filter((o) => isBotOption(o) && o.folder === f && o.active);
      if (!items.length) continue;
      const det = document.createElement("details");
      det.className = "folder"; det.open = true;
      det.innerHTML = `<summary>${esc(f)}</summary>`;
      items.forEach((o) => det.appendChild(SLIDER_SETTINGS.has(o.key) && o.default && typeof o.default === "object" ? behaviourSliders(o, store) : optionRow(o, store)));
      box.appendChild(det);
    }
    if (!box.children.length) box.innerHTML = `<p class="note">This commander has no settings to change here.</p>`;
    drawC3(t, body.querySelector(".teamcfg-c3"), draw);
    body.querySelector('[data-f="name"]').addEventListener("change", (e) => {
      const name = e.target.value.trim();
      if (name && !lab.teams.some((o, oi) => oi !== ti && o.name === name)) t.name = name;
      save(); drawTeams();
    });
    body.querySelector('[data-f="colour"]').addEventListener("input", (e) => { t.colour = e.target.value; save(); drawTeams(); });
    body.querySelector('[data-f="bot"]').addEventListener("change", (e) => {
      t.bot = e.target.value;
      // settings of the old bot that the new one does not read are dropped
      const keep = new Set((lab.registry || []).filter((o) => isBotOption(o) && (BOT_FOLDERS[t.bot] || []).includes(o.folder)).map((o) => o.key));
      for (const k of Object.keys(t.settings)) if (!keep.has(k) && k !== "PROTOS_PER_ACTIVATION") delete t.settings[k];
      save(); drawTeams(); draw();
    });
  };
  draw();
}

// ===== The network editor of a team (Core p.198-199; Daniel's mockup, 2026-12-09: "That works.") =====
// Units are listed with a sprite by what they carry (Masters, Slaves, C3i, Nova) and dropped into slots: C3 is a three-tier tree (a Company Master, three
// Lance Master slots, three Slave slots under each), C3i a hexagon of six sockets, Nova a triangle of three. A Master carrying spare Master computers
// leaves a ghost lance leader in a lance slot for each (the spare computer runs a lance of its own). Drag a unit, or tap it and then tap a slot; a small x
// takes a placed unit out. The layout lives in `t.c3nets` (the truth); `c3eSync` writes the links the engine reads (`u.c3`: parent_ui or net) from it.
// The rules are those of `c3.rs` `illegal_links` (which the engine runs again at the start of a battle): one to three Slaves OR one to three Masters
// under a Master, never both (a lance whose Slaves are all Masters is allowed); at most 12 'Mechs in a network; C3i holds six, Nova three, and neither mixes with C3.
const C3E_NAMES = "ABCDEF";
const C3E_COL = { master: "#b5c64a", slave: "#aab0be", c3i: "#5fc3e6", nova: "#f0a050" };
const c3eBlank = () => ({ co: null, la: [null, null, null], sl: [[null, null, null], [null, null, null], [null, null, null]] });
const c3eNetName = (k, i) => (k === "nv" ? "N" + (i + 1) : i < 6 ? C3E_NAMES[i] : "X" + (i + 1));
// what a unit can be: "master", "slave" (a unit with both is offered as either, the book: it designates one at the start), "c3i", "nova"
function c3eTypes(u) {
  const k = (u.c3info && u.c3info.kind) || "", out = [];
  if (k === "c3i") out.push("c3i");
  else { if (/master/.test(k)) out.push("master"); if (/slave/.test(k)) out.push("slave"); }
  if (u.c3info && u.c3info.nova) out.push("nova");
  return out;
}
const c3eComputers = (t, i) => Math.max(1, (t.units[i].c3info && t.units[i].c3info.masters) || 1);
function c3eLoc(t, s) {
  const p = s.split(":"), net = t.c3nets[p[0]][+p[1]];
  return { k: p[0], ni: +p[1], net, t: p[2], a: +p[3], b: +p[4] };
}
function c3eGet(t, s) { const l = c3eLoc(t, s); return l.t === "co" ? l.net.co : l.t === "la" ? l.net.la[l.a] : l.t === "sl" ? l.net.sl[l.a][l.b] : l.net.hx[l.a]; }
function c3eSet(t, s, v) { const l = c3eLoc(t, s); if (l.t === "co") l.net.co = v; else if (l.t === "la") l.net.la[l.a] = v; else if (l.t === "sl") l.net.sl[l.a][l.b] = v; else l.net.hx[l.a] = v; }
function c3eSlots(t) {
  const o = [];
  t.c3nets.c3.forEach((n, i) => { o.push(`c3:${i}:co`); for (let a = 0; a < 3; a++) { o.push(`c3:${i}:la:${a}`); for (let b = 0; b < 3; b++) o.push(`c3:${i}:sl:${a}:${b}`); } });
  for (const k of ["ci", "nv"]) t.c3nets[k].forEach((n, i) => n.hx.forEach((_, a) => o.push(`${k}:${i}:hx:${a}`)));
  return o;
}
const c3ePlaced = (t) => new Set(c3eSlots(t).map((s) => c3eGet(t, s)).filter((v) => typeof v === "number"));
function c3eNetUnits(n) { return new Set([n.co].concat(n.la, n.sl.flat()).filter((v) => typeof v === "number")); }
function c3eClean(t) { t.c3nets.c3.forEach((n) => { for (let a = 0; a < 3; a++) if (n.la[a] == null) n.sl[a] = [null, null, null]; }); }
function c3eRemove(t, ui) { for (const s of c3eSlots(t)) { const v = c3eGet(t, s); if (v === ui || (v && v.g === ui)) c3eSet(t, s, null); } c3eClean(t); }
// a Company Master's spare Master computers: a ghost lance leader in a lance slot for each (made when it is put in the Company slot)
function c3eSpawn(n, t) {
  const want = n.co == null ? 0 : Math.max(0, c3eComputers(t, n.co) - 1);
  let have = n.la.map((v, a) => (v && v.g != null ? a : -1)).filter((a) => a >= 0);
  while (have.length > want) n.la[have.pop()] = null;
  have.forEach((a) => { n.la[a] = { g: n.co }; });
  for (let k = have.length; k < want; k++) { const a = n.la.indexOf(null); if (a >= 0) n.la[a] = { g: n.co }; }
}
// why this unit may not go in this slot ("" when it may)
function c3eWhy(t, ui, s) {
  const u = t.units[ui], ty = c3eTypes(u), l = c3eLoc(t, s), v = c3eGet(t, s);
  if (v && v.g === ui) return "That is this unit's own spare Master computer.";
  const need = l.t === "co" || l.t === "la" ? ["master"] : l.t === "sl" ? ["slave", "master"] : [l.k === "ci" ? "c3i" : "nova"];
  if (!need.some((x) => ty.includes(x))) {
    return l.t === "co" || l.t === "la" ? "Only a unit with a C3 Master goes there."
      : l.t === "sl" ? "A Slave slot takes a C3 Slave (or, in a lance of all Masters, a Master)."
      : l.k === "ci" ? "Only C3i units go in a C3i network; C3i never mixes with C3." : "Only a unit with a Nova CEWS goes in a Nova network.";
  }
  if (l.t === "sl") {
    if (l.net.la[l.a] == null) return "Put a Lance Master at the top of this column first.";
    const role = (x) => (c3eTypes(t.units[x]).includes("slave") ? "slave" : "master");
    const col = l.net.sl[l.a].filter((x, i) => i !== l.b && typeof x === "number").map(role);
    const mine = ty.includes("slave") ? "slave" : "master";
    if (mine === "master" && col.includes("slave")) return "This lance has Slaves: a Master controls Masters or Slaves, never both.";
    if (mine === "slave" && col.includes("master") && !ty.includes("master")) return "This lance is all Masters: a Master controls Masters or Slaves, never both.";
  }
  if (l.k === "c3") {
    const have = c3eNetUnits(l.net);
    if (!have.has(ui) && have.size - (typeof v === "number" ? 1 : 0) >= 12) return "A C3 network holds at most 12 units.";
  }
  return "";
}
function c3ePlace(t, ui, s) {
  const why = c3eWhy(t, ui, s);
  if (why) return why;
  const l = c3eLoc(t, s);
  c3eRemove(t, ui);
  if (l.t === "sl" && l.net.la[l.a] == null) return "Put a Lance Master at the top of this column first.";
  c3eSet(t, s, ui);
  if (l.t === "co") c3eSpawn(l.net, t);
  c3eClean(t);
  return "";
}
// the links the engine reads, from the layout
function c3eSync(t) {
  t.units.forEach((u) => { delete u.c3; });
  for (const n of t.c3nets.c3) {
    n.la.forEach((v, a) => {
      if (v == null) return;
      const m = typeof v === "number" ? v : v.g;
      if (typeof v === "number" && typeof n.co === "number") t.units[v].c3 = { parent_ui: n.co };
      n.sl[a].forEach((x) => { if (typeof x === "number") t.units[x].c3 = { parent_ui: m }; });
    });
  }
  for (const k of ["ci", "nv"]) t.c3nets[k].forEach((n, i) => {
    const mem = n.hx.filter((v) => typeof v === "number");
    if (mem.length >= 2) mem.forEach((x) => { t.units[x].c3 = { net: c3eNetName(k, i) }; });
  });
}
// a unit left the team (index `gone`): later places move up one
function c3eUnitRemoved(t, gone) {
  if (!t.c3nets) return;
  const fix = (v) => (typeof v === "number" ? (v === gone ? null : v > gone ? v - 1 : v) : v && v.g != null ? (v.g === gone ? null : { g: v.g > gone ? v.g - 1 : v.g }) : null);
  for (const s of c3eSlots(t)) c3eSet(t, s, fix(c3eGet(t, s)));
  c3eClean(t);
}
// a layout from the links alone (a team restored from a saved run, or an older save): the same shapes the editor makes
function c3eFromLinks(t) {
  const N = { c3: [], ci: [], nv: [] };
  const kids = (i) => t.units.map((x, j) => (x.c3 && x.c3.parent_ui === i ? j : -1)).filter((j) => j >= 0);
  const isM = (j) => c3eTypes(t.units[j]).includes("master") && !c3eTypes(t.units[j]).includes("slave");
  t.units.forEach((u, i) => {
    if (!u.c3info || u.c3 || !kids(i).length) return;                  // a top: carries kids and has no parent
    const n = c3eBlank(), ks = kids(i), company = ks.some((k) => kids(k).length) || (ks.some(isM) && ks.some((k) => !isM(k)));
    if (!company) { n.la[0] = i; ks.slice(0, 3).forEach((k, b) => { n.sl[0][b] = k; }); }
    else {
      n.co = i; c3eSpawn(n, t);
      const ghosts = n.la.map((v, a) => (v && v.g != null ? a : -1)).filter((a) => a >= 0);
      const leaders = ks.filter((k) => kids(k).length || isM(k)), slaves = ks.filter((k) => !leaders.includes(k));
      leaders.forEach((k) => { const a = n.la.indexOf(null); if (a >= 0) { n.la[a] = k; kids(k).slice(0, 3).forEach((x, b) => { n.sl[a][b] = x; }); } });
      slaves.forEach((k, j) => { const a = ghosts[Math.floor(j / 3)]; if (a != null) n.sl[a][j % 3] = k; });
    }
    N.c3.push(n);
  });
  const by = new Map();
  t.units.forEach((u, i) => { if (u.c3 && u.c3.net) { if (!by.has(u.c3.net)) by.set(u.c3.net, []); by.get(u.c3.net).push(i); } });
  for (const [name, mem] of by) { const k = /^N\d+$/.test(name) ? "nv" : "ci"; N[k].push({ hx: Array.from({ length: k === "nv" ? 3 : 6 }, (_, b) => (mem[b] != null ? mem[b] : null)) }); }
  return N;
}
// the layout, made or checked: nothing out of range, nobody twice, everybody where the rules allow
function c3eEnsure(t) {
  if (!t.c3nets) t.c3nets = c3eFromLinks(t);
  const N = t.c3nets;
  for (const k of ["c3", "ci", "nv"]) if (!Array.isArray(N[k])) N[k] = [];
  const seen = new Set();
  for (const s of c3eSlots(t)) {
    const v = c3eGet(t, s);
    if (typeof v === "number" && (!t.units[v] || !t.units[v].c3info || seen.has(v))) c3eSet(t, s, null);
    else if (typeof v === "number") seen.add(v);
    else if (v && (v.g == null || !t.units[v.g])) c3eSet(t, s, null);
  }
  const types = new Set(t.units.flatMap((u) => (u.c3info ? c3eTypes(u) : [])));
  if ((types.has("master") || types.has("slave")) && !N.c3.length) N.c3.push(c3eBlank());
  if (types.has("c3i") && !N.ci.length) N.ci.push({ hx: [null, null, null, null, null, null] });
  if (types.has("nova") && !N.nv.length) N.nv.push({ hx: [null, null, null] });
  c3eClean(t);
}
// AUTO-CONFIGURE (Daniel, 2026-12-09; "kind of a stub"): the unit with the most Master computers is the company commander, then the highest Battle Value;
// lance commanders in Battle Value order; Slaves, highest first, go to the lance with the lowest total Battle Value that has room, so the lances come out
// as even as can be. More units than one network holds start more networks. Returns the notes to show.
function c3eAuto(t) {
  const notes = [], bv = (i) => unitBv(t.units[i]) || 0;
  t.c3nets = { c3: [], ci: [], nv: [] };
  const all = t.units.map((u, i) => i).filter((i) => t.units[i].c3info);
  const ty = (i) => c3eTypes(t.units[i]), used = new Set();
  let M = all.filter((i) => ty(i).includes("master")), S = all.filter((i) => ty(i).includes("slave") && !ty(i).includes("master")).sort((a, b) => bv(b) - bv(a));
  const best = (a, b) => c3eComputers(t, b) - c3eComputers(t, a) || bv(b) - bv(a);
  const makeNet = (c, rest) => {
    const n = c3eBlank(), lanes = [];                              // lanes: {m: leader index, ghost}
    const spare = Math.max(0, c3eComputers(t, c) - 1);
    if (spare === 0 && !rest.length) { n.la[0] = c; lanes.push({ m: c }); }
    else {
      n.co = c; used.add(c);
      for (let g = 0; g < Math.min(spare, 3); g++) lanes.push({ m: c, ghost: true });
      while (lanes.length < 3 && rest.length) lanes.push({ m: rest.shift() });
      lanes.forEach((ln, a) => { n.la[a] = ln.ghost ? { g: c } : ln.m; });
    }
    lanes.forEach((ln) => used.add(ln.m));
    return { n, lanes, tot: lanes.map((ln) => bv(ln.m)) };
  };
  const nets = [];
  while (M.length) {
    const c = M.slice().sort(best)[0], rest = M.filter((x) => x !== c).sort((a, b) => bv(b) - bv(a));
    const made = makeNet(c, rest);
    nets.push(made); t.c3nets.c3.push(made.n);
    M = rest;
  }
  const feed = (made) => {                                       // Slaves to the lowest lance with room, while the network has room
    const { n, tot } = made;
    while (S.length) {
      if (c3eNetUnits(n).size >= 12) break;
      let a = -1;
      for (let i = 0; i < 3; i++) if (n.la[i] != null && n.sl[i].indexOf(null) >= 0 && (a < 0 || tot[i] < tot[a])) a = i;
      if (a < 0) break;
      const x = S.shift(); n.sl[a][n.sl[a].indexOf(null)] = x; tot[a] += bv(x); used.add(x);
    }
  };
  nets.forEach(feed);
  if (S.length) notes.push(nets.length ? `${S.length} Slave${S.length === 1 ? "" : "s"} left out: every lance is full.` : `${S.length} Slave${S.length === 1 ? "" : "s"} left out: the team has no C3 Master.`);
  const chunk = (list, size, key, blankLen) => {                  // networks of `size`; a lone last unit takes one from the one before
    const parts = []; for (let i = 0; i < list.length; i += size) parts.push(list.slice(i, i + size));
    if (parts.length > 1 && parts[parts.length - 1].length === 1) parts[parts.length - 1].unshift(parts[parts.length - 2].pop());
    parts.forEach((p) => t.c3nets[key].push({ hx: Array.from({ length: blankLen }, (_, b) => (p[b] != null ? p[b] : null)) }));
    for (const p of parts) for (const x of p) used.add(x);
  };
  chunk(all.filter((i) => ty(i).includes("c3i") && !used.has(i)), 6, "ci", 6);
  chunk(all.filter((i) => ty(i).includes("nova") && !used.has(i)), 3, "nv", 3);
  c3eEnsure(t); c3eSync(t);
  return notes;
}
// ---- drawing ----
function c3eSprite(u, role) {
  const tons = u.tons || 50, sc = tons <= 35 ? 0.82 : tons <= 55 ? 0.92 : tons <= 75 ? 1 : 1.08, c = C3E_COL[role] || C3E_COL.slave;
  const extra = role === "master" ? '<path d="M20 3V-1" stroke="#fff" stroke-width="1.4"/><circle cx="20" cy="-1" r="1.6" fill="#fff"/>' : role === "c3i" || role === "nova" ? '<circle cx="20" cy="17" r="3.2" fill="#fff" stroke="#111" stroke-width="1"/>' : "";
  return `<svg viewBox="0 -4 40 44" width="30" height="32" style="flex:none"><g transform="translate(20 21) scale(${sc}) translate(-20 -21)" fill="${c}" stroke="#111" stroke-width="1.2"><rect x="16" y="3" width="8" height="6" rx="1.5"/><rect x="11" y="10" width="18" height="13" rx="2"/><rect x="4" y="11" width="6" height="14" rx="1.5"/><rect x="30" y="11" width="6" height="14" rx="1.5"/><rect x="12" y="24" width="6" height="13"/><rect x="22" y="24" width="6" height="13"/>${extra}</g></svg>`;
}
function c3eStatusC3(t, n) {
  const units = c3eNetUnits(n), notes = [], lanes = n.la.filter((v) => v != null).length;
  if (!units.size) return `<span class="c3e-warn">Empty network.</span>`;
  if (n.co != null && lanes === 0) notes.push("The Company Master has no Lance Masters under it.");
  if (n.co == null && lanes > 1) notes.push("These lances are separate networks until a Company Master joins them.");
  n.la.forEach((v, a) => { if (v != null && !n.sl[a].some((x) => x != null)) notes.push(`Lance ${a + 1} has a Master but no Slaves.`); });
  const k = units.size;
  return (notes.length ? notes.map((x) => `<div class="c3e-warn">&#9888; ${esc(x)}</div>`).join("") : `<div class="c3e-good">&#10003; Legal.</div>`) + `<div>${k} of 12 units</div>`;
}
function c3eStatusHx(n, size) {
  const k = n.hx.filter((x) => x != null).length;
  if (!k) return `<span class="c3e-warn">Empty network.</span>`;
  if (k === 1) return `<div class="c3e-warn">&#9888; One unit alone is not a network.</div>`;
  return `<div class="c3e-good">&#10003; Legal.</div><div>${k} units linked</div>`;
}
function c3eDraw(t, box) {
  c3eEnsure(t);
  const N = t.c3nets, placed = c3ePlaced(t);
  const idx = t.units.map((u, i) => i).filter((i) => t.units[i].c3info);
  const first = (i) => c3eTypes(t.units[i])[0];
  const free = (ty) => idx.filter((i) => first(i) === ty && !placed.has(i));
  const has = (ty) => idx.some((i) => first(i) === ty);
  const role = (i, slotT) => slotT === "sl" ? (c3eTypes(t.units[i]).includes("slave") ? "slave" : "master") : slotT === "hx" ? first(i) : "master";
  const chip = (i) => { const u = t.units[i], ty = first(i);
    return `<div class="c3e-chip" data-cu="${i}" style="border-color:${C3E_COL[ty]}">${c3eSprite(u, ty)}<span>${esc(sideName(t, i))}${c3eTypes(u).includes("master") && c3eComputers(t, i) > 1 ? `<b class="c3e-badge">${c3eComputers(t, i)} masters</b>` : ""}<small>${esc(u.name).slice(0, 22)} &middot; BV ${unitBv(u) ?? "?"}</small></span></div>`; };
  const card = (i, ghost, slotT) => { const u = t.units[i];
    return `<div class="c3e-card" data-cu="${i}">${c3eSprite(u, role(i, slotT))}<span><b>${esc(sideName(t, i))}</b><small>${ghost ? "spare Master (copy)" : esc(u.name).slice(0, 13)}</small></span></div>`; };
  const slot = (s, label) => { const v = c3eGet(t, s), l = c3eLoc(t, s); let cls = "c3e-slot", inner = esc(label);
    if (v && v.g != null) { cls += " ghost"; inner = card(v.g, true, "la"); }
    else if (typeof v === "number") { cls += " full"; inner = card(v, false, l.t) + `<button class="c3e-x" data-cx="${v}" title="Take out">&times;</button>`; }
    return `<div class="${cls}" data-cs="${s}">${inner}</div>`; };
  const pool = (ty, title) => `<p class="c3e-lbl">${title}</p><div class="c3e-pool" data-cpool="1">${free(ty).length ? free(ty).map(chip).join("") : `<span class="c3e-good">All placed &#10003;</span>`}</div>`;
  let h = `<p class="note c3msg"></p>`;
  if (!idx.length) { box.innerHTML = `<p class="note">No unit of this team carries C3 or a Nova CEWS.</p>`; return; }
  const bits = [], cnt = (f) => idx.filter(f).length;
  if (cnt((i) => first(i) === "master")) bits.push(`<b>${cnt((i) => first(i) === "master")}</b> C3 Master units`);
  if (cnt((i) => first(i) === "slave")) bits.push(`<b>${cnt((i) => first(i) === "slave")}</b> C3 Slaves`);
  if (cnt((i) => first(i) === "c3i")) bits.push(`<b>${cnt((i) => first(i) === "c3i")}</b> C3i units`);
  if (cnt((i) => first(i) === "nova")) bits.push(`<b>${cnt((i) => first(i) === "nova")}</b> Nova CEWS units`);
  h += `<div class="c3e-tools"><button class="btn small" data-cact="auto" title="A quick guess, not a plan">Auto-configure (quick and dumb)</button>${box._c3undo ? `<button class="btn small" data-cact="undo">Undo auto-configure</button>` : ""}<button class="btn small c3clear" data-cact="clear">Clear this team's links</button></div>
    <p class="note c3e-warnnote">&#9888; Auto-configure is kinda dumb: it picks the unit with the most Master computers (then the highest Battle Value) as company commander, fills lance commanders in Battle Value order, and deals the Slaves out to even up each lance's total Battle Value. It replaces your setup (Undo brings it back). Fine for a quick start; it does not know your plan.</p>
    <div class="c3e-detect">Found on this team: ${bits.join(", ")}.</div>`;
  if (has("master") || has("slave")) {
    h += `<div class="c3e-sec"><h4>C3 networks</h4>${has("master") ? pool("master", "Masters waiting") : ""}${has("slave") ? pool("slave", "Slaves waiting") : ""}`;
    N.c3.forEach((n, i) => { const p = `c3:${i}:`;
      h += `<div class="c3e-net" data-cnet="c3:${i}"><svg class="c3e-ln"></svg><h5><span>C3 network ${i + 1}</span>${N.c3.length > 1 ? `<button class="btn small" data-crm="c3:${i}">Remove</button>` : ""}</h5>
        <div class="c3e-rowco"><div><p class="c3e-lbl">Company Master</p>${slot(p + "co", "Company Master")}</div></div><div class="c3e-rowla">`;
      for (let a = 0; a < 3; a++) { h += `<div class="c3e-col"><p class="c3e-lbl">Lance ${a + 1} Master</p>${slot(p + "la:" + a, "Lance Master")}`; for (let b = 0; b < 3; b++) h += `<div class="c3e-sl">${slot(p + `sl:${a}:${b}`, "Slave")}</div>`; h += `</div>`; }
      h += `</div><div class="c3e-status">${c3eStatusC3(t, n)}</div></div>`; });
    h += `<button class="btn small c3e-add" data-cact="addc3">+ Add another C3 network</button></div>`;
  }
  if (has("c3i")) {
    h += `<div class="c3e-sec"><h4>C3i networks</h4>${pool("c3i", "C3i units waiting")}`;
    N.ci.forEach((n, i) => { const p = `ci:${i}:hx:`;
      h += `<div class="c3e-net" data-cnet="ci:${i}"><svg class="c3e-ln"></svg><h5><span>C3i network ${c3eNetName("ci", i)}</span>${N.ci.length > 1 ? `<button class="btn small" data-crm="ci:${i}">Remove</button>` : ""}</h5><div class="c3e-hex">`;
      for (let a = 0; a < 6; a++) { const ang = (-90 + 60 * a) * Math.PI / 180; h += `<div class="c3e-at" style="left:${(50 + 34 * Math.cos(ang)).toFixed(1)}%;top:${(50 + 38 * Math.sin(ang)).toFixed(1)}%">${slot(p + a, "C3i socket")}</div>`; }
      h += `</div><div class="c3e-status">${c3eStatusHx(n, 6)}</div></div>`; });
    h += `<button class="btn small c3e-add" data-cact="addci">+ Add another C3i network</button></div>`;
  }
  if (has("nova")) {
    h += `<div class="c3e-sec"><h4>Nova networks</h4>${pool("nova", "Nova units waiting")}`;
    N.nv.forEach((n, i) => { const p = `nv:${i}:hx:`;
      h += `<div class="c3e-net" data-cnet="nv:${i}"><svg class="c3e-ln"></svg><h5><span>Nova network ${i + 1}</span>${N.nv.length > 1 ? `<button class="btn small" data-crm="nv:${i}">Remove</button>` : ""}</h5><div class="c3e-hex" style="height:230px">`;
      [-90, 30, 150].forEach((d, a) => { const ang = d * Math.PI / 180; h += `<div class="c3e-at" style="left:${(50 + 32 * Math.cos(ang)).toFixed(1)}%;top:${(52 + 36 * Math.sin(ang)).toFixed(1)}%">${slot(p + a, "Nova socket")}</div>`; });
      h += `</div><div class="c3e-status">${c3eStatusHx(n, 3)}</div></div>`; });
    h += `<button class="btn small c3e-add" data-cact="addnv">+ Add another Nova network</button></div>`;
  }
  h += `<p class="note">Drag a unit into a slot, or tap a unit (it glows) and then tap a slot. Drop a unit on its list, or tap its small x, to take it out. A dashed copy is a Master's spare Master computer: it runs a lance of its own.</p>`;
  box.innerHTML = h;
  c3eDecorate(t, box);
  requestAnimationFrame(() => c3eLines(t, box));
}
function c3eDecorate(t, box) {
  const held = box._c3held, hu = held != null ? held : null;
  box.querySelectorAll("[data-cu]").forEach((e) => e.classList.toggle("held", hu != null && +e.dataset.cu === hu));
  box.querySelectorAll("[data-cs]").forEach((e) => { e.classList.remove("ok", "no"); if (hu != null) e.classList.add(c3eWhy(t, hu, e.dataset.cs) ? "no" : "ok"); });
  box.querySelectorAll("[data-cpool]").forEach((e) => e.classList.toggle("ok", hu != null));
}
function c3eLines(t, box) {
  box.querySelectorAll(".c3e-net").forEach((el) => {
    const svg = el.querySelector("svg.c3e-ln"); if (!svg) return;
    const r = el.getBoundingClientRect(); svg.setAttribute("width", r.width); svg.setAttribute("height", r.height);
    const [k, ni] = el.dataset.cnet.split(":"), n = t.c3nets && t.c3nets[k] && t.c3nets[k][+ni]; let h = "";
    if (!n) return;                                                  // the page is about to be drawn again
    const g = (s) => { const e = el.querySelector(`[data-cs="${s}"]`); if (!e) return null; const b = e.getBoundingClientRect(); return { cx: b.left - r.left + b.width / 2, l: b.left - r.left, t: b.top - r.top, bt: b.bottom - r.top, cy: b.top - r.top + b.height / 2 }; };
    if (k === "c3") {
      const p = `c3:${ni}:`, co = g(p + "co");
      for (let a = 0; a < 3; a++) {
        const v = n.la[a]; if (v == null) continue; const la = g(p + "la:" + a);
        if (n.co != null && co) { const m = (co.bt + la.t) / 2; h += `<path d="M${co.cx} ${co.bt}V${m}H${la.cx}V${la.t}" fill="none" stroke="#e6c34a" stroke-width="3"${v.g != null ? ' stroke-dasharray="5 4"' : ""}/>`; }
        let last = null; for (let b = 0; b < 3; b++) if (n.sl[a][b] != null) last = b;
        if (last !== null) { h += `<path d="M${la.l + 8} ${la.bt}V${g(p + `sl:${a}:${last}`).cy}" stroke="#e6c34a" stroke-width="3" fill="none"/>`; for (let b = 0; b < 3; b++) if (n.sl[a][b] != null) { const s = g(p + `sl:${a}:${b}`); h += `<path d="M${la.l + 8} ${s.cy}H${s.l}" stroke="#e6c34a" stroke-width="3"/>`; } }
      }
    } else {
      const pts = []; n.hx.forEach((v, a) => { if (v != null) pts.push(g(`${k}:${ni}:hx:${a}`)); });
      for (let i = 0; i < pts.length; i++) for (let j = i + 1; j < pts.length; j++) h += `<line x1="${pts[i].cx}" y1="${pts[i].cy}" x2="${pts[j].cx}" y2="${pts[j].cy}" stroke="${k === "nv" ? "#f0a050" : "#4fc3e8"}" stroke-width="2.5" stroke-dasharray="9 5"/>`;
    }
    svg.innerHTML = h;
  });
}
// the team's network editor (called from the team configuration window)
async function drawC3(t, box, redraw) {
  for (const u of t.units) {
    if (u.c3info !== undefined && (u.c3info === null || u.c3info.v === 2)) continue;
    let text = u.mtf;
    if (!text) { const r = await api("unit_text", { id: u.id }); text = r.text; }
    const r = text ? await api("unit_eval", { text }) : {};
    u.c3info = (r && r.c3) || null;
  }
  c3eDraw(t, box);
  if (box._c3wired) return;
  box._c3wired = true;
  const again = () => { c3eSync(t); save(); drawTeams(); c3eDraw(t, box); };
  const say = (m) => { const e = box.querySelector(".c3msg"); if (e) e.textContent = m || ""; };
  const dropOn = (ui, target) => {
    const sl = target && target.closest && target.closest("[data-cs]"), pl = target && target.closest && target.closest("[data-cpool]");
    if (sl) return !c3ePlace(t, ui, sl.dataset.cs);   // a slot the unit cannot fill is greyed while it is held; a drop there does nothing (Daniel, 2026-12-12)
    if (pl) { c3eRemove(t, ui); return true; }
    return null;
  };
  box.addEventListener("click", (e) => {
    if (box._c3skip) return;
    const act = e.target.closest("[data-cact]"), xb = e.target.closest("[data-cx]"), rm = e.target.closest("[data-crm]"), sl = e.target.closest("[data-cs]"), un = e.target.closest("[data-cu]"), pl = e.target.closest("[data-cpool]");
    if (act) {
      const a = act.dataset.cact;
      if (a === "auto") { box._c3undo = JSON.stringify(t.c3nets); const notes = c3eAuto(t); again(); say(notes.join(" ")); return; }
      if (a === "undo") { t.c3nets = JSON.parse(box._c3undo); box._c3undo = null; again(); return; }
      if (a === "clear") { t.c3nets = { c3: [], ci: [], nv: [] }; box._c3held = null; again(); return; }
      if (a === "addc3") t.c3nets.c3.push(c3eBlank());
      if (a === "addci") t.c3nets.ci.push({ hx: [null, null, null, null, null, null] });
      if (a === "addnv") t.c3nets.nv.push({ hx: [null, null, null] });
      again(); return;
    }
    if (xb) { c3eRemove(t, +xb.dataset.cx); if (box._c3held === +xb.dataset.cx) box._c3held = null; again(); return; }
    if (rm) { const [k, i] = rm.dataset.crm.split(":"); t.c3nets[k].splice(+i, 1); again(); return; }
    const held = box._c3held;
    if (un && un.classList.contains("c3e-chip")) { const id = +un.dataset.cu; box._c3held = box._c3held === id ? null : id; c3eDecorate(t, box); return; }
    if (sl) {
      const s = sl.dataset.cs, v = c3eGet(t, s);
      if (held != null && v !== held) { const r = dropOn(held, sl); if (r) { box._c3held = null; again(); } else c3eDecorate(t, box); return; }
      if (held != null && v === held) { box._c3held = null; c3eDecorate(t, box); return; }
      if (typeof v === "number") { box._c3held = v; c3eDecorate(t, box); return; }
      if (v && v.g != null) say("That is a copy of the company Master's spare computer. Drop another Master on it to replace it.");
      return;
    }
    if (pl && held != null) { c3eRemove(t, held); box._c3held = null; again(); return; }
    if (un) { const id = +un.dataset.cu; box._c3held = box._c3held === id ? null : id; c3eDecorate(t, box); }
  });
  let drag = null;
  box.addEventListener("pointerdown", (e) => {
    const un = e.target.closest("[data-cu]"); if (!un || e.button > 0) return;
    drag = { id: +un.dataset.cu, x: e.clientX, y: e.clientY, on: false, el: null };
    const move = (ev) => {
      if (!drag) return;
      if (!drag.on && Math.hypot(ev.clientX - drag.x, ev.clientY - drag.y) > 8) {
        drag.on = true; box._c3held = drag.id; c3eDecorate(t, box);
        const f = document.createElement("div"); f.className = "c3e-float"; f.innerHTML = `${c3eSprite(t.units[drag.id], c3eTypes(t.units[drag.id])[0])}<span>${esc(sideName(t, drag.id))}</span>`; document.body.appendChild(f); drag.el = f;
      }
      if (drag.on) { ev.preventDefault(); drag.el.style.left = ev.clientX + 8 + "px"; drag.el.style.top = ev.clientY - 30 + "px"; }
    };
    const up = (ev) => {
      document.removeEventListener("pointermove", move); document.removeEventListener("pointerup", up); document.removeEventListener("pointercancel", up);
      const d = drag; drag = null; if (!d || !d.on) return;
      d.el.remove(); box._c3skip = true; setTimeout(() => { box._c3skip = false; }, 0);
      const r = ev.type === "pointercancel" ? null : dropOn(d.id, document.elementFromPoint(ev.clientX, ev.clientY));
      if (r) box._c3held = null; again();
    };
    document.addEventListener("pointermove", move, { passive: false }); document.addEventListener("pointerup", up); document.addEventListener("pointercancel", up);
  });
  if (window.ResizeObserver) new ResizeObserver(() => c3eLines(t, box)).observe(box);
}

async function openUnitConfig(ti, ui) {
  const t = lab.teams[ti], u = t.units[ui];
  document.querySelectorAll(`.dialog.unitcfg[data-key="${ti}-${ui}"]`).forEach((x) => x.remove());
  const d = openDialog(`Configure ${u.name}`, "unitcfg");
  d.dataset.key = `${ti}-${ui}`;
  const body = d.querySelector(".dialog-body");
  body.innerHTML = `<p class="note">Reading the unit...</p>`;
  let text = u.mtf;
  if (!text) { const r = await api("unit_text", { id: u.id }); if (r.error) { body.innerHTML = `<p class="note">${esc(r.error)}</p>`; return; } text = r.text; }
  const r = await api("unit_eval", { text });
  const bins = (r && r.bins) || [], start = (r && r.start) || [];
  u.ammo = u.ammo || {}; u.start = u.start || {};
  // munition NAMES only, no description of what each does (Daniel, 2026-12-15: "We're not actively trying to teach people to play")
  const label = { standard: "Standard", narc: "Narc homing", inferno: "Inferno", homing: "Homing", semiguided: "Semi-guided", ap: "Armor-piercing",
    precision: "Precision", caseless: "Caseless", ax: "Acid (AX)", flak: "Flak", smoke: "Smoke IV", inferno_iv: "Inferno IV", thunder: "Thunder",
    heat_seeking: "Heat-seeking", ftl: "Follow-the-leader", arad: "Anti-radiation", tandem: "Tandem-charge", swarm: "Swarm", swarm_i: "Swarm-I",
    magnetic_pulse: "Magnetic pulse", incendiary: "Incendiary", mine_clearance: "Mine clearance", airburst: "Airburst", copperhead: "Copperhead",
    bola: "Bola pod", er: "Extended-range (ER)", he: "High-explosive (HE)", imp: "IMP", iiw: "IIW", conventional: "Conventional mines" };
  // a Narc / iNarc launcher's bin carries pods, not missiles: its "homing" is the Narc beacon pod (Core pp.193-194), not the Arrow IV
  // homing round, so pod bins get pod names (Daniel, 2026-12-12: "With TAG" was wrong on a Narc pod and redundant elsewhere; the TAG
  // tooltips went with the other descriptions, 2026-12-15)
  const POD = { homing: "Homing pod", explosive: "Explosive pod", ecm: "ECM pod", haywire: "Haywire pod", nemesis: "Nemesis pod" };
  // a mortar bin's plain round is shaped charge, TO:AUE p.185 (armor-piercing: 2 damage a shell, in 2-point groups)
  const nameOf = (b, c) => { const pod = b.choices.includes("explosive"); return { lab: (pod && POD[c]) || (c === "standard" && b.choices.includes("airburst") && "Shaped charge") || label[c] || c }; };
  body.innerHTML = `<div class="team-head">
      <label>Gunnery <input type="number" min="0" max="8" data-f="gunnery" value="${u.gunnery}"></label>
      ${UT.skill2(u) ? `<label>${esc(UT.skill2(u))} <input type="number" min="0" max="8" data-f="piloting" value="${u.piloting}"></label>` : ""}
      ${UT.suitRow(u)}
      ${(r && r.console) ? `<label>Console warrior: Gunnery <input type="number" min="0" max="8" data-f="gunnery2" value="${(u.crew2 || {}).gunnery ?? u.gunnery}"></label>
      <label>Piloting <input type="number" min="0" max="8" data-f="piloting2" value="${(u.crew2 || {}).piloting ?? u.piloting}"></label>` : ""}
      ${r.unit && r.unit.kind === "lam" ? `<label>Aerospace piloting <input type="number" min="0" max="8" data-f="piloting2" value="${(u.crew2 || {}).piloting ?? u.piloting}"></label>` : ""}
      <button class="btn" data-f="edit" title="${UT.isBlk(text) ? "This unit's record sheet" : "Edit this unit's stats and equipment"}">${UT.isBlk(text) ? "Record sheet..." : "Edit unit stats..."}</button></div>
    <div id="ut-berths"></div>
    <h4>Ammunition</h4>
    ${bins.length ? `<table class="ammo"><thead><tr><th>Location</th><th>Ammunition</th><th>Rounds</th><th>Half load</th></tr></thead><tbody>${bins.map((b) => {
      const key = `${b.loc}:${b.slot}`, cur = u.ammo[key] || b.munition || "standard";
      // every bin, one-shot weapon and mine dispenser is a menu, even with one round to pick (Daniel, 2026-12-15); an ATM bin's name
      // drops its kind, which the menu now says
      const shown = pretty(b.choices.includes("er") ? b.name.replace(/(ATM-?\d+)\s+(ER|HE|IMP|IIW)\b/i, "$1") : b.name);
      const pick = `<select data-bin="${esc(key)}" data-file="${esc(b.munition || "standard")}">${(b.choices.length ? b.choices : [cur]).map((c) => { const n = nameOf(b, c); return `<option value="${c}"${c === cur ? " selected" : ""}>${esc(shown)}: ${esc(n.lab)}</option>`; }).join("")}</select>`;
      // a one-shot weapon and a mine dispenser hold no ton of rounds to halve (Core p.37)
      const half = b.whole ? "" : `<input type="checkbox" data-half="${esc(key)}"${u.ammo[key + ":half"] ? " checked" : ""}>`;
      return `<tr><td>${esc(b.loc)} ${b.slot + 1}</td><td>${pick}</td><td>${b.shots ?? ""}</td><td>${half}</td></tr>`;
    }).join("")}</tbody></table>` : `<p class="note">This unit carries no ammunition.</p>`}
    <h4>Starting states</h4>
    ${start.length ? `<table class="ammo"><tbody>${start.map((x) => `<tr><td>${esc(x.label)}</td><td><select data-start="${esc(x.key)}" data-def="${x.on}"><option value="1"${(u.start[x.key] ?? x.on) ? " selected" : ""}>${x.names ? esc(x.names[0]) : x.kind === "bombast" ? "Charged" : "On"}</option><option value="0"${(u.start[x.key] ?? x.on) ? "" : " selected"}>${x.names ? esc(x.names[1]) : x.kind === "bombast" ? "Uncharged" : "Off"}</option></select></td></tr>`).join("")}</tbody></table>` : `<p class="note">This unit has no gear with a starting state.</p>`}`;
  const num = (f) => body.querySelector(`[data-f="${f}"]`);
  num("gunnery").addEventListener("change", (e) => { u.gunnery = Math.max(0, Math.min(8, +e.target.value)); save(); drawTeams(); });
  if (num("suits")) num("suits").addEventListener("change", (e) => {
    if (+e.target.value === UT.entry(u).men) delete u.suits; else u.suits = +e.target.value;
    save(); drawTeams(); UT.berthRows(t, ui, body.querySelector("#ut-berths"));
  });
  UT.berthRows(t, ui, body.querySelector("#ut-berths"));
  if (num("piloting")) num("piloting").addEventListener("change", (e) => { u.piloting = Math.max(0, Math.min(8, +e.target.value)); save(); drawTeams(); });
  const setCrew2 = () => { const g = num("gunnery2") ? +num("gunnery2").value : u.gunnery, p = +num("piloting2").value; if (g === u.gunnery && p === u.piloting) delete u.crew2; else u.crew2 = { gunnery: Math.max(0, Math.min(8, g)), piloting: Math.max(0, Math.min(8, p)) }; save(); drawTeams(); };
  for (const f of ["gunnery2", "piloting2"]) if (num(f)) num(f).addEventListener("change", setCrew2);
  num("edit").addEventListener("click", () => openSheet(u.id, ti, ui));
  body.querySelectorAll("[data-start]").forEach((sel) => sel.addEventListener("change", () => {
    // a state set back to the default is no choice at all
    if ((sel.value === "1") === (sel.dataset.def === "true")) delete u.start[sel.dataset.start]; else u.start[sel.dataset.start] = sel.value === "1";
    save(); drawTeams();
  }));
  body.querySelectorAll("[data-half]").forEach((c) => c.addEventListener("change", () => {
    if (c.checked) u.ammo[`${c.dataset.half}:half`] = "1"; else delete u.ammo[`${c.dataset.half}:half`];
    save(); drawTeams();
  }));
  body.querySelectorAll("[data-bin]").forEach((sel) => sel.addEventListener("change", () => {
    // a bin set back to what the file loads is no choice at all
    if (sel.value === sel.dataset.file) delete u.ammo[sel.dataset.bin]; else u.ammo[sel.dataset.bin] = sel.value;
    save(); drawTeams();
  }));
}

function drawOptions() {
  // the bots' settings moved to each team's Configure team window (N5): the Bot features pane only says so
  // No Bot features button when there are no bot features to show here (the owner, 2026-12-21): the sub-tab bar and the pane go, and the one line stays at the top of Game setup
  $("opt-folders-bots").innerHTML = ""; $("opt-pane-bots").hidden = true; $("opt-subtabs").hidden = true;
  if (!$("opt-bots-note")) { const n = document.createElement("p"); n.id = "opt-bots-note"; n.className = "note"; n.innerHTML = `Bot settings are set per team: on the Units page, press a team's <b>Configure team</b> button.`; $("opt-pane-game").prepend(n); }
  for (const [top, id] of [["Game setup", "opt-folders-game"]]) {
    const box = $(id); box.innerHTML = "";
    const folders = [...new Set(lab.registry.filter((o) => o.top === top).map((o) => o.folder))];
    for (const f of folders) {
      const d = document.createElement("details");
      d.className = "folder"; d.dataset.folder = f;
      const items = lab.registry.filter((o) => o.top === top && o.folder === f);
      // folders that are mostly inert (debug switches, a bot with nothing wired) start closed
      d.open = items.some((o) => o.active) && f !== "Technical and debugging";
      d.innerHTML = `<summary>${esc(f)} <span class="note">(${items.filter((o) => o.active).length} active of ${items.length})</span></summary>`;
      items.forEach((o) => d.appendChild(optionRow(o)));
      box.appendChild(d);
    }
  }
  optionCounts(); filterOptions();
}

function optionCounts() {
  const n = Object.keys(lab.options).length;
  $("opt-count").textContent = n ? `${n} option${n === 1 ? "" : "s"} changed from the defaults` : "All options at their defaults";
  $("opt-reset-all").disabled = !n;
}

// the search: every word must appear in a row's name, key, description or folder; folders with no hit disappear and
// folders with hits open; each sub-tab says how many hits it holds
function filterOptions() {
  const words = $("opt-search").value.toLowerCase().split(/\s+/).filter(Boolean);
  const hits = { game: 0, bots: 0 };
  for (const pane of ["game", "bots"]) {
    document.querySelectorAll(`#opt-pane-${pane} details.folder`).forEach((d) => {
      let any = 0;
      d.querySelectorAll(".opt, p[data-search]").forEach((r) => {
        const show = words.every((w) => r.dataset.search.includes(w));
        r.hidden = !show; if (show) any++;
      });
      d.hidden = words.length > 0 && !any;
      if (words.length && any) d.open = true;
      hits[pane] += any;
    });
  }
  const label = { game: "Game setup", bots: "Bot features" };
  document.querySelectorAll(".subtab").forEach((b) => { b.textContent = words.length ? `${label[b.dataset.pane]} (${hits[b.dataset.pane]})` : label[b.dataset.pane]; });
  if (words.length) {
    const cur = document.querySelector('.subtab[aria-selected="true"]').dataset.pane;
    if (!hits[cur] && hits[cur === "game" ? "bots" : "game"]) showOptionPane(cur === "game" ? "bots" : "game");
  }
  $("opt-none").hidden = !(words.length && !hits.game && !hits.bots);
}

function showOptionPane(pane) {
  document.querySelectorAll(".subtab").forEach((b) => b.setAttribute("aria-selected", String(b.dataset.pane === pane)));
  $("opt-pane-game").hidden = pane !== "game"; $("opt-pane-bots").hidden = pane !== "bots";
}
