// BATTLEROM page, part 2 of 7: Units page, windows, sizes, Unit Browser. The parts: see the top of lab.js.
// ---------------------------------------------------------------- UNITS page
function drawTeams() {
  const box = $("teams");
  const scroll = lab.teams.map((_, i) => { const l = $(`list-${i}`); return l ? l.scrollTop : 0; });   // a list keeps its place when a unit is added
  const pk = $("picker"); if (pk && box.contains(pk)) $("page-units").appendChild(pk);     // the picker rides in a team's column: keep it out of the redraw
  // the page keeps its place too: with the columns emptied the page is short, and the browser clamps its scroll position to the top (online play
  // redraws the teams whenever the other player edits, which made the scroll bar bounce back up)
  const pg = $("page-units"), pageTop = pg.scrollTop;
  box.innerHTML = "";
  if (!lab.teams[lab.cur]) lab.cur = Math.max(0, Math.min(lab.cur || 0, lab.teams.length - 1));
  // every team is drawn; the page shows the current one (a narrow screen) or all of them side by side (a wide one), by CSS
  lab.teams.forEach((t, ti) => {
    const el = teamPanel(t, ti);
    const col = document.createElement("div"); col.className = "tcol"; col.classList.toggle("cur", ti === lab.cur);
    col.appendChild(el); box.appendChild(col);
  });
  // set only after every column is in: setting a scroll position forces a layout, and a half-built page would clamp the page's own scroll
  lab.teams.forEach((_, ti) => { const l = $(`list-${ti}`); if (l) l.scrollTop = scroll[ti] || 0; });
  if (pk && !pk.hidden) placePicker(lab.addTo);
  drawStrip();
  drawAddTo();
  fillMissingBv();                 // a unit with its own text and no Battle Value yet asks the engine (lab_editor.js)
  fitZoneLines();
  $("team-sum").textContent = `${lab.teams.length} teams, ${lab.teams.reduce((s, t) => s + t.units.length, 0)} units`;
  paintZoneGrids();
  drawCommit();
  pg.scrollTop = pageTop;
}

// the team strip (the owner, 2026-12-02): one chip per team, the current one lit; the arrows step through the teams, and at the last team
// the right arrow becomes a plus that adds a team. The chip after the last team does the same.
const teamBv = (t) => t.units.reduce((s, u, ui) => s + Math.floor((unitBv(u) || 0) * (1 + c3Increase(t, ui)) + 0.5), 0);
function drawStrip() {
  const chips = $("team-chips");
  chips.innerHTML = lab.teams.map((t, i) => `<button class="chip${i === lab.cur ? " on" : ""}" role="tab" aria-selected="${i === lab.cur}" data-team="${i}" style="border-left-color:${t.colour}"><b>${esc(t.name)}</b><small>${t.units.length} unit${t.units.length === 1 ? "" : "s"} &middot; BV ${teamBv(t)}</small><span id="cf-${i}">${readyFlag(i)}</span></button>`).join("") + `<button class="chip add" id="team-add" aria-label="Add a team"><b>+</b><small>Team</small></button>`;
  chips.querySelectorAll("[data-team]").forEach((b) => b.addEventListener("click", () => selectTeam(+b.dataset.team)));
  $("team-add").disabled = !!lab.locked;       // an online game is two teams, fixed
  $("team-add").addEventListener("click", addTeam);
  const last = lab.cur >= lab.teams.length - 1;
  $("team-prev").disabled = lab.cur <= 0;
  $("team-next").innerHTML = last ? "+" : "&rsaquo;";
  $("team-next").disabled = !!lab.locked && last;
  $("team-next").setAttribute("aria-label", last ? "Add a team" : "Next team");
  // bring the lit chip into view inside the strip only: scrollIntoView would also scroll the whole page up to the strip on every redraw
  const on = chips.querySelector(".chip.on");
  if (on) { const l = on.getBoundingClientRect().left - chips.getBoundingClientRect().left + chips.scrollLeft, r = l + on.offsetWidth; if (l < chips.scrollLeft) chips.scrollLeft = l; else if (r > chips.scrollLeft + chips.clientWidth) chips.scrollLeft = r - chips.clientWidth; }
}
// the action bar's spare slot (the owner, 2026-12-02): the lobby's Ready button when a lobby is open (lab_online.js owns it then); otherwise, on a
// phone's Map tab, "Preview map"; otherwise Spectate when only bots play, else empty
// SPECTATE (the owner, 2026-12-16: "If team 1 and 2 are bots, Context button slot 1 can become a Spectate button. Toggling it will set the run counter to
// 1"): a toggle; while it is on, the big button reads Watch and starts one watched battle (no Team 3 to add: `playGame` adds an empty person's team
// to the setup it hands over). Off again, the Runs counter shows the count it had.
const canSpectate = () => !lab.teams.some((t) => t.bot === "human") && lab.teams.filter((t) => t.units.length).length >= 2;
const spectating = () => !!lab.spectate && canSpectate();
function drawSpare() {
  const rd = $("ready-btn"); if (!rd) return;
  if (window.__online && window.__online.on) return;
  const peekNow = lab.page === "map" && narrow(), spec = !peekNow && canSpectate();
  rd.dataset.mode = peekNow ? "peek" : spec ? "spectate" : "";
  rd.classList.toggle("spare", !peekNow && !spec); rd.disabled = !peekNow && !spec;
  rd.classList.toggle("on", spec && !!lab.spectate);
  if (spec) rd.setAttribute("aria-pressed", lab.spectate ? "true" : "false"); else rd.removeAttribute("aria-pressed");
  if (peekNow || spec) { rd.removeAttribute("aria-hidden"); rd.removeAttribute("tabindex"); rd.querySelector(".l").textContent = peekNow ? "Preview map" : "Spectate"; }
  else { rd.setAttribute("aria-hidden", "true"); rd.tabIndex = -1; }
}
function selectTeam(i) {
  lab.cur = clampNum(i, 0, lab.teams.length - 1); lab.addTo = lab.cur;
  document.querySelectorAll("#teams .tcol").forEach((p, k) => p.classList.toggle("cur", k === lab.cur));
  if (!$("picker").hidden) placePicker(lab.cur);
  drawStrip(); drawAddTo(); updatePickerTitle();
}
function addTeam() { if (lab.locked) return; setTeamCount(lab.teams.length + 1); selectTeam(lab.teams.length - 1); }

// the unit picker slides down over the top of the page (it is the old Unit Browser); the force list stays in view beneath it
function updatePickerTitle() { const t = lab.teams[lab.addTo]; $("picker-title").textContent = `Add units to ${t ? t.name : "a team"}`; }
// the picker sits at the top of the column of the team it adds to, as wide as that team's panel (the owner, 2026-12-02)
function placePicker(ti) { const col = $("teams").children[ti]; const pk = $("picker"); if (col && pk.parentElement !== col) col.insertBefore(pk, col.firstChild); }
function openPicker(ti) { selectTeam(ti); placePicker(ti); $("picker").hidden = false; updatePickerTitle(); const n = $("ub-name"); if (n && !narrow()) n.focus(); }
function closePicker() { $("picker").hidden = true; }

const COARSE = matchMedia("(pointer: coarse)").matches;   // a touch screen: rows are not draggable (a swipe must scroll the list, sideways too)
// a long press (about 650 ms, like the Viewer's commit button) on anything: `fn` runs once; a click that follows it is swallowed
const HOLD_MS = 650, HOLD_SLOP = 10;
// While the finger stays down the thing tints (the cue that holding does something, the same fill idea as the commit button); a short
// tap teaches it once per visit through `hint` (shown in the status line).
function hintOnce(msg) { try { if (sessionStorage.getItem("lp-hint")) return; sessionStorage.setItem("lp-hint", "1"); } catch (e) { /* storage off: say it every time */ } setStatus(msg); }
function onLongPress(el, fn, hint) {
  let timer = 0, x0 = 0, y0 = 0, fired = false;
  const stop = () => { clearTimeout(timer); timer = 0; el.classList.remove("lp-hold"); };
  el.addEventListener("pointerdown", (e) => {
    if (e.button > 0 || e.target.closest("input, select, textarea, button")) return;
    fired = false; x0 = e.clientX; y0 = e.clientY; stop();
    el.classList.add("lp-hold");
    timer = setTimeout(() => { timer = 0; fired = true; el.classList.remove("lp-hold"); fn(e); }, HOLD_MS);
  });
  if (hint) el.addEventListener("click", (e) => { if (!fired && !e.target.closest("input, select, textarea, button")) hintOnce(hint); });
  el.addEventListener("pointermove", (e) => { if (timer && Math.hypot(e.clientX - x0, e.clientY - y0) > HOLD_SLOP) stop(); });
  for (const ev of ["pointerup", "pointercancel", "pointerleave"]) el.addEventListener(ev, stop);
  el.addEventListener("click", (e) => { if (fired) { e.preventDefault(); e.stopPropagation(); fired = false; } }, true);
  el.addEventListener("contextmenu", (e) => { if (timer || fired) e.preventDefault(); });
}

