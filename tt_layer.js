// REC LAYER, view part (INTEGRATION__TIMELINE_SYNC.md Section 4; the build prompt SONNET_PROMPT_REC_TIMELINE.md Sections 2.1-2.4).
//
// RULE 0: with REC closed the play page is exactly what it was. This file adds one NEW layer on top of play.js and touches it in a few named
// hooks only (`TT.enter` in redraw, `TT.draw` in drawMap, `TT.sync` at the end of chrome / openReport / closeReport, the REC button). Everything it
// adds has an id or class starting "tt-". It never writes into the live state `S` except through `TT.enter`, which swaps `S.units`, `S.log` and
// `S.req` for the length of ONE draw and puts them back (try / finally), so no past state is ever left in the live game.
//
// What it shows: the strip under the top bar (turn readout, two sliders: turn and sub-phase, arrows, Live), the report panel's tabs (Log, Report,
// Timelines), and on the board the battle as it stood at the chosen sub-phase, the mover's path and the attack arrows with their results, the
// camera on the event. The data is the replay record the engine keeps (history.rs: steps with the state of every unit, event slices; the
// {"q": "history"} query while a question waits, or `end.replay` once the game is over).
"use strict";
const TT = (() => {
  const st = { open: false, rec: null, steps: [], evs: [], evStep: [], turns: [], ti: 0, pi: 0, si: 0, tab: "log", seq: -1, over: false, openedReport: false, logs: [], err: "" };

  // ---------------------------------------------------------------- CSS (all tt- names)
  const css = document.createElement("style");
  css.textContent = `
#tt-strip{position:absolute;z-index:11;display:none;grid-template-columns:minmax(120px,200px) minmax(120px,1fr) auto auto;gap:6px;align-items:center;padding:4px 6px;background:var(--panel);border:1px solid var(--bd);box-shadow:0 2px 10px rgba(0,0,0,.45)}
#tt-strip.on{display:grid}
#tt-strip .tt-read{font-size:11px;line-height:1.25;min-width:0;grid-area:rd}
#tt-strip.nar{grid-template-columns:1fr auto;grid-template-areas:"rd lv" "sl ar"}
#tt-strip .tt-sl{grid-area:sl}#tt-strip .tt-ar{grid-area:ar}#tt-strip .tt-go{grid-area:lv;display:flex;gap:4px}#tt-strip .tt-go button{font-size:12px;font-weight:700;padding:0 8px}
#tt-strip:not(.nar){grid-template-areas:"rd sl ar lv"}
#tt-strip .tt-read b{display:block;font-size:12px}
#tt-strip .tt-sl{display:flex;flex-direction:column;gap:2px;min-width:0}
#tt-strip label{display:flex;align-items:center;gap:5px;font-size:10px;color:var(--muted)}#tt-strip label i{flex:none;width:30px;font-style:normal}
#tt-strip input[type=range]{width:100%;min-width:0;margin:0;height:18px;accent-color:var(--link,#4b8fd8)}
#tt-strip .tt-ar{display:flex;gap:2px}
#tt-strip button{min-height:30px;min-width:28px;padding:0 5px;font-size:14px}
#tt-strip .tt-small{font-size:12px;font-weight:700;letter-spacing:.04em}
#tt-strip button.tt-live.now{background:var(--go);border-color:var(--ok);color:#fff}
#tt-tabs{display:none;gap:4px;padding:4px 8px;background:var(--panel);border-bottom:1px solid var(--sh);flex:none}
#tt-tabs.on{display:flex}
#tt-tabs button{min-height:28px;padding:0 10px;font-size:12px}
#tt-tabs button.on{outline:2px solid var(--link,#4b8fd8)}
#tt-pane{display:none;flex:1;overflow:auto;padding:8px 10px;font-size:13px;line-height:1.45}
#tt-pane.on{display:block}
#tt-pane .tt-h{font-weight:700;margin:0 0 4px}
#tt-pane .tt-l{margin:2px 0}
#tt-pane .tt-l.hit{color:#ff9b8f}#tt-pane .tt-l.miss{color:var(--muted)}#tt-pane .tt-l.crit{color:#ffd24a;font-weight:600}
#tt-pane .tt-do{margin-top:10px;display:flex;gap:6px;flex-wrap:wrap}
#tt-top{position:sticky;top:-8px;z-index:1;margin:-8px -10px 4px;padding:8px 10px 6px;background:var(--panel);border-bottom:1px solid var(--bd)}#tt-top:empty{display:none}#tt-top .tt-do{margin-top:0}
#tt-list{position:relative}#tt-list .ev{cursor:pointer}#tt-list .ev.cur{background:var(--face);font-weight:700;outline:1px solid var(--link,#4b8fd8)}
/* REC IS NOT THE REPORT (the owner, 2026-12-23: "Didnt' think to look at it because the rec log is so much like the normal report"): while REC is open its strip and its
   panel carry REC's own red, the panel says REC where the report says Report, and the tabs stand on a red band with the REC mark in front */
body.tt-on #tt-strip,body.tt-on #rbox{border:2px solid var(--err)}
body.tt-on #tt-tabs{align-items:center;background:color-mix(in srgb,var(--err) 30%,var(--panel))}body.tt-on #tt-pane{background:color-mix(in srgb,var(--err) 7%,var(--panel))}
body.tt-on #tt-top{background:color-mix(in srgb,var(--err) 7%,var(--panel))}
#tt-tabs .tt-mark{flex:none;font-weight:700;font-size:12px;letter-spacing:.06em;color:var(--tx);margin-right:4px}#tt-tabs .tt-mark i{font-style:normal;color:var(--err)}
body.tt-replay .tbar .rec{display:none}body.tt-replay #tt-tabs [data-tt-tab="timelines"]{display:none}
#tt-repcopy,#tt-inspcopy{position:fixed;z-index:1100;display:none}
#tt-repcopy.on,#tt-inspcopy.on{display:block}
`;
  document.head.appendChild(css);

  // ---------------------------------------------------------------- the record
  const turnOf = (s) => s.turn || 0;
  // THE THIRD BAR (the owner, 2026-12-23: "Might need a Third bar for the REC timeline.  Turn/Phase/individual event."): turn, phase, and the single event, which is a line
  // of the Log. false = two bars again, turn and event, the event bar then running over the whole turn; nothing else depends on it.
  const PHASE_BAR = true;
  function index(rec) {
    st.rec = rec; st.steps = rec.steps || []; st.turns = []; st.log = []; st.logEnd = [];
    // the whole log once, and where it stood after each step (code review E9: a copy of the log so far at every step took time and memory
    // that grew with the square of the battle's length)
    st.steps.forEach((s) => {
      for (const line of s.log || []) st.log.push(noRefs(line));
      st.logEnd.push(st.log.length);
    });
    // the battle's events (its lines in the Log) and the step each belongs to: an attack's own step (every shot is rolled in the first attack's step, before any of
    // them lands), else the step its line was written in
    st.evs = eventsOf(st.log);
    st.evStep = st.evs.map((e) => {
      const own = e.k === "phys" ? "phys" : ["fire", "nolos", "swarm"].includes(e.k) ? "fire" : null;   // a unit that held its fire has its own step too
      if (own) for (let j = st.steps.length - 1; j >= 0; j--) { const s = st.steps[j]; if (s.k === own && turnOf(s) === e.turn && s.unit === e.u && s.target === e.o) return j; }
      return st.logEnd.findIndex((end) => end > e.at[0]);
    });
    // what the bars run over: the turns, the phases of each, the events of each phase
    st.evs.forEach((e, k) => {
      if (e.k === "turn") return;
      let t = st.turns[st.turns.length - 1]; if (!t || t.n !== e.turn) st.turns.push(t = { n: e.turn, phases: [] });
      let p = t.phases[t.phases.length - 1]; if (!p || (PHASE_BAR && p.sec !== e.sec)) t.phases.push(p = { sec: e.sec, evs: [] });
      p.evs.push(k);
    });
  }
  // THE RECORD THIS PAGE HAS SEEN ITSELF, out of the steps it was sent and has shown (play_playback.js PB.hist). The engine hands over its record only while it waits at a
  // question, and a battle nobody plays in (watched, here or online; or one the person's units are gone from) never waits at one: REC could not be opened in it until it
  // was over. It ends at the action on the screen, not where the engine is, which is far ahead. null: the page came in later than the first step (a resumed game).
  function ownRecord() {
    const its = PB.hist.filter((it) => it.step && it.step.k !== "decl"), events = [];
    if (!its.length || !its[0].head) return null;
    for (let k = 0; k < its.length; k++) { const { i, step } = its[k]; if (i !== k || (step.ev && step.ev[0] !== events.length)) return null; for (const e of its[k].events || []) events.push(e); }
    return { ...its[0].head, steps: its.map((it) => it.step), events, partial: true };
  }
  const nobodyPlays = () => PB.watch || !S.units.some((u) => SAVE.human.includes(u.team) && !u.destroyed);
  async function load() {
    let rec = null; st.own = false;
    try {
      if (S.over && S.end && S.end.replay) rec = S.end.replay;
      else if (SAVE.candidate && origin()) rec = origin().rec;   // a timeline not kept yet: the bars go on showing the WHOLE battle it came from
      else if (!S.req && nobodyPlays() && (rec = ownRecord())) st.own = true;
      else {
        // the engine answers one query at a time (the page's own look at the move's reach may be in flight): try again a few times
        for (let n = 0; n < 14 && !rec; n++) {
          const r = await api("play_query", { query: { q: "history" } });
          if (r && r.history) rec = r.history; else { st.err = (r && r.error) || "the engine did not answer"; if (!/no question is waiting/.test(st.err)) break; await new Promise((ok) => setTimeout(ok, 350)); }
        }
      }
    } catch (e) { st.err = String(e); }
    if (rec) { st.err = ""; index(rec); st.seq = S.seq; st.over = !!S.over; }
    return !!rec;
  }
  const stale = () => st.seq !== S.seq || st.over !== !!S.over;
  // the live game moved on while REC was open: read the record again, keep the place if it still exists
  async function refresh() {
    const at = curK();
    if (!(await load())) return;
    if (at != null && at < st.evs.length) goEvent(at, true); else live(true);
  }

  // ---------------------------------------------------------------- the place in the record
  const liveIdx = () => st.turns.length;                  // the slider's last stop
  const phaseNow = () => { const t = st.turns[st.ti]; return t && t.phases[Math.min(st.pi, t.phases.length - 1)]; };
  // the event looked at (its number in st.evs), and the step the board stands at for it; null: live
  function curK() { const p = st.open && phaseNow(); return p ? p.evs[Math.min(st.si, p.evs.length - 1)] : null; }
  function pastIndex() { const k = curK(); return k == null ? null : st.evStep[k]; }
  // where the bars stand for an event
  function placeOf(k) { for (let ti = 0; ti < st.turns.length; ti++) for (let pi = 0; pi < st.turns[ti].phases.length; pi++) { const si = st.turns[ti].phases[pi].evs.indexOf(k); if (si >= 0) return { ti, pi, si }; } return null; }
  function goEvent(k, quiet) { Object.assign(st, placeOf(k)); afterMove(quiet); }
  function live(quiet) { st.ti = liveIdx(); st.pi = st.si = 0; afterMove(quiet); }
  function afterMove(quiet) {
    if (!quiet) reopenReport();
    redraw(); focusNow();
  }
  function step(d, quiet) {                              // one event, across phase and turn borders
    const flat = st.turns.flatMap((t) => t.phases.flatMap((p) => p.evs)), cur = curK(), i = (cur == null ? flat.length : flat.indexOf(cur)) + d;
    if (i >= flat.length) return live(quiet);
    goEvent(flat[Math.max(0, i)], quiet);
  }
  // PLAY (the owner, 2026-12-23: "Also a play button that replays the battle with the timeline ticking along with it."): one event after another, at the playback speed
  // chosen in the watcher's bar, from the event on show, or from the start when the bars stand at the end. Any touch of the bars, a line, the arrows, Meddle or REC stops it.
  let ticking = 0;
  const TICK = { move: 1100, fire: 1500, phys: 1500, psr: 1000, dead: 1200 };      // ms on an event before the next; the rest (heat, notes) TICK_ELSE
  const TICK_ELSE = 600;
  function stopPlay() { if (!ticking) return; clearTimeout(ticking); ticking = 0; paintStrip(); }
  function tick() {
    const k = curK(), e = k == null ? null : st.evs[k];
    if (!st.open || !e) { ticking = 0; paintStrip(); return; }     // the end: the bars stand at it
    ticking = setTimeout(() => { step(1, true); tick(); }, (TICK[e.k] || TICK_ELSE) / ((typeof PB !== "undefined" && PB.speed) || 1));
  }
  function play() {
    if (ticking) return stopPlay();
    if (!st.turns.length) return;
    if (curK() == null) goEvent(st.turns[0].phases[0].evs[0], true);
    tick(); paintStrip();
  }
  function turnJump(d) {
    let k = st.ti + d; if (k < 0) k = 0; if (k > liveIdx()) k = liveIdx();
    if (k >= liveIdx()) return live();
    st.ti = k; st.pi = st.si = 0; afterMove();
  }

  // ---------------------------------------------------------------- the board at a past step (one draw at a time)
  // a recorded unit state as the page's units have it: the record keeps the MP of the step short, as `mp` [walk, run, jump] (history.rs `unit_state`)
  const stateOf = (p) => (p && p.mp ? { ...p, walk: p.mp[0], run: p.mp[1], jump: p.mp[2] } : p);
  function enter() {
    if (st.entered) return null;                         // already drawing from the past state (chrome called inside redraw): the outer draw puts it back
    const EMPTY = { fires: [], mines: [], smoke: [] };
    const i = pastIndex(); if (i == null) { MV.setEffects(S.effects || EMPTY); return null; }   // the live board's own fire, mines and smoke
    const stp = st.steps[i], saved = { units: S.units, log: S.log, req: S.req, fire: S.fire, decl: S.decl, phys: S.phys, effects: S.effects };
    S.effects = stp.fx || EMPTY; MV.setEffects(S.effects);   // the fire, mines and smoke of that step (the map keeps them until the next draw says otherwise)
    S.units = S.units.map((u) => { const p = stateOf(stp.state && stp.state[u.name]); if (!p) return u;
      // what the wings and the inspector read must be the unit as it was at this step, not as it is now: the slots destroyed then, the sinks working then
      const q = { ...u, flip: false, ut: null, ...p, moved: null, move_heat: 0 };   // `flip` is in a step only while the arms are flipped
      if (p.crit_dead && u.crit_alive) { q.crit_alive = {}; for (const loc of Object.keys(u.crit_alive)) q.crit_alive[loc] = u.crit_alive[loc].map((_, i) => !(p.crit_dead[loc] || []).includes(i)); }
      return q; });
    S.log = st.logEnd[i] != null ? st.log.slice(0, st.logEnd[i]) : [];
    S.req = null; S.fire = S.decl = S.phys = null;       // the live question's controls, and the plan being made in answer to it, are not shown over a past board (a plan
    // without its question stopped the wing's Hex page: "Cannot read properties of null (reading 'enemies')")
    st.entered = true;
    return () => { st.entered = false; Object.assign(S, saved); };
  }
  const hexesOf = (w) => String(w || "").split(/\s+/).filter(Boolean).map((e) => e.split("/")[0]);
  const evs = () => (st.rec && st.rec.events) || [];
  function stepEvents(stp) { const r = stp.ev; return r ? evs().slice(r[0], r[1]) : []; }
  function moveInfo(i) {
    const stp = st.steps[i], me = stp.unit, es = stepEvents(stp).filter((e) => e.u === me);
    const path = es.find((e) => e.k === "MOVE_PATH"), mv = es.find((e) => e.k === "MOVE");
    const prev = i > 0 ? st.steps[i - 1].state[me] : null, now = stp.state[me];
    const start = prev && prev.hex, end = (mv && mv.w) || (now && now.hex);
    let hexes = path ? [start, ...hexesOf(path.w)].filter(Boolean) : (start && end ? [start, end] : []);
    return { hexes, mode: mv && mv.s, mp: mv && mv.n, jump: !path, es };
  }
  function attackInfo(i) {
    const stp = st.steps[i], a = stp.unit, t = stp.target, turn = turnOf(stp);
    const all = evs().filter((e) => e.t === turn && e.u === a && e.o === t);
    const shots = stp.k === "fire" ? all.filter((e) => e.k === "ATTACK") : all.filter((e) => /^PHYS_/.test(e.k));
    const lands = stepEvents(stp).filter((e) => e.k === "HIT" && e.o === a && e.u === t);
    const dmg = lands.reduce((s, e) => s + (e.d || 0), 0);
    return { a, t, shots, lands, dmg, hits: shots.filter((e) => e.ok).length };
  }
  function draw(layerDyn, layerTop) {
    const i = pastIndex(); if (i == null) return;
    const stp = st.steps[i], ev = st.evs[curK()], uh = MV.unitHeight(), ringOf = (hex, col) => hex && el("polygon", { points: HP(hex, 0.96, uh), fill: "none", stroke: col, "stroke-width": 3 * lsc(hex), "pointer-events": "none" }, layerDyn);
    const unitHex = (label) => { const u = S.units.find((x) => x.name === label); return u && u.hex; };
    if (stp.k === "move" && stp.unit) {
      const m = moveInfo(i), col = "#00e5ff";
      const pts = m.hexes.map((h) => at(h, uh));
      if (pts.length > 1) {
        const s = sc(m.hexes[0]);
        el("polyline", { points: pts.map((p) => p.join(",")).join(" "), fill: "none", stroke: "#000", "stroke-opacity": ".55", "stroke-width": 7 * s, "stroke-linejoin": "round", "pointer-events": "none" }, layerDyn);
        el("polyline", { points: pts.map((p) => p.join(",")).join(" "), fill: "none", stroke: col, "stroke-width": 4 * s, "stroke-dasharray": m.jump ? `${3 * s} ${4 * s}` : "", "stroke-linejoin": "round", "pointer-events": "none" }, layerDyn);
        pts.forEach((p, k) => el("circle", { cx: p[0], cy: p[1], r: (k === 0 || k === pts.length - 1 ? 5 : 2.5) * s, fill: k === 0 ? "#fff" : col, stroke: "#000", "stroke-width": 1 * s, "pointer-events": "none" }, layerDyn));
      }
      ringOf(unitHex(stp.unit), "#fff");
    } else if ((stp.k === "fire" || stp.k === "phys") && ev.k === stp.k && stp.unit && stp.target) {
      const A = unitHex(stp.unit), T = unitHex(stp.target); if (!A || !T) return;
      const info = attackInfo(i), col = stp.k === "fire" ? "#ff5a4a" : "#ffb000", s = (sc(A) + sc(T)) / 2;
      const [x1, y1] = at(A, uh), [x2, y2] = at(T, uh), len = Math.hypot(x2 - x1, y2 - y1) || 1, ux = (x2 - x1) / len, uy = (y2 - y1) / len, R0 = 34 * s;
      const ex = x2 - ux * R0 * 0.7, ey = y2 - uy * R0 * 0.7;
      el("line", { x1, y1, x2: ex, y2: ey, stroke: "#000", "stroke-opacity": ".6", "stroke-width": 8 * s, "pointer-events": "none" }, layerTop);
      el("line", { x1, y1, x2: ex, y2: ey, stroke: col, "stroke-width": 4.5 * s, "stroke-dasharray": stp.k === "fire" ? "" : `${3 * s} ${3 * s}`, "pointer-events": "none" }, layerTop);
      el("polygon", { points: `${ex + ux * 9 * s},${ey + uy * 9 * s} ${ex - uy * 7 * s},${ey + ux * 7 * s} ${ex + uy * 7 * s},${ey - ux * 7 * s}`, fill: col, stroke: "#000", "stroke-width": 1.2 * s, "pointer-events": "none" }, layerTop);
      const lx = (x1 + ex) / 2, ly = (y1 + ey) / 2, label = `${info.hits}/${info.shots.length}${info.dmg ? " · " + info.dmg : ""}`;
      el("rect", { x: lx - 24 * s, y: ly - 11 * s, width: 48 * s, height: 18 * s, rx: 4 * s, fill: "#0c0f13", "fill-opacity": ".92", stroke: col, "stroke-width": 1.4 * s, "pointer-events": "none" }, layerTop);
      const tx = el("text", { x: lx, y: ly + 3 * s, "text-anchor": "middle", "font-size": 12 * s, "font-weight": 700, fill: "#fff", "pointer-events": "none" }, layerTop); tx.textContent = label;
      ringOf(A, "#fff"); ringOf(T, col);
    } else if (ev.u) ringOf(unitHex(ev.u), "#fff");
  }
  function focusNow() {
    const i = pastIndex(); if (i == null) return;
    const stp = st.steps[i], ev = st.evs[curK()]; let labels = [];
    const unitHex = (l) => { const u = S.units.find((x) => x.name === l); return u && u.hex; };
    if (stp.k === "move" && stp.unit) { const m = moveInfo(i); labels = [m.hexes[0], m.hexes[m.hexes.length - 1]]; }
    else if (ev.k === stp.k && stp.unit && stp.target) { const p = st.steps[i].state; labels = [p[stp.unit] && p[stp.unit].hex, p[stp.target] && p[stp.target].hex]; }
    else { const p = ev.u && stp.state[ev.u]; if (p) labels = [p.hex]; }   // a unit's heat, fall or loss: that unit
    labels = labels.filter(Boolean);
    if (labels.length) { try { MV.focusOn(labels, 2); } catch (e) { /* the view may not be built yet */ } }
  }

  // ---------------------------------------------------------------- words (the Log tab)
  const esc = (t) => String(t == null ? "" : t).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
  const nm = (label) => { const u = S.units.find((x) => x.name === label); return u ? (u.mech || label) : label; };
  const readout = () => {
    const i = pastIndex();
    if (SAVE.candidate && i == null) return "<b>New timeline</b>not kept yet";
    if (i == null && st.replay) return "<b>End</b>of the battle";
    if (i == null) { const turn = (S.log.map((l) => /=== TURN (\d+)/.exec(l)).filter(Boolean).pop() || [])[1]; return `<b>Live</b>${turn ? "Turn " + turn : ""}`; }
    const e = st.evs[curK()];
    return `<b>${e.turn ? `Turn ${e.turn} · ${PHASE_NAME[e.sec] || ""}` : "Deployment"}</b>${e.u ? esc(nm(e.u)) : ""}${e.o ? " → " + esc(nm(e.o)) : ""}`;
  };

  // ---------------------------------------------------------------- the DOM: strip, report tabs, the two punch-through buttons
  const $ = (id) => document.getElementById(id);
  function strip() {
    let s = $("tt-strip"); if (s) return s;
    s = document.createElement("div"); s.id = "tt-strip";
    s.innerHTML = `<div class="tt-read" id="tt-read"></div>
      <div class="tt-sl"><label><i>Turn</i><input type="range" id="tt-a" min="0" max="0" step="1" aria-label="Turn"></label>${PHASE_BAR ? '<label><i>Phase</i><input type="range" id="tt-p" min="0" max="0" step="1" aria-label="Phase"></label>' : ""}<label><i>Event</i><input type="range" id="tt-b" min="0" max="0" step="1" aria-label="Event"></label></div>
      <div class="tt-ar"><button data-tt="bigback" aria-label="Previous turn" title="Previous turn">&laquo;</button><button data-tt="back" aria-label="Back one action" title="Back one action">&lsaquo;</button><button data-tt="fwd" aria-label="Forward one action" title="Forward one action">&rsaquo;</button><button data-tt="bigfwd" aria-label="Next turn" title="Next turn">&raquo;</button></div>
      <div class="tt-go"><button data-tt="play" aria-label="Play the battle" title="Play the battle">&#9654;</button><button data-tt="meddle" title="Take over the highlighted action">Meddle</button><button class="tt-live" data-tt="live">Live</button></div>`;
    $("app").appendChild(s);
    s.addEventListener("click", (e) => { const b = e.target.closest("[data-tt]"); if (!b) return; e.stopPropagation(); if (b.dataset.tt !== "play") stopPlay(); ({ play, bigback: () => turnJump(-1), back: () => step(-1), fwd: () => step(1), bigfwd: () => turnJump(1), live: () => (SAVE.candidate ? abandon() : live()), meddle: modifyHere })[b.dataset.tt](); });
    $("tt-a").addEventListener("input", (e) => { stopPlay(); st.ti = +e.target.value; st.pi = st.si = 0; afterMove(); });
    if (PHASE_BAR) $("tt-p").addEventListener("input", (e) => { stopPlay(); st.pi = +e.target.value; st.si = 0; afterMove(); });
    $("tt-b").addEventListener("input", (e) => { stopPlay(); st.si = +e.target.value; afterMove(); });
    return s;
  }
  function paintStrip() {
    const s = strip(); s.classList.toggle("on", st.open);
    if (!st.open) return;
    { const p = s.querySelector('[data-tt="play"]'), on = !!ticking; p.innerHTML = on ? "&#10073;&#10073;" : "&#9654;"; p.setAttribute("aria-label", on ? "Pause" : "Play the battle"); p.title = on ? "Pause" : "Play the battle"; p.classList.toggle("on", on); }
    const a = $("tt-a"), b = $("tt-b"), atLive = st.ti >= liveIdx();
    a.max = liveIdx(); a.value = st.ti;
    const bar = (el, n, at) => { el.max = Math.max(0, n - 1); el.value = at; el.disabled = n < 2; };
    if (PHASE_BAR) bar($("tt-p"), atLive ? 0 : st.turns[st.ti].phases.length, st.pi);
    bar(b, atLive ? 0 : phaseNow().evs.length, st.si);
    s.querySelector(".tt-live").classList.toggle("now", atLive); s.querySelector(".tt-live").textContent = st.replay ? "End" : "Live";
    { const A = $("app"), I0 = UI.ins || { l: 0, r: 0 }; s.classList.toggle("nar", (UI.wide ? A.clientWidth - I0.l - I0.r : A.clientWidth) < 720); }
    { const i = pastIndex(); s.querySelector('[data-tt="meddle"]').disabled = i == null || !(st.replay || SAVE.setup) || !modifySpec(i); }   // greyed on a line that is no unit's own action
    $("tt-read").innerHTML = readout();
    // place it: under the top bar (upright) or over the clear middle (sideways); the page's own panels are not moved
    const app = $("app"), wide = UI.wide, I = UI.ins || { l: 0, r: 0 };
    if (wide) { s.style.left = I.l + 6 + "px"; s.style.right = I.r + 6 + "px"; s.style.top = "6px"; }
    else { const tb = document.querySelector("#pnE .tbar"); s.style.left = "6px"; s.style.right = "6px"; s.style.top = (tb ? tb.offsetHeight + 4 : 38) + "px"; }
  }
  function decorate() {
    const rep = $("report"); if (!rep || !rep.firstChild) return;
    const box = $("rbox"); let tabs = $("tt-tabs"), pane = $("tt-pane");
    if (!tabs) {
      tabs = document.createElement("div"); tabs.id = "tt-tabs";
      tabs.innerHTML = '<span class="tt-mark"><i>&#9679;</i> REC</span><button data-tt-tab="log">Log</button><button data-tt-tab="report">Report</button><button data-tt-tab="teams">Teams</button><button data-tt-tab="timelines">Timelines</button>';
      box.insertBefore(tabs, $("rbody"));
      pane = document.createElement("div"); pane.id = "tt-pane"; box.appendChild(pane);
      tabs.addEventListener("click", (e) => { const b = e.target.closest("[data-tt-tab]"); if (b) { st.tab = b.dataset.ttTab; paintPane(); } });
      pane.addEventListener("click", (e) => { const r = !e.target.closest(".evb") && e.target.closest("[data-tt-go]"); if (r) { stopPlay(); goEvent(+r.dataset.ttGo); } const d = e.target.closest("[data-tt-do]"); if (d) doAction(d.dataset.ttDo); });
      pane.addEventListener("change", (e) => { if (e.target.dataset && e.target.dataset.ttTeam) st.teamPick = { ...(st.teamPick || {}), [e.target.dataset.ttTeam]: e.target.value }; });
    }
    tabs.classList.toggle("on", st.open);
    paintPane();
  }
  function paintPane() {
    const pane = $("tt-pane"), tabs = $("tt-tabs"); if (!pane) return;
    const show = st.open && st.tab !== "report";
    pane.classList.toggle("on", show); $("rbody").style.display = st.open && st.tab !== "report" ? "none" : "";
    [...tabs.querySelectorAll("button")].forEach((b) => b.classList.toggle("on", b.dataset.ttTab === st.tab));
    if (!st.open) return;
    if (st.tab === "log") paintLog(pane);
    else if (st.tab === "timelines") pane.innerHTML = timelinesHtml();
    else if (st.tab === "teams") pane.innerHTML = teamsHtml();
  }
  // THE LOG (the owner, 2026-12-23): the battle one line per event, the report's own lines (play_report.js eventsOf); the line of the action on the board is
  // highlighted, and a tap on a line goes to it. The whole battle is written once per record, so moving the bars only moves the highlight.
  function paintLog(pane) {
    if (st.err || !st.steps.length) { pane.innerHTML = `<div class="tt-l miss">${st.err ? "The game's record could not be read: " + esc(st.err) : "Nothing has happened yet."}</div>`; return; }
    if (!$("tt-list")) { pane.innerHTML = '<div id="tt-top"></div><div id="tt-list"></div>'; listOf = null; }
    const head = headHtml(); if ($("tt-top").innerHTML !== head) $("tt-top").innerHTML = head;
    paintList();
  }
  function headHtml() {
    const i = pastIndex();
    const banner = SAVE.candidate ? '<div class="tt-l crit">A NEW TIMELINE, not kept yet. Hold Modify on your first answer to keep it. The bars still show the whole battle you came from; Live, or closing REC, goes back to it.</div>' : i == null ? '<div class="tt-l miss">Tap a line, or move a slider back to it. Meddle then takes that action over.</div>' : "";
    return `${banner}${st.replay && i != null ? '<div class="tt-do"><button data-tt-do="from" class="go">Play from here</button></div>' : ""}`;
  }
  let listOf = null, listAt;
  function paintList() {
    const listEl = $("tt-list");
    if (listOf !== st.evs) { listEl.innerHTML = nameHtml(st.evs.map((e, i) => (e.k === "turn" ? fmtLine(e.lines[0]) : (i && st.evs[i - 1].sec === e.sec && st.evs[i - 1].k !== "turn" ? "" : `<div class="rp">${PHASE_NAME[e.sec] || ""}</div>`) + eventRow(e, "rec:" + i, { go: i }))).join("")); listOf = st.evs; listAt = undefined; EV_LISTS.rec = st.evs; }
    const pane = $("tt-pane"), at = curEvent(), old = listEl.querySelector(".ev.cur"), row = at == null ? null : listEl.querySelector(`[data-tt-go="${at}"]`);
    if (old && old !== row) old.classList.remove("cur");
    if (row) row.classList.add("cur");
    if (!pane.clientHeight) { listAt = undefined; return; }   // the panel is shut: the line is brought into view when it opens
    if (listAt === `${st.evs.length}:${at}`) return;      // nothing moved: the list stays where the person scrolled it
    listAt = `${st.evs.length}:${at}`;
    if (!row) { pane.scrollTop = pane.scrollHeight; return; }
    // the highlighted line is brought into view, clear of the buttons over the list
    const top = $("tt-top").offsetHeight, r = row.getBoundingClientRect(), p = pane.getBoundingClientRect();
    if (r.top < p.top + top || r.bottom > p.bottom) pane.scrollTop += r.top - p.top - top - (p.height - top) / 3;
  }
  // the highlighted line: the event the bars stand at; live: none, but the action being changed while a new timeline waits
  function curEvent() {
    if (curK() != null) return curK();
    return SAVE.candidate && !S.over && SAVE.from ? st.evStep.indexOf(SAVE.from.step) : null;
  }
  function timelinesHtml() {
    return `<div class="tt-l">Games you can switch between in this browser.</div><div class="tt-do">
      ${SAVE.parent ? '<button data-tt-do="parent">Back to the earlier timeline</button>' : ""}${SAVE.child ? '<button data-tt-do="child">On to the later timeline</button>' : ""}
      <button data-tt-do="file">Save game to a file</button></div>${SAVE.parent || SAVE.child ? "" : '<div class="tt-l miss">This game has no other timeline yet.</div>'}`;
  }
  function doAction(a) {
    if (a === "apply") { if (st.replay) playFromHere(true); else applyTeams(); }
    else if (a === "from") playFromHere(false);
    else if (a === "keep") { commitCandidate(); toast("Kept: this is the game now."); }
    else if (a === "discard") abandon();
    else if (a === "parent") backToParent();
    else if (a === "child") forwardToChild();
    else if (a === "file") saveToFile();
  }
  function reopenReport() { const r = $("report"); if (r && r.style.display !== "block") { openReport(false); st.openedReport = true; } decorate(); }

  // the two deliberate exceptions to rule 0 (prompt 2.1, 2.2): the Report button and the Inspect button stay on top of their panels. A copy of
  // the button, fixed over the original's place, with the same data-act so the page's own handler does the work.
  function copyOf(id, on, original, act, label) {
    let c = $(id);
    if (!c) { c = document.createElement("button"); c.id = id; c.dataset.act = act; c.textContent = label; $("app").appendChild(c); }
    if (!on || !original) { c.classList.remove("on"); return; }
    const r = original.getBoundingClientRect();
    // only when something lies over the real button (the report and the inspector now keep clear of the side panels and bands, so usually nothing
    // does and the real button is all there is: no copy sitting on the text under it, the owner 2026-11-27)
    c.classList.remove("on"); const over = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2);
    if (!over || over === original || original.contains(over)) return; c.style.left = r.left + "px"; c.style.top = r.top + "px"; c.style.width = r.width + "px"; c.style.height = r.height + "px";
    c.classList.add("on");
  }
  // THE REPORT covers the BOTTOM HALF of the map area (the owner, 2026-12-05): the whole width between the side panels and everything down to the bottom
  // panel, so it covers the action bar too (upright: the bottom panel with the Report / Close button stays visible under it; landscape: down to the
  // screen's bottom). Its Close is the Report button in its usual place. (The layout numbers are the page's own, UI.ins.)
  function fitReport() {
    const rep = $("report"); if (!rep || rep.style.display !== "block") return;
    const app = $("app"), ar = app.getBoundingClientRect(), I = UI.ins || { l: 0, r: 0, t: 0, b: 0 };
    // it grows UP FROM THE ACTIVE BAR (the owner, 2026-12-09): upright the bottom panel (whose first line is the Active bar) stays uncovered; on a wide
    // screen the Active bar (#actbar), between the side columns, which bound the report on both sides whether the wings are open or not
    const wide = app.classList.contains("wide"), side = wide ? parseInt(app.style.getPropertyValue("--side")) || 0 : 0;
    const below = wide ? $("actbar").offsetHeight : $("pnF").offsetHeight;
    const mapTop = ar.top + (I.t || 0), mapBottom = ar.bottom - below;
    rep.style.left = ar.left + Math.max(I.l || 0, side) + "px"; rep.style.right = (window.innerWidth - ar.right) + Math.max(I.r || 0, side) + "px";
    rep.style.bottom = (window.innerHeight - mapBottom) + "px"; rep.style.top = (mapTop + (mapBottom - mapTop) * (rep.dataset.full === "1" ? 0 : 0.5)) + "px";   // the same half as the inspector (the owner, 2026-12-09)
  }
  function punch() {
    fitReport();
    const rep = $("report");
    copyOf("tt-repcopy", !!(rep && rep.style.display === "block"), $("rep-btn"), "report-close", "Close");
    copyOf("tt-inspcopy", !!(UI.insp && UI.insp.open), document.querySelector('#app [data-act="inspect"]'), "inspect", "Close");
  }

  // ---------------------------------------------------------------- Modify: a candidate timeline (prompt Section 3)
  // The step the person looks at, as a cut in the order list. A move is one decision, so the cut is just before it. All fire declarations (and all
  // physical ones) are made before any is resolved, so the cut for a fire / physical step is at the start of that phase and the person takes over
  // THAT unit's decisions. `flow` = how many list events (not branch events) had been written when the step before the cut was marked.
  const teamOf = (label) => { const u = S.units.find((x) => x.name === label); return u && u.team; };
  function cutFor(i) {
    const s = st.steps[i]; let j = i;
    if (s.k === "fire" || s.k === "phys") { const f = st.steps.findIndex((x) => turnOf(x) === turnOf(s) && x.k === s.k); if (f >= 0) j = f; }
    return { after: j, flow: j === 0 ? 0 : st.steps[j - 1].orders, step: i };
  }
  function modifySpec(i) {
    const s = st.steps[i]; if (!s || !s.unit || !["move", "fire", "phys"].includes(s.k) || (st.evs[curK()] || {}).u !== s.unit) return null;   // the line must be that unit's own: others share its step
    const team = teamOf(s.unit); if (!team) return null;
    return s.k === "move" ? { team, phase: "move" } : { team, phase: s.k, unit: s.unit };
  }
  // THE BATTLE A NEW TIMELINE CAME FROM (the owner, 2026-12-23: "I think I got locked into a truncated timeline despite not commiting to a modify plan"): the page of the
  // new timeline replays only the part before the cut, so what follows the cut lives nowhere in it. Until the first answer is held this tab keeps the whole battle:
  // its record (the bars show it), its game file (another action of it can be modified) and, when it was over, its end. Kept in sessionStorage: this tab's own, gone
  // with it, and not counted in the saves' room. A battle too long for that: the bars show the part before the cut, and the way back still works.
  let from_;
  function origin() {
    if (from_ === undefined) { try { from_ = JSON.parse(sessionStorage.getItem("bm_from") || "null"); } catch (e) { from_ = null; } if (from_ && !from_.rec && from_.end) from_.rec = from_.end.replay; }
    return from_;
  }
  function keepOrigin(o) { from_ = undefined; try { sessionStorage.setItem("bm_from", JSON.stringify(o)); } catch (e) { try { sessionStorage.removeItem("bm_from"); } catch (e2) { /* storage off */ } } }
  function dropOrigin() { from_ = null; try { sessionStorage.removeItem("bm_from"); } catch (e) { /* storage off */ } }
  // The original game is stored as it stands, the branch is written to "bm_try" and the page reloads into it (play.html?resume=try). Nothing of the
  // game being left is overwritten: bm_save stays as it was until the first answer of the new timeline is held.
  function makeBranch(body, cut, label, src) {
    // src: where the game being branched comes from: the live game (default) or a replay's own record and order list (replay mode: Play from here)
    // a second thought while a new timeline waits: the branch is cut from the battle both came from, not from the timeline that was not kept
    const again = SAVE.candidate && !S.over ? origin() : null;
    if (again) src = { file: SAVE.parent || again.file, events: again.file.orders.events };
    if (!src) saveNow();
    const kind = again ? again.kind : src ? "replay" : S.over ? "over" : PB.watch ? "watch" : "live";
    const f = src ? src.file : saveFile(true); if (!f) { toast("There is nothing to branch from."); return; }
    const events = src ? src.events : SAVE.events, marks = again ? again.file.marks || [] : src ? [] : SAVE.marks;
    let n = 0; const prefix = [];
    for (const e of events) { if (e.branch) { if (e.branch.after_step <= cut.after) prefix.push(e); continue; } if (n >= cut.flow) break; prefix.push(e); n++; }
    const seed = Math.floor(Math.random() * 0xFFFFFFFE) + 1;
    prefix.push({ branch: { after_step: cut.after, reseed: String(seed), ...body } });
    const { unit: who, target } = st.steps[cut.step] || {};
    const file = { ...f, from: { kind, step: cut.step, ...(body.meddle ? { unit: who, target } : {}) }, parent: kind === "replay" ? null : { ...f, child: null }, child: null, marks: marks.filter((m) => m.at < prefix.length), title: (f.title || "game").replace(/ \(.*\)$/, "") + " (" + label + ")", orders: { ...f.orders, events: prefix }, branched_at: label, reseed: String(seed) };
    try { localStorage.setItem("bm_try", JSON.stringify(file)); } catch (e) { toast("This browser will not keep the new timeline (storage is full or off): save the game to a file first."); return; }
    if (!again) keepOrigin({ kind, seen: PB.hist.length, ...(kind === "over" ? { end: S.end } : { rec: st.rec }), file: { ...f, parent: null, child: null, orders: { ...f.orders, events } } });
    SAVE.frozen = true;
    (window.top || window).location.href = "play.html?resume=try";
  }
  // REPLAY MODE (play.html?replay=1, shown in the Lab's Replay tab): the record of a finished battle (a bot battle or a human game) is the whole page.
  // Play from here = a candidate timeline from the step being looked at, built from the record's own setup, seed and order list.
  function playFromHere(useTeams) {
    const i = pastIndex(); if (i == null) { toast("Move a slider to the action you want to play from."); return; }
    const meta = st.meta, rec = st.rec; if (!meta || !meta.setup) { toast("This replay has no setup to play from."); return; }
    const setup = meta.setup, humanNow = (setup.teams || []).filter((t) => t.bot === "human").map((t) => t.name);
    const file = { battlerom_game: 1, saved: new Date().toISOString(), title: (setup.teams || []).map((t) => t.name).join(" vs "), setup, seed: String(rec.seed), sim: rec.sim || 1,
      orders: { order_format: 1, engine: "browser", seed: String(rec.seed), human: humanNow, events: [] }, marks: [], parent: null, child: null };
    const ch = []; const want = useTeams ? st.teamPick || {} : {};
    for (const t of (setup.teams || []).map((x) => x.name)) { const w = want[t]; if (w && w !== currentByMeta(t)) ch.push({ team: t, by: w }); }
    let body = {};
    if (ch.length) body = { control: ch };
    else if (!humanNow.length) { const team = teamOf(st.steps[i].unit || st.steps[i].target) || (setup.teams[0] || {}).name; body = { control: [{ team, by: "human" }] }; }   // a bot battle: the person takes the team of the action
    makeBranch(body, cutFor(i), "play from here", { file, events: (meta.orders && meta.orders.events) || [] });
  }
  function currentByMeta(team) {
    let by = null; for (const e of (st.meta.orders && st.meta.orders.events) || []) if (e.branch && e.branch.control) for (const c of e.branch.control) if (c.team === team) by = c.by;
    if (by) return by;
    const t = ((st.meta.setup || {}).teams || []).find((x) => x.name === team); return (t && t.bot) || "gladiator";
  }
  async function replayBoot() {
    let meta = null; try { meta = JSON.parse(localStorage.getItem("bm_replay") || "null"); } catch (e) { meta = null; }
    if (!meta || !meta.record || !meta.record.steps) { setPhase("no replay"); ask('<h3>No replay</h3><div class="msg">Open a battle from the Results tab.</div>'); return; }
    const rec = meta.record; st.meta = meta; st.replay = true; document.body.classList.add("tt-replay");
    S.setup = meta.setup || null; COLOURS = rec.colours || {};
    const last = rec.steps[rec.steps.length - 1].state, labels = Object.keys(rec.mechs);
    S.units = labels.map((label, i) => { const m = rec.mechs[label];
      return { id: i, name: label, mech: m.name, team: rec.teams[label], tons: m.tons, kind: m.kind, gunnery: m.gunnery, piloting: m.piloting, walk: "?", run: "?", jump: 0, max_heat: 30, sinks: 0, moved: null, crit_alive: {}, equipment: {}, weapons: [], ...stateOf(last[label]) }; });   // "?": a replay recorded before 2026-12-23 has no MP and no skills
    S.board = rec.board; S.myTeam = (rec.team_order || [])[0]; S.over = true; S.end = { replay: rec };
    fullFrom(rec);
    buildMap(); S.needFocus = false;
    await load(); st.open = true; st.tab = "log";
    S.log = st.log; S.shown = st.log.slice();            // the Report tab: the whole battle (it said "Nothing to report yet" in a replay)
    setPhase("Replay: " + ((S.setup && S.setup.teams) ? S.setup.teams.map((t) => t.name).join(" vs ") : "battle"));
    live(true); reopenReport(); chrome(); redraw(); MV.fit();
  }
  function modifyHere() {
    const i = pastIndex(); if (i == null) return;
    const m = modifySpec(i); if (!m) return;
    if (st.replay) { const meta = st.meta, setup = meta.setup, rec = st.rec;
      const file = { battlerom_game: 1, saved: new Date().toISOString(), title: (setup.teams || []).map((t) => t.name).join(" vs "), setup, seed: String(rec.seed), sim: rec.sim || 1, orders: { order_format: 1, engine: "browser", seed: String(rec.seed), human: (setup.teams || []).filter((t) => t.bot === "human").map((t) => t.name), events: [] }, marks: [], parent: null, child: null };
      return makeBranch({ meddle: m }, cutFor(i), "meddle", { file, events: (meta.orders && meta.orders.events) || [] }); }
    makeBranch({ meddle: m }, cutFor(i), "meddle");
  }
  // THE COMMANDERS are the Team window's own list (the engine's `info`), asked for once: a list kept here by hand had only two of the six bots
  let BOTS = null;
  async function needBots() { try { const r = await api("info", {}); BOTS = r && Array.isArray(r.bots) ? r.bots : []; } catch (e) { BOTS = []; } if (st.tab === "teams") paintPane(); }
  function currentBy(team) {
    if (st.replay) return currentByMeta(team);
    let by = null; for (const e of SAVE.events) if (e.branch && e.branch.control) for (const c of e.branch.control) if (c.team === team) by = c.by;
    if (by) return by;
    const t = ((S.setup || {}).teams || []).find((x) => x.name === team); return (t && t.bot) || "gladiator";
  }
  function teamsHtml() {
    if (!BOTS) { BOTS = []; needBots(); }
    const teams = ((S.setup || {}).teams || []).map((t) => t.name), i = pastIndex();
    const rows = teams.map((t) => { const cur = (st.teamPick && st.teamPick[t]) || currentBy(t); const list = BOTS.includes(cur) ? BOTS : [cur, ...BOTS];
      return `<div class="tt-l"><b>${esc(t)}</b> <select data-tt-team="${esc(t)}">${list.map((b) => `<option value="${esc(b)}" ${b === cur ? "selected" : ""}>${esc(botLabel(b))}</option>`).join("")}</select></div>`; }).join("");
    return `<div class="tt-l">Who plays each team from the action you are looking at to the end of the game. A change takes effect in a NEW timeline; Human means you answer for that team.</div>${rows}
      <div class="tt-do"><button data-tt-do="apply" class="go" ${i == null || !(st.replay || SAVE.setup) ? "disabled" : ""}>${st.replay ? "Play from here" : "Apply from here"}</button></div>${i == null ? '<div class="tt-l miss">Move a slider back to the action to change from.</div>' : ""}`;
  }
  function applyTeams() {
    const i = pastIndex(); if (i == null) return;
    const ch = []; for (const t of ((S.setup || {}).teams || []).map((x) => x.name)) { const want = (st.teamPick && st.teamPick[t]) || currentBy(t); if (want !== currentBy(t)) ch.push({ team: t, by: want }); }
    if (!ch.length) { toast("No team has a different setting."); return; }
    makeBranch({ control: ch }, cutFor(i), "new teams");
  }
  // Back to the battle the timeline came from: the saved game, the Replay tab, or the finished battle (which finish() took out of the saves: "resume=1" found no game)
  function abandon() {
    const kind = (SAVE.from || {}).kind; SAVE.frozen = true;
    const again = kind === "over" || kind === "watch";      // play.html?resume=over / watch reads them, and then drops them
    if (!again) { try { localStorage.removeItem("bm_try"); } catch (e) { /* storage off */ } dropOrigin(); }
    location.href = kind === "replay" ? "index.html?replay=1" : `play.html?resume=${again ? kind : 1}`;
  }
  // play.html?resume=over: the finished battle as it ended, from what this tab kept of it. False: this tab holds nothing (storage full), and boot plays it back from its list
  function backToEnd() {
    const o = origin(); if (!o || !o.end || !o.rec) return false;
    const rec = o.rec, f = o.file, end = { ...o.end, log: rec.steps.flatMap((s) => s.log || []) };
    try { localStorage.removeItem("bm_try"); } catch (e) { /* storage off */ }
    dropOrigin();
    S.setup = f.setup; COLOURS = rec.colours || {}; S.board = rec.board;
    SAVE.setup = f.setup; SAVE.seed = f.seed; SAVE.human = f.orders.human || []; SAVE.events = f.orders.events; SAVE.marks = f.marks || [];
    if ((f.setup.teams || []).some((t) => t.bot === "human" && !(t.units || []).length)) PB.watch = SAVE.watching = true;
    if (!PB.watch) S.myTeam = SAVE.human[0] || (rec.team_order || [])[0];   // a watcher has no team: both show as they did
    takeBoard(end); fullFrom(rec);
    buildMap(); finish(end); closeReport(); chrome(); redraw(); MV.fit();
    return true;
  }
  // play.html?resume=watch: the battle being watched, played again from its seed (nothing keeps a watched battle) and shown at once up to where the watcher had left it
  function backToWatch() {
    const o = origin(); if (!o || o.kind !== "watch" || !o.file) return null;
    try { localStorage.removeItem("bm_try"); } catch (e) { /* storage off */ }
    dropOrigin(); PB.watch = SAVE.watching = true; PB.behind = () => PB.hist.length < o.seen;
    return o.file;
  }
  function commitCandidate() {
    if (!SAVE.candidate) return;
    SAVE.candidate = false; SAVE.from = null; dropOrigin();
    { const f = saveFile(true); if (f) { try { localStorage.setItem("bm_save", JSON.stringify(f)); } catch (e) { toast("This browser will not keep the new timeline."); } } }   // bm_save is the new timeline now (its parent is the game left behind); a game already over is kept too
    try { localStorage.removeItem("bm_try"); } catch (e) { /* storage off */ }
    SAVE.child = null; paintStrip(); paintPane();
  }
  // a candidate whose game ends without asking anything (a team handed to a bot): keep it or discard it
  function candidateOver() {
    if (!SAVE.candidate || !S.over) return;
    const a = $("ask"); if (!a) return;
    a.insertAdjacentHTML("beforeend", '<div class="row"><b>A new timeline.</b> It ends without asking you anything.</div><div class="row"><button class="go" data-tt-keep="1">Keep this timeline</button><button data-tt-discard="1">Back to the earlier one</button></div>');
    a.querySelector("[data-tt-keep]").addEventListener("click", () => { commitCandidate(); toast("Kept: this is the game now."); });
    a.querySelector("[data-tt-discard]").addEventListener("click", abandon);
  }
  let cStarted = false;
  function afterTake() { if (SAVE.candidate && !cStarted && !st.open) { cStarted = true; toggle(true); } }   // its bars only: the panel would lie over the very question, and the buttons, the new timeline opens on
  // STRAIGHT TO THE ACTION BEING CHANGED (the owner, 2026-12-23: "It didn't immediately take me to the conditions I wanted to change"): the unit, and what it had aimed
  // at, that the first question of a new timeline opens on (play_questions.js); null in any other game, and once the timeline is kept
  const aim = (key) => { const u = SAVE.candidate && SAVE.from && SAVE.from[key] && S.units.find((x) => x.name === SAVE.from[key]); return u ? u.id : null; };
  const followTeam = () => !!SAVE.candidate || SAVE.events.some((e) => e.branch);

  // ---------------------------------------------------------------- called from the page
  function sync() {
    document.body.classList.toggle("tt-on", st.open); syncRepBtn();   // the panel's name on the Active bar: REC, not Report
    punch();
    if (!st.open) { const t = $("tt-tabs"); if (t) { t.classList.remove("on"); paintPane(); } paintStrip(); const ask = $("ask"); if (ask) ask.style.visibility = ""; return; }
    paintStrip(); decorate();
    { const ask = $("ask"); if (ask) ask.style.visibility = pastIndex() != null ? "hidden" : ""; }   // the live question's words are not shown over a past board
    // the map frames what the panels leave: the top half while the report is up, below the strip
    const rep = $("report"), I = UI.ins; if (I) {
      const strip_ = $("tt-strip"), H = $("app").clientHeight;
      const below = strip_ ? strip_.offsetTop + strip_.offsetHeight + 4 : 0;
      if (below > I.t) for (const [id, by] of [["topline", 6], ["selcard", 40], ["ask", 44], ["card", 44], ["toast", 8]]) { const e = $(id); if (e && e.style.top !== "auto") e.style.top = below + by + "px"; }   // what floats over the map's top stands below the strip (three bars are taller than two)
      if (!UI.wide) I.t = Math.max(I.t, below);
      if (rep && rep.style.display === "block") I.b = Math.max(I.b, Math.round(H / 2));
      if (MV.setInsets(I) && S.board) { if (S.lastFocus) MV.focusOn(S.lastFocus[0], S.lastFocus[1]); }
    }
  }
  async function toggle(quiet) {
    if (st.replay) return;                               // the replay page is always open
    stopPlay();
    if (st.open) {
      if (SAVE.candidate) return abandon();   // REC closed before Modify was held: nothing is written, back to the game you left
      st.open = false; PB.hold = false; live(true);
      if (st.openedReport) { closeReport(); st.openedReport = false; }
      sync(); redraw(); return;
    }
    if (!S.board) return;
    st.open = true; st.tab = "log";
    if (!(await load())) { st.open = false; toast(/no question is waiting/.test(st.err) ? "REC opens again at your next question, or when the battle is over" : "REC could not read the game: " + (st.err || "no record")); sync(); return; }
    PB.hold = st.own && !S.over;                         // the battle waits where it stands, and goes on when REC is closed
    live(true); if (quiet !== true) reopenReport(); sync(); redraw();
  }
  // taps on the board do nothing at a past step (the live controls are not drawn there)
  document.addEventListener("click", (e) => { if (pastIndex() != null && e.target.closest && e.target.closest("#map")) { e.stopPropagation(); e.preventDefault(); } }, true);
  window.addEventListener("resize", () => { if (st.open) sync(); });

  return { toggle, enter, draw, sync, replayBoot, commitCandidate, candidateOver, backToEnd, backToWatch, afterTake, aim, followTeam, isOpen: () => st.open, past: () => curK() != null, placeOf: (step) => { let k = st.evs.findIndex((e, i) => st.evStep[i] === step && e.k !== "turn"); if (k < 0) k = st.evs.reduce((b, e, i) => (st.evStep[i] <= step && e.k !== "turn" ? i : b), st.turns[0].phases[0].evs[0]); return placeOf(k); },   // a step with no line of its own (the end of a phase nothing happened in): the last line before it
    refreshIfStale: () => { if (st.open && stale()) refresh(); }, _st: st };
})();
