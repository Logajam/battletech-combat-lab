// COMBAT LAB page, part 3 of 7: Options page, Configure team / unit. The parts: see the top of lab.js.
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
  save(); drawTeams();
  drawOptions();
}

// Where an option row reads and writes its value: the Options tab's own changes (lab.options), or a team's own bot settings
// (the Configure team window, N5: t.settings, sent as that team's TEAM_SETTINGS).
const OPTIONS_STORE = { values: () => lab.options, changed: () => { save(); optionCounts(); } };
const optValue = (o, store = OPTIONS_STORE) => (o.key in store.values() ? store.values()[o.key] : o.default);

function optionRow(o, store = OPTIONS_STORE) {
  const vals = store.values();
  const row = document.createElement("div");
  const id = `opt-${store === OPTIONS_STORE ? "" : "t-"}${o.key}`;
  // live = can be changed here. A LOCKED setting (o.locked = why) is shown greyed out like an inactive one: the engine reads it,
  // but it has only one working value for now (Daniel, 2026-12-03: passive buildings, "not really a choice")
  const live = o.active && !o.locked;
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
      ${live ? "" : o.locked ? `<span class="tag off" title="${esc(o.locked)}">only choice for now</span>` : `<span class="tag off">not active yet</span>`}<span class="tag chg" ${o.key in vals ? "" : "hidden"}>changed</span>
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
    if (JSON.stringify(v) === JSON.stringify(o.default)) delete vals[o.key]; else vals[o.key] = v;
    changed();
  });
  row.querySelector("[data-reset]").addEventListener("click", () => {
    delete vals[o.key];
    if (o.kind === "bool") input.checked = !!o.default; else input.value = o.choices ? JSON.stringify(o.default ?? null) : o.kind === "json" ? JSON.stringify(o.default) : o.default;
    input.classList.remove("bad"); changed();
  });
  if (o.key in vals) row.classList.add("changed");
  return row;
}

// ---------------------------------------------------------------- Configure team / Configure unit (N5, Daniel 2026-11-20)
// "That edit unit stats button is going to have to go a layer deeper under a configure unit button." "Configure team as another
// option. Put the Princess/CASPAR control sliders in there plus any other options or switches a bot may have. That will let us
// remove those options from the options tab." Each team keeps its own bot settings (t.settings); a unit its ammunition per bin
// (u.ammo = {"<location>:<slot>": munition}). The engine reads them as TEAM_SETTINGS and a FORCES entry's "ammo".
const BOT_FOLDERS = { gladiator: ["Gladiator", "Legate"], princess: ["Princess"], caspar: ["Princess"], hydra: ["Hydra"], bttt: [] };
// a bot's name for the team window: BTTT is an acronym (a re-implementation of the computer opponent of BTTT: BattleTech TableTop, bttt.rs)
const botLabel = (b) => (b === "bttt" ? "BTTT" : b[0].toUpperCase() + b.slice(1));
const isBotOption = (o) => o.top === "Bot features";
// Princess's behaviour sliders (MegaMek's 0-10 scales), shown as sliders rather than a line of JSON
const SLIDER_LABELS = { fall_shame: "Piloting caution (fall shame)", bravery: "Bravery", hyper_aggression: "Aggression", self_preservation: "Self-preservation",
  mutual_support: "Herding (mutual support)", anti_crowding: "Anti-crowding", facing_enemies: "Facing enemies" };
function behaviourSliders(o, store) {
  const row = document.createElement("div");
  row.className = "opt sliders";
  const vals = store.values();
  const cur = () => ({ ...o.default, ...(vals[o.key] || {}) });
  row.innerHTML = `<div class="opt-main"><span class="label">${esc(o.label)}</span><button class="btn small" data-reset title="Back to MegaMek's defaults">Reset</button></div>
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
        <label>Bot <select data-f="bot">${bots}</select></label></div>
      <p class="note">This team's own bot settings: they leave every other team as it is. A setting not changed here plays at its default.</p>
      <details class="folder" open><summary>C3 network</summary><div class="teamcfg-c3"><p class="note">Looking for C3 equipment...</p></div></details>
      <div class="teamcfg-opts"></div>`;
    const box = body.querySelector(".teamcfg-opts");
    const store = { values: () => t.settings, changed: () => { save(); drawTeams(); } };
    const folders = BOT_FOLDERS[t.bot] || [];
    for (const f of folders) {
      const items = (lab.registry || []).filter((o) => isBotOption(o) && o.folder === f && o.active);
      if (!items.length) continue;
      const det = document.createElement("details");
      det.className = "folder"; det.open = true;
      det.innerHTML = `<summary>${esc(f)}</summary>`;
      items.forEach((o) => det.appendChild(o.key === "PRINCESS_BEHAVIOR" && o.default && typeof o.default === "object" ? behaviourSliders(o, store) : optionRow(o, store)));
      box.appendChild(det);
    }
    if (!box.children.length) box.innerHTML = `<p class="note">This bot has no settings to change here.</p>`;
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
      for (const k of Object.keys(t.settings)) if (!keep.has(k)) delete t.settings[k];
      save(); drawTeams(); draw();
    });
  };
  draw();
}