// the Play / Run button: its wording follows the setup, and it needs a press and hold like the Viewer's commit button (the owner, 2026-12-02)
function commitMode() {
  // connected to a network game: the big button is the lobby's READY button, never a local game (the owner, 2026-12-05: "If you've connected to a
  // networked game, you should stay in that game"); its wording and whether it is off follow the lobby's Ready button
  const ON = window.__online;
  if (ON && ON.on) { const rd = $("ready-btn"); return { lab: rd.querySelector(".l").textContent, sub: "hold to confirm", off: rd.disabled, human: true, online: true }; }
  const human = lab.teams.some((t) => t.bot === "human") || spectating();
  const n = Math.max(1, +$("battles").value || 20);
  if (lab.teams.filter((t) => t.units.length).length < 2) return { lab: "Add units", sub: "two teams need units", off: true, human };
  const plays = lab.teams.some((t) => t.bot === "human" && t.units.length);
  return human ? { lab: plays ? "Play" : "Watch", sub: "hold to start", human } : { lab: `Run ${n}`, sub: "hold to start", human };
}
function drawCommit() {
  const m = commitMode(), b = $("commit-btn");
  b.querySelector(".lab").textContent = m.lab; b.querySelector(".sub").textContent = m.sub; b.disabled = !!m.off;
  // the Runs counter greys out and shows 1 while a person is in the game: a game with a person is one battle
  const rb = $("runs-btn");
  $("runs-val").textContent = m.human ? "1" : String(Math.max(1, +$("battles").value || 20));
  rb.disabled = m.human;
  $("runs-why").textContent = m.human ? "A game with a person in it is one battle." : "";
  if (m.human) $("runs-pop").hidden = true;
  drawSpare();
}
const startNow = () => { if (window.__online && window.__online.on) return window.__online.press(); return commitMode().human ? playGame() : runBatch(); };
// the Ready flag on each team box's title bar (the owner, 2026-12-05): who has pressed Ready; painted by the lobby whenever its status changes
function readyFlag(ti) {
  const ON = window.__online; if (!ON || !ON.on || ON.started) return "";
  const on = ON.readyOf ? ON.readyOf(ti) : ti === ON.slot ? ON.meReady : ti === 1 - ON.slot ? ON.peerReady : false;
  return `<span class="rflag${on ? " on" : ""}">${on ? "&#10003; Ready" : "Not ready"}</span>`;
}
function paintReadyFlags() { lab.teams.forEach((_, ti) => { const f = $(`rf-${ti}`); if (f) f.innerHTML = readyFlag(ti); const c = $(`cf-${ti}`); if (c) c.innerHTML = readyFlag(ti); }); }
// The press-and-hold start button. A real Android phone (the owner's diagnostic log, 2026-12-17) sent `pointercancel` about 26 ms into a hold: with
// `touch-action: manipulation` the browser may take a touch over as a page scroll (the address bar slides and the window resizes), and the hold
// was dropped without a word. So the button takes `touch-action: none` (lab.css), its inner spans pass touches through to it, a hold that wanders
// is allowed HOLD_STRAY pixels, and a cancel the page cannot prevent now says so. What happens at the end of a hold goes in the diagnostic log.
const HOLD_STRAY = 90;
function wireCommit() {
  const b = $("commit-btn"), fill = b.querySelector(".fill");
  let t0 = 0, raf = 0, x0 = 0, y0 = 0;
  const note = (t) => { try { if (window.LOG) window.LOG("HOLD", t); } catch (e) { /* the log is optional */ } };
  const cancel = () => { cancelAnimationFrame(raf); t0 = 0; fill.style.width = "0"; };
  const step = () => {
    if (!t0) return;
    const p = Math.min(1, (performance.now() - t0) / HOLD_MS);
    fill.style.width = `${p * 100}%`;
    if (p >= 1) { note("hold complete: starting"); cancel(); startNow(); } else raf = requestAnimationFrame(step);
  };
  // a hint about holding the button goes by itself (the owner, 2026-12-25: "it tells me to hold it forever. Need an X ... or a timer"); other errors stay until tapped
  let hintTimer = 0;
  const holdHint = (words) => { $("run-error").textContent = words; clearTimeout(hintTimer); hintTimer = setTimeout(() => { if ($("run-error").textContent === words) $("run-error").textContent = ""; }, 5000); };
  const begin = () => { if (b.disabled || t0) return; $("run-error").textContent = ""; t0 = performance.now(); raf = requestAnimationFrame(step); };
  const early = () => { if (t0) { note("released early"); cancel(); holdHint("Press and hold the button to start."); } };
  b.addEventListener("pointerdown", (e) => { if (e.button > 0) return; x0 = e.clientX; y0 = e.clientY; try { b.setPointerCapture(e.pointerId); } catch (x) { /* no capture */ } begin(); });
  b.addEventListener("pointermove", (e) => { if (t0 && Math.hypot(e.clientX - x0, e.clientY - y0) > HOLD_STRAY) { note("finger strayed"); cancel(); holdHint("Keep your finger on the button until it fills."); } });
  b.addEventListener("pointerup", early);
  b.addEventListener("pointercancel", () => { if (t0) { note("pointercancel (the phone took the touch)"); cancel(); holdHint("The phone took the touch away. Hold the button again and keep your finger on it."); } });
  b.addEventListener("keydown", (e) => { if ((e.key === "Enter" || e.key === " ") && !e.repeat) { e.preventDefault(); begin(); } });
  b.addEventListener("keyup", (e) => { if (e.key === "Enter" || e.key === " ") early(); });
  b.addEventListener("contextmenu", (e) => e.preventDefault());
  $("run-error").addEventListener("click", () => { $("run-error").textContent = ""; });   // the error toast over the status bar: a tap clears it
  // every message the start path gives goes in the diagnostic log too, so a log from a phone says why a start was refused
  new MutationObserver(() => { const t = $("run-error").textContent; if (t) note("message: " + t); }).observe($("run-error"), { childList: true, characterData: true, subtree: true });
}

