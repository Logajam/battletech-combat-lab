// BATTLEROM page: EVERY UNIT TYPE BUT THE PLAIN 'MECH (vehicles, infantry, battle armor, ProtoMechs, QuadVees, Land-Air 'Mechs), on the set-up pages.
// Part of the Lab's shared scripts (see the top of lab.js). Everything here is off, and leaves no trace on the page, unless the option
// VEHICLES is on: "Combined Arms" on the Options tab, off by default (the owner, 2026-12-23: "relativly untested so being able to quarantine it seems a good
// idea"). `lab.vehicles` says that it is on; the units themselves are fetched the first time it is. A list entry with a `kind` is such a unit; `family` (vehicle, infantry, armor, proto) is missing for QuadVees and Land-Air 'Mechs,
// which stand among the 'Mechs. INTEGRATION__UNIT_TYPES_SPEC_1.md, Tb.
const UT = (() => {
  // the Type menu's choices, in the order of the list; `line` is a small drawing of the type for the list's first column
  const FAMILIES = [
    { key: "", label: "All types" },
    { key: "mek", label: "'Mechs" },
    { key: "vehicle", label: "Vehicles", line: '<rect x="2" y="9" width="16" height="6" rx="2"/><rect x="6" y="5" width="8" height="4"/><rect x="13" y="6" width="6" height="1.6"/>' },
    { key: "infantry", label: "Infantry", line: '<circle cx="5" cy="6" r="1.8"/><rect x="3.6" y="8.4" width="2.8" height="7"/><circle cx="10" cy="6" r="1.8"/><rect x="8.6" y="8.4" width="2.8" height="7"/><circle cx="15" cy="6" r="1.8"/><rect x="13.6" y="8.4" width="2.8" height="7"/>' },
    { key: "armor", label: "Battle Armor", line: '<circle cx="10" cy="4.5" r="2.4"/><rect x="5.5" y="7.4" width="9" height="6" rx="2"/><rect x="6" y="13.6" width="3.2" height="4.4"/><rect x="10.8" y="13.6" width="3.2" height="4.4"/>' },
    { key: "proto", label: "ProtoMechs", line: '<circle cx="10" cy="5" r="1.8"/><rect x="7" y="7.2" width="6" height="5"/><rect x="4.6" y="7.2" width="2" height="5"/><rect x="13.4" y="7.2" width="2" height="5"/><rect x="7.4" y="12.6" width="1.9" height="4.4"/><rect x="10.7" y="12.6" width="1.9" height="4.4"/>' },
  ];
  const MOTIVES = [["", "Any"], ["tracked", "Tracked"], ["wheeled", "Wheeled"], ["hover", "Hover"], ["VTOL", "VTOL"], ["WiGE", "WiGE"], ["naval", "Naval"], ["hydrofoil", "Hydrofoil"], ["submarine", "Submarine"]];
  const HULLS = [["", "Any"], ["combat", "Combat vehicles"], ["support", "Support vehicles"], ["trailer", "Trailers"]];
  const pick = { family: "mek", motive: "", hull: "", own: false };      // what the list shows; it opens on 'Mechs ("" = every type)
  // the picker's Source changed (custom_units.js). A player's own units (`own`: an account alone, without the library) open on every type, so that none
  // is missing from a short list; back at the library its own choice returns
  let atLibrary = "mek";
  function source(own) {
    if (own === pick.own) return;
    if (own) { atLibrary = pick.family; pick.family = ""; } else pick.family = atLibrary;
    pick.own = own;
  }

  // ---- Combined Arms on or off
  let others = null;         // the units it adds, once fetched
  const wanted = (options) => !!(options && options.VEHICLES !== undefined ? options.VEHICLES : lab.info.vehicles);
  // the page is being opened: is it on in the choices this browser kept? (they are read in full only after the unit list)
  function atStart() { let o; try { o = (JSON.parse(localStorage.getItem(STORE)) || {}).options; } catch (e) { /* no storage */ } lab.vehicles = wanted(o); }
  const strangers = () => lab.teams.flatMap((t) => t.units).filter((u) => entry(u).kind);
  // the page follows the option. On: the list gains the other units (fetched the first time; a team may hold one before the list is here: `newcomer`).
  // Off: they go from the list and from the teams
  function sync() {
    const on = wanted(lab.options);
    if (on === lab.vehicles) return;
    lab.vehicles = on;
    if (on) {
      if (others) { list(others); return; }
      setStatus("Loading the combined arms units...");
      api("list_units", { others: true }).then((r) => {
        if (r.error || !r.units) throw new Error(r.error || "no list");
        others = r.units.filter((u) => u.kind); setStatus("");
        if (lab.vehicles) list(others);
      }).catch((e) => { setStatus(""); $("run-error").textContent = `The combined arms units could not be loaded: ${e.message || e} (switch the option off and on to try again)`; });
      return;
    }
    lab.teams.forEach((t) => { for (let i = t.units.length - 1; i >= 0; i--) if (entry(t.units[i]).kind) { t.units.splice(i, 1); removed(t, i); } });
    others = others || lab.units.filter((u) => u.kind); lab.units = lab.units.filter((u) => !u.kind);
    [...lab.byId].forEach(([id, u]) => { if (u.kind) lab.byId.delete(id); });
    atLibrary = "mek"; pick.family = pick.own ? "" : "mek"; redraw();
  }
  function list(units) {
    units.forEach((u) => { if (!lab.byId.has(u.id)) { lab.units.push(u); lab.byId.set(u.id, u); } });
    lab.teams.forEach((t) => { t.units.forEach((u) => { if (u.newcomer) { const e = lab.byId.get(u.id); if (e) Object.assign(u, { name: e.name, tons: e.tons, bv: e.bv, newcomer: undefined }); } });
      for (let i = t.units.length - 1; i >= 0; i--) if (t.units[i].newcomer) { t.units.splice(i, 1); removed(t, i); } });     // a file that is no longer in the library
    redraw();
  }
  function redraw() { lab.picked.clear(); $("loaded").textContent = `${lab.units.length} units loaded`; save(); drawTeams(); pickedChanged(); if (window.CU) window.CU.refresh(); }
  // Combined Arms is on and its units are not in the list yet (a page opened with it on has them from the start, `others` unset)
  const loading = () => lab.vehicles && !others && !lab.units.some((u) => u.kind);
  // waits, at most a minute, until the list is as long as the options make it (lab_online.js: before a unit is called missing)
  async function listed() { for (let i = 0; i < 600 && loading(); i++) await new Promise((r) => setTimeout(r, 100)); }
  const newcomer = (id, g, p) => (loading() ? { id, name: id.replace(/^.*\/|\.(blk|mtf)$/gi, ""), tons: null, bv: null, gunnery: g, piloting: p, newcomer: true } : undefined);
  // on, with the list here: for a MekBay force that holds such units (custom_units.js). False = it could not be
  async function turnOn() {
    if (!lab.vehicles) { lab.options.VEHICLES = true; save(); sync(); drawOptions(); }
    await listed();
    return !!(lab.vehicles && !loading());
  }
  // the option was just switched by hand: off takes units out of the teams, so it asks first. False = it stays on
  function mayChange() {
    if (!lab.vehicles || wanted(lab.options)) return true;
    const n = strangers().length;
    return !n || confirm(`Switching Combined Arms off takes ${n} unit${n === 1 ? "" : "s"} that ${n === 1 ? "is" : "are"} not 'Mechs out of your teams. Go on?`);
  }
  // a unit's list entry: itself, or, for a unit on a team, the list's (a custom unit carries its own few facts)
  const entry = (u) => (u.kind !== undefined || !u.id ? u : lab.byId.get(u.id) || u);
  const family = (u) => entry(u).family || "mek";
  const isBlk = (text) => /<UnitType>/i.test(text || "");
  const tag = (text, key) => ((String(text).match(new RegExp(`<${key}>\\s*([^<]*?)\\s*</${key}>`, "i")) || [])[1] || "").trim();

  // what a .blk text says of itself without asking the engine: enough for a team's row
  function facts(text) {
    const type = tag(text, "UnitType").toLowerCase(), motion = tag(text, "motion_type"), f = type === "infantry" ? "infantry" : type === "battlearmor" ? "armor" : /^proto/.test(type) ? "proto" : "vehicle";
    const word = MOTIVES.map((m) => m[0]).find((m) => m && m.toLowerCase() === motion.toLowerCase());
    return { family: f, kind: f === "vehicle" ? word || "tracked" : { infantry: "infantry", armor: "battle armor", proto: "protomech" }[f], hull: f !== "vehicle" ? "" : /<trailer>/i.test(text) ? "trailer" : type.includes("support") ? "support" : "combat", chassis: tag(text, "Name"), model: tag(text, "Model"), tons: f === "vehicle" || f === "proto" ? +tag(text, "tonnage") || null : null };
  }

  // the second skill's name: TW's Driving for a vehicle, Anti-'Mech for infantry; null where it has none to use
  function skill2(u) {
    const e = entry(u), f = family(u);
    if (f === "vehicle") return "Driving";
    if (f === "proto") return null;
    if (f === "infantry" || f === "armor") return e.anti_mech === false ? null : "Anti-'Mech";
    return "Piloting";
  }
  // battle armor: the squad's size, the file's own (4 Inner Sphere, 5 Clan) unless the Configure unit window set another, and its Battle Value
  const suits = (u) => u.suits ?? entry(u).men;
  const bv = (u, base) => (u.suits && entry(u).bvs ? entry(u).bvs[u.suits - 1] : base);
  const suitRow = (u) => (family(u) === "armor" ? `<label>Suits <select data-f="suits">${[1, 2, 3, 4, 5, 6].map((n) => `<option value="${n}"${n === suits(u) ? " selected" : ""}>${n}</option>`).join("")}</select></label>` : "");
  const weight = (u) => { const f = family(u); return f === "infantry" || f === "armor" ? (entry(u).men == null ? "" : f === "armor" ? `${suits(u)} suit${suits(u) === 1 ? "" : "s"}` : `${entry(u).men} men`) : u.tons ?? ""; };
  function icon(u) {
    const f = FAMILIES.find((x) => x.key === family(u));
    if (!f.line) return classIcon(u.tons);
    const c = f.key === "vehicle" ? classOf(u.tons) : "medium", what = `${entry(u).kind || f.label}`;
    return `<span class="grip">&#8942;&#8942;</span><svg class="cls cls-${c}" viewBox="0 0 20 20" role="img" aria-label="${esc(what)}"><title>${esc(what)}</title>${f.line}</svg>`;
  }

  // ---- the picker: the Type menu beside Name and Source (the owner, 2026-12-23: "would probably fit better as a drop down menu"), and a vehicle's two filters. Each choice says how many units of the Source it holds, and one that
  // could match nothing is greyed out
  const fits = (u, f, motive, hull) => { const e = entry(u); return !f || (family(u) === f && (f !== "vehicle" || ((!motive || e.kind === motive) && (!hull || e.hull === hull)))); };
  const shown = (u) => !lab.vehicles || fits(u, pick.family, pick.motive, pick.hull);
  // a vehicle of which only the list is known (Mordel.Net's does not say how it moves): its file must be read before these filters can judge it
  const unread = (u) => family(u) === "vehicle" && entry(u).kind === undefined && !u.bad;
  const needsRead = () => lab.vehicles && pick.family === "vehicle" && !!(pick.motive || pick.hull);
  function drawBar() {
    let bar = $("ut-bar");
    if (!lab.vehicles) { if (bar) bar.remove(); return; }
    if (!bar) {
      const sel = (key, label, list) => `<label>${label} <select data-utf="${key}">${list.map(([v, l]) => `<option value="${v}">${l}</option>`).join("")}</select></label>`;
      bar = document.createElement("span"); bar.id = "ut-bar"; bar.className = "ut-bar";
      bar.innerHTML = sel("family", "Type", FAMILIES.map((f) => [f.key, f.label])) + sel("motive", "Moves as", MOTIVES) + sel("hull", "Kind", HULLS);
      $("ub-class").closest("label").before(bar);
      bar.addEventListener("change", (e) => { const s = e.target; if (s.dataset.utf === "family") choose(s.value); else { pick[s.dataset.utf] = s.value; drawBrowser(); } });
    }
    const CU = window.CU, units = (CU && CU.active() ? CU.pool() : lab.units).filter((u) => u.ok !== false), n = { "": units.length }, unsure = units.some(unread);
    bar.hidden = !!(CU && CU.active() && CU.forces());                       // a list of saved forces has no types
    for (const u of units) n[family(u)] = (n[family(u)] || 0) + 1;
    const at = (key) => bar.querySelector(`[data-utf="${key}"]`);
    for (const o of at("family").options) { const f = FAMILIES.find((x) => x.key === o.value), text = `${f.label} (${n[f.key] || 0})`;
      if (o.textContent !== text) o.textContent = text;       // (written only when it changed: an account that is loading redraws this once a second)
      o.disabled = !n[f.key] && f.key !== pick.family; }
    at("family").value = pick.family;
    const vehicles = pick.family === "vehicle" ? units.filter((u) => family(u) === "vehicle") : [];
    for (const key of ["motive", "hull"]) { const s = at(key); s.value = pick[key]; s.closest("label").hidden = pick.family !== "vehicle";
      for (const o of s.options) o.disabled = !unsure && !!o.value && o.value !== pick[key] && !vehicles.some((u) => (key === "motive" ? fits(u, "vehicle", o.value, pick.hull) : fits(u, "vehicle", pick.motive, o.value))); }
    // weight classes are a 'Mech's and a vehicle's
    $("ub-class").closest("label").hidden = !["", "mek", "vehicle"].includes(pick.family);
  }
  function choose(f) { pick.family = f; lab.picked.clear(); if (window.CU) window.CU.untick(); $("ub-class").value = ""; pickedChanged(); }
  // how it moves, for the list's Move column and the record sheet: a vehicle's Cruise and Flank are a 'Mech's Walk and Run
  const move = (u) => (family(u) === "vehicle" ? `${u.walk ?? ""}/${u.walk != null ? Math.ceil(u.walk * 1.5) : ""}${u.jump ? `/${u.jump}` : ""}` : family(u) === "mek" || family(u) === "proto" ? `${u.walk ?? ""}/${u.walk != null ? Math.ceil(u.walk * 1.5) : ""}/${u.jump ?? ""}` : `${u.walk ?? ""}/${u.jump ?? ""}`);

  // ---- the setup that is sent: how many suits, and where a rider or trailer starts
  const suitsOut = (u) => (u.suits ? { suits: u.suits } : {});
  // `u.aboard`: the place in the team of the unit it starts aboard of (or, a trailer, behind); -1 = nobody; missing = the engine picks
  const aboardOut = (t, u) => (u.aboard == null ? {} : { aboard: u.aboard < 0 || !t.units[u.aboard] ? "" : sideName(t, u.aboard) });
  function aboardIn(t, name) {
    if (name == null) return undefined;
    const n = t.units.length, i = t.units.findIndex((_, j) => (n > 1 ? `${t.name} ${j + 1}` : t.name) === name);
    return i;
  }
  function removed(t, gone) { t.units.forEach((x) => { if (x.aboard == null || x.aboard < 0) return; if (x.aboard === gone) delete x.aboard; else if (x.aboard > gone) x.aboard--; }); }

  // ---- the Configure unit window's part: who starts aboard whom. The engine says who fits (its `berths`), so the page has no rules of its own
  async function berthRows(t, ui, box) {
    if (!lab.vehicles || !t.units.some((u) => ["infantry", "armor"].includes(family(u)) || entry(u).hull === "trailer")) return;
    const s = setup();
    // (a battle has two teams: this one again under another name stands in for the enemy, so that another team's faults do not matter here)
    const units = s.teams.find((x) => x.name === t.name).units.map(({ aboard, ...u }) => u), side = (name) => ({ name, colour: t.colour, bot: "gladiator", units });
    const r = await api("berths", { setup: { ...s, zone_mode: "fixed", teams: [side(t.name), side(`${t.name} (the others)`)] } });
    if (!r || r.error || !box.isConnected) return;
    const me = sideName(t, ui), B = r.berths, at = (name) => t.units.findIndex((_, i) => sideName(t, i) === name), label = (i) => `${i + 1}. ${t.units[i].name}`;
    let html = "";
    const own = B[me];
    if (own) {
      const trailer = entry(t.units[ui]).hull === "trailer", cur = t.units[ui].aboard, none = trailer ? "Not hitched" : "On the ground";
      const auto = own.auto == null ? none : label(at(own.auto));
      html += `<h4>${trailer ? "Hitched to" : "Starts aboard"}</h4>${own.open.length ? `<select data-aboard="${ui}"><option value="">Automatic (${esc(auto)})</option><option value="-1"${cur === -1 ? " selected" : ""}>${none}</option>${own.open.map((n) => `<option value="${at(n)}"${cur === at(n) ? " selected" : ""}>${esc(label(at(n)))}</option>`).join("")}</select>` : `<p class="note">${trailer ? "No unit of this team can pull it." : "No unit of this team has room for it."}</p>`}`;
    }
    const mine = Object.entries(B).filter(([, x]) => x.open.includes(me));
    if (mine.length) {
      const rows = mine.map(([n, x]) => { const i = at(n), u = t.units[i], here = u.aboard == null ? x.auto === me : u.aboard === ui;
        return `<label class="row"><input type="checkbox" data-carries="${i}"${here ? " checked" : ""}> ${esc(label(i))}${entry(u).hull === "trailer" ? " (trailer)" : ""}</label>`; }).join("");
      html += `<h4>Carries at the start</h4><div class="checks">${rows}</div><p class="note">One that no longer fits starts on the ground.</p>`;
    }
    box.innerHTML = html;
    const kept = () => { save(); drawTeams(); };
    box.querySelectorAll("[data-aboard]").forEach((e) => e.addEventListener("change", () => { if (e.value === "") delete t.units[ui].aboard; else t.units[ui].aboard = +e.value; kept(); }));
    box.querySelectorAll("[data-carries]").forEach((e) => e.addEventListener("change", () => { t.units[+e.dataset.carries].aboard = e.checked ? ui : -1; kept(); }));
  }

  // ---- the team window's part: how many ProtoMechs take their turn together (TW p.184)
  function teamRows(t, box) {
    if (!lab.vehicles || !t.units.some((u) => family(u) === "proto")) return;
    const row = document.createElement("div"); row.className = "team-head";
    row.innerHTML = `<label>ProtoMechs per activation <input type="number" min="1" max="5" value="${t.settings.PROTOS_PER_ACTIVATION ?? 5}" id="ut-protos"></label>`;
    box.prepend(row);
    row.querySelector("input").addEventListener("change", (e) => { const n = Math.max(1, Math.min(5, Math.round(+e.target.value) || 5)); e.target.value = n; if (n === 5) delete t.settings.PROTOS_PER_ACTIVATION; else t.settings.PROTOS_PER_ACTIVATION = n; save(); drawTeams(); });
  }

  // ---- a .blk unit's record sheet, to look at (the 'Mech sheet and its editor read .mtf text)
  async function sheet(u, text) {
    const r = await api("unit_eval", { text }), e = r.unit || {}, s = r.sheet, d = openDialog(`${e.name || u.name || "Unit"}`, "utsheet"), body = d.querySelector(".dialog-body");
    if (!s) { body.innerHTML = `<p class="note">${esc(e.why || r.error || "The engine could not read this unit.")}</p>`; return; }
    const f = e.family, facts = [["Type", `${e.kind[0].toUpperCase()}${e.kind.slice(1)}${e.hull && e.hull !== "combat" ? ` (${e.hull})` : ""}`], [f === "infantry" || f === "armor" ? "Men" : "Tons", f === "infantry" || f === "armor" ? e.men : e.tons],
      [f === "vehicle" ? "Cruise / Flank" : f === "proto" ? "Walk / Run / Jump" : "Move / Jump", move(e)], ["Battle Value", e.bv], ["Tech base", e.tech], ["Year", e.era ?? ""], ["Role", e.role || ""], ["Source", e.book || ""], ...(e.troops ? [["Troop space", `${e.troops} tons`]] : [])];
    const cell = (x) => `<td>${esc(x)}</td>`;
    body.innerHTML = `<table class="ammo"><tbody>${facts.map(([k, v]) => `<tr><th>${k}</th>${cell(v)}</tr>`).join("")}</tbody></table>
      <h4>${f === "infantry" ? "Strength" : "Armor"}</h4><table class="ammo"><thead><tr><th>Location</th><th>Armor</th><th>Structure</th></tr></thead><tbody>${s.locations.map((l) => `<tr>${l.map(cell).join("")}</tr>`).join("")}</tbody></table>
      <h4>Weapons and equipment</h4><table class="ammo"><tbody>${s.gear.map(([p, n, c]) => `<tr>${cell(p)}${cell(pretty(n) + (c > 1 ? ` x${c}` : ""))}</tr>`).join("") || `<tr><td>None</td></tr>`}</tbody></table>
      ${(e.warnings || []).map((w) => `<p class="note">${esc(w.replace(/^NOTE: /, ""))}</p>`).join("")}`;
  }

  return { atStart, sync, mayChange, listed, turnOn, newcomer, suits, bv, suitRow, suitsOut, entry, family, isBlk, facts, skill2, weight, icon, drawBar, shown, move, aboardOut, aboardIn, removed, berthRows, teamRows, sheet, pick, source, unread, needsRead };
})();