// The C3 network of a team (Core p.198), drawn as MekBay draws it (Daniel, 2026-12-09: "drag lines from one unit to the next to set up the connection"):
// a card for each unit that carries C3, and a line is dragged from one card to another. Standard C3: the line runs from the Slave (or lance Master) to
// the Master that controls it, so a drag between a Slave and a Master makes the Master the parent whichever way it is dragged; C3i: a drag between two
// C3i units puts both in one network (up to six). A line is clicked to take it away. The engine checks the links again when the battle starts and drops
// (in its log) any the rules do not allow; the page stops the plain mistakes at once (a fourth Slave, a loop, standard with C3i).
async function drawC3(t, box, redraw) {
  for (const u of t.units) {
    if (u.c3info !== undefined) continue;
    let text = u.mtf;
    if (!text) { const r = await api("unit_text", { id: u.id }); text = r.text; }
    const r = text ? await api("unit_eval", { text }) : {};
    u.c3info = (r && r.c3) || null;
  }
  const withC3 = t.units.map((u, i) => [u, i]).filter(([u]) => u.c3info);
  if (!withC3.length) { box.innerHTML = `<p class="note">No unit of this team carries a C3 computer.</p>`; return; }
  const CW = 150, CH = 40, GX = 24, GY = 46, COLS = 3, pos = new Map();
  withC3.forEach(([, i], k) => pos.set(i, { x: 10 + (k % COLS) * (CW + GX), y: 10 + Math.floor(k / COLS) * (CH + GY) }));
  const W = 20 + COLS * CW + (COLS - 1) * GX, H = 20 + Math.ceil(withC3.length / COLS) * (CH + GY) - GY;
  const isMaster = (u) => /master/.test(u.c3info.kind), isC3i = (u) => u.c3info.kind === "c3i";
  const ctr = (i) => ({ x: pos.get(i).x + CW / 2, y: pos.get(i).y + CH / 2 });
  // the lines: [from, to, kind, who clicks away]
  const lines = [];
  for (const [u, i] of withC3) {
    if (u.c3 && u.c3.parent_ui != null && pos.has(u.c3.parent_ui)) lines.push({ a: i, b: u.c3.parent_ui, kind: "c3" });
    if (u.c3 && u.c3.net) { const first = withC3.find(([o]) => o.c3 && o.c3.net === u.c3.net)[1]; if (first !== i) lines.push({ a: i, b: first, kind: "c3i" }); }
  }
  const edge = (a, b) => { const p = ctr(a), q = ctr(b), dx = q.x - p.x, dy = q.y - p.y, k = Math.min(Math.abs(CW / 2 / (dx || 1e-9)), Math.abs(CH / 2 / (dy || 1e-9))); return { x: q.x - dx * k, y: q.y - dy * k }; };
  const cards = withC3.map(([u, i]) => { const p = pos.get(i), net = u.c3 && u.c3.net;
    return `<g class="c3card" data-card="${i}" style="cursor:crosshair"><rect x="${p.x}" y="${p.y}" width="${CW}" height="${CH}" rx="6" fill="${isC3i(u) ? "#2b3f55" : isMaster(u) ? "#3d4a2c" : "#3b3b46"}" stroke="${esc(t.colour)}" stroke-width="2"/>
      <text x="${p.x + 8}" y="${p.y + 16}" fill="#fff" font-size="11.5" pointer-events="none">${esc(sideName(t, i))}: ${esc(u.name).slice(0, 13)}</text>
      <text x="${p.x + 8}" y="${p.y + 31}" fill="#cfd6de" font-size="10.5" pointer-events="none">${esc(u.c3info.kind)}${u.c3info.boosted ? " (boosted)" : ""}${net ? " - net " + esc(net) : ""}</text></g>`; }).join("");
  const ls = lines.map((l, n) => { const p = ctr(l.a), q = edge(l.a, l.b), c3i = l.kind === "c3i";
    return `<g class="c3line" data-line="${n}" style="cursor:pointer"><line x1="${p.x}" y1="${p.y}" x2="${q.x}" y2="${q.y}" stroke="transparent" stroke-width="14"/><line x1="${p.x}" y1="${p.y}" x2="${q.x}" y2="${q.y}" stroke="${c3i ? "#6fb1ff" : "#e6c34a"}" stroke-width="3" ${c3i ? 'stroke-dasharray="7 4"' : 'marker-end="url(#c3arrow)"'}><title>Click to take this link away</title></line></g>`; }).join("");
  box.innerHTML = `<svg class="c3graph" viewBox="0 0 ${W} ${H}" width="100%" style="max-width:${W}px;touch-action:none;background:#1b1e23;border-radius:6px">
      <defs><marker id="c3arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto"><path d="M0,0 L10,5 L0,10 z" fill="#e6c34a"/></marker></defs>
      <g class="c3lines">${ls}</g>${cards}<line class="c3rubber" x1="0" y1="0" x2="0" y2="0" stroke="#fff" stroke-width="2" stroke-dasharray="4 3" visibility="hidden" pointer-events="none"/></svg>
    <p class="note c3msg"></p>
    <p class="note">Drag from one unit to another to link them: a Slave (or a lance Master) to the Master that controls it; C3i units to each other. Click a line to take it away. A Master controls up to three Slaves, or up to three lance Masters (a company of 12). Networked units add to their Battle Value: +10% for two, +5% for each more, at most +40% (Core p.220).</p>
    <button class="btn small c3clear">Clear this team's links</button>`;
  const say = (m) => { box.querySelector(".c3msg").textContent = m || ""; };
  const kids = (j, except) => t.units.filter((x, i) => i !== except && x.c3 && x.c3.parent_ui === j);
  const above = (i, j) => { for (let k = 0, p = i; k < 4 && p != null; k++) { if (p === j) return true; p = t.units[p].c3 && t.units[p].c3.parent_ui; } return false; };   // is j on i's way up?
  function link(ai, bi) {
    const A = t.units[ai], B = t.units[bi];
    if (ai === bi) return;
    if (isC3i(A) || isC3i(B)) {
      if (!(isC3i(A) && isC3i(B))) return say("C3i units link only to other C3i units (p.199).");
      const net = (B.c3 && B.c3.net) || (A.c3 && A.c3.net) || ["A", "B", "C", "D", "E", "F"].find((n) => !t.units.some((x) => x.c3 && x.c3.net === n)) || "A";
      const members = new Set(t.units.map((x, i) => (x.c3 && x.c3.net === net ? i : -1)).filter((i) => i >= 0).concat([ai, bi]));
      if (members.size > 6) return say("A C3i network holds at most six units.");
      A.c3 = { net }; B.c3 = { net }; return done();
    }
    // standard: the Master is the parent; between two Masters the drag runs from the lance Master to the company Master
    let child = ai, parent = bi;
    if (!isMaster(B) && isMaster(A)) { child = bi; parent = ai; }
    else if (!isMaster(B)) return say("A Slave links to a Master: drag between a Slave and a Master.");
    if (above(parent, child)) return say("That would make a loop.");
    if (kids(parent, child).length >= 3) return say(`${sideName(t, parent)} already controls three units.`);
    t.units[child].c3 = { parent_ui: parent }; done();
  }
  function done() { say(""); save(); drawTeams(); drawC3(t, box, redraw); }
  const svg = box.querySelector("svg"), rub = svg.querySelector(".c3rubber");
  const toSvg = (e) => { const r = svg.getBoundingClientRect(), k = W / r.width; return { x: (e.clientX - r.left) * k, y: (e.clientY - r.top) * k }; };
  let from = null;
  svg.addEventListener("pointerdown", (e) => {
    const c = e.target.closest("[data-card]"); if (!c) return;
    from = +c.dataset.card; svg.setPointerCapture(e.pointerId);
    const p = ctr(from); rub.setAttribute("x1", p.x); rub.setAttribute("y1", p.y); rub.setAttribute("x2", p.x); rub.setAttribute("y2", p.y); rub.setAttribute("visibility", "visible");
  });
  svg.addEventListener("pointermove", (e) => { if (from == null) return; const q = toSvg(e); rub.setAttribute("x2", q.x); rub.setAttribute("y2", q.y); });
  const end = (e) => {
    if (from == null) return;
    const hit = document.elementFromPoint(e.clientX, e.clientY), c = hit && hit.closest && hit.closest("[data-card]"), a = from;
    from = null; rub.setAttribute("visibility", "hidden");
    if (c && +c.dataset.card !== a) link(a, +c.dataset.card);
  };
  svg.addEventListener("pointerup", end);
  svg.addEventListener("pointercancel", () => { from = null; rub.setAttribute("visibility", "hidden"); });
  svg.querySelectorAll("[data-line]").forEach((g) => g.addEventListener("click", () => {
    const l = lines[+g.dataset.line], u = t.units[l.a];
    if (l.kind === "c3") delete u.c3;
    else { const net = u.c3.net; delete u.c3; if (t.units.filter((x) => x.c3 && x.c3.net === net).length < 2) t.units.forEach((x) => { if (x.c3 && x.c3.net === net) delete x.c3; }); }
    done();
  }));
  box.querySelector(".c3clear").addEventListener("click", () => { t.units.forEach((u) => { delete u.c3; }); done(); });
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
  const bins = (r && r.bins) || [];
  u.ammo = u.ammo || {};
  const label = { standard: "Standard", narc: "Narc homing", inferno: "Inferno", homing: "Homing (with TAG)",
    semiguided: "Semi-guided (with TAG)", ap: "Armor-piercing (x0.8 shots)", precision: "Precision (x0.6 shots)", caseless: "Caseless (x2 shots)", ax: "Acid (AX): 3 damage a missile against some armors", flak: "Flak (cluster of the rating, 5-point groups)", smoke: "Smoke IV (heavy smoke on the hex)", inferno_iv: "Inferno IV (fire and 10 heat)", thunder: "Thunder (lays a minefield)" };
  body.innerHTML = `<div class="team-head">
      <label>Gunnery <input type="number" min="0" max="8" data-f="gunnery" value="${u.gunnery}"></label>
      <label>Piloting <input type="number" min="0" max="8" data-f="piloting" value="${u.piloting}"></label>
      <button class="btn" data-f="edit" title="Edit this unit's stats and equipment">Edit unit stats...</button></div>
    <h4>Ammunition</h4>
    ${bins.length ? `<table class="ammo"><thead><tr><th>Location</th><th>Bin</th><th>Load with</th></tr></thead><tbody>${bins.map((b) => {
      const key = `${b.loc}:${b.slot}`, cur = u.ammo[key] || b.munition || "standard";
      return `<tr><td>${esc(b.loc)} ${b.slot + 1}</td><td>${esc(pretty(b.name))}</td><td><select data-bin="${esc(key)}" data-file="${esc(b.munition || "standard")}">${b.choices.map((c) => `<option value="${c}"${c === cur ? " selected" : ""}>${esc(label[c] || c)}</option>`).join("")}</select></td></tr>`;
    }).join("")}</tbody></table>` : `<p class="note">No bin of this unit has a choice of ammunition yet.</p>`}
    <p class="note">The Narc homing rule (Options, Rules) loads a Narc team's standard LRM / SRM bins with Narc missiles; a bin chosen here keeps its choice.</p>`;
  const num = (f) => body.querySelector(`[data-f="${f}"]`);
  num("gunnery").addEventListener("change", (e) => { u.gunnery = Math.max(0, Math.min(8, +e.target.value)); save(); drawTeams(); });
  num("piloting").addEventListener("change", (e) => { u.piloting = Math.max(0, Math.min(8, +e.target.value)); save(); drawTeams(); });
  num("edit").addEventListener("click", () => openSheet(u.id, ti, ui));
  body.querySelectorAll("[data-bin]").forEach((sel) => sel.addEventListener("change", () => {
    // a bin set back to what the file loads is no choice at all
    if (sel.value === sel.dataset.file) delete u.ammo[sel.dataset.bin]; else u.ammo[sel.dataset.bin] = sel.value;
    save(); drawTeams();
  }));
}

function drawOptions() {
  // the bots' settings moved to each team's Configure team window (N5): the Bot features pane only says so
  $("opt-folders-bots").innerHTML = `<p class="note">Bot settings are now set per team: on the Units page, press a team's <b>Configure team</b> button.</p>`;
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