// ---------------------------------------------------------------- windows (CL11)
// A panel docks in its column; dragging its title bar pulls it out into a floating window (resize at the corner);
// double-clicking the title docks it again. Positions are kept in the browser (localStorage), "Reset layout" clears them.
const LAYOUT_KEY = "battlerom.layout.v1";
let zTop = 30;
// a window that opens, or is clicked, goes on top of the others. A window that must clear the Viewer (z-index 50) names its floor in
// data-z-min (the report: it opens from the Viewer's bar); the counter climbs to it, so windows raised later stay above it. An inline
// z-index beats the stylesheet, so the floor has to be here, not only in lab.css (the report opened UNDER the Viewer: keeper K10).
const raiseWindow = (el) => { el.style.zIndex = zTop = Math.max(zTop + 1, +el.dataset.zMin || 0); };
try { lab.layout = JSON.parse(localStorage.getItem(LAYOUT_KEY) || "{}") || {}; } catch (e) { lab.layout = {}; }
function saveLayout() { try { localStorage.setItem(LAYOUT_KEY, JSON.stringify(lab.layout)); } catch (e) { /* storage off */ } }
const narrow = () => window.matchMedia("(max-width: 900px)").matches;
const clampNum = (v, lo, hi) => Math.max(lo, Math.min(hi, v));
// weight-class icons (CL12): a grip and a little 'Mech whose build grows with the class
const classOf = (t) => (t == null ? null : t <= 35 ? "light" : t <= 55 ? "medium" : t <= 75 ? "heavy" : t <= 100 ? "assault" : "superheavy");
const CLASS_SHAPES = {
  light: '<circle cx="10" cy="4" r="2.2"/><rect x="8" y="7" width="4" height="6"/><rect x="7" y="13" width="2" height="5"/><rect x="11" y="13" width="2" height="5"/>',
  medium: '<circle cx="10" cy="4" r="2.5"/><rect x="6" y="7" width="8" height="6"/><rect x="4" y="7" width="2" height="6"/><rect x="14" y="7" width="2" height="6"/><rect x="6.5" y="13" width="3" height="5"/><rect x="10.5" y="13" width="3" height="5"/>',
  heavy: '<circle cx="10" cy="3.8" r="2.4"/><rect x="5" y="6.5" width="10" height="7.5"/><rect x="2.5" y="6.5" width="2.5" height="7"/><rect x="15" y="6.5" width="2.5" height="7"/><rect x="5.5" y="14" width="3.5" height="4.5"/><rect x="11" y="14" width="3.5" height="4.5"/>',
  assault: '<circle cx="10" cy="3.5" r="2.4"/><rect x="4" y="6" width="12" height="8.5"/><rect x="1" y="5.5" width="3" height="9"/><rect x="16" y="5.5" width="3" height="9"/><rect x="5" y="14.5" width="4" height="4"/><rect x="11" y="14.5" width="4" height="4"/>',
};
CLASS_SHAPES.superheavy = CLASS_SHAPES.assault;
function classIcon(tons) {
  const c = classOf(tons);
  if (!c) return `<span class="grip">&#8942;&#8942;</span>`;
  const [lo, hi] = CLASSES[c];
  return `<span class="grip">&#8942;&#8942;</span><svg class="cls cls-${c}" viewBox="0 0 20 20" role="img" aria-label="${c}"><title>${c[0].toUpperCase() + c.slice(1)} (${c === "superheavy" ? "over 100" : lo + "-" + hi} t)</title>${CLASS_SHAPES[c]}</svg>`;
}

// a unit's name in two parts, as the unit file writes them (the owner, 2026-12-15: "a units Name and its Model ... in separate columns"): the
// library's list carries chassis and model; a unit that carries its own text (custom, modified) is read from that text, and a modified one
// keeps "(modified)" on its model
const UNIT_PARTS = new Map();         // unit text or id -> { unit, model }
function unitParts(u) {
  const key = u.mtf || `id:${u.id}`;
  if (UNIT_PARTS.has(key)) return UNIT_PARTS.get(key);
  let unit = "", model = "";
  if (u.mtf && UT.isBlk(u.mtf)) {
    const f = UT.facts(u.mtf); unit = f.chassis; model = f.model;
  } else if (u.mtf) {
    const field = (k) => ((u.mtf.match(new RegExp(`^${k}:(.*)$`, "im")) || [])[1] || "").trim();
    unit = field("chassis"); model = field("model");
    if (u.modified && unit && !/modified/i.test(model)) model = `${model} (modified)`.trim();
  } else {
    const lib = lab.byId.get(u.id) || {};
    unit = lib.chassis || ""; model = lib.model || "";
  }
  const out = unit ? { unit, model } : { unit: u.name || "", model: "" };
  UNIT_PARTS.set(key, out);
  return out;
}
// a skill box with its own up and down arrows (the owner, 2026-12-15: "The Gunnery and pilot values should have up down arrows next to them"). The
// column is exactly as wide as the box and its arrows (lab.css --step-w), so an upright phone shows Configure and Remove without scrolling sideways.
// An arrow that would go past 0 or 8 is greyed out.
const SKILL_MIN = 0, SKILL_MAX = 8;
function skillStepper(id, v, label) {
  return `<span class="step"><input type="number" min="${SKILL_MIN}" max="${SKILL_MAX}" value="${v}" id="${id}" aria-label="${label}" inputmode="numeric"><span class="arr">` +
    `<button type="button" class="up" data-step="${id}" data-by="1" aria-label="${label} up" tabindex="-1"${v >= SKILL_MAX ? " disabled" : ""}>&#9650;</button>` +
    `<button type="button" class="dn" data-step="${id}" data-by="-1" aria-label="${label} down" tabindex="-1"${v <= SKILL_MIN ? " disabled" : ""}>&#9660;</button></span></span>`;
}
// an arrow moves its box by one and fires the box's own change, so the arrows and typing take the same road (the team redraws with the new BV)
function wireSteppers(root) {
  root.querySelectorAll("button[data-step]").forEach((b) => b.addEventListener("click", (e) => {
    e.stopPropagation();
    const box = root.querySelector(`#${b.dataset.step}`); if (!box) return;
    const v = Math.max(SKILL_MIN, Math.min(SKILL_MAX, (+box.value || 0) + +b.dataset.by));
    if (v === +box.value) return;
    box.value = v; box.dispatchEvent(new Event("change", { bubbles: true }));
  }));
}

function teamPanel(t, ti) {
  const el = document.createElement("div");
  el.className = "win team";
  const bots = lab.info.bots.map((b) => `<option value="${b}"${b === t.bot ? " selected" : ""}>${botLabel(b)}</option>`).join("");
  const tons = Math.round(t.units.reduce((s, u) => s + (u.tons || 0), 0) * 10) / 10;
  const bv = t.units.reduce((s, u, ui) => s + Math.floor((unitBv(u) || 0) * (1 + c3Increase(t, ui)) + 0.5), 0);
  el.innerHTML = `
    <div class="wtitle" id="wt-${ti}" style="border-left-color:${t.colour}"><span class="tl"><span class="name">Team ${ti + 1}</span><span id="rf-${ti}">${readyFlag(ti)}</span></span><span class="tsum">${t.units.length} unit${t.units.length === 1 ? "" : "s"} &middot; ${tons} t &middot; BV ${bv}</span><button type="button" class="closebox tx" id="trm-${ti}" aria-label="Remove team ${ti + 1}" title="Take this team out of the game"${lab.teams.length <= 2 || lab.locked ? " disabled" : ""}>&times;</button></div>
    <div class="wbody">
    <div class="team-head">
      <div class="th-fields">
        <label class="fld f-col" for="tcol-${ti}"><span>Colour</span><input type="color" id="tcol-${ti}" value="${t.colour}"></label>
        <label class="fld f-name" for="tname-${ti}"><span>Name</span><input type="text" id="tname-${ti}" value="${esc(t.name)}" maxlength="24"></label>
        <label class="fld f-bot" for="tbot-${ti}"><span>Commander</span><select id="tbot-${ti}">${bots}</select></label>
        <button class="btn small f-cfg" id="tcfg-${ti}" title="This team's settings (name, colour, commander and every setting the commander has)">Configure team${t.settings && Object.keys(t.settings).length ? " *" : ""}</button>
      </div>
      <div class="team-zone" id="zmini-${ti}"></div>
    </div>
    <div class="list sunken" id="list-${ti}" data-dense="${t.units.length >= 9 ? 2 : t.units.length >= 5 ? 1 : 0}"><table>
      <thead><tr><th data-ck="ico"></th><th data-ck="name">Unit</th><th data-ck="model">Model</th><th data-ck="tons" class="num tons">Tons</th><th data-ck="bv" class="num">BV</th><th data-ck="g" class="skill" title="Gunnery skill">G</th><th data-ck="p" class="skill" title="Piloting skill">P</th><th data-ck="x"></th></tr></thead>
      <tbody>${t.units.length ? t.units.map((u, ui) => `<tr data-ui="${ui}" title="Press and hold for this unit's details and editing">
        <td class="ico">${UT.icon(u)}</td>
        <td class="name">${esc(unitParts(u).unit)}</td><td class="model">${esc(unitParts(u).model)}</td><td class="num tons">${UT.weight(u)}</td><td class="num" id="bv-${ti}-${ui}">${unitBv(u) == null ? "" : Math.floor(unitBv(u) * (1 + c3Increase(t, ui)) + 0.5)}</td>
        <td class="skill">${skillStepper(`g-${ti}-${ui}`, u.gunnery, "Gunnery")}</td>
        <td class="skill"${UT.skill2(u) === "Piloting" ? "" : ` title="${esc(UT.skill2(u) || "No second skill")}"`}>${UT.skill2(u) ? skillStepper(`p-${ti}-${ui}`, u.piloting, UT.skill2(u)) : `<input type="hidden" id="p-${ti}-${ui}">`}</td>
        <td class="acts"><button class="btn small" data-config="${ui}" title="Configure this unit: pilot, ammunition, and its stats and equipment">&#9881;${(u.ammo && Object.keys(u.ammo).length) || (u.start && Object.keys(u.start).length) || u.aboard != null ? "*" : ""}</button><button class="btn small" data-remove="${ui}" title="Remove">&times;</button></td></tr>`).join("")
        : `<tr class="empty"><td colspan="8">No units yet. Press Add unit.</td></tr>`}</tbody>
    </table></div>
    <div class="team-buttons"><button class="btn" id="tadd-${ti}">+ Add unit</button></div>
    </div>`;
  const redraw = () => { save(); drawTeams(); };
  el.querySelector(`#tname-${ti}`).addEventListener("change", (e) => {
    const name = e.target.value.trim();
    if (name && !lab.teams.some((o, oi) => oi !== ti && o.name === name)) t.name = name;
    redraw();
  });
  el.querySelector(`#tcol-${ti}`).addEventListener("input", (e) => { t.colour = e.target.value; el.querySelector(".wtitle").style.borderLeftColor = t.colour; save(); });
  el.querySelector(`#tbot-${ti}`).addEventListener("change", (e) => {
    t.bot = e.target.value;
    if (t.settings) {      // settings of the old bot that the new one does not read are dropped
      const keep = new Set((lab.registry || []).filter((o) => isBotOption(o) && (BOT_FOLDERS[t.bot] || []).includes(o.folder)).map((o) => o.key));
      for (const k of Object.keys(t.settings)) if (!keep.has(k) && k !== "PROTOS_PER_ACTIVATION") delete t.settings[k];
    }
    redraw();
  });
  el.querySelectorAll("[data-config]").forEach((b) => b.addEventListener("click", () => openUnitConfig(ti, +b.dataset.config)));
  el.querySelector(`#tcfg-${ti}`).addEventListener("click", () => openTeamConfig(ti));
  el.querySelector(`#tadd-${ti}`).addEventListener("click", () => openPicker(ti));
  el.querySelector(`#trm-${ti}`).addEventListener("click", () => {
    if (lab.teams.length <= 2 || lab.locked) return;
    lab.teams.splice(ti, 1);
    lab.cur = Math.min(lab.cur, lab.teams.length - 1); lab.addTo = lab.cur;
    $("team-count").value = lab.teams.length;
    save(); drawTeams(); drawZones();
  });
  el.querySelectorAll("tbody tr[data-ui]").forEach((r) => onLongPress(r, () => openUnitConfig(ti, +r.dataset.ui), "Press and hold a unit for its details and editing."));
  el.querySelectorAll("[data-remove]").forEach((b) => b.addEventListener("click", () => {
    const gone = +b.dataset.remove;
    t.units.splice(gone, 1);
    // C3 links point at units by their place in the team: a link to the removed unit goes, later places move up one
    t.units.forEach((x) => { if (x.c3 && x.c3.parent_ui != null) { if (x.c3.parent_ui === gone) delete x.c3; else if (x.c3.parent_ui > gone) x.c3.parent_ui--; } });
    if (t.c3nets) { c3eUnitRemoved(t, gone); c3eSync(t); }   // the network editor's layout follows (lab_options.js)
    UT.removed(t, gone);
    redraw();
  }));
  t.units.forEach((u, ui) => {
    // a skill change re-draws the team, so the unit's BV and the team's total follow it
    el.querySelector(`#g-${ti}-${ui}`).addEventListener("change", (e) => { u.gunnery = Math.max(0, Math.min(8, +e.target.value)); redraw(); });
    el.querySelector(`#p-${ti}-${ui}`).addEventListener("change", (e) => { u.piloting = Math.max(0, Math.min(8, +e.target.value)); redraw(); });
  });
  wireSteppers(el);
  el.querySelector(`#zmini-${ti}`).replaceWith(zoneGrid(ti, true));
  colResize(el.querySelector(".list table"), "team");
  const files = (list) => addFiles(t, list);
  // drops: units dragged from the Unit Browser, or unit files from the computer
  el.addEventListener("dragover", (e) => { e.preventDefault(); el.classList.add("drop"); });
  el.addEventListener("dragleave", () => el.classList.remove("drop"));
  el.addEventListener("drop", (e) => {
    e.preventDefault(); el.classList.remove("drop");
    const ids = e.dataTransfer.getData("text/x-lab-units");
    if (ids) addUnits(t, JSON.parse(ids)); else files(e.dataTransfer.files);
  });
  return el;
}

function addUnits(t, ids) {
  if (window.LOG) window.LOG("ADD", `${ids.length} unit(s) into ${t && t.name}`);
  const added = ids.map((id) => unitEntry(id)).filter((u) => u && lab.byId.get(u.id).ok);
  t.units.push(...added);
  setStatus(`${added.length} unit${added.length === 1 ? "" : "s"} added to ${t.name}`);
  save(); drawTeams();
}

// a .mtf file (dropped on a team panel, or picked with the browser's From file...). The desktop Lab copies it into the project's unit
// folder and adds it; the website (and a phone) cannot write files, so there it is kept as a custom unit that travels in the team
// (custom_units.js; the owner, 2026-12-01: "Phones need custom mechs").
async function addFiles(t, list) {
  for (const f of list) {
    if (!/\.mtf$/i.test(f.name) && !(lab.vehicles && /\.blk$/i.test(f.name))) { setStatus(`${f.name}: only ${lab.vehicles ? ".mtf and .blk" : ".mtf"} unit files can be added`); continue; }
    const text = await f.text();
    const r = await api("add_unit", { file: f.name, text });
    if (r.error) {
      const c = await customFromText(text, `file ${f.name}`);
      if (c.error) { setStatus(`${f.name}: ${c.error}`); continue; }
      t.units.push(c.entry);
      setStatus(`${c.entry.name} added as a custom unit${c.warnings.length ? ` (${c.warnings.length} note${c.warnings.length === 1 ? "" : "s"} from the engine: see Custom units)` : ""}`);
      continue;
    }
    if (!lab.byId.has(r.unit.id)) { lab.units.push(r.unit); lab.byId.set(r.unit.id, r.unit); }
    t.units.push(unitEntry(r.unit.id));
    setStatus(r.copied ? `${r.unit.name} copied into the project's unit folder and added` : `${r.unit.name} added (already in the project)`);
  }
  save(); drawTeams();
}

// ---------------------------------------------------------------- sizes (the owner, 2026-11-15)
// Column widths: drag the right edge of a header. The widths are kept per table kind ("ub" = the Unit Browser, "team") in the
// layout; a table with saved widths gets a fixed layout, wider than its box if need be (the box scrolls sideways).
function colResize(table, kind) {
  const ths = [...table.tHead.rows[0].cells];
  const saved = (lab.layout.cols && lab.layout.cols[kind]) || {};
  const total = () => ths.reduce((n, th) => n + (parseFloat(th.style.width) || 0), 0);
  const fix = (widths) => { table.style.tableLayout = "fixed"; ths.forEach((th, i) => { th.style.width = `${widths[i]}px`; }); table.style.width = `${total()}px`; };
  // a skill column (the team list's G and P) is never resized: it is exactly the box and its arrows wide (lab.css --step-w)
  const stepW = () => parseFloat(getComputedStyle(table).getPropertyValue("--step-w")) || 40;
  const isSkill = (th) => th.classList.contains("skill");
  if (ths.some((th) => saved[th.dataset.ck])) fix(ths.map((th) => (isSkill(th) ? stepW() : saved[th.dataset.ck] || (th.dataset.ck === "name" ? 170 : th.dataset.ck === "model" ? 110 : th.dataset.ck === "ico" ? 40 : 60))));
  ths.forEach((th, i) => {
    if (th.dataset.ck === "ico" || th.dataset.ck === "eye" || isSkill(th)) return;
    const h = document.createElement("span"); h.className = "rz"; h.title = "Drag to resize the column; double-click to reset all widths";
    h.addEventListener("click", (e) => e.stopPropagation());
    h.addEventListener("dblclick", (e) => { e.stopPropagation(); if (lab.layout.cols) delete lab.layout.cols[kind]; saveLayout(); table.style.tableLayout = ""; table.style.width = ""; ths.forEach((t) => { t.style.width = ""; }); });
    h.addEventListener("pointerdown", (e) => {
      e.preventDefault(); e.stopPropagation();
      if (table.style.tableLayout !== "fixed") fix(ths.map((t) => (isSkill(t) ? stepW() : t.getBoundingClientRect().width)));
      const x0 = e.clientX, w0 = parseFloat(th.style.width);
      const move = (m) => { th.style.width = `${Math.max(22, w0 + m.clientX - x0)}px`; table.style.width = `${total()}px`; };
      const up = () => {
        window.removeEventListener("pointermove", move);
        lab.layout.cols = lab.layout.cols || {}; lab.layout.cols[kind] = Object.fromEntries(ths.map((t) => [t.dataset.ck, parseFloat(t.style.width)])); saveLayout();
      };
      window.addEventListener("pointermove", move); window.addEventListener("pointerup", up, { once: true });
    });
    th.appendChild(h);
  });
}

// The start line on a team panel always tries to be one line: the text shrinks until it fits (never below 7 px; then it wraps).
function fitZoneLines() {
  document.querySelectorAll(".zone-mini").forEach((w) => {
    w.style.flexWrap = "nowrap";
    let fs = 12; w.style.fontSize = `${fs}px`;
    while (w.scrollWidth > w.clientWidth + 1 && fs > 7) { fs -= 0.5; w.style.fontSize = `${fs}px`; }
    if (w.scrollWidth > w.clientWidth + 1) w.style.flexWrap = "wrap";
  });
}
window.addEventListener("resize", () => fitZoneLines());
if (window.ResizeObserver) { const zw = new ResizeObserver(() => fitZoneLines()); window.addEventListener("load", () => document.querySelectorAll("#teams-left, #teams-right").forEach((c) => zw.observe(c))); }

// the Unit Browser's "Add to" row (MegaMek style): choose the team once, then add the selection, a double-clicked unit, or a file
function drawAddTo() {
  const sel = $("ub-addto");
  if (!lab.teams[lab.addTo]) lab.addTo = 0;
  const html = lab.teams.map((t, i) => `<option value="${i}">${i + 1}: ${esc(t.name)}</option>`).join("");
  if (sel.dataset.html !== html) { sel.dataset.html = html; sel.innerHTML = html; }      // not rebuilt when unchanged: a rebuild closes an open drop-down
  sel.value = lab.addTo;
  const n = window.CU && window.CU.active() ? window.CU.count() : lab.picked.size;      // the linked account's rows, when that Source is chosen
  const b = $("ub-add"); b.disabled = !n; b.textContent = `Add selected (${n})`;
}

function setTeamCount(n) {
  n = Math.max(2, Math.min(999, n || 2));
  while (lab.teams.length < n) {
    const i = lab.teams.length;
    lab.teams.push({ name: freshTeamName(i), colour: defaultColour(i), bot: "gladiator", units: [] });
  }
  lab.teams.length = n;
  if (lab.cur >= n) lab.cur = n - 1;
  $("team-count").value = n;
  save(); drawTeams(); drawZones();
}

async function estimate() {
  $("estimate").textContent = "Playing a few test battles...";
  const r = await api("estimate", { setup: setup() });
  $("estimate").textContent = r.error ? r.error : `About ${fmtSecs(r.seconds)} (${r.per_battle.toFixed(2)} s a battle, ${r.threads} at a time)`;
}

// ---------------------------------------------------------------- the UNIT BROWSER window
const browse = { sort: "name", dir: 1, shown: [] };

// ---- advanced search (CL13): Mekbay-style filters. `adv` holds them; drawBrowser applies them.
const ADV_KEY = "battlerom.adv.v1", PRESET_KEY = "battlerom.advpresets.v1";
const ADV_EMPTY = () => ({ ranges: {}, tech: "", source: "", book: "", armor_type: "", structure: "", sets: { config: [], role: [], rules: [] }, playable: true, weapons: [], faction: "", fyear: "" });
let adv = ADV_EMPTY();
let availability = null;          // availability.json (who fielded what, when): loaded the first time a faction is chosen
const RANGES = [["Tons", "tons"], ["Battle Value", "bv"], ["Walk MP", "walk"], ["Jump MP", "jump"], ["Armor points", "armor"], ["Heat sinks", "sinks"], ["Year introduced", "era"]];
const store = (k, v) => { try { localStorage.setItem(k, JSON.stringify(v)); } catch (e) { /* storage off */ } };
const fetchStore = (k, d) => { try { return JSON.parse(localStorage.getItem(k) || "null") ?? d; } catch (e) { return d; } };
// an equipment id as the file writes it ("ISERLargeLaser") in words ("ER Large Laser"; Clan ones say so)
function weaponLabel(id) {
  let s = id, clan = false;
  if (/^CL/.test(s)) { clan = true; s = s.slice(2); } else if (/^IS/.test(s)) s = s.slice(2);
  s = s.replace(/([a-z])([A-Z])/g, "$1 $2").replace(/([A-Z]+)([A-Z][a-z])/g, "$1 $2").replace(/([A-Za-z])(\d)/g, "$1 $2");
  s = s.replace(/^Arrow IV System$/, "Arrow IV");   // the unit files spell it "ISArrowIVSystem" in some and "Arrow IV" in others: one name (the owner, 2026-12-07)
  s = s.replace(/\bC 3/g, "C3").replace(/(\d)([A-Z][a-z])/g, "$1 $2");      // "C3", "C3i" and "C3 Master" have no space (the owner, 2026-12-09)
  return clan ? `${s} (Clan)` : s;
}
// a name as it is compared: capitals, spaces and hyphens do not matter, so "C 3", "c3" and "C3" all find the C3 items
// spellings of one weapon are one key ("Light Auto Cannon/5" = "LAC/5", "Machine Gun Array" = "MGA", "i Narc" = "Improved Narc"; soon plan Batch 1 item 4), so the
// unit filter and the weapon list find one entry for each
const NAME_ALIAS = [[/autocannon/g, "ac"], [/machinegun/g, "mg"], [/antimissilesystem/g, "ams"], [/^inarc/, "improvednarc"], [/^mek/, "mech"], [/^lightmgarray$/, "lmga"], [/^heavymgarray$/, "hmga"], [/^mgarray$/, "mga"], [/silverbulletgaussrifle/, "sbgr"], [/^lightac/, "lac"], [/^hypervelocityac/, "hvac"]];
const nameKey = (s) => NAME_ALIAS.reduce((k, [re, to]) => k.replace(re, to), String(s ?? "").toLowerCase().replace(/[\s\-_]+/g, ""));
// does the advanced search ask for anything a linked unit's file must be read for
const advNeedsFacts = () => Object.keys(adv.ranges).some((k) => k !== "tons" && k !== "bv") || ["tech", "book", "armor_type", "structure"].some((k) => adv[k]) ||
  Object.values(adv.sets).some((l) => l.length) || adv.weapons.some((w) => w.name.trim());
// armor and structure types are spelled a few ways in the unit files ("Hardened(Clan)" and "Hardened (Clan)", "Endo-Steel" and "Endo Steel"):
// one entry in the list for each, found by the text without spaces, hyphens and capitals, shown in its commonest spelling
const typeKey = (s) => String(s ?? "").toLowerCase().replace(/[\s\-_]+/g, "");
function uniqueTypes(key) {
  const groups = new Map();
  for (const u of lab.units) { const v = u[key]; if (!v) continue; const g = groups.get(typeKey(v)) || new Map(); g.set(v, (g.get(v) || 0) + 1); groups.set(typeKey(v), g); }
  return [...groups.values()].map((g) => [...g.entries()].sort((a, b) => b[1] - a[1])[0][0]).sort((a, b) => a.localeCompare(b));
}
const unique = (key) => [...new Set(lab.units.map((u) => u[key]).filter((x) => x !== null && x !== undefined && x !== ""))].sort((a, b) => (typeof a === "number" ? a - b : String(a).localeCompare(String(b))));
const selectHtml = (id, values, label, current) => `<label for="${id}">${label} <select id="${id}"><option value="">Any</option>${values.map((v) => `<option value="${esc(v)}"${String(v) === String(current) ? " selected" : ""}>${esc(v === "project" ? "Project folder" : v)}</option>`).join("")}</select></label>`;
const checksHtml = (name, values, picked) => `<div class="checks">${values.map((v) => `<label class="row"><input type="checkbox" data-set="${name}" value="${esc(v)}" ${picked.includes(String(v)) ? "checked" : ""}> ${esc(v)}</label>`).join("")}</div>`;

// the suggestion list: every item the Library and the linked accounts' units carry, each ONCE (items that differ only in capitals, spaces
// or hyphens are one entry; the list's own spelling wins). It is shown in the page's OWN drop-down (`showWeaponDrop`), not the browser's
// <datalist>: a datalist hands the field to the browser's and keyboard's suggestion and autofill systems (the owner, 2026-12-09: "I am
// uncomfortable even being near saved personal information")
function wlistLabels() {
  const seen = new Map();
  for (const id of [...(lab.weaponNames || []), ...(window.CU && CU.weaponNames ? CU.weaponNames() : [])]) { const l = weaponLabel(id); if (!seen.has(nameKey(l))) seen.set(nameKey(l), l); }
  return [...seen.values()].sort((a, b) => a.localeCompare(b));
}

// The page's OWN drop-down under a text field (the owner, 2026-12-09: "a filtering drop down menu like MekBay does"; "I am uncomfortable even being near saved
// personal information"): `items()` gives [[value, note]]; those containing what is typed (spaces, hyphens and capitals ignored) are listed under the
// field, tapped to choose. Not a <datalist>: that hands the field to the browser's and the keyboard's suggestion and autofill systems.
function attachDrop(input, items) {
  const drop = document.createElement("div");
  drop.className = "wdrop"; drop.hidden = true;
  input.insertAdjacentElement("afterend", drop);
  input.setAttribute("role", "combobox"); input.setAttribute("aria-expanded", "false"); input.setAttribute("autocomplete", "off");
  const hide = () => { drop.hidden = true; input.setAttribute("aria-expanded", "false"); };
  const show = () => {
    const k = nameKey(input.value), hits = items().filter(([v]) => !k || nameKey(v).includes(k)).slice(0, 80);
    drop.innerHTML = hits.map(([v, note]) => `<div class="wopt" data-v="${esc(v)}">${esc(v)}${note ? ` <span class="wnote">${esc(note)}</span>` : ""}</div>`).join("") || `<div class="wnone">Nothing of that name</div>`;
    drop.hidden = false; input.setAttribute("aria-expanded", "true");
  };
  input.addEventListener("focus", show); input.addEventListener("input", show); input.addEventListener("blur", () => setTimeout(hide, 150));
  input.addEventListener("keydown", (e) => { if (e.key === "Escape") hide(); });
  // pointerdown, with the default prevented, so the field keeps its focus and the tap is not lost to the blur
  drop.addEventListener("pointerdown", (e) => { const o = e.target.closest(".wopt"); if (!o) return; e.preventDefault(); input.value = o.dataset.v; input.dispatchEvent(new Event("input", { bubbles: true })); hide(); });
}

function buildAdvanced() {
  const grid = RANGES.map(([label, k]) => `<label>${label} <span class="pair"><input type="number" data-range="${k}" data-end="0" placeholder="min" value="${adv.ranges[k]?.[0] ?? ""}"><input type="number" data-range="${k}" data-end="1" placeholder="max" value="${adv.ranges[k]?.[1] ?? ""}"></span></label>`).join("");
  const wnames = [...new Set(lab.units.flatMap((u) => (u.weapons || []).map((w) => w[0])))].sort((a, b) => weaponLabel(a).localeCompare(weaponLabel(b)));
  lab.weaponNames = wnames;
  const factions = lab.availFactions || [];
  $("adv-body").innerHTML = `
    <fieldset><legend>Numbers</legend><div class="adv-grid">${grid}</div></fieldset>
    <fieldset><legend>Kind</legend><div class="adv-grid">
      ${selectHtml("adv-tech", ["Inner Sphere", "Clan", "Mixed"], "Tech base", adv.tech)}
      ${selectHtml("adv-armor", uniqueTypes("armor_type"), "Armor type", adv.armor_type)}
      ${selectHtml("adv-structure", uniqueTypes("structure"), "Structure", adv.structure)}
      ${selectHtml("adv-source", unique("source"), "Unit set", adv.source)}
      <label for="adv-book">Source book contains <input type="text" id="adv-book" value="${esc(adv.book)}" placeholder="e.g. TRO 3050"></label></div>
      <p class="note" style="margin:6px 0 2px">Configuration</p>${checksHtml("config", unique("config"), adv.sets.config)}
      <p class="note" style="margin:6px 0 2px">Role</p>${checksHtml("role", unique("role"), adv.sets.role)}
      <p class="note" style="margin:6px 0 2px">Rules level</p>${checksHtml("rules", unique("rules"), adv.sets.rules)}
    </fieldset>
    <fieldset><legend>Weapons and equipment (all must be carried)</legend><div id="adv-weapons"></div>
      <button class="btn small" id="adv-add-weapon">Add a weapon</button>
      </fieldset>
    <fieldset><legend>Who fielded it (MegaMek's availability data)</legend><div class="adv-grid">
      <label for="adv-faction">Faction <select id="adv-faction"><option value="">Any</option>${factions.map((f) => `<option value="${esc(f.key)}"${f.key === adv.faction ? " selected" : ""}>${esc(f.name)}</option>`).join("")}</select></label>
      <label for="adv-fyear">In the year <input type="number" id="adv-fyear" min="2398" max="3200" value="${esc(adv.fyear)}" placeholder="any year"></label></div>
      <p class="note" id="adv-avail-note">Pick a faction to see only the 'Mechs it could field. A year uses the nearest earlier era table; no year means any era. Only 'Mechs MegaMek has availability for can match.</p></fieldset>
    <label class="row" for="adv-playable"><input type="checkbox" id="adv-playable" ${adv.playable ? "checked" : ""}> Playable only (the engine can load them)</label>`;
  drawAdvWeapons();
  const body = $("adv-body");
  const changed = () => { store(ADV_KEY, adv); advCount(); drawBrowser(); };
  body.querySelectorAll("[data-range]").forEach((i) => i.addEventListener("input", () => {
    const k = i.dataset.range, r = adv.ranges[k] || [null, null];
    r[+i.dataset.end] = i.value === "" ? null : +i.value;
    if (r[0] === null && r[1] === null) delete adv.ranges[k]; else adv.ranges[k] = r;
    changed();
  }));
  for (const [id, key] of [["adv-tech", "tech"], ["adv-armor", "armor_type"], ["adv-structure", "structure"], ["adv-source", "source"]]) $(id).addEventListener("change", (e) => { adv[key] = e.target.value; changed(); });
  $("adv-book").addEventListener("input", (e) => { adv.book = e.target.value; changed(); });
  body.querySelectorAll("[data-set]").forEach((i) => i.addEventListener("change", () => {
    const list = adv.sets[i.dataset.set];
    if (i.checked) list.push(i.value); else list.splice(list.indexOf(i.value), 1);
    changed();
  }));
  $("adv-playable").addEventListener("change", (e) => { adv.playable = e.target.checked; changed(); });
  $("adv-faction").addEventListener("change", async (e) => { adv.faction = e.target.value; if (adv.faction) await loadAvailability(); changed(); });
  $("adv-fyear").addEventListener("input", (e) => { adv.fyear = e.target.value; changed(); });
  $("adv-add-weapon").addEventListener("click", () => { adv.weapons.push({ name: "", min: 1 }); drawAdvWeapons(); });
  advCount();
}

function drawAdvWeapons() {
  const box = $("adv-weapons");
  box.innerHTML = adv.weapons.map((w, i) => `<div class="wrow"><input type="text" autocomplete="off" autocapitalize="off" spellcheck="false" data-w="${i}" value="${esc(w.name)}" placeholder="weapon name, e.g. ER Large Laser" aria-label="Weapon"><span class="note">at least</span><input type="number" min="1" data-wn="${i}" value="${w.min}" aria-label="Count"><button class="btn small" data-wd="${i}" title="Remove">&times;</button></div>`).join("");
  // "input" for typing, "change" too: some phones fire only that one when a name is picked from the list
  box.querySelectorAll("[data-w]").forEach((i) => ["input", "change"].forEach((ev) => i.addEventListener(ev, () => { adv.weapons[+i.dataset.w].name = i.value; store(ADV_KEY, adv); advCount(); drawBrowser(); })));
  box.querySelectorAll("[data-w]").forEach((i) => attachDrop(i, () => wlistLabels().map((l) => [l, ""])));
  box.querySelectorAll("[data-wn]").forEach((i) => i.addEventListener("input", () => { adv.weapons[+i.dataset.wn].min = Math.max(1, +i.value || 1); store(ADV_KEY, adv); drawBrowser(); }));
  box.querySelectorAll("[data-wd]").forEach((b) => b.addEventListener("click", () => { adv.weapons.splice(+b.dataset.wd, 1); drawAdvWeapons(); store(ADV_KEY, adv); advCount(); drawBrowser(); }));
}

async function loadAvailability() {
  if (availability) return;
  $("adv-avail-note").textContent = "Loading availability tables...";
  try {
    const r = await fetch("availability.json");
    availability = r.ok ? await r.json() : { eras: [], factions: [], units: {} };
  } catch (e) { availability = { eras: [], factions: [], units: {} }; }
  $("adv-avail-note").textContent = availability.eras.length ? "A year uses the nearest earlier era table; no year means any era. Only 'Mechs MegaMek has availability for can match." : "No availability data in this copy.";
}

// a searched weapon name as it is compared (a saved "Arrow IV System" still finds the Arrow IV)
const wantOf = (n) => nameKey(n).replace(/^arrowivsystem$/, "arrowiv");
// does a unit pass the advanced filters
function passes(u) {
  if (adv.playable && !u.ok) return false;
  for (const [k, [lo, hi]] of Object.entries(adv.ranges)) {
    const v = u[k]; if (v === null || v === undefined) return false;
    if (lo !== null && v < lo) return false; if (hi !== null && v > hi) return false;
  }
  if (adv.tech && !foldText(u.tech).includes(foldText(adv.tech))) return false;
  if (adv.source && u.source !== adv.source) return false;
  if (adv.armor_type && typeKey(u.armor_type) !== typeKey(adv.armor_type)) return false;
  if (adv.structure && typeKey(u.structure) !== typeKey(adv.structure)) return false;
  if (adv.book && !foldText(u.book).includes(foldText(adv.book))) return false;
  for (const k of ["config", "role", "rules"]) if (adv.sets[k].length && !adv.sets[k].includes(String(u[k]))) return false;
  for (const w of adv.weapons) {
    if (!w.name.trim()) continue;
    const want = wantOf(w.name);
    const have = (u.weapons || []).filter((x) => nameKey(weaponLabel(x[0])).includes(want)).reduce((s, x) => s + x[1], 0);
    if (have < w.min) return false;
  }
  if (adv.faction && availability) {
    const row = availability.units[u.name]; if (!row) return false;
    const fi = availability.factions.findIndex((f) => f.key === adv.faction);
    const bit = (m) => Math.floor(m / 2 ** fi) % 2 === 1;      // masks have up to 47 bits: no bit operators
    if (adv.fyear === "") return row.some(bit);
    const ei = availability.eras.filter((y) => y <= +adv.fyear).length - 1;
    return ei >= 0 && bit(row[ei]);
  }
  return true;
}

function advCount() {
  const n = Object.keys(adv.ranges).length + ["tech", "source", "book", "armor_type", "structure", "faction"].filter((k) => adv[k]).length +
    Object.values(adv.sets).filter((l) => l.length).length + adv.weapons.filter((w) => w.name.trim()).length + (adv.playable ? 0 : 1);
  $("ub-adv-btn").textContent = n ? `Advanced search (${n})…` : "Advanced search…";
}

function advPresets() {
  const presets = fetchStore(PRESET_KEY, {});
  $("adv-preset").innerHTML = `<option value="">(none)</option>` + Object.keys(presets).map((n) => `<option value="${esc(n)}">${esc(n)}</option>`).join("");
  return presets;
}

async function initBrowser() {
  adv = { ...ADV_EMPTY(), ...fetchStore(ADV_KEY, {}) };
  adv.sets = { config: [], role: [], rules: [], ...(adv.sets || {}) };
  // the faction list is small: it comes with the availability file, loaded now so the choice list is there; a saved faction filter needs the tables
  try { const r = await fetch("availability.json"); if (r.ok) { availability = await r.json(); lab.availFactions = availability.factions; } } catch (e) { /* demo or no file */ }
  if (adv.faction && !availability) adv.faction = "";
  buildAdvanced();
  advPresets();
  drawBrowser();
}

// The table's columns (the owner, 2026-11-15): Unit, Tons and BV are always there; every other column appears only while the
// search uses it (a range, a pick list or a weapon), so a plain browse stays narrow. `on` says when; `show` is the cell.
const COLS = [
  { key: "move", head: "Move", title: "Walk / run / jump MP", num: true, on: () => "walk" in adv.ranges || "jump" in adv.ranges, show: (u) => UT.move(u), sort: "walk" },
  { key: "armor", head: "Armor", num: true, on: () => "armor" in adv.ranges, show: (u) => u.armor ?? "" },
  { key: "sinks", head: "Sinks", title: "Heat sinks", num: true, on: () => "sinks" in adv.ranges, show: (u) => u.sinks ?? "" },
  { key: "era", head: "Year", num: true, on: () => "era" in adv.ranges || adv.fyear !== "", show: (u) => u.era ?? "" },
  { key: "role", head: "Role", on: () => adv.sets.role.length > 0, show: (u) => u.role || "" },
  { key: "config", head: "Type", on: () => adv.sets.config.length > 0, show: (u) => u.config || "" },
  { key: "rules", head: "Rules", title: "Rules level", num: true, on: () => adv.sets.rules.length > 0, show: (u) => u.rules ?? "" },
  { key: "tech", head: "Tech", on: () => !!adv.tech, show: (u) => u.tech || "" },
  { key: "armor_type", head: "Armor type", on: () => !!adv.armor_type, show: (u) => u.armor_type || "" },
  { key: "structure", head: "Structure", on: () => !!adv.structure, show: (u) => u.structure || "" },
  { key: "book", head: "Book", on: () => !!adv.book, show: (u) => u.book || "" },
  { key: "weapons", head: "Weapons", title: "How many of each searched weapon the unit carries", on: () => adv.weapons.some((w) => w.name.trim()), sortable: false,
    show: (u) => adv.weapons.filter((w) => w.name.trim()).map((w) => (u.weapons || []).filter((x) => nameKey(weaponLabel(x[0])).includes(wantOf(w.name))).reduce((n, x) => n + x[1], 0)).join(" / ") },
];
const EYE = '<svg class="eye" viewBox="0 0 20 12" width="16" height="10" aria-label="Preview"><path d="M1 6 C4 1.5 16 1.5 19 6 C16 10.5 4 10.5 1 6 Z" fill="none" stroke="currentColor" stroke-width="1.4"/><circle cx="10" cy="6" r="2.4" fill="currentColor"/></svg>';
const STRING_SORTS = new Set(["name", "model", "role", "config", "tech", "armor_type", "structure", "book"]);

function drawBrowser() {
  UT.drawBar();
  const words = nameWords($("ub-name").value);
  const cls = $("ub-class").value;
  // the name search reads the chassis AND the model (the owner, 2026-12-09: "if I search as7 I get an atlas back")
  const list = lab.units.filter((u) => UT.shown(u) && nameHit(u, words) !== null && (!cls || classOf(u.tons) === cls) && passes(u));
  const cols = COLS.filter((c) => c.on());
  // a sort on a column that has gone away falls back to the name
  if (browse.sort !== "name" && browse.sort !== "model" && browse.sort !== "tons" && browse.sort !== "bv" && !cols.some((c) => (c.sort || c.key) === browse.sort)) { browse.sort = "name"; browse.dir = 1; }
  const k = browse.sort, d = browse.dir;
  list.sort((a, b) => (STRING_SORTS.has(k) ? String(a[k] ?? "").localeCompare(String(b[k] ?? "")) || a.name.localeCompare(b.name) : ((a[k] ?? -1) - (b[k] ?? -1)) || a.name.localeCompare(b.name)) * d);
  browse.shown = list.slice(0, 400);
  $("ub-count").textContent = `${list.length} unit${list.length === 1 ? "" : "s"}${list.length > 400 ? " (first 400 shown: narrow the search)" : ""}`;
  const th = (key, head, cls, title) => `<th data-ck="${esc(key || head)}" ${key ? `data-sort="${key}" ` : ""}class="${cls || ""}"${title ? ` title="${esc(title)}"` : ""}>${head}</th>`;
  $("ub-list").tHead.innerHTML = `<tr><th data-ck="ico"></th><th data-ck="eye" class="eyeh" title="Click an eye to open that unit's sheet; open several to compare them side by side">${EYE}</th>${th("name", "Unit")}${th("model", "Model")}${th("tons", ["infantry", "armor"].includes(UT.pick.family) && lab.vehicles ? "Men" : "Tons", "num")}${th("bv", "BV", "num")}${cols.map((c) => th(c.sortable === false ? "" : (c.sort || c.key), c.head, c.num ? "num" : "", c.title)).join("")}</tr>`;
  document.querySelectorAll("#ub-list th[data-sort]").forEach((h) => h.addEventListener("click", () => {
    browse.dir = browse.sort === h.dataset.sort ? -browse.dir : 1; browse.sort = h.dataset.sort; drawBrowser();
  }));
  const body = $("ub-list").tBodies[0];
  // the same rows again (a redraw for another reason): keep the list where the player scrolled it
  const sig = browse.shown.map((u) => u.id).join("|"), lib = $("ub-lib"), keep = sig === browse.sig ? lib.scrollTop : 0; browse.sig = sig;
  body.innerHTML = browse.shown.map((u, i) => `<tr data-i="${i}" draggable="${u.ok && !COARSE}" class="${lab.picked.has(u.id) ? "on" : ""}${u.ok ? "" : " bad"}" title="${esc(u.ok ? "Drag onto a team" : u.why)}">
      <td class="ico">${UT.icon(u)}</td><td class="eye"><span class="eyebtn" data-eye title="Open this unit's sheet">${EYE}</span></td><td title="${esc(u.name)}${u.also ? `\nAlso stands for: ${esc(u.also)}` : ""}"><span class="nm">${esc(u.chassis ?? u.name)}${u.clanname ? ` <small>(${esc(u.clanname)})</small>` : ""}</span></td><td><span class="nm">${esc(u.model ?? "")}${wasNote(u, words) ? ` <small>${esc(wasNote(u, words))}</small>` : ""}</span></td><td class="num">${u.tons ?? u.men ?? ""}</td><td class="num">${u.bv ?? ""}</td>${cols.map((c) => `<td${c.num ? ' class="num"' : ""}>${esc(String(c.show(u)))}</td>`).join("")}</tr>`).join("");
  body.querySelectorAll("tr").forEach((tr) => {
    const u = browse.shown[+tr.dataset.i];
    tr.querySelector("[data-eye]").addEventListener("click", (e) => { e.stopPropagation(); openSheet(u.id, null, null); });
    // a double click adds the unit; on a touch screen a double TAP does (a phone sends no dblclick), and a long press opens its sheet (the owner, 2026-12-07)
    const addOnce = () => { if (!u.ok || Date.now() - (tr._added || 0) < 600) return; tr._added = Date.now(); addUnits(lab.teams[lab.addTo], [u.id]); };
    tr.addEventListener("dblclick", addOnce);
    let tapAt = 0, tapX = 0, tapY = 0;
    tr.addEventListener("pointerup", (e) => {
      if (e.pointerType === "mouse" || e.target.closest("[data-eye]")) return;
      const now = Date.now(), near = Math.hypot(e.clientX - tapX, e.clientY - tapY) < 24;
      if (now - tapAt < 400 && near) { tapAt = 0; addOnce(); } else { tapAt = now; tapX = e.clientX; tapY = e.clientY; }
    });
    onLongPress(tr, () => openSheet(u.id, null, null), "Double-tap a unit to add it; press and hold to see its sheet.");
    tr.addEventListener("click", (e) => {
      if (!u.ok) return;
      if (!(e.ctrlKey || e.metaKey || e.shiftKey)) { if (lab.picked.has(u.id) && lab.picked.size === 1) lab.picked.clear(); else { lab.picked.clear(); lab.picked.add(u.id); } }
      else if (lab.picked.has(u.id)) lab.picked.delete(u.id); else lab.picked.add(u.id);
      pickedChanged();
    });
    tr.addEventListener("dragstart", (e) => {
      const ids = lab.picked.has(u.id) ? [...lab.picked] : [u.id];
      e.dataTransfer.setData("text/x-lab-units", JSON.stringify(ids));
      e.dataTransfer.effectAllowed = "copy";
    });
  });
  lib.scrollTop = keep;
  if (!keep) lib.scrollLeft = 0;   // a new list starts at its left edge, where the eye is
  { const ic = $("ub-list").tHead.rows[0].cells[0]; if (ic) lib.style.setProperty("--ub-icow", `${Math.round(ic.getBoundingClientRect().width)}px`); }
  document.querySelectorAll("#ub-list th[data-sort]").forEach((th) => { th.classList.toggle("sorted", th.dataset.sort === k); th.dataset.dir = String(d); });   // CSS draws the up / down triangle
  colResize($("ub-list"), "ub");
  if (window.CU && CU.active()) CU.redraw();   // the account list answers to the same advanced search
}

function pickedChanged() {
  $("ub-picked").textContent = lab.picked.size ? `${lab.picked.size} selected: press "Add selected"` : "Click units to select several, then press Add selected. The eye shows a unit's sheet.";
  drawBrowser();
  drawAddTo();
}

// a popup window (Advanced search) moves by its title bar
function wireDialogMove(w, bar) {
  bar.addEventListener("pointerdown", (e) => {
    if (e.target.closest("button")) return;
    const r = w.getBoundingClientRect(), dx = e.clientX - r.left, dy = e.clientY - r.top;
    bar.setPointerCapture(e.pointerId);
    const move = (m) => { w.style.left = `${Math.max(0, m.clientX - dx)}px`; w.style.top = `${Math.max(0, m.clientY - dy)}px`; w.style.marginLeft = "0"; w.style.right = "auto"; };
    bar.addEventListener("pointermove", move);
    bar.addEventListener("pointerup", () => bar.removeEventListener("pointermove", move), { once: true });
  });
}
function wireBrowserWindow() {
  wireSheetWindow();
  wireDialogMove($("adv"), $("adv-title"));
  $("ub-adv-btn").addEventListener("click", () => { $("adv").hidden = !$("adv").hidden; });
  $("adv-close").addEventListener("click", () => { $("adv").hidden = true; });
  $("adv-close2").addEventListener("click", () => { $("adv").hidden = true; });
  wireDialogMove($("critmap"), $("critmap-title"));
  for (const id of ["critmap-close", "critmap-close2"]) $(id).addEventListener("click", () => { $("critmap").hidden = true; });
  $("ub-name").addEventListener("input", drawBrowser);
  $("ub-class").addEventListener("change", drawBrowser);
  $("adv-clear").addEventListener("click", () => { adv = ADV_EMPTY(); store(ADV_KEY, adv); buildAdvanced(); drawBrowser(); });
  $("adv-save").addEventListener("click", () => {
    const name = (prompt("Name this search:") || "").trim();
    if (!name) return;
    const presets = fetchStore(PRESET_KEY, {}); presets[name] = adv; store(PRESET_KEY, presets); advPresets(); $("adv-preset").value = name;
  });
  $("adv-preset").addEventListener("change", async (e) => {
    const p = fetchStore(PRESET_KEY, {})[e.target.value]; if (!p) return;
    adv = { ...ADV_EMPTY(), ...JSON.parse(JSON.stringify(p)) }; if (adv.faction) await loadAvailability();
    store(ADV_KEY, adv); buildAdvanced(); drawBrowser();
  });
  $("adv-del").addEventListener("click", () => { const n = $("adv-preset").value; if (!n) return; const p = fetchStore(PRESET_KEY, {}); delete p[n]; store(PRESET_KEY, p); advPresets(); });
  $("ub-addto").addEventListener("change", (e) => selectTeam(+e.target.value));
  $("ub-add").addEventListener("click", () => (window.CU && window.CU.active() ? window.CU.addSelected() : addUnits(lab.teams[lab.addTo], [...lab.picked])));
  $("ub-file").addEventListener("click", () => $("ub-fileinput").click());
  $("ub-fileinput").addEventListener("change", (e) => { addFiles(lab.teams[lab.addTo], e.target.files); e.target.value = ""; });
  $("ub-clear").addEventListener("click", () => { lab.picked.clear(); if (window.CU) window.CU.clear(); pickedChanged(); });
}
