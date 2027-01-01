"use strict";
// BATTLEROM play page, part 4 of 6: the questions: movement, fire, end phase. The parts: see the top of play.js.
// ---------------------------------------------------------------- drawing for the question
// REDRAWS ARE JOINED (code review 2026-12-17; measured by tools/measure_redraws.py: in a played game 192 calls of redraw() came in 148 turns of the script,
// so 44 draws, about a quarter of the draw time, were made for nothing). The calls made in one turn of the script are ONE draw, made when that turn ends
// (a microtask: before the browser paints, so nothing shows late). Code that must read the page at once after a change calls `redrawNow()`, the draw itself.
let redrawQueued = false;
function redraw() {
  if (redrawQueued) return;
  redrawQueued = true;
  queueMicrotask(() => { redrawQueued = false; redrawNow(); });
}
function redrawNow() {
  redrawQueued = false;   // a draw made at once covers the calls waiting
  if (!gDyn) return;
  // REC layer: at a past step the board is drawn from the replay's state for this one draw (tt_layer.js); with REC closed this does nothing
  const back = typeof TT !== "undefined" ? TT.enter() : null, t0 = performance.now();
  try {
    syncTabletop();
    drawMap();
    chrome();
  } finally { if (back) back(); MV.busy(performance.now() - t0); }
}
// 3D only. Hex numbers: small on the tile, only where the hex is big enough to read and on the screen (a 4x4 splice has over a thousand).
// 3D only: the tabletop lays a flat mine mark on each minefield; this adds the white damage box beside it (5 a cluster, Core p.156) when the hex is big on
// the screen, and a small red hazard triangle when it is far away (the flat map does the same in mapview.js)
function drawMineTags(layer) {
  for (const [h, n] of (S.effects && S.effects.mines) || []) {
    const s = sc(h), [x, y] = at(h, 0); if (x < -40 || y < -40 || x > svg.viewBox.baseVal.width + 40 || y > svg.viewBox.baseVal.height + 40 || x === undefined) continue;
    const g = el("g", { "pointer-events": "none" }, layer);
    if (s >= MINE_TAG_SCALE) {
      const dmg = String(n * 5), fs = 11 * Math.min(1.6, s), bw = fs * 0.62 * dmg.length + fs * 0.9, bh = fs * 1.35, [bx, by] = P(h, 0.55, 0.5);
      el("rect", { x: bx - bw / 2, y: by - bh / 2, width: bw, height: bh, rx: fs * 0.25, fill: "#fff", stroke: "#15171b", "stroke-width": 1.2 }, g);
      const t = el("text", { x: bx, y: by + fs * 0.36, "text-anchor": "middle", "font-size": fs, "font-weight": 800, fill: "#15171b", "font-family": "ui-monospace,monospace" }, g); t.textContent = dmg;
    } else {
      const z = Math.max(3.5, 7.5 * s), [tx, ty] = at(h, 0);   // a sign standing in the hex, not the hex itself: small
      el("path", { d: `M${tx},${ty - z} L${tx + z * 0.95},${ty + z * 0.7} L${tx - z * 0.95},${ty + z * 0.7} Z`, fill: "#ff3b30", stroke: "#fff", "stroke-width": 1.6, "stroke-linejoin": "round" }, g);
      el("rect", { x: tx - 1, y: ty - z * 0.45, width: 2, height: z * 0.7, fill: "#fff" }, g); el("circle", { cx: tx, cy: ty + z * 0.42, r: 1.2, fill: "#fff" }, g);
    }
  }
}
const MINE_TAG_SCALE = 0.75;   // hex size on the screen (sc) from which a minefield shows its damage box
function drawHexNumbers(layer) {
  if (!O.labels || !S.board) return;
  const vb = svg.viewBox.baseVal, W = vb.width, H = vb.height;
  const stood = new Set(S.units.filter((u) => PT.onMap(u) && MV.figured(u)).map((u) => u.hex));   // a figure stands there: its hex's number would be printed across its legs
  for (const label of Object.keys(S.board.hexes)) {
    if (stood.has(label)) continue;
    // the place first, the scale only for a hex that is on the screen (code review 2026-12-17: the scale was worked out for every hex of the board on
    // every camera frame, and a small far hex ended the whole loop with `return`, so the numbers of the rest were missing: it is `continue`)
    const [x, y] = P(label, 0, -0.62); if (x < -20 || y < -20 || x > W + 20 || y > H + 20) continue;
    const s = sc(label); if (s < 0.75) continue;
    const t = el("text", { x, y, "text-anchor": "middle", "font-size": 8 * s, fill: "#000", "fill-opacity": ".55", "font-family": "ui-monospace,monospace", "pointer-events": "none" }, layer); t.textContent = label;
  }
}
// 3D only. DROP-LINES: a thin line from a unit's base down to the table under a raised hex, so its place on the ground stays clear when the tiles
// in front are glass (the owner: "light outlines to keep track of surface to ground tethering").
function drawDropLines(layer) {
  for (const u of S.units) {
    if (!PT.onMap(u) || !MV.raised(u.hex)) continue;
    const [x1, y1] = PT.pt(u, 0, 0, MV.unitHeight()), [x2, y2] = at(u.hex, -MV.dropDepth(u.hex));
    el("line", { x1, y1, x2, y2, stroke: teamColour(u), "stroke-width": 1.2, "stroke-opacity": ".55", "stroke-dasharray": "3 3", "pointer-events": "none" }, layer);
  }
}
// what the 3D tabletop shows besides the board: the unit pieces (hex bases with their pictures), the woods they stand in, and the points the
// cut-away keeps in view (the units and the route being planned). Harmless in the flat view (mapview.js keeps it for when the 3D view opens).
function syncTabletop() {
  const live = S.units.filter(PT.onMap);
  const gs = ghostSpot();
  MV.setUnits(live.map((u) => ({ id: u.id, hex: u.hex, facing: u.gun_facing || u.facing, torso: u.gun_facing || (PT.stands(u) ? u.facing : torsoFacing(u)), tons: u.tons, colour: teamColour(u), mech: u.mech, prone: !!u.prone, sel: S.sel === u.id, foe: u.team !== S.myTeam, ...PT.piece(u) }))
    .concat(gs ? [{ id: "ghost", hex: gs.hex, facing: gs.facing, tons: gs.u.tons, colour: teamColour(gs.u), mech: gs.u.mech, ghost: true, ...PT.ghost(gs.u, gs.hex) }] : []));
  MV.setOccupied(live.map((u) => u.hex));
  const f = live.map((u) => ({ label: u.hex, up: 24 })); if (S.path) for (const st of S.path) f.push({ label: st.hex, up: 12 }); if (S.dest) f.push({ label: S.dest, up: 12 });
  MV.setFocus(f);
}
// the marks over the map; in the 3D tabletop they are projected, so a camera move draws them again (a frame at most)
let camQueued = false;
function onCamera(now) { if (!gDyn) return; if (now) { const t0 = performance.now(); drawMap(); MV.busy(performance.now() - t0); return; } if (camQueued) return; camQueued = true; requestAnimationFrame(() => { camQueued = false; if (MV.is3d()) { const t0 = performance.now(); drawMap(); MV.busy(performance.now() - t0); } }); }
function drawMap() {
  gDyn.innerHTML = ""; gTop.innerHTML = ""; if (typeof drawDebug === "function") drawDebug();
  const r = S.req;
  if (MV.is3d()) { drawHexNumbers(gDyn); drawDropLines(gDyn); drawMineTags(gDyn); }
  drawLosShade(gDyn);
  if (r && (r.kind === "declaration" || r.kind === "target")) { drawRings(gDyn); drawArcLines(gDyn); }
  if (moving()) drawReach(gDyn);
  if (r && r.kind === "deploy") drawDeploy(gDyn);
  if (r && r.kind === "target") drawTargets(gDyn);
  if (r && r.kind === "tag") { drawPickTargets(gDyn); drawTagLine(gDyn, r); }
  if (r && r.kind === "device") drawDeviceHexes(gDyn, r);
  if (r && (r.kind === "target" || r.kind === "declaration")) drawSpots(gDyn);
  drawStrikes(gDyn);   // the player's own distant shots in flight, on their target hexes
  drawFieldFx(gDyn);   // ECM walls and probe pings (play_fx.js), under the links and the units
  drawNetLines(gDyn);
  drawHexPods(gDyn);   // Nemesis pods lying in hexes (play_map.js)
  drawAttackLines(gDyn);
  drawUnits(gDyn);
  if (r && (r.kind === "declaration" || r.kind === "target")) drawTwistArrows(gTop);
  if (r && r.kind === "tag") drawTagStanceArrows(gTop, r);
  if (moving()) { drawGhost(gDyn); drawDestHex(gDyn); drawPath(gDyn); drawWayMarks(gDyn); drawAttackStops(gDyn); if (!standing() || S.standOn) drawTurnArrows(gTop); PT.drawLevel(gTop); }
  if (r && r.kind === "deploy") { drawDeployMarker(gDyn, false); drawDeployMarker(gTop, true); }
  if (r && r.kind === "stand_up" && S.prone && !S.standOn) drawProneArrows(gTop);
  drawMoved(gDyn);
  if (UI.mine.length) drawMyAttacks(gDyn);
  if (r && r.kind === "physical") drawPhysTargets(gDyn);
  if (r && r.kind === "declaration") { drawAim(gDyn); drawShotLine(gTop, r.unit, r.target, r.distance); }
  if (r && r.kind === "target" && S.fire && S.fire.tcur != null) { const me = unit(r.unit), th = hexOfKey(S.fire.tcur); drawAim(gDyn); drawShotLine(gTop, r.unit, S.fire.tcur, th ? (me && me.hex ? dist(me.hex, th) : null) : (r.enemies.find((e) => e.id === S.fire.tcur) || {}).distance); }
  if (typeof TT !== "undefined") TT.draw(gDyn, gTop);   // REC layer: the mover's path and the attack arrows of the step being looked at
  if (r && r.kind === "physical" && physTarget() != null) { const t = tgtOf(physTarget()), me = unit(r.unit); if (t && me && t.hex && me.hex) drawShotLine(gTop, r.unit, t.id, dist(me.hex, t.hex)); }
  drawPbLine(gTop);   // spectator playback: the attack line being shown (play_playback.js)
  drawPbBlasts(gTop); drawPbFalls(gTop);   // and the explosions of area-effect weapons (play_playback.js)
}
function setPhase(t) { S.phaseText = t; $("phase").innerHTML = esc(t); document.querySelectorAll(".phtxt").forEach((e) => (e.innerHTML = esc(t))); }
// WHOSE TURN (Section 24 item 4, the owner: "Who won initiative, how many units need to be activated, and where we're at in whose turn to activate
// should probably be displayed in the Title bar"): who has the Initiative this turn and, while moving, each side's units still to move
function turnStatus() {
  const il = S.log.slice().reverse().find((l) => /^\s*Initiative/.test(l)) || "";
  const loser = (/Initiative: (.+?) lost the roll/.exec(il) || [])[1];
  const teams = [...new Set(S.units.map((u) => u.team))];
  const winner = loser && teams.length === 2 ? teams.find((t) => t !== loser) : null;
  let txt = winner ? ` · ${winner === S.myTeam ? "you have" : winner + " has"} the initiative` : "";
  if (inMovement()) {
    const left = teams.map((t) => [t, S.units.filter((u) => u.team === t && u.hex && !u.destroyed && !u.shutdown && !u.moved).length]);
    txt += " · to move: " + left.map(([t, n]) => `${t === S.myTeam ? "you" : t} ${n}`).join(", ");
  }
  return txt;
}
// THE QUESTION BOX: a question that needs words and has no place on the map or the action buttons (MASC, jump boosters, spotting, TAG, the End
// Phase switches, deployment, the end of the battle) at the top of the clear area; "sheet" is the old name, kept for the handlers
function ask(html) { $("ask").innerHTML = html; }
const sheet = ask;
async function send(answer) {
  if (S.req && S.req.fo && answer.unit == null) answer = { ...answer, unit: S.req.unit };   // a pick in the fire order: the answer names its unit (play_session.rs fire_order)
  if (SAVE.candidate && typeof TT !== "undefined") TT.commitCandidate();   // holding Modify: the new timeline is written now
  // the order the person's units act in, for next turn's first pick (ACT)
  if (S.req && (S.req.kind === "move_order" || S.req.kind === "movement")) actNote("move", S.req.kind === "move_order" ? answer.unit : S.req.unit);
  if (S.req && (S.req.fo || S.req.kind === "fire_order" || (S.req.kind === "target" && !S.req.secondary))) actNote("fire", answer.unit != null ? answer.unit : S.req.unit);
  const seq = S.seq; if (S.req && S.req.unit != null && phaseKey() !== "move") UI.done.add(S.req.unit);
  S.req = null; S.decl = null; S.pv = null; S.fire = null; S.phys = null; ask(""); redraw();
  const r = await api("play_answer", { seq, answer });
  if (r.error) toast(r.error); else saveSoon();
  loop();
}
async function loop() {
  if (PB.watch && !PB.awaiting) { PB.awaiting = true; pbAwaitEnd(); }
  while (!S.over) {
    let p; try { p = await api("play_poll", { wait_ms: 20000, feed_from: PB.got }); } catch (e) { setPhase("connection lost"); await new Promise((r) => setTimeout(r, 1500)); continue; }
    // the engine stopping comes with an `error` too: it is taken first, or it would read as an ordinary error and nothing would be kept
    if (p.error && p.state !== "failed") { setPhase("error"); ask(`<div class="err">${esc(p.error)}</div>`); return; }
    // SPECTATOR PLAYBACK: the other team's moves and attacks since the last poll are shown one at a time before the question or the end (play_playback.js)
    if (p.feed && !PB.jumped) await pbTake(p);
    if (PB.jumped) { pbShowEnd(); return; }
    if (p.state === "done" && PB.watch) { S.log = []; S.shown = []; S.queue = []; S.fresh = []; }   // a watched battle: the end's log is the whole battle's, shown again from the start
    if (p.state === "waiting") continue;
    if (p.state === "failed") { gameCrashed(p.error); return; }   // after the steps above: the battle is shown up to where it stopped
    if (p.state === "done") { finish(p.end); return; }
    if (p.seq === S.seq && S.req) { await new Promise((r) => setTimeout(r, 300)); continue; }
    S.seq = p.seq;
    // P32: the first question after a saved game was played back says at which step the teams were handed over; the list this page keeps says it as an
    // ordinary `after_step` from here on (a list that still said "at the end of the replay" would hand them over again at the end of a longer one)
    if (S.takeover) {
      S.takeover = false;
      const t = await api("play_query", { query: { q: "takeover" } });
      if (t && t.takeover_at != null) SAVE.events = SAVE.events.map((e) => (e.branch && e.branch.at_resume ? { branch: { after_step: t.takeover_at, ...Object.fromEntries(Object.entries(e.branch).filter(([k]) => k !== "at_resume")) } } : e));
    }
    take(p.request); return;
  }
}
// ARE THE TWO BATTLES THE SAME? Each machine sends a fingerprint of every question it is asked (its kind, unit and every unit's state); the other
// compares it with its own for the same question number. A difference is shown at once, with what each side saw, instead of both sides waiting for
// each other forever.
const FP = { mine: new Map(), theirs: new Map() };
const hash32 = (str) => { let h = 5381; for (let i = 0; i < str.length; i++) h = (((h << 5) + h) + str.charCodeAt(i)) | 0; return h >>> 0; };
// The question number the two machines compare is the GAME's own count: a page that came back (resumed from its save) numbers its questions from 1
// again, so the number of questions already answered before it came back is added (S.seqBase, set by startOnline)
const gseq = () => S.seq + (S.seqBase || 0);
function syncCheck(r) {
  // the first question a page that came back is asked is built from the replayed save, and carries more of the state than the same question did live: it is
  // not compared (the next one is; the online return check shows both battles still end the same)
  if (S.fpSkipFirst) { S.fpSkipFirst = false; return; }
  const mine = { seq: gseq(), fp: hash32(JSON.stringify([r.kind, r.unit, r.candidates, r.units])), kind: r.kind, unit: r.unit === undefined ? null : r.unit, log: (r.log || []).length };
  FP.mine.set(gseq(), mine);
  ONL.peer.send({ t: "fp", ...mine });
  fpCompare(gseq());
}
function fpCompare(seq) {
  const a = FP.mine.get(seq), b = FP.theirs.get(seq);
  if (!a || !b || a.fp === b.fp) return;
  window.__desync = { seq, mine: a, theirs: b };
  console.error("OUT OF STEP", window.__desync);
  setPhase(`OUT OF STEP at question ${seq}`);
  ask(`<h3>The two games have drifted apart</h3><div class="msg">At question ${seq} this machine was asked <b>${esc(a.kind)}</b> (unit ${esc(a.unit)}); the other machine was asked <b>${esc(b.kind)}</b> (unit ${esc(b.unit)}). Use Menu, Save game to a file, and send the file with a note of what you did just before.</div>`);
}
// the team a question is about: its unit's, or (the move order) its first candidate's
function reqTeam(r) { const id = r.unit != null ? r.unit : (r.candidates || [])[0]; const u = (r.units || []).find((x) => x.id === id); return u ? u.team : null; }
// the online record as a file, for a bug report: what this machine sent, received and was asked, in order, with the clock
function onlineLogDownload() {
  const P = ONL.peer, d = { battlerom_online_log: 1, saved: new Date().toISOString(), role: ONL.role || null, me: S.myTeam, peer: ONL.peerName || null, state: P.state, seq: S.seq, sent: P.outbox.length, got: P.gotGame, queued: P.gameQ.length, desync: window.__desync || null, log: P.log };
  const a = document.createElement("a"); a.href = URL.createObjectURL(new Blob([JSON.stringify(d)], { type: "application/json" }));
  a.download = `online_log_${(S.myTeam || "me").replace(/[^A-Za-z0-9_.-]+/g, "_")}.json`; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 4000);
}
// the other player's question: nothing to answer here. Their queries are run (to keep the battle the same) and their answer is given to the engine.
async function remoteWait(r) {
  const seq = S.seq, who = (unit(r.unit ?? (r.candidates || [])[0]) || {}).team || "the other player";
  // when the link is lost the waiting message says so and carries the Reconnect button (2026-12-05: the Menu's Reconnect was hard to find on a phone)
  const waitMsg = (lost) => `<div class="msg">Waiting for <b>${esc(who)}</b>...${lost ? `<br><b>The connection to the other player is lost.</b>${ONL.peer.roomGone ? " The game's room has closed: host a new game and start it from this browser's saved game." : ONL.peer.autoActive ? (ONL.peer.keepTrying ? " Reconnecting by itself (up to 15 minutes; if the other player comes back later, press Reconnect)..." : " Reconnecting by itself (up to 5 minutes)...") : ""} <button class="sm" data-act="online-reconnect">Reconnect</button>` : ""}</div>`;
  let lostShown = false, lostAuto = false;
  ask(waitMsg(false)); setPhase(S.phaseText + ` · waiting for ${who}`);
  // a lost event is asked for again every 4 s (online.js `resync`; it sends only while the channel is open, so it is tried whatever the link's state says)
  const nag = setInterval(() => {
    ONL.peer.resync();
    const lost = ONL.peer.state !== "open";
    if (lost !== lostShown || (lost && lostAuto !== ONL.peer.autoActive)) { lostShown = lost; lostAuto = ONL.peer.autoActive; ask(waitMsg(lost)); }
  }, 4000);
  let refused = false;
  try { refused = (await remoteLoop(seq)) === "refused"; } finally { clearInterval(nag); }
  if (!S.over && !refused) loop();
}
async function remoteLoop(seq) {
  for (;;) {
    const ev = ONLINE_SAFE.deep(await ONL.peer.nextGame());
    ONL.peer.note("apply", { seq, ev: OnlinePeer.brief(ev.q !== undefined ? { q: ev.q } : { a: ev.a }) });
    if (S.over) return;
    REMOTE_APPLY = true;
    let r = null;
    try {
      if (ev.q !== undefined) { r = await api("play_query", { query: ev.q }); if (!(r && r.error)) { S.recvApplied = (S.recvApplied || 0) + 1; continue; } }
      else if (ev.a !== undefined) {
        if (SAVE.setup) SAVE.events.push({ answer: ev.a }); S.req = null;
        r = await api("play_answer", { seq, answer: ev.a });
        if (r && r.error) { if (SAVE.setup) SAVE.events.pop(); }
        else { S.recvApplied = (S.recvApplied || 0) + 1; saveSoon(); break; }
      }
    } finally { REMOTE_APPLY = false; }
    // this machine's engine refused the other player's move (code review S8): stop here and say so, instead of carrying on and
    // finding out later as a confusing OUT OF STEP
    if (r && r.error) {
      window.__desync = { seq: gseq(), refused: ev, error: r.error };
      console.error("REMOTE MOVE REFUSED", window.__desync);
      setPhase(`OUT OF STEP at question ${gseq()}`);
      ask(`<h3>The other player's move could not be applied here</h3><div class="msg">At question ${gseq()} this machine's engine refused it: ${esc(r.error)}. Use Menu, Save game to a file, and send the file with a note of what you did just before.</div>`);
      return "refused";
    }
  }
}
const HANDLERS = {};
// WHAT A PAGE KNOWS OF THE BOARD (play_session.rs `board_state`): every question brings it, and so does each step fed to a page that only watches
// (play_playback.js `pbApply`), so a watched battle shows what a player's page does (the owner, 2026-12-17). `part`: a fed step's "units" holds only the
// units it changed; the rest stay as they were
function takeBoard(r, part) {
  if (part) { const by = new Map(r.units.map((u) => [u.id, u])); S.units = S.units.map((u) => by.get(u.id) || u); } else S.units = r.units;
  if (r.effects) { S.effects = r.effects; MV.setEffects(r.effects); }   // fire, mines, smoke on the ground
  // A marker stays until its shell LANDS on the page (the owner, 2026-12-21: "The artillery targeted at this hex icon disappeared at the start of the firing phase. I'd
  // leave it up until the attack lands"): the engine lands the shots at the start of the phase, the explosion plays at its end, and the list a question brings no longer
  // names them, so a marker the new list leaves out is kept (`landing`) until its blast plays (play_playback.js `pbBlast`)
  if (r.kind === "move_order" || r.kind === "movement") S.strikes = (S.strikes || []).filter((k) => !k.landing);   // a shell with no blast to play (off the board) leaves with the phase
  if (r.strikes) S.strikes = [...r.strikes, ...(S.strikes || []).filter((k) => !r.strikes.some((n) => n.hex === k.hex && n.weapon === k.weapon && n.by === k.by)).map((k) => ({ ...k, landing: true }))];   // this player's own distant shots in flight (only a question names them, and only to the team asked: play_session.rs)
  for (const u of S.units) { // first sight of a unit: its full armour, structure and slot names (for the bars and the criticals tab)
    if (!S.maxLoc[u.id]) S.maxLoc[u.id] = JSON.parse(JSON.stringify(u.locs || {}));
    if (u.crit_names) S.critNames[u.id] = u.crit_names;
    if (u.weapons) S.wlist[u.id] = u.weapons;
  }
}
// the units' full armour, structure and hit points from a battle's record (its "mechs"): a page whose first sight of them is not the battle's start (a replay, a watched battle,
// a finished one shown again) took the damaged unit for a whole one, and its bars and percentages read 100%
function fullFrom(rec) { for (const u of S.units) { const m = rec && rec.mechs && rec.mechs[u.name]; if (m) { S.maxLoc[u.id] = JSON.parse(JSON.stringify(m.max || {})); S.max[u.id] = { hp: Math.max(1, m.max_hp || 0) }; } } }
function take(r) {
  if (ONL) { syncCheck(r); ONL.peer.note("ask", { seq: S.seq, kind: r.kind, unit: r.unit === undefined ? null : r.unit, team: reqTeam(r), mine: reqTeam(r) === S.myTeam }); }
  const rem = !!(ONL && reqTeam(r) !== S.myTeam);   // a question about the other player's team: shown read-only while their answer comes over the connection
  if (typeof TT !== "undefined") TT.refreshIfStale();
  if (SAVE.setup) {
    // a MARK for time travel: this question's place in the list, and where the game was (turn, phase, unit)
    const tn = (S.log.map((l) => /=== TURN (\d+)/.exec(l)).filter(Boolean).pop() || [])[1];
    const ph = { move: "Move", fire: "Fire", phys: "Physical", end: "Heat" }[phaseKey_(r.kind, r)];
    SAVE.marks.push({ at: SAVE.events.length, turn: tn ? +tn : 0, label: `${tn ? "Turn " + tn + " \u00b7 " : ""}${ph} \u00b7 ${r.name || (r.kind === "move_order" ? "who moves next" : r.kind)}${r.name ? " (" + r.kind + ")" : ""}` });
    SAVE.events.push({ post: { kind: r.kind, unit: r.unit === undefined ? null : r.unit } }); saveSoon();
  }
  S.req = rem ? null : r; S.theirs = rem; takeBoard(r);
  // A TEAM THAT LOST EVERY UNIT in a game that goes on (the owner, 2026-12-02): the engine plays on until fewer than two teams stand; this person is told once
  // and can keep watching or leave (a game with one person and bots ends for them with "Battle over", so this is for games with several people)
  if (!S.over && S.myTeam && !S.outShown) { const mine = S.units.filter((u) => u.team === S.myTeam); if (mine.length && mine.every((u) => u.destroyed)) { S.outShown = true; showCard('<b>Your team is out</b><div class="msg">Every unit of your team has been destroyed. The battle goes on without you: you can keep watching, or leave.</div><div class="row"><button class="sm" data-act="lab">Leave</button></div>'); } }
  if (r.kind !== "fire_order") S.fo = null;
  if (r.kind !== "target" && r.kind !== "declaration") S.script = null;   // a plan never reaches past its own unit's fire questions
  if (r.board && !S.board) { S.board = r.board; buildMap(); S.needFocus = true; }
  if (r.log && r.log.length) feedLog(r.log);
  releaseLog(r.kind);
  const mine = unit(r.unit ?? (r.candidates || [])[0]);
  // after a meddle or a change of control the question may be another team's. TWO OR MORE HUMAN TEAMS IN ONE BROWSER (the owner, 2026-12-17: "Playing both
  // teams as a human. The engine is considering one side to be the enemy and won't show me that side's weapon tab in the wings, even though its that
  // team's turn."): "my" team is whichever human team is being asked now, so the wings, the tabs and the controls follow the acting team. Online, the
  // other team really is remote and S.myTeam stays fixed; a game with one human team never changes team, so it is untouched
  if (mine && r.kind !== "spot" && !ONL && (!S.myTeam || SAVE.human.length > 1 || (typeof TT !== "undefined" && TT.followTeam()))) S.myTeam = mine.team;
  if (r.unit != null) { if (r.unit !== S.sel) UI.view = null; S.sel = r.unit; }          // a question about another unit: the pages go back to it
  S.dest = null; S.facing = null; S.facingHand = false; S.mode = null; S.decl = null; S.pv = null; S.fire = null; S.path = null; S.rolls = null; S.attackSel = null; S.attackTarget = null; S.attackConfirm = false; S.reachIdx = null; S.mv = null; S.order = false; S.views = {}; S.way = []; S.wrIdx = null; S.backOn = false; S.backs = []; S.prone = null; S.drop = false; S.entryHow = null;
  S.booby = !!(r.booby && r.booby.armed); S.boobyOk = false; S.heatOk = false; S.standOn = false; S.standRun = false; S.aim = null; S.phys = null; UI.aimOpen = false; UI.cyc = null; UI.pickHex = null; UI.aord = []; UI.twist = null; UI.flip = false; UI.atkSel = null; ask("");
  // a new phase: its done marks and its committed attacks start again
  const pk = phaseKey(); if (pk !== UI.phase) { UI.phase = pk; UI.done.clear(); UI.mine = []; if (!UI.wide) UI.wing = { L: 0, R: 0 }; }
  if (r.error && !rem) toast(r.error);
  const turn = (S.log.map((l) => /=== TURN (\d+)/.exec(l)).filter(Boolean).pop() || [])[1];
  const PH = { deploy: "Deployment", move_order: "Movement", movement: "Movement", stand_up: "Movement", boost: "Movement", jump_boost: "Movement", spot: "Ranged attacks", tag: "TAG", device: "TAG: devices", homing: "Ranged attacks", fire_order: "Ranged attacks", target: "Ranged attacks", declaration: "Ranged attacks", physical: "Physical attacks", end_phase: "Heat" };
  setPhase(r.kind === "deploy" ? "Deployment" : `Turn ${turn || "?"} · ${PH[r.kind] || ({ fire: "Ranged attacks", phys: "Physical attacks", end: "Heat" }[phaseKey_(r.kind, r)]) || r.kind}${rem ? "" : turnStatus()}`);
  if (Array.isArray(r.declared)) {
    // SECRET DECLARATIONS (house rule, the owner 2026-12-12; Batch 5): until every attack of the phase is declared a player sees only their own team's. It hides the
    // data from the page, it does not seal it: a modified page could read the other player's answer (paranoia check F7; true commit-then-reveal needs an engine
    // that can declare both sides before either is applied)
    const mineOnly = (x) => !r.secret || ((unit(x.a) || {}).team === S.myTeam);
    syncDeclared(r.declared.filter(mineOnly), (r.hex_declared || []).filter(mineOnly));
  }
  if (rem) remoteWait(r); else HANDLERS[r.kind](r);
  redraw();
  if (typeof TT !== "undefined") TT.afterTake();
  if (S.needFocus && r.kind !== "deploy") { S.needFocus = false; const mine = S.units.filter((u) => u.team === S.myTeam && u.hex).map((u) => u.hex); if (mine.length) look(mine, 3); }
}
const errLine = (r) => (r.error ? `<div class="err">${esc(r.error)}</div>` : "");
const eq = (u) => (u && u.equipment) || {};

// ---------------------------------------------------------------- the questions
// STANDING UP IS PART OF THE MOVE (bug A2, the owner 2026-11-22; the overlay UI, the owner 2026-11-26, Section 14 G2). A prone 'Mech's move is shown
// as it would be after standing at the first try (2 MP spent; any facing is free, p.51); tapping a lit hex adds Stand up first (and says so), and
// the extra button beside the MP display is Stand up. WALK OR RUN is declared with the stand (Core pp.44, 51; the owner, 2026-12-22): the button goes
// stay prone, stand walking, stand running; a move beyond the walking MP makes it a run by itself; asked again after a failed roll or a fall, the mode
// declared before the first try is the only one left. With Stand up off, Commit says Stay prone: the arrows round the 'Mech turn it on
// the ground, 1 MP a hexside (p.51). Nothing is rolled until Commit is held; a failed roll is reported and the player decides again (G3).
HANDLERS.stand_up = (r) => {
  S.mv = null; S.prone = { facing: null }; S.standOn = false; S.standRun = false;
  UI.last = null; standPlan();
  // ASKED AGAIN (G3, the owner 2026-11-26): a stand failed, or the 'Mech fell partway through its move; say what happened and what is left
  if (r.again) {
    const tail = S.log.slice(-40), roll = tail.map((l) => /Stand attempt \d+: needs (\d+).*Rolled (\d+)/.exec(l)).filter(Boolean).pop(), fell = tail.map((l) => /fell at (\d{4})/.exec(l)).filter(Boolean).pop();
    const what = roll && tail.some((l) => /Failed to stand/.test(l)) ? `did not stand (rolled ${roll[2]}, needed ${roll[1]}) and fell` : fell ? `fell at ${fell[1]}` : "fell";
    toast(`${r.name} ${what}: the fall's damage is in the report. ${r.run} ${standModes()[0] === "Walk" ? "walking" : "running"} MP left: stand again and plan the rest, or stay prone.`);
  }
};
function drawProneArrows(layer) {
  const r = S.req, u = unit(r.unit); if (!u || !u.hex) return;
  const by = Object.fromEntries((r.prone_turns || []).map((t) => [t.facing, t]));
  arrowRing(layer, u.hex, Object.keys(by), S.prone.facing || u.facing, (f) => modeCol(by[f].mode), (f) => { S.prone.facing = S.prone.facing === f ? null : f; redraw(); });
}
// the modes the stand may still be declared in, and the one the plan declares: a run when it was picked or when the move needs it, else a walk
const standModes = () => (S.req && S.req.modes) || ["Run"];
function standDecl() {
  const ms = standModes(); if (ms.length < 2) return ms[0];
  const o = S.dest ? optNow() : null; return S.standRun || (o && o.mode === "Run") ? "Run" : "Walk";
}
const standWord = () => (standDecl() === "Walk" ? "walking" : "running");
const runQ = () => (S.standRun ? { run: true } : {});   // goes with every query about the move after the stand: a run declared outright
// the Stand up button: stay prone -> stand walking -> stand running -> stay prone (one mode left: on and off)
async function standNext() {
  if (!S.standOn) S.standOn = true;
  else if (standModes().length > 1 && standDecl() === "Walk") { S.standRun = true; await standPlan(true); }
  else { S.standOn = false; clearPlan(); await standAuto(); }
  sndPlay(S.standOn ? "toggle_on" : "toggle_off"); toast(S.standOn ? `Stand up (${S.req.tn}+), ${standWord()}` : "Stays prone"); redraw();
}
// back to the plan where the move itself says walk or run
async function standAuto() { if (!S.standRun) return; S.standRun = false; await standPlan(); }
async function standPlan(keep) {
  const r = S.req, seq = S.seq; if (!r || r.kind !== "stand_up") return;
  const v = await query({ q: "reach", unit: r.unit, ...runQ() });
  if (seq !== S.seq || !S.req || S.req.kind !== "stand_up") return;
  if (v.error || !v.view) { toast(v.error || "No move after standing can be shown: Commit stands up or stays prone."); redraw(); return; }
  const way = keep && !S.backOn && !S.backs.some((x) => x) ? S.way : [];   // the route drawn is priced again as a run (a run never backs up)
  clearPlan(); S.mv = v.view; S.mode = S.standRun || !(S.mv.standup_walk >= 0) ? "Run" : "Walk";
  if (way.length) await setWay(way);
  redraw();
}
HANDLERS.boost = (r) => {
  const u = unit(r.unit), e = eq(u), b = (e.boost || {});
  ask(`<h3>${esc(r.name)}: ${e.masc && e.supercharger ? "MASC and supercharger" : e.masc ? "MASC" : "supercharger"}</h3>${errLine(r)}<div class="msg">Next roll <b>${b.tn}+</b>. Your choice stays until you change it.</div><div class="row"><button class="${b.on ? "go" : ""}" data-act="boost" data-v="1">Use it</button><button class="${b.on ? "" : "go"}" data-act="boost" data-v="0">Not this turn</button></div>`);
};
// MECHANICAL JUMP BOOSTERS (TO:AUE p.105; engine pass 2026-11-25): jump on them this turn instead of the jets. No heat, may be used under
// water, but the 'Mech lands facing the way it took off, cannot make a Death From Above, and cannot use boosters and jets in the same turn.
HANDLERS.jump_boost = (r) => {
  const e = eq(unit(r.unit)), j = e.jump_boosters || {};
  ask(`<h3>${esc(r.name)}: mechanical jump boosters</h3>${errLine(r)}<div class="msg">Boosters: <b>${j.mp}</b> jump MP${j.jets ? ` (jets: ${j.jets})` : ""}.</div><div class="row"><button class="${j.on ? "go" : ""}" data-act="jump-boost" data-v="1">Jump on the boosters</button><button class="${j.on ? "" : "go"}" data-act="jump-boost" data-v="0">${j.jets ? "Jets / ground move" : "Not this turn"}</button></div>`);
};
// FIRE ORDER (Core p.56, Declaration Order; P21 (b), the owner 2026-12-03). It works like the Movement Phase: the side whose turn it is picks ANY of its
// units that has not declared (a tap on the unit, its placard or its team-list chip; the unit first in line is selected to begin with), looks at its
// options (the ordinary fire screen: weapons, targets, numbers), makes a plan and COMMITS it. Only the commit declares; everything before it is just
// looking, and a tap on another unit drops the plan. The engine's fire_order question carries each candidate's target data (`r.fire[id]`), so the page
// shows the unit chosen as if the engine had asked its target question, and the answer is {unit, target}: the pick and the plan's first target
// together (the rest of the plan plays on as after any target question).
const foReq = (r, id) => { const q = { ...r, ...r.fire[id], kind: "target", fo: true }; delete q.fire; return q; };
const meddleAim = (key, among) => { const id = typeof TT !== "undefined" ? TT.aim(key) : null; return id != null && among.includes(id) ? id : null; };   // the unit, or its target, that Meddle was pressed on
HANDLERS.fire_order = (r) => { const first = meddleAim("unit", r.candidates) ?? actFirst("fire", r.candidates); S.req = foReq(r, first != null ? first : r.candidates[0]); S.fo = r; HANDLERS.target(S.req); };
function foSelect(id) {
  const r = S.fo; if (!r || !S.req || !S.req.fo || !r.candidates.includes(id) || id === S.req.unit) return;
  S.script = null; S.fire = null; S.decl = null; S.pv = null; S.aim = null; UI.aimOpen = false; UI.cyc = null; UI.pickHex = null; UI.aord = []; UI.twist = null; UI.flip = false; UI.atkSel = null;
  S.req = foReq(r, id); S.sel = id; UI.view = id; UI.last = { kind: "unit", id };
  HANDLERS.target(S.req);
}
// TAG IN THE ATTACK FORMAT (the owner, 2026-12-03: "Tag is still running the question format. Fairly sure we asked to use the attack format"): no pop-up.
// The map shows the units TAG can reach (gold), the first in line is selected; a tap on another (unit, placard, chip) selects it, a tap on the
// selected one again clears it. The action bar's context button 1 flips between the 'Mech and its hex when both are possible; Commit (hold)
// designates ("TAG!", with the target and its number), or skips when nothing is selected.
S.tag = null;
const tagCand = () => (S.req && S.req.kind === "tag" && S.tag ? S.req.candidates.find((c) => c.id === S.tag.sel) || null : null);
const tagTn = (c) => (c ? (S.tag.aim === "hex" ? c.tn_hex : c.tn_mech) : null);
// a BARE hex (the owner, 2026-12-07: artillery, Thunder, cannons, or LRM 15/20 and mines on the team make an empty hex worth a TAG): the engine lists the hexes in `hexes`
const tagFree = () => (S.req && S.req.kind === "tag" && S.tag && S.tag.free ? (S.req.hexes || []).find((h) => h.hex === S.tag.free) || null : null);
function tagPick(id) {
  const c = S.req.candidates.find((x) => x.id === id); if (!c) return false;
  if (S.tag.sel === id) { S.tag.free = null; S.tag.sel = null; } else { S.tag.free = null; S.tag.sel = id; if (tagTn(c) == null) S.tag.aim = S.tag.aim === "hex" ? "mech" : "hex"; }
  chrome(); redraw(); return true;
}
// A TAP ON THE MAP in the TAG step, as in the Weapon Attack Phase (the owner, 2026-12-06: muscle memory): the first tap on a unit that can be designated
// picks it ('Mech), the next tap on the same hex aims at the HEX (when the engine gives that a number), the next goes back to the 'Mech. Returns
// false for a hex with no target in it (the tap is then the ordinary one).
function tagTap(l) {
  const c = S.req.candidates.find((x) => gnd((unit(x.id) || {}).hex) === l);
  if (!c) {
    const f = (S.req.hexes || []).find((h) => h.hex === l); if (!f) return false;
    S.tag.sel = null; S.tag.free = S.tag.free === l ? null : l; toast(S.tag.free ? `TAG the hex ${l} (${f.tn}+)` : "TAG hex put away"); chrome(); redraw(); return true;
  }
  if (S.tag.sel !== c.id) { S.tag.free = null; S.tag.sel = c.id; S.tag.aim = c.tn_mech != null ? "mech" : "hex"; toast(c.tn_hex != null && c.tn_mech != null ? `${c.name}: tap again to aim at its hex` : `${c.name}`); }
  else { const to = S.tag.aim === "hex" ? "mech" : "hex"; if ((to === "hex" ? c.tn_hex : c.tn_mech) != null) S.tag.aim = to; toast(S.tag.aim === "hex" ? `TAG the hex ${l}` : `TAG ${c.name}`); }
  chrome(); redraw(); return true;
}
// the TAG step's line: from the unit to the picked target (its hex when the hex is aimed at), with the range and the number on it
function drawTagLine(layer, r) {
  const f = tagFree(), u0 = unit(r.unit);
  if (f && u0 && u0.hex) {
    drawShotLine(layer, r.unit, "hex:" + f.hex, dist(u0.hex, f.hex));
    const s = sc(f.hex), [x, y] = at(f.hex), g = el("g", { "pointer-events": "none" }, layer); el("rect", { x: x - 16 * s, y: y - 27 * s, width: 32 * s, height: 16 * s, rx: 8 * s, fill: "#000", stroke: "#e07468", "stroke-width": 1.2 * s }, g); const tx = el("text", { x, y: y - 15 * s, "text-anchor": "middle", "font-size": 11 * s, "font-weight": 700, fill: "#fff" }, g); tx.textContent = f.tn + "+"; return;
  }
  const c = tagCand(), tn = tagTn(c), u = unit(r.unit), t = c && unit(c.id); if (!c || !u || !u.hex || !t || !t.hex) return;
  drawShotLine(layer, r.unit, S.tag.aim === "hex" ? "hex:" + t.hex : c.id, c.distance);
  if (tn != null) { const s = sc(t.hex), [x, y] = at(t.hex), g = el("g", { "pointer-events": "none" }, layer); el("rect", { x: x - 16 * s, y: y - 27 * s, width: 32 * s, height: 16 * s, rx: 8 * s, fill: "#000", stroke: "#e07468", "stroke-width": 1.2 * s }, g); const tx = el("text", { x, y: y - 15 * s, "text-anchor": "middle", "font-size": 11 * s, "font-weight": 700, fill: "#fff" }, g); tx.textContent = tn + "+"; }
}
// THE HOMING QUESTION (Core p.190; the owner, 2026-12-06: "the question format is an appropriate way to give players agency"). After the unit that fired
// homing Arrow IV rounds has committed its fire plan, each round that finds more than one TAG-designated target in reach asks which one it is
// assigned to: one question per round, in the hazard pop-up's place (the question box above Commit). One target, or none, is not asked.
HANDLERS.homing = (r) => {
  const rows = r.candidates.map((c) => `<button data-act="homing" data-t="${c.id}"${c.bare ? ` data-h="${esc(c.hex)}"` : ""}>${c.aim === "hex" ? `Hex ${esc(c.hex || "")}` : esc(c.name)} &middot; ${c.distance} hex${c.distance === 1 ? "" : "es"} away</button>`).join("");
  const left = r.of - r.number + 1;
  ask(`<div class="cfm"><h3>&#9888; ${esc(r.name)}: homing round${r.of > 1 ? ` ${r.number} of ${r.of}` : ""}</h3>${errLine(r)}<div class="msg">${esc(r.weapon)}: which TAG-designated target does this round go to?${r.of > 1 ? ` ${left} round${left === 1 ? "" : "s"} still to assign.` : ""}</div><div class="col">${rows}</div></div>`);
  look(r.candidates.map((c) => c.bare ? c.hex : (unit(c.id) || {}).hex).filter(Boolean), 3);
};
// THE TIED AMMO BINS (Core p.107; Batch 4, the owner 2026-12-13): heat sets off an explosion and several bins tie on damage value and shots left, so the
// controlling player says which one goes. Rare: two bins of the same kind and the same load.
HANDLERS.bin_tie = (r) => {
  const rows = r.bins.map((b, k) => `<button data-act="bin" data-k="${k}">${esc(b.name)} &middot; ${esc(b.loc)}</button>`).join("");
  ask(`<div class="cfm"><h3>&#9888; ${esc(r.name)}: ammunition explosion</h3>${errLine(r)}<div class="msg">Heat sets off an ammunition explosion, and these bins tie on damage and shots left. Which one explodes?</div><div class="col">${rows}</div></div>`);
};
// THE SHIELD QUESTION (Core p.195; the owner, 2026-12-12: "question pop-up for shields"): asked at the start of an attack phase when the unit has a shield
// with capacity left and its Weapons-tab shield mode is "Choose" (the default). "Automatic" raises the first arm without asking.
HANDLERS.shield = (r) => {
  const rows = r.arms.map((a) => `<button data-act="shield" data-arm="${esc(a)}">Raise the ${esc(a)} shield</button>`).join("");
  ask(`<div class="cfm"><h3>&#9888; ${esc(r.name)}: shield</h3>${errLine(r)}<div class="msg">${esc(r.phase)} attack phase: raise a shield? A raised shield covers its arm's locations (they cannot attack) and takes hits meant for them.</div><div class="col">${rows}<button data-act="shield">Keep the shield lowered</button></div></div>`);
};
// ONE THING OUT OF A LIST: an attack at close quarters, brushing a swarm off, a jam to clear. Asked only when there is something to choose.
HANDLERS.choice = (r) => {
  const head = { assault: "at close quarters", sweep: "swarmed", jam: "jammed" }[r.what] || "";
  ask(`<div class="cfm"><h3>${esc(r.name)}: ${head}</h3>${errLine(r)}<div class="msg">${esc(r.text)}</div><div class="col">${r.options.map((o, k) => `<button data-act="pick" data-k="${k}">${esc(o)}</button>`).join("")}</div></div>`);
};
// THE DEVICES STEP (the owner, 2026-12-10: chaff pods and mine dispensers are used in the TAG phase, the pods before any TAG roll; "I don't want question boxes if
// they can be avoided"). They sit on the weapons grid like the TAG does: tap a chaff box to select the pod; tap a mine dispenser's box and then a striped hex
// (or the hex first and then the boxes) to lay a minefield there; the start and end hexes of the unit's move glow with a hazard stripe. A unit with four
// dispensers can lay two in one hex and two in the other. Commit fires what is selected; with nothing selected it skips. A dispenser is used once a turn and
// holds two shots in all; a spent device greys out.
// Battle armor lays with one trooper a turn (TO:AUE p.137), each with its own kind of mine: the grid shows one dispenser, and a box beside it that steps
// through the troopers. Command-detonated mines that may be set off now have a box each (TO:AR p.177).
S.dev = null;
const devSummary = () => { const d = S.dev; if (!d) return ""; const out = []; if (d.chaff != null) out.push("chaff pod"); if (d.mines.size) out.push(`${d.mines.size} mine${d.mines.size > 1 ? "s" : ""}`); if (d.det.size) out.push(`detonate ${[...d.det].join(", ")}`); return out.join(" + "); };
HANDLERS.device = (r) => {
  S.dev = { chaff: null, mines: new Map(), sel: null, hex: r.mine_hexes.length === 1 ? r.mine_hexes[0] : null, pick: r.mines[0], det: new Set() };
  ask(""); toast(`${r.name}: tap a striped hex, then a mine dispenser (or a chaff pod), add more if you like, then hold Commit. Nothing selected: skip.`);
};
// the device boxes of the grid: each of the unit's devices (chaff, mine dispenser, booby trap), the rest of the weapons greyed
function devBoxes() {
  const r = S.req, d = S.dev; if (!r || !d) return [];
  // only the devices of this step: the booby trap and the ordinary weapons are not shown in the TAG phase (the owner, 2026-12-10)
  const boxes = (S.wlist[r.unit] || []).filter((w) => w.device === "chaff" || w.device === "mine" && (!r.suits || w.id === d.pick)).map((w) => {
    const kind = w.device, live = kind === "chaff" ? r.chaff.includes(w.id) : kind === "mine" ? r.mines.includes(w.id) : false;
    const on = kind === "chaff" ? d.chaff === w.id : kind === "mine" ? d.mines.has(w.id) : false;
    const st = !live ? "out" : on ? "on" : d.sel === w.id ? "foc" : "rdy";
    const label = kind === "chaff" ? "CHAFF" : kind === "mine" ? "MINE" : shortName(w.name);
    const extra = kind === "mine" && on ? `<span class="to">&rarr; ${esc(d.mines.get(w.id))}</span>` : kind === "mine" && w.shots_left != null ? `<span class="to">${w.shots_left}</span>` : "";
    return `<div class="wb ${st}${d.sel === w.id ? " foc" : ""}" data-act="${live && (kind === "chaff" || kind === "mine") ? "devbox" : "none"}" data-w="${w.id}" data-loc="${locOf(w)}" title="${esc(w.name)}${kind === "mine" && r.mine_kinds[w.id] ? ": " + esc(r.mine_kinds[w.id]) : ""}${live ? "" : " (used up)"}">${label}${extra}</div>`;
  });
  if (r.suits && r.mines.length > 1) boxes.push(`<div class="wb rdy" data-act="devmode" title="Which trooper lays, and what its dispenser holds">${esc(r.mine_kinds[d.pick])}</div>`);
  for (const h of r.detonate) boxes.push(`<div class="wb ${d.det.has(h) ? "on" : "rdy"}" data-act="devdet" data-v="${h}" title="Set off the command-detonated mines in ${h}">DETONATE<span class="to">${h}</span></div>`);
  return boxes;
}
// the next trooper's dispenser; a hex already chosen for the last one goes with it
function devMode() {
  const r = S.req, d = S.dev, next = r.mines[(r.mines.indexOf(d.pick) + 1) % r.mines.length], hex = d.mines.get(d.pick);
  d.mines.delete(d.pick); if (hex) d.mines.set(next, hex); if (d.sel === d.pick) d.sel = next; d.pick = next;
  chrome(); redraw();
}
function devDetonate(h) { const d = S.dev; if (!d.det.delete(h)) d.det.add(h); chrome(); redraw(); }
// a box of the grid was pressed
function devBox(id) {
  const r = S.req, d = S.dev, w = (S.wlist[r.unit] || []).find((x) => x.id === id); if (!w) return;
  if (w.device === "chaff") d.chaff = d.chaff === id ? null : id;
  else if (w.device === "mine") {
    if (d.mines.has(id)) { d.mines.delete(id); d.sel = null; }
    else if (d.hex) d.mines.set(id, d.hex);
    else { d.sel = d.sel === id ? null : id; if (d.sel) toast("Now tap a striped hex"); }
  }
  chrome(); redraw();
}
// a tap on a striped hex: the selected dispenser lays there; with none selected the hex is picked, and the next dispenser boxes go into it
function devTap(l) {
  const r = S.req; if (!r || r.kind !== "device" || !S.dev || !r.mine_hexes.includes(l)) return false;
  const d = S.dev;
  if (d.sel != null) { d.mines.set(d.sel, l); d.sel = null; d.hex = l; }
  else d.hex = d.hex === l ? null : l;
  chrome(); redraw(); return true;
}
function drawDeviceHexes(layer, r) {
  for (const l of r.mine_hexes || []) {
    const s = sc(l), pts = HP(l, 0.97), sel = S.dev && (S.dev.hex === l || [...S.dev.mines.values()].includes(l));
    el("polygon", { points: pts, fill: sel ? "#ffd400" : "none", "fill-opacity": ".18", stroke: "#111", "stroke-width": 6 * s, "pointer-events": "none" }, layer);
    const y = el("polygon", { points: pts, fill: "none", stroke: "#ffd400", "stroke-width": 6 * s, "stroke-dasharray": `${7 * s} ${7 * s}`, style: "filter:drop-shadow(0 0 5px #ffd400)", "pointer-events": "none" }, layer);
    const tt = el("title", {}, y); tt.textContent = `Mine dispenser: ${l}`;
  }
}
HANDLERS.tag = (r) => {
  const first = r.candidates[0]; S.tag = { sel: first ? first.id : null, aim: first && first.tn_mech != null ? "mech" : "hex", st: null, base: { candidates: r.candidates, hexes: r.hexes || [] } };
  ask(""); toast(`${r.name}: TAG. Tap a target, hold Commit to designate it (or with none selected to skip).`);
};
// TWIST OR FLIP BEFORE TAG (Core p.53; P34, the owner 2026-12-12): the engine lists each twist / arm flip the unit may declare first (`stances`, each with
// what it could TAG then). Amber arrows on the unit's hex, as in the fire phase: a twist arrow turns the torso, the curved arrow flips the arms; tap
// the one picked (or the body's facing) to stand as it is again. The lists the TAG step reads (`candidates`, `hexes`) become that stance's, and
// Commit sends its `twist` / `flip` with the target. Declared with the TAG, it stands for the rest of the turn (the fire phase offers no other).
function tagStance(i) {
  const r = S.req, T = S.tag; if (!r || r.kind !== "tag" || !T) return;
  T.st = i; const L = i == null ? T.base : r.stances[i];
  r.candidates = L.candidates; r.hexes = L.hexes || [];
  if (T.free && !r.hexes.some((h) => h.hex === T.free)) T.free = null;
  const c = r.candidates.find((x) => x.id === T.sel) || null;
  if (!c) { const f = r.candidates[0]; T.sel = f && !T.free ? f.id : null; T.aim = f && f.tn_mech != null ? "mech" : "hex"; }
  else if (tagTn(c) == null) T.aim = T.aim === "hex" ? "mech" : "hex";
  chrome(); redraw();
}
const tagStanceNow = () => (S.tag && S.tag.st != null && S.req && S.req.stances ? S.req.stances[S.tag.st] : null);
function tagStanceAnswer() { const s = tagStanceNow(); return !s ? {} : s.flip ? { flip: true } : { twist: s.twist }; }
function tagStanceText() { const s = tagStanceNow(); return !s ? "" : s.flip ? " · arms flipped" : ` · torso ${s.twist > 0 ? "right" : "left"}`; }
function drawTagStanceArrows(layer, r) {
  const u = unit(r.unit); if (!u || !u.hex || !S.tag || !(r.stances || []).length) return;
  const f0 = COMPASS.indexOf(u.facing), byFacing = {};
  r.stances.forEach((st, i) => { if (!st.flip) byFacing[COMPASS[(f0 + st.twist + 12) % 6]] = i; });
  const now = tagStanceNow(), cur = COMPASS[(f0 + (now && !now.flip ? now.twist : 0) + 12) % 6];
  const reach = (st) => st.candidates.length + (st.hexes || []).length;
  arrowRing(layer, u.hex, [u.facing, ...Object.keys(byFacing)], cur, () => "#ffb000", (f) => {
    const i = f === u.facing ? null : byFacing[f]; tagStance(i);
    toast(i == null ? "Torso: as it stands" : `Torso twisted ${r.stances[i].twist > 0 ? "right" : "left"} for the TAG: ${reach(r.stances[i])} target${reach(r.stances[i]) === 1 ? "" : "s"} in reach`);
  }, true, () => toast(now ? (now.flip ? "Arms flipped for the TAG" : `Torso twisted ${now.twist > 0 ? "right" : "left"} for the TAG`) : "Torso: as it stands"));
  const fi = r.stances.findIndex((st) => st.flip);
  if (fi >= 0) flipArrow(layer, u, !!(now && now.flip), () => { const on = !(now && now.flip); tagStance(on ? fi : null); toast(on ? `Arms flipped for the TAG: ${reach(r.stances[fi])} target${reach(r.stances[fi]) === 1 ? "" : "s"} in reach` : "Arms: as they stand"); }, Object.keys(byFacing));
}
// THE SPOT TOGGLE (the owner, 2026-12-03: "When a spot button is pressed the target you have selected now becomes spotted. Push it again to
// unspot"). The unit firing now spots the target in view (enemy or hex) for its friends' indirect fire; the button is the action bar's context
// button (option 1) and is there only when a friend could use the spot (the preview's `spotters` count). A spotter that fires takes +1 on its own
// attacks (Core p.70): the engine puts it in the numbers at once; if weapons were already assigned, a hazard warning lists their new numbers.
// What the spot adds to a friend's indirect attack is not shown here: it is part of that friend's base number when it fires indirectly.
// A spotted target's hex carries a hazard-bar outline, as in MegaMek.
function spotCount(t) { const F = S.fire, e = F && t != null && F.pvt.get(t); return e && e.spotters != null ? e.spotters : null; }
const spotting = (u, t) => t != null && (S.spots || []).some((p) => p.spotter === u && p.target === t && !p.tag);
async function spotToggle(t) {
  const F = S.fire; if (!F) return; t = t ?? F.tcur; if (t == null) return;
  const u = F.unit, off = spotting(u, t);
  const before = new Map(); for (const [w, tg] of F.assign) { const row = ((F.pvt.get(tg) || {}).req || { weapons: [] }).weapons.find((x) => x.id === w); if (row) before.set(w, { tg, tn: row.tn, n: row.name }); }
  const r = await query({ q: "spot", spotter: u, target: off ? null : t, fires: true }); if (S.fire !== F) return;
  if (r.error) { toast(r.error); return; }
  S.spots = r.spots || [];
  await refreshPreview(false);
  const who = (unit(u) || {}).name || "", tn = (tgtOf(t) || {}).name || "";
  if (!off && before.size) {
    const lines = [...before].map(([w, b]) => { const row = ((F.pvt.get(b.tg) || {}).req || { weapons: [] }).weapons.find((x) => x.id === w) || {}; return `<div>${esc(b.n)}: ${b.tn ?? "-"}+ &rarr; <b>${row.tn ?? "-"}+</b></div>`; }).join("");
    ask(`<div class="cfm"><h3>&#9888; ${esc(who)} spots ${esc(tn)}</h3><div class="msg">Its weapons already assigned now need:</div>${lines}<div class="row"><button class="go" data-act="spot-ok">OK</button><button data-act="spot" data-t="${t}">Unspot</button></div></div>`);
  } else toast(off ? `${who} no longer spots ${tn}` : `${who} spots ${tn}`);
  chrome(); redraw();
}
// THE MARKERS OF A PLAYER'S OWN DISTANT SHOTS (the owner, 2026-12-20: "Add the markers"): a shot announced last turn lands in the next Ranged Attack Phase, and its
// target hex is secret from the other side (Core p.182), so only this player's map shows it: a cyan reticle on the hex, with who fired it and when it lands.
// The list comes with the questions put to this player (play_session.rs `strikes`); no other page, watcher or log is told.
S.strikes = [];
function drawStrikes(layer) {
  for (const k of S.strikes || []) {
    const [cx, cy] = at(k.hex, 0); if (cx == null) continue;
    const s = sc(k.hex), pts = HP(k.hex, 0.9), r = 16 * s;
    el("polygon", { points: pts, fill: "#4cc9f0", "fill-opacity": ".12", stroke: "#4cc9f0", "stroke-width": 3 * s, "stroke-dasharray": `${5 * s} ${4 * s}`, "pointer-events": "none" }, layer);
    el("circle", { cx, cy, r, fill: "none", stroke: "#4cc9f0", "stroke-width": 2.5 * s, "pointer-events": "none" }, layer);
    for (const [dx, dy] of [[-1, 0], [1, 0], [0, -1], [0, 1]]) el("line", { x1: cx + dx * r * 0.45, y1: cy + dy * r * 0.45, x2: cx + dx * r * 1.45, y2: cy + dy * r * 1.45, stroke: "#4cc9f0", "stroke-width": 2.5 * s, "pointer-events": "none" }, layer);
    const t = el("title", {}, layer.lastChild); t.textContent = `${k.by}'s ${k.weapon}: lands on hex ${k.hex} ${k.landing ? "now" : "in turn " + k.lands}`;
  }
}
// the hazard bar: a black and yellow striped outline round the hex of each spotted target
function drawSpots(layer) {
  for (const p of S.spots || []) {
    const t = tgtOf(p.target); if (!t || !t.hex) continue;
    const s = sc(t.hex), pts = HP(t.hex, 0.97);
    el("polygon", { points: pts, fill: "none", stroke: "#111", "stroke-width": 4.5 * s, "pointer-events": "none" }, layer);
    const y = el("polygon", { points: pts, fill: "none", stroke: "#ffd400", "stroke-width": 4.5 * s, "stroke-dasharray": `${6 * s} ${6 * s}`, "pointer-events": "none" }, layer);
    const tt = el("title", {}, y); tt.textContent = `${p.name} spots ${p.target_name}${p.tag ? " (TAG)" : ""}`;
  }
}
function drawPickTargets(layer) {
  for (const c of (S.req.candidates || [])) { const u = unit(c.id); if (!u || !u.hex) continue; el("polygon", { points: HP(u.hex, 0.95), fill: "#dba94a", "fill-opacity": ".2", stroke: "#dba94a", "stroke-width": 2.5 * sc(u.hex), "pointer-events": "none" }, layer); }
}

// ---- movement (also the planning done while choosing which unit moves, and placing units before turn 1)
// S.mv is the movement view being shown: the movement question itself, or, in the move_order question, the view of whichever
// candidate is selected (fetched with the "reach" query), so the player can look over every unit before moving one.
// JUMP TOGGLE (Section 24 item 1, the owner 2026-11-24: "Jump toggle in the movement tracker in the lower left of the screen"; "The chosen option
// is remembered from one turn to the next"): for a unit with jump MP, on = only the jumps are lit, off = only walking and running.
S.jumpPref = {};
const jumpOn = () => !!(S.mv && S.mv.jump > 0 && S.jumpPref[S.mv.unit]);
function reachIndex(r) {
  const filter = r === S.mv && S.mv.jump > 0 && !standing(), j = jumpOn();
  const byHex = {}; for (const o of r.options) { if (filter && (o.mode === "Jump") !== j) continue; (byHex[o.hex] = byHex[o.hex] || []).push(o); } return byHex;
}
const moving = () => !!S.mv && !!S.req && (S.req.kind === "movement" || S.req.kind === "move_order" || S.req.kind === "stand_up");
const standing = () => !!S.req && S.req.kind === "stand_up";
// THE LIT HEXES. Made cheap, because in the 3D view they are drawn again with every camera frame (2026-12-19, the owner's recording: 439 and 701 marks in the
// busiest windows, `drawMap` 43 to 121 ms while a movement question waited, and the slow draws made the automatic 3D quality step down). The cause was one
// element per hex per job (a fill for each mode, a line for each border side, a transparent polygon with its own listener), each made with
// createElementNS and setAttribute and all of them thrown away on the next frame. Now: hexes off the screen are left out; each mode's fills are ONE path,
// its border lines one path per line width (a hex's width follows its scale, so the widths are grouped in steps of 0.1); the whole layer is built as one
// piece of markup; and the tap on a lit hex is taken by ONE listener on the map (play_map.js, `data-reach`), not one per hex. The marks look the same.
function drawReach(layer) {
  S.reachIdx = S.reachIdx || reachIndex(S.mv);
  const idx = usesWay() ? S.wrIdx : S.reachIdx;
  const vb = svg.viewBox.baseVal, W = vb.width, H = vb.height;
  const flat = !MV.is3d();   // the flat view: its hexes are in board units, and all are kept
  const seen = (h) => { if (flat) return true; const [x, y] = P(h, 0, 0); return x > -90 && y > -90 && x < W + 90 && y < H + 90; };   // a hex that is on the screen (or just off it)
  const shown = new Map(); const on = (h) => { let v = shown.get(h); if (v === undefined) shown.set(h, (v = seen(h))); return v; };
  const sets = { Walk: new Set(), Run: new Set(), Jump: new Set() }, boosted = new Set();
  for (const [h, os] of Object.entries(idx)) {
    if (!on(h)) continue;
    for (const o of os) if (sets[o.mode]) sets[o.mode].add(h);
    // hexes only MASC / a supercharger reach (every way there is a boosted Run): tinted orange (the owner, 2026-12-01)
    if (os.length && os.every((o) => (o.boost || 0) > 0)) boosted.add(h);
  }
  const outline = new Map();   // a hex's outline path, made once for the modes it is lit in (a Walk hex is a Run hex too)
  const shape = (hs, k) => { let d = ""; for (const h of hs) { let o = outline.get(h); if (o === undefined) outline.set(h, (o = "M" + HP(h, k).trim().split(/\s+/).join("L") + "Z")); d += o; } return d; };
  let html = "";
  if (boosted.size) html += `<path d="${shape(boosted, 0.96)}" fill="${boostCol()}" fill-opacity=".34" pointer-events="none"/>`;
  for (const mode of ["Jump", "Run", "Walk"]) {
    if (!sets[mode].size) continue;
    const col = modeCol(mode);
    html += `<path d="${shape(sets[mode], 0.96)}" fill="${col}" fill-opacity="${mode === "Walk" ? ".22" : ".14"}" pointer-events="none"/>`;
    const byWidth = new Map();   // line width step -> the path of the border sides of that width
    for (const h of sets[mode]) { // only the outer border of each mode's reach (MegaMek's look)
      const s = Math.max(0.1, Math.round(lsc(h) * 10) / 10);
      neighbours(h).forEach((n, i) => {
        if (sets[mode].has(n) || sets[mode].has(n + "i")) return;
        const a = Math.PI / 3 * i, b2 = Math.PI / 3 * (i + 1), [x1, y1] = P(h, Math.cos(a), Math.sin(a)), [x2, y2] = P(h, Math.cos(b2), Math.sin(b2));
        byWidth.set(s, (byWidth.get(s) || "") + `M${x1.toFixed(1)},${y1.toFixed(1)}L${x2.toFixed(1)},${y2.toFixed(1)}`);
      });
    }
    for (const [s, d] of byWidth) html += `<path d="${d}" fill="none" stroke="${col}" stroke-width="${2.4 * s}" stroke-dasharray="${modeDash(mode, s)}" pointer-events="none"/>`;
  }
  // the lit hexes that take the tap, near ones last (on top)
  for (const h of MV.order(Object.keys(idx).filter(on))) html += `<polygon points="${HP(h)}" fill="transparent" data-reach="${h}" style="cursor:pointer"/>`;
  layer.insertAdjacentHTML("beforeend", html);
}
// the unit being moved: its walking / running / jumping MP
// (after a stand: what is left of them once the attempt has taken its 2)
const mvBudget = (mode) => (mode === "Jump" ? S.mv.jump : S.mv.standup_mp != null ? (mode === "Walk" ? Math.max(0, S.mv.standup_walk) : S.mv.standup_mp) : mode === "Run" ? S.mv.run : S.mv.walk);
// the MP of a ground move with nothing picked yet: the running MP; after a stand those of the mode declared
const mvGround = () => mvBudget(S.mv.standup_mp == null ? "Run" : standing() ? standDecl() : S.mv.standup_walk >= S.mv.standup_mp ? "Walk" : "Run");
// may the mover back up: walking points only (Core p.51), so not in a jump and not after a stand declared a run
const canBack = () => !!S.mv && !S.mv.entry && !jumpOn() && (S.mv.standup_mp != null ? S.mv.standup_walk : S.mv.walk) > 0;
// the question's own movement view; in move_order, the view of the unit chosen from the candidates
HANDLERS.movement = (r) => {
  S.sel = r.unit; S.mv = r; S.order = false; S.reachIdx = null;
  moveIntro(); PT.resume();
};
HANDLERS.move_order = (r) => {
  S.order = true; S.cands = r.candidates; S.views = S.views || {};
  const first = meddleAim("unit", r.candidates) ?? actFirst("move", r.candidates);
  if (first != null) S.sel = first; else if (!r.candidates.includes(S.sel)) S.sel = r.candidates[0];
  selectMover(S.sel);
};
// ACTIVATION ORDER (the owner, 2026-12-16: "Activation sequence should go in the same order as was declared last turn ... So if I moved the atlas then
// the Griffen this turn, next turn should start with the atlas. If I switch to the griffen then the turn after that it would start with the griffen.
// The same logic applies to the Firing phase, tracked separately"). The page notes the order the person's units moved, and declared fire, each turn;
// at the next turn's who-goes-next questions the unit selected to begin with is the first of the candidates in last turn's order (a unit that did
// not act last turn comes after). With no last turn to go by, the old default stands.
const ACT = { move: { turn: -1, now: [], last: [] }, fire: { turn: -1, now: [], last: [] } };
function actTurn() { return +((S.log.map((l) => /=== TURN (\d+)/.exec(l)).filter(Boolean).pop() || [])[1] || 0); }
function actRoll(ph) { const a = ACT[ph], t = actTurn(); if (t !== a.turn) { if (a.now.length) a.last = a.now; a.now = []; a.turn = t; } return a; }
function actNote(ph, id) { if (id == null) return; const a = actRoll(ph); if (!a.now.includes(id)) a.now.push(id); }
function actFirst(ph, cands) {
  const a = actRoll(ph), at = (id) => { const i = a.last.indexOf(id); return i < 0 ? Infinity : i; };
  if (!a.last.length || !cands || !cands.length) return null;
  return cands.slice().sort((x, y) => at(x) - at(y))[0];
}
async function selectMover(id) {
  const mu = unit(id); if (mu && mu.hex) MV.centreOn(mu.hex);      // the selected unit becomes the centre of the view (the owner, 2026-12-05)
  S.sel = id; S.dest = null; S.path = null; S.rolls = null; S.attackSel = null; S.attackTarget = null; S.attackConfirm = false; S.reachIdx = null; S.way = []; S.wrIdx = null; S.backOn = false; S.backs = []; S.entryHow = null;
  const seq = S.seq;
  let v = S.views[id];
  if (!v || v.seq !== seq) {
    S.mv = null; redraw();
    const r = await query({ q: "reach", unit: id });
    if (seq !== S.seq || !S.req || S.req.kind !== "move_order") return;
    v = S.views[id] = { seq, error: r.error, view: r.view, stand: r.stand || null };
  }
  if (S.sel !== id) return;
  S.pstand = v.stand || null;   // a prone unit: its move is planned as if it stood (the number the stand needs)
  S.mv = v.view || null; S.reachIdx = null; moveIntro(v.error); redraw();
}
// the plan starts empty: the lit hexes and the arrows are the choices, the action buttons say what holding Commit does (Section 14, F)
function moveIntro(unavailable) { if (unavailable) toast(unavailable); }
// WAYPOINTS: each tap inside the lit range adds a waypoint and the range re-lights from there with the points left; the last tap is the
// destination. The unit WALKS THE ROUTE AS DRAWN (the owner, 2026-11-24, replacing the 2026-11-22 ruling): the cheapest way to each waypoint
// in turn, then the turns to the chosen facing. The cost, mode, hexes moved, TMM, heat, piloting rolls and terrain damage shown are those
// of that route, and the answer carries the waypoints so the engine walks the same one (`drawn_route.rs`), rolling each piloting skill
// roll and taking each hazard where the route puts it. A route round a hazard therefore avoids it.
const enrich = (o) => { const e = ((S.reachIdx || {})[o.hex] || []).find((x) => x.facing === o.facing && x.mode === o.mode) || ((S.reachIdx || {})[o.hex] || [])[0] || {}; return { tmm: 0, hexes: 0, heat: 0, ...e, ...o }; };
// BACK UP (the owner, 2026-11-27: "a Back up movement action is missing in the inspector"): while it is on, the lit hexes are those the unit can back
// into (backward steps cost walking points only, Core p.51) and each waypoint drawn is a leg that may back up. The route goes by waypoints either way.
const usesWay = () => S.way.length > 0 || S.backOn;
async function refreshBack() {
  if (S.way.length) { await setWay(S.way); return; }
  S.dest = null; S.path = null; S.rolls = null;
  if (S.backOn) {
    const seq = S.seq, r = await query({ q: "way", unit: S.mv.unit, waypoints: [], backs: [], back_reach: true, ...runQ() });
    if (seq !== S.seq || !S.req) return;
    if (r.error) { toast(r.error); S.backOn = false; S.wrIdx = null; } else S.wrIdx = reachIndex({ options: r.reach.map(enrich) });
  } else S.wrIdx = null;
  redraw();
}
async function setWay(way, fresh) {
  const backs = way.map((_, i) => (i < S.backs.length ? S.backs[i] : S.backOn));
  const seq = S.seq, r = await query({ q: "way", unit: S.mv.unit, waypoints: way, backs, back_reach: S.backOn, ...runQ() });
  if (seq !== S.seq || !S.req) return false;
  if (r.error) { toast(r.error); return false; }
  S.way = way; S.backs = backs; S.wrIdx = reachIndex({ options: r.reach.map(enrich) }); S.attackSel = null;
  S.path = r.legs.map((l, i, a) => ({ ...l, k: i && a[i - 1].hex === l.hex ? "turn" : "forward" }));
  S.dest = way[way.length - 1];
  const os = S.wrIdx[S.dest] || [], cheapest = os.reduce((a, b) => (a.mp <= b.mp ? a : b), os[0]);
  if (!cheapest) return false;
  if (fresh || !os.some((o) => o.mode === S.mode)) S.mode = cheapest.mode;
  const same = os.filter((o) => o.mode === S.mode), cur = unit(S.mv.unit);
  S.facing = naturalFacing(same, cur);
  const o = optNow(); if (o && o.legs) S.path = o.legs.map((l, i, a) => ({ ...l, k: i && a[i - 1].hex === l.hex ? "turn" : "forward" }));   // that facing's own route (bug B2)
  redraw();
  return true;
}
async function pickDest(h) {
  if (!S.mv) return;
  const lying = standing() && !S.standOn; if (lying) S.standOn = true;
  const said = () => { if (lying) toast(`Stand up added (${S.req.tn}+), ${standWord()}`); };
  S.reachIdx = S.reachIdx || reachIndex(S.mv);
  const idx = usesWay() ? S.wrIdx : S.reachIdx, os = idx && idx[h]; if (!os) return;
  if (PT.climbs()) MV.centreOn(h);   // its up / down arrows stand by the destination: keep them in view
  // a unit walking on from its edge draws a route like any other move (the owner, 2026-12-10: walking on is the default); the engine finds the edge hex
  const canWay = os.some((o) => o.mode !== "Jump");
  S.entryHow = null;
  if (!usesWay() && os.every((o) => o.careful)) { setCareful(os[0]); redraw(); return; }   // too strong to force: with care or not at all
  if (!usesWay() && !canWay) {   // a jump: the destination alone, by the shortest path (the owner, 2026-12-13: for now)
    const cheapest = os.reduce((a, b) => (a.mp <= b.mp ? a : b));
    S.dest = h; S.mode = cheapest.mode; S.attackSel = null;
    const same = os.filter((o) => o.mode === S.mode), cur = unit(S.mv.unit);
    S.facing = naturalFacing(same, cur);
    redraw(); loadPath(); return;
  }
  if (S.way.length && S.way[S.way.length - 1] === h && !S.backOn) return;
  // a hex the route finder lights because the unit can BACK into it, tapped with Back up off (the owner, 2026-12-07: "it shows hexes reachable using
  // backwards movement, but won't let you actually get to them"): the plan is tried forward first; if that finds no way there, Back up is switched on and it is tried again
  const keep = { way: S.way, backs: S.backs, dest: S.dest, path: S.path, wrIdx: S.wrIdx, mode: S.mode, facing: S.facing }, undo = () => Object.assign(S, { way: keep.way, backs: keep.backs, dest: keep.dest, path: keep.path, wrIdx: keep.wrIdx, mode: keep.mode, facing: keep.facing });
  if (await setWay([...S.way, h])) { said(); return; }
  if (S.backOn || !canBack()) return;
  undo(); S.backOn = true;
  if (await setWay([...S.way, h])) { toast("Backing up to that hex (Back up is on)"); chrome(); return; }
  undo(); S.backOn = false; redraw();
}
// the facing a move ends in unless the player turns it: the one the walk itself arrives in (the cheapest, no extra turn), not the facing the
// unit started with (the owner, 2026-11-27). A facing the player chose by hand (S.facingHand) is kept while it is still possible there.
function naturalFacing(same, cur) {
  if (S.facingHand && same.some((o) => o.facing === S.facing)) return S.facing;
  return same.reduce((a, o) => (o.mp < a.mp ? o : a), same.find((o) => cur && o.facing === cur.facing) || same[0]).facing;
}
const destOpts = () => (usesWay() ? (S.wrIdx || {})[S.dest] : (S.reachIdx || {})[S.dest]) || [];
// HOW THE MOVE GOES INTO A BUILDING (CORE_BUILDINGS; Core pp.132-133): forced (null), "careful" (its whole move, straight ahead: the engine's one `careful` option)
// or "smash" (the forced entry fails on purpose, to bring the building down). A button beside Commit steps through what this plan allows (play_panels.js).
const carefulNow = () => (S.mv && S.mv.careful && S.dest === S.mv.careful.hex && S.way.length < 2 && !S.backOn ? S.mv.careful : null);
const isCareful = () => S.entryHow === "careful" && !!carefulNow();
const intoBuilding = () => !!S.mv && !S.attackSel && !jumpOn() && (S.path || []).some((p) => isIn(p.hex) && p.k !== "turn");
function setCareful(c) {
  S.entryHow = "careful"; S.dest = c.hex; S.mode = c.mode; S.facing = c.facing; S.facingHand = false; S.attackSel = null; S.way = []; S.wrIdx = null; S.backs = [];
  S.path = [{ k: "forward", hex: c.hex, mp: c.mp }]; S.rolls = [];
}
async function stepEntry() {
  const c = carefulNow(), forced = ((S.reachIdx || {})[S.dest] || []).some((o) => !o.careful), how = S.entryHow || "forced";
  const all = [...(forced || !c ? ["forced", "smash"] : []), ...(c ? ["careful"] : [])], to = all[(all.indexOf(how) + 1) % all.length];
  if (to === how) return;
  if (to === "careful") { setCareful(c); redraw(); return; }
  if (how === "careful") { const h = S.dest; S.dest = null; S.entryHow = null; await pickDest(h); }
  S.entryHow = to === "smash" ? "smash" : null; redraw();
}
const optNow = () => (isCareful() ? carefulNow() : null) || destOpts().find((o) => o.mode === S.mode && o.facing === S.facing);
async function loadPath() {
  if (usesWay() && !S.attackSel && S.way.length) {             // the route through the waypoints is already drawn,
    // unless the facing picked at the last waypoint arrives by a route of its own (bug B2, the owner 2026-12-07: back, turn, back instead of
    // a back-lateral shift): the way query gives each facing there its legs
    const o = S.dest === S.way[S.way.length - 1] && optNow();
    if (o && o.legs) { S.path = o.legs.map((l, i, a) => ({ ...l, k: i && a[i - 1].hex === l.hex ? "turn" : "forward" })); redraw(); }
    return;
  }
  const seq = S.seq; let q;
  S.drawnMp = null;
  if (S.attackSel && S.way.length) {   // a charge drawn through waypoints: the way query prices the whole walk plus the charge step
    const w = await query({ q: "way", unit: S.mv.unit, waypoints: S.way, backs: S.backs, back_reach: S.backOn, rolls: true, attack: S.attackSel });
    if (seq !== S.seq || !S.req) return;
    if (w.error) { toast(w.error); S.way = []; S.backs = []; S.wrIdx = null; S.backOn = false; loadPath(); return; }
    S.path = w.legs.map((l, i, a) => ({ ...l, k: i && a[i - 1].hex === l.hex ? "turn" : "forward" })); S.rolls = w.rolls || []; S.drawnMp = w.mp; redraw(); return;
  }
  if (S.attackSel) q = { q: "path", unit: S.mv.unit, attack: S.attackSel };
  else if (S.dest) q = { q: "path", unit: S.mv.unit, hex: S.dest, facing: S.facing, mode: S.mode, ...runQ() };
  else { S.path = null; S.rolls = null; return; }
  const r = await query(q);
  if (seq !== S.seq || !S.req) return;
  S.path = r.path || null; S.rolls = r.rolls || []; redraw();
}
function drawPath(layer) {
  if (!S.path || !S.path.length) return;
  const u = unit(S.mv.unit), black = !!S.attackSel && !S.attackConfirm, col = black ? "#000" : modeCol(S.attackSel ? S.attackSel.mode : S.mode);
  const pt = [u && u.hex ? at(u.hex) : null, ...S.path.map((s) => at(s.hex))].filter(Boolean), s0 = u && u.hex ? lsc(u.hex) : 1;
  el("polyline", { points: pt.map((p) => p.join(",")).join(" "), fill: "none", stroke: black ? "#fff" : "#000", "stroke-width": 7 * s0, "stroke-opacity": ".55", "pointer-events": "none" }, layer);
  el("polyline", { points: pt.map((p) => p.join(",")).join(" "), fill: "none", stroke: col, "stroke-width": 3.5 * s0, "stroke-dasharray": modeDash(S.mode, s0), "pointer-events": "none" }, layer);
  S.path.forEach((st, i) => { if (st.k === "turn") return; const s = sc(st.hex), [x, y] = at(st.hex); const t = el("text", { x, y: y - 10 * s, "text-anchor": "middle", "font-size": 9 * s, "font-weight": 700, fill: "#fff", stroke: "#000", "stroke-width": 2.5 * s, "paint-order": "stroke", "pointer-events": "none" }, layer); t.textContent = st.mp; });
}
function drawWayMarks(layer) {
  S.way.forEach((h, i) => { const s = sc(h), [x, y] = P(h, -0.5, -0.5); el("circle", { cx: x, cy: y, r: 9 * s, fill: "#fff", stroke: "#000", "stroke-width": 1.5 * s, "pointer-events": "none" }, layer); const t = el("text", { x, y: y + 3.5 * s, "text-anchor": "middle", "font-size": 11 * s, "font-weight": 700, fill: "#000", "pointer-events": "none" }, layer); t.textContent = i + 1; });
}
// THE GHOST (the owner, 2026-12-01: "When placing waypoints a ghost version of the unit should preview at that location in the currently selected facing"):
// a see-through copy of the moving unit on the chosen destination (else the last waypoint), turned the way the unit would end. The flat map draws it
// here; the tabletop view gets it as one more entry of its unit list (syncTabletop, `ghost: true`).
function ghostSpot() {
  if (!moving() || !S.mv) return null;
  const u = unit(S.mv.unit || S.sel); if (!u || !u.hex) return null;
  const hex = S.dest || (S.way && S.way.length ? S.way[S.way.length - 1] : null); if (!hex || hex === u.hex) return null;
  return { u, hex, facing: S.facing || u.facing };
}
function drawGhost(layer) {
  const g = ghostSpot(); if (!g || MV.is3d()) return;
  const [x, y] = at(g.hex), col = teamColour(g.u), grp = el("g", { opacity: ".55", "pointer-events": "none" }, layer);
  el("polygon", { points: pts(x, y, 0.8), fill: col, "fill-opacity": ".5", stroke: col, "stroke-width": 1.8, "stroke-dasharray": "5 4" }, grp);
  const pic = (loadSprites(), PT.pic(g.u) ?? spriteHref(g.u.mech || g.u.name)), w = R * 1.6, h = w * 72 / 84;
  if (pic) el("image", { href: pic, x: x - w / 2, y: y - h / 2, width: w, height: h, transform: `rotate(${SPRITE_FACE[g.facing] || 0} ${x} ${y})` }, grp);
  else { const d = DIR[g.facing] || DIR.N; el("polygon", { points: `${P(g.hex, d[0] * 0.8, d[1] * 0.8)} ${P(g.hex, d[0] * 0.3 - d[1] * 0.3, d[1] * 0.3 + d[0] * 0.3)} ${P(g.hex, d[0] * 0.3 + d[1] * 0.3, d[1] * 0.3 - d[0] * 0.3)}`, fill: "#fff" }, grp); }
}
function drawDestHex(layer) {
  if (!S.dest) return;
  el("polygon", { points: HP(S.dest, 0.98), fill: "none", stroke: modeCol(S.mode), "stroke-width": 3 * lsc(S.dest), "pointer-events": "none" }, layer);
}
// The turn arrows: a ring of triangles hugging the hex, one for each facing the unit could end in, none on the side it already faces,
// each coloured by the movement mode that facing needs. Drawn on the TOP layer with a generous tap area so that a unit standing in
// the hex a turn points at can never take the tap.
function arrowRing(layer, hex, facings, current, colourOf, onPick, grow, onNow) {
  const s = sc(hex);
  // never smaller than a thumb (P18, the owner 2026-12-01): with the camera far back the hex is a dozen pixels across, so the arrows grow with m (1 when the hex is big)
  const p0 = P(hex, 0, 0), p1 = P(hex, 1, 0), rpx = Math.hypot(p1[0] - p0[0], p1[1] - p0[1]) || 1, m = grow ? Math.max(1, Math.min(6, 38 / rpx)) : 1;   // `grow`: the torso-twist arrows only (the turn arrows keep their size; a test taps them with a real mouse)
  const shape = (d) => { const n = [-d[1], d[0]]; return { tip: P(hex, d[0] * (0.78 + 0.32 * m), d[1] * (0.78 + 0.32 * m)), c1: P(hex, d[0] * 0.78 + n[0] * 0.26 * m, d[1] * 0.78 + n[1] * 0.26 * m), c2: P(hex, d[0] * 0.78 - n[0] * 0.26 * m, d[1] * 0.78 - n[1] * 0.26 * m), tap: P(hex, d[0] * 0.95, d[1] * 0.95) }; };
  // the CURRENT facing is drawn as a black arrow among the others (the owner, 2026-11-29, P18 item 11). Where it is given `onNow` (the torso-twist rings) it
  // TAKES ITS OWN TAPS: grown on a far-back camera it reaches over the hexes in front of the unit, and a tap on it went through to the hex beneath, so two
  // taps made that empty hex the target (the owner's PC game, 2026-12-12: turns 1 to 3 each opened fire at an empty hex just ahead, with no twist sent)
  const cd = DIR[current];
  if (cd) {
    const a = shape(cd), g = el("g", onNow ? { "data-arrow-now": current, style: "cursor:pointer" } : { "data-arrow-now": current, "pointer-events": "none" }, layer);
    if (onNow) el("circle", { cx: a.tap[0], cy: a.tap[1], r: R * 0.5 * s, fill: "transparent" }, g);
    el("polygon", { points: `${a.tip} ${a.c1} ${a.c2}`, fill: "#000", stroke: "#fff", "stroke-width": 1.4 * s, "stroke-linejoin": "round" }, g);
    const t = el("title", {}, g); t.textContent = "facing now";
    if (onNow) g.addEventListener("click", (e) => { e.stopPropagation(); onNow(current); });
  }
  for (const f of facings) {
    if (f === current) continue;
    const d = DIR[f], col = colourOf(f), a = shape(d);
    const g = el("g", { "data-arrow": f, style: "cursor:pointer" }, layer);
    el("circle", { cx: a.tap[0], cy: a.tap[1], r: R * 0.5 * s, fill: "transparent" }, g);   // the tap circle keeps its size (a bigger one covered its neighbours); the grown arrow itself takes taps too
    el("polygon", { points: `${a.tip} ${a.c1} ${a.c2}`, fill: col, stroke: "#000", "stroke-width": 1.4 * s, "stroke-linejoin": "round" }, g);
    g.addEventListener("click", (e) => { e.stopPropagation(); onPick(f); });
    // NO MP COUNT ON THE ARROWS (the owner, 2026-12-15: "The MP counts next to the turn arrows during the movement phase are to be removed"; they were
    // added 2026-12-12, DR 18): the arrow's colour already says the movement mode the facing needs
  }
}
function drawTurnArrows(layer) {
  if (!S.dest) {                                          // nothing chosen: the facings it can end in without leaving its hex
    const u = unit(S.mv.unit); if (!u || !u.hex || S.attackTarget) return;
    S.reachIdx = S.reachIdx || reachIndex(S.mv);
    const here = S.reachIdx[u.hex] || [], cheap = {};
    for (const o of here) if (!cheap[o.facing] || o.mp < cheap[o.facing].mp) cheap[o.facing] = o;
    arrowRing(layer, u.hex, Object.keys(cheap), u.facing, (f) => modeCol(cheap[f].mode), async (f) => {
      await pickDest(u.hex);
      const os = destOpts(), o = os.find((x) => x.facing === f && x.mode === S.mode) || os.filter((x) => x.facing === f).sort((a, b) => a.mp - b.mp)[0];
      if (o) { S.entryHow = null; S.facing = f; S.facingHand = true; S.mode = o.mode; redraw(); loadPath(); }
    });
    return;
  }
  const os = destOpts(), cheap = {};
  for (const o of os) if (!cheap[o.facing] || o.mp < cheap[o.facing].mp) cheap[o.facing] = o;
  arrowRing(layer, S.dest, Object.keys(cheap), S.facing, (f) => modeCol((os.find((o) => o.facing === f && o.mode === S.mode) || cheap[f]).mode), (f) => {
    const same = os.find((o) => o.facing === f && o.mode === S.mode);
    if (isCareful() && f !== S.facing) S.entryHow = null;
    S.facing = f; S.facingHand = true; if (!same) S.mode = cheap[f].mode;
    redraw(); loadPath();
  });
}
function drawAttackStops(layer) {
  if (!S.attackSel && !S.attackTarget) return;
  for (const a of S.mv.attacks.filter((x) => x.target === S.attackTarget)) {
    const s = sc(a.hex), [x, y] = at(a.hex), sel = S.attackSel && S.attackSel.hex === a.hex && S.attackSel.facing === a.facing && S.attackSel.kind === a.kind;
    const p = el("polygon", { points: HP(a.hex, 0.92), fill: "#000", "fill-opacity": sel ? ".5" : ".3", stroke: "#fff", "stroke-width": (sel ? 3 : 1.5) * s, style: "cursor:pointer", "data-stop": a.hex }, layer);
    const t = el("text", { x, y: y + 4 * s, "text-anchor": "middle", "font-size": 10 * s, "font-weight": 700, fill: "#fff", "pointer-events": "none" }, layer); t.textContent = a.kind === "charge" ? "CHG" : "DFA";
    p.addEventListener("click", (e) => { e.stopPropagation(); chooseAttack(a); });
  }
}
// Leaving the 'Mech where it stands needs no button of its own: Commit with no destination chosen is the stay (the owner, 2026-11-22).
// Hazard confirmation (the owner, 2026-11-22): a move that calls for piloting rolls or crosses dangerous terrain lists each risk and asks first
function routeHazards(o, noPsr) {
  const out = [];
  if (o.psrs && !noPsr) out.push(`${o.psrs} piloting skill roll${o.psrs > 1 ? "s" : ""} on this path`);
  if (o.hazard) out.push(`about ${(+o.hazard).toFixed(1)} damage from terrain`);
  const seen = new Set();
  for (const p of (S.path || [])) { const h = p.hex; if (!h || seen.has(h)) continue; seen.add(h); const f = ((S.board.hexes[gnd(h)] || {}).f) || {}; for (const k of Object.keys(f)) if (/lava|rubble|ice|mine|swamp|water|fire|magma|sand/i.test(k) && !(k === "water" && String(f[k])[0] === "0")) out.push(`${hexText(h)}: ${k}${f[k] && f[k] !== true && f[k] !== 0 ? " " + f[k] : ""}`); }
  return out;
}

// ---- HEAT HAZARDS (the owner, 2026-12-09): when the heat reaches a level that calls for a roll, say the number needed to avoid it, as for every
// other risk the player takes. Core p.103 (the heat scale) and p.192 (inferno ammunition has its own table); a damaged life support costs the
// MechWarrior hits at 10+ heat (p.105). The page warns in the Movement and Weapon Attack phases, from the heat the plan ends the turn at (not
// when the unit holds its fire); coolant pods and the radical heat sink are chosen in the End Phase, where the heat scale's own numbers apply.
// THE NUMBERS ARE THE ENGINE'S (2026-12-12): each unit carries `heat_risks` (heat.rs `heat_risks`), the heat scale's steps with that unit's own
// numbers applied (technical officer, laser heat sinks, which ammunition is left, a hit life support, a torso cockpit), so the page keeps no copy.
const tabAt = (T, h) => { const r = (T || []).find(([n]) => h >= n); return r ? r[1] : null; };
function tabHazards(u, h) {
  const R = u.heat_risks, out = []; if (!R) return out;
  if (R.shutdown_auto != null && h >= R.shutdown_auto) out.push(`shuts down (automatic at ${R.shutdown_auto})`);
  else { const sd = tabAt(R.shutdown, h); if (sd) out.push(`shutdown: avoid on ${sd}+`); }
  const am = tabAt(R.ammo, h); if (am) out.push(`ammunition explosion: avoid on ${am}+`);
  const inf = tabAt(R.inferno, h); if (inf) out.push(`inferno ammunition explosion: avoid on ${inf}+`);
  const ls = tabAt(R.life_support, h); if (ls) out.push(`life support damaged: the MechWarrior takes ${ls} hit${ls > 1 ? "s" : ""}`);
  return out;
}
// THE HEAT ROLL POP-UP (the owner, 2026-12-12: "If your overheat level after firing weapons is high enough that a Dice roll is needed to determine what
// happens, it needs a hazard warning pop up"): when the weapons picked would end the turn at a heat that calls for a roll, Fire! asks first, with the
// heat and each roll's number. Null when nothing is picked or no roll is called for. People only: the bots never come through the page's Commit.
function fireHeatRisk() {
  const a = activeUnit(), n = S.fire ? S.fire.assign.size : S.decl ? S.decl.sel.size : 0; if (!a || !n || !S.decl) return null;
  const h = heatIfFired(), z = tabHazards(a, h);
  return z.length ? { h, z } : null;
}
// the move's hazard list with the heat hazards added
function hazardList(o, noPsr) { const out = routeHazards(o, noPsr), a = activeUnit(); if (o && a) { const h = Math.max(0, (a.heat || 0) + (o.heat || 0) - (a.sinks ?? 0)); for (const z of tabHazards(a, h)) out.push(`heat ${h} at the end of the turn: ${z}`); } return out; }
// UNDO (Section 14, F9): one step back: the last waypoint, the stand, the jump; the last weapon or attack turned on. CLEAR: the whole plan.
function undo() {
  if (!S.req) return;
  const k = phaseKey();
  if (k === "fire") { const id = UI.aord.pop(); const D = S.decl; if (id == null) { clearAll(); return; } if (D) D.sel.delete(id); if (S.fire) S.fire.assign.delete(id); afterAssign(); return; }
  if (k === "phys") { if (S.phys && S.phys.on.size) { const last = [...S.phys.on].pop(); S.phys.on.delete(last); } redraw(); return; }
  if (S.req.kind === "deploy" && S.dp) { S.dp.hex = null; HANDLERS.deploy(S.req); redraw(); return; }
  if (S.attackSel) { S.attackSel = null; S.attackTarget = null; S.attackConfirm = false; S.path = null; S.rolls = null; redraw(); return; }
  if (moving() && S.way.length > 1) { setWay(S.way.slice(0, -1), true); return; }   // the shorter route costs its own mode: no run left over from the hex taken back
  if (moving() && (S.way.length || S.dest)) { S.mode = null; S.way = []; S.wrIdx = null; S.backOn = false; S.backs = []; S.dest = null; S.path = null; S.rolls = null; redraw(); return; }
  if (S.entryHow === "smash") { S.entryHow = null; redraw(); return; }
  if (S.drop) { S.drop = false; redraw(); return; }
  if (standing() && S.standRun) { standAuto(); return; }
  if (standing() && S.standOn) { S.standOn = false; redraw(); return; }
  if (standing() && S.prone && S.prone.facing) { S.prone.facing = null; redraw(); return; }
  if (S.mv && jumpOn()) { S.jumpPref[S.mv.unit] = false; clearPlan(); redraw(); }
}
// Send the move: in the move_order question the move is a plan that goes with the unit chosen; later the movement question uses it.
// DROP TO THE GROUND (Core p.51; engine pass 2026-11-24): after a ground move with 1 MP to spare, not a jump; it ends prone, same facing.
// A toggle in the move sheet (also with nothing chosen: drop where it stands); it goes with the answer as "prone": true.
function dropOk(o) { const v = S.mv; if (!v || standing() || v.standup_mp != null || v.entry) return false; const mode = o ? o.mode : "Stand Still", mp = o ? o.mp : 0; return mode !== "Jump" && mp + 1 <= v.run; }
function commitMove(answer) { answer = PT.withFloor(answer); if (S.mv) UI.done.add(S.mv.unit); if (S.drop && (answer.stay || answer.hex) && dropOk(answer.stay ? null : optNow())) answer = { ...answer, prone: true }; if (standing()) send({ stand: true, mode: standDecl(), plan: answer }); else if (S.order) send({ unit: S.mv.unit, plan: answer }); else send(answer); }
// a tap on a unit while moving: the mover's own hex turns it in place; another unit to choose from becomes the mover; an enemy goes to the Last
// line, and when a charge or death from above can reach it the buttons for them stand beside it (Section 14, G4)
function onUnitTap(id) {
  const r = S.req;
  if (r && r.kind === "move_order" && r.candidates.includes(id)) { if (id !== S.sel) selectMover(id); else redraw(); return; }
  if (moving() && S.mv && id === S.mv.unit) {                      // its own hex (the token covers it): turn in place
    const u = unit(id); S.reachIdx = S.reachIdx || reachIndex(S.mv);
    if (u && u.hex && !S.way.length && S.reachIdx[u.hex]) { pickDest(u.hex); return; }
  }
  UI.last = { kind: "unit", id };
  redraw();
}
// a charge or a death from above, planned: the path to the stop, Commit says Charge (the stops to choose from are the black hexes)
async function chooseAttack(a) {
  if (!a) return;
  S.attackTarget = a.target; S.attackSel = a; S.attackConfirm = true; S.dest = null;
  // waypoints already drawn stay: the charge walks through them to its stop hex (the owner, 2026-12-13); without any it takes the shortest path
  if (!S.way.length) { S.wrIdx = null; S.backOn = false; S.backs = []; }
  redraw(); loadPath();
}
// ---- deployment: the units that are placed before turn 1 go on free hexes of the player's own deployment area
HANDLERS.deploy = (r) => {
  S.sel = r.unit; S.dp = S.dp && S.dp.seq === S.seq ? S.dp : { seq: S.seq, hex: null, facing: r.facing || "N" };
  const dp = S.dp, u = unit(r.unit) || {};
  ask(`<h3>Place ${esc(r.name)} ${esc(u.mech || "")}</h3>${errLine(r)}<div class="msg">${dp.hex ? `Placing at <b>${dp.hex}</b> facing <b>${dp.facing}</b>. Tap an arrow to turn it, or another hex to move it.` : "Tap one of the green hexes."}</div>`);
};
function drawDeploy(layer) {
  const r = S.req, dp = S.dp; if (!r || r.kind !== "deploy") return;
  for (const h of MV.order(r.hexes)) {
    const on = dp && dp.hex === h, s = sc(h);
    const p = el("polygon", { points: HP(h, 0.96), fill: "#3ddc84", "fill-opacity": on ? ".6" : ".38", stroke: "#eaffef", "stroke-width": (on ? 3 : 1.6) * s, "stroke-dasharray": on ? "" : `${4 * s} ${3 * s}`, "data-deploy": h, style: "cursor:pointer" }, layer);
    p.addEventListener("click", () => { S.dp.hex = h; HANDLERS.deploy(S.req); redraw(); });
  }
}
function drawDeployMarker(layer, top) {
  const dp = S.dp, r = S.req; if (!dp || !dp.hex || !r || r.kind !== "deploy") return;
  const col = teamColour({ team: S.myTeam }) || "#4b8fd8", s = sc(dp.hex);
  if (!top) {
    el("polygon", { points: HP(dp.hex, 0.8), fill: col, "fill-opacity": ".6", stroke: "#fff", "stroke-width": 2.5 * s, "pointer-events": "none" }, layer);
    const d = DIR[dp.facing] || DIR.N, n = [-d[1], d[0]], w = 5 / R;
    el("polygon", { points: `${P(dp.hex, d[0] * 0.78, d[1] * 0.78)} ${P(dp.hex, d[0] * 0.5 + n[0] * w, d[1] * 0.5 + n[1] * w)} ${P(dp.hex, d[0] * 0.5 - n[0] * w, d[1] * 0.5 - n[1] * w)}`, fill: "#fff", "pointer-events": "none" }, layer);
    return;
  }
  arrowRing(layer, dp.hex, Object.keys(DIR), dp.facing, () => "#6fbf86", (f) => { dp.facing = f; HANDLERS.deploy(S.req); redraw(); });
}

// ---- target, weapons
// THE FIRE SCREEN (the target question). The owner, 2026-11-22: "Select weapon. Click on a target. Push the fire button. Click on another target,
// fire on a secondary target. That's how it works in the demo." The engine asks for a target, then the weapons; the page asks the engine for a
// `preview` (every enemy's declaration as it would be asked, numbers included), lets the person assign weapons to any number of targets, and on
// Fire! plays the engine's questions itself in order: the primary target and its weapons, then each secondary target (split fire, p.64) and
// its weapons. `S.fire` holds the plan (weapon -> target); `S.decl` is the declaration view of the target being looked at, so the weapon panel,
// arcs, Strike, modes and ammunition all work as they do in the declaration.
const nearestFirst = () => S.req.enemies.slice().sort((a, b) => (a.distance ?? 99) - (b.distance ?? 99));
const primaryOf = () => { const F = S.fire; return F.order.find((id) => (F.pvt.get(id) || {}).forward) ?? F.order[0] ?? null; };
HANDLERS.target = async (r) => {
  S.sel = r.unit; S.decl = null;
  const sc = S.script;
  if (scriptLive(r)) {                                   // Fire! is playing the plan: the next target, or no more
    sc.at = S.seq;
    const e = sc.entries[sc.i];
    if (sc.i > 0 && e && (isHexKey(e.t) || r.enemies.some((x) => x.id === e.t))) { send({ target: e.t }); return; }
    S.script = null; send({ target: null }); return;
  }
  S.script = null; S.spots = r.spots || [];
  S.fire = { unit: r.unit, pvt: new Map(), arcs: {}, assign: new Map(), order: [], tcur: meddleAim("target", r.enemies.map((e) => e.id)) ?? (nearestFirst()[0] || {}).id ?? null, secondary: !!r.secondary, primary: r.primary ?? null, lastPrimary: null, hexes: [], full: new Map() };
  if (isHexKey(r.primary)) S.fire.hexes.push(hexOfKey(r.primary));
  if (S.fire.tcur != null) UI.last = { kind: "unit", id: S.fire.tcur };
  redraw();
  await refreshPreview(true);
};
function ingest(pv) { const F = S.fire; F.pvt = new Map((pv.targets || []).map((t) => [t.id, t])); F.friends = new Map((pv.friends || []).map((f) => [f.id, f])); F.arcs = pv.arcs || F.arcs; }
async function refreshPreview(first) {
  const F = S.fire, seq = S.seq, p = primaryOf();
  const pv = await query({ q: "preview", unit: F.unit, hexes: F.hexes, ...(p != null ? { primary: p } : {}), ...(S.aim ? { aimed: { [F.tcur]: S.aim.loc } } : {}) });
  if (seq !== S.seq || S.fire !== F || !S.req || S.req.kind !== "target") return;
  if (pv.error) { toast(pv.error); return; }
  ingest(pv); F.lastPrimary = p; if (pv.spots) S.spots = pv.spots;
  // each target's stances as a FIRST target (a preview with no primary): the plan's twist is chosen from them (planStance)
  if (p == null) for (const t of pv.targets || []) if (t.req && t.req.twists) F.full.set(t.id, t.req.twists);
  if (first) lookAtTarget();
  fireRebuild();
}
function fireRebuild() {
  const F = S.fire, e = F.pvt.get(F.tcur), keep = S.decl;
  if (!e || !e.req) {                                       // nothing can be declared at this one (no line of sight, a secondary target the book refuses)
    S.decl = null;
    const tu = tgtOf(F.tcur) || {};
    toast(`${tu.name || ""}: no shot`);
    redraw(); return;
  }
  const rows = e.req.weapons.map((w) => ({ ...w, ...(F.arcs[w.id] || {}) }));
  S.decl = { req: e.req, rows, sel: new Set([...F.assign].filter(([, t]) => t === F.tcur).map(([w]) => w)), aim: keep ? keep.aim : {}, charge: keep ? keep.charge : new Set(rows.filter((w) => w.charge).map((w) => w.name)),
    focus: keep && rows.some((w) => w.id === keep.focus) ? keep.focus : (rows.find((w) => w.in_range) || rows[0] || {}).id, aimFor: null, bin: keep ? keep.bin : null, strike: keep ? keep.strike : 0, groups: [] };
  redraw();
}
// the plan -> S.decl.sel of the target in view, and back: assigning a weapon here takes it off any other target
function syncAssign() {
  const F = S.fire, D = S.decl; if (!F || !D) return;
  for (const w of D.rows) {
    if (D.sel.has(w.id)) { if (F.assign.get(w.id) !== F.tcur) F.assign.set(w.id, F.tcur); } else if (F.assign.get(w.id) === F.tcur) F.assign.delete(w.id);
  }
  const used = new Set(F.assign.values());
  F.order = F.order.filter((t) => used.has(t)); for (const t of used) if (!F.order.includes(t)) F.order.push(t);
  if (primaryOf() !== F.lastPrimary) { F.lastPrimary = primaryOf(); setTimeout(() => { if (S.fire === F) refreshPreview(false); }, 0); }  // the others are secondary targets now (+1)
}
const assignedElsewhere = (w) => S.fire && S.fire.assign.has(w.id) && S.fire.assign.get(w.id) !== S.fire.tcur;
function fireTotals() {
  const F = S.fire, per = new Map(), st = fireStance();   // a weapon the stance leaves out of arc does not fire, so it is not counted
  for (const [wid, t] of F.assign) { if (st && stanceOut(t, st).includes(wid)) continue; const row = ((F.pvt.get(t) || {}).req || { weapons: [] }).weapons.find((x) => x.id === wid) || {}; const p = per.get(t) || { n: 0, ev: 0, heat: 0 }; p.n++; p.ev += row.ev || 0; p.heat += row.heat || 0; per.set(t, p); }
  let n = 0, ev = 0, heat = 0; for (const p of per.values()) { n += p.n; ev += p.ev; heat += p.heat; }
  return { per, n, ev, heat };
}
// A selected enemy or hex becomes the centre of the view, at the camera's own angle and distance (the owner, 2026-12-05: "The camera will pan to focus on
// that location maintaining its current angle and distance. This includes during the firing phase. There is no requirement to keep the attacking
// unit on screen."): no framing of the shooter and the target together any more
function lookAtTarget() { const t = tgtOf(S.fire && S.fire.tcur); if (t && t.hex) MV.centreOn(t.hex); }
// NEXT TARGET (the owner, 2026-12-05; the action bar's third context button in the firing phase): the enemies by base to-hit number, lowest first, and
// among equal numbers in a CLOCKWISE sweep round the shooter starting from straight ahead (then nearest first); the button steps to the next one
function sweepOrder() {
  const F = S.fire, me = unit(F.unit), f = me && DIR[me.facing] ? Math.atan2(DIR[me.facing][0], -DIR[me.facing][1]) : 0, c0 = me && me.hex ? MV.centre(me.hex) : null;
  const key = (e) => {
    const r = (F.pvt.get(e.id) || {}).req, tn = r && r.base_tn != null ? r.base_tn : 99, t = unit(e.id);
    let ang = 0; if (c0 && t && t.hex) { const c = MV.centre(t.hex); ang = ((Math.atan2(c[0] - c0[0], -(c[1] - c0[1])) - f) % (2 * Math.PI) + 2 * Math.PI) % (2 * Math.PI); }
    return [tn, Math.round(ang * 1000) / 1000, e.distance ?? 99];
  };
  return S.req.enemies.map((e) => ({ e, k: key(e) })).sort((a, b) => a.k[0] - b.k[0] || a.k[1] - b.k[1] || a.k[2] - b.k[2]).map((x) => x.e);
}
function nextTarget() { const o = sweepOrder(); if (!o.length) return; const i = o.findIndex((e) => e.id === S.fire.tcur); setTcur(o[(i + 1) % o.length].id); }
function setTcur(id) {
  const F = S.fire, hk = hexOfKey(id); if (!F || !S.req || S.req.kind !== "target" || (!hk && !S.req.enemies.some((e) => e.id === id))) return false;
  const was = F.tcur; F.tcur = id; UI.last = hk ? { kind: "hex", l: hk } : { kind: "unit", id }; UI.pickHex = null;
  if (was !== id) { UI.aimOpen = false; if (S.aim) { S.aim = null; if (!hk) refreshPreview(false); } }
  // a hex the screen has not looked at yet: the engine works out its weapon rows (the preview asks for every hex in F.hexes)
  if (hk && !F.pvt.has(id)) { if (!F.hexes.includes(hk)) F.hexes.push(hk); refreshPreview(false).then(() => { if (S.fire === F && F.tcur === id) { lookAtTarget(); const e = F.pvt.get(id); if (e && e.req) toast(`Hex ${hk}: base to-hit ${e.req.base_tn}`); } }); return true; }
  fireRebuild(); lookAtTarget(); return true;
}
function cycleTcur(dir) { const o = nearestFirst(); if (!o.length) return; const i = Math.max(0, o.findIndex((e) => e.id === S.fire.tcur)); setTcur(o[(i + dir + o.length) % o.length].id); }
function fireGo() {
  const F = S.fire, D = S.decl; if (!F || !F.assign.size) return;
  const p = primaryOf(), order = [p, ...F.order.filter((t) => t !== p)];
  let entries = order.map((t, i) => ({ twist: i === 0 ? UI.twist : null, flip: i === 0 && UI.flip, t, ids: [...F.assign].filter(([, x]) => x === t).map(([w]) => w), charge: D ? [...D.charge] : [], aim: D ? { ...D.aim } : {}, aimed: S.aim && t === F.tcur ? S.aim.loc : null }));
  const ps = planStance(entries);
  if (ps) { entries[0].twist = ps.flip ? null : ps.twist; entries[0].flip = !!ps.flip; toast(`${stanceText(ps)} for this turn's fire, so the most of the planned weapons can bear`); }
  // the weapons the stance leaves out of arc are not sent (the grid has them greyed); a target left with none drops out, and the stance goes with
  // the new first declaration
  const st = fireStance();
  if (st) {
    const lead = { twist: entries[0].twist, flip: entries[0].flip };
    entries = entries.map((e) => ({ ...e, ids: e.ids.filter((w) => !stanceOut(e.t, st).includes(w)) })).filter((e) => e.ids.length);
    if (!entries.length) return;
    entries.forEach((e, i) => { e.twist = i === 0 ? lead.twist : null; e.flip = i === 0 && lead.flip; });
  }
  // the committed attacks stay on the field (Section 14, K2): one per target (I8)
  const me = unit(F.unit); for (const e of entries) { const req = (F.pvt.get(e.t) || {}).req || { weapons: [] }; UI.mine.push({ a: me ? me.name : "", aid: F.unit, t: (tgtOf(e.t) || {}).name || "", tid: e.t, w: e.ids.map((id) => { const w = req.weapons.find((x) => x.id === id) || {}; return { n: w.name || id, tn: w.tn, parts: w.parts }; }) }); }
  S.script = { unit: F.unit, entries, i: 0, at: S.seq };
  send({ target: entries[0].t, ...boobyJ() });
}
// THE PLAN'S TWIST (the owner, 2026-12-12: the torso twist "is supposed to automate to support what the player is trying to do, not fight against it"). The
// twist or arm flip goes with the FIRST declaration and stands for the other targets (p.64), and with none picked by hand the engine chose it for the
// first target alone, so the other targets' weapons could be left out of arc. With weapons on more than one target and no twist or flip picked by hand,
// it is chosen for the WHOLE plan: the stance that leaves the fewest planned weapons unable to bear, from each target's own numbers as a first target.
// When no stance beats the unit as it stands (or a target has no such numbers), the engine picks for the first target, as before.
function planStance(entries) {
  const F = S.fire; if (UI.twist != null || UI.flip || entries.length < 2 || !F || !F.full) return null;
  const lists = entries.map((e) => F.full.get(e.t)); if (lists.some((l) => !l || !l.length)) return null;
  const same = (a, b) => a.twist === b.twist && !!a.flip === !!b.flip;
  const lost = (c) => { let n = 0; for (let i = 0; i < entries.length; i++) { const m = lists[i].find((x) => same(x, c)); if (!m) return null; n += entries[i].ids.filter((w) => (m.out || []).includes(w)).length; } return n; };
  const asIs = lost({ twist: 0, flip: false });
  let best = null;
  for (const c of lists[0]) { const n = lost(c); if (n != null && (best == null || n < best.n)) best = { c, n }; }
  return best && asIs != null && best.n < asIs ? { twist: best.c.flip ? 0 : best.c.twist, flip: !!best.c.flip } : null;
}
// THE AUTOMATIC TWIST, SHOWN WHILE PLANNING (the owner, 2026-12-16: with front and rear weapons planned at one target, "when one was declared and the
// automatic torso twist activated: The Sprite should show the torso twist, weapons that are no longer valid to be shot would change their state in
// the weapon's grid"). With no twist or flip picked by hand, the stance the shot will take is worked out from the plan as it stands: the plan's
// stance (planStance) for weapons on more than one target, else the engine's own pick for the first target (the first stance that leaves the
// fewest of its planned weapons out, as play_session's declaration does). The sprite and the arc lines turn with it, and a planned weapon it leaves
// out of arc greys on the grid (a tap takes it off the plan) and is not sent.
function fireStance() {
  const F = S.fire; if (!F || !S.req || S.req.kind !== "target") return null;
  if (UI.flip) return { twist: 0, flip: true };
  if (UI.twist != null) return { twist: UI.twist, flip: false };
  if (!F.assign.size) return null;
  const p = primaryOf(), order = [p, ...F.order.filter((t) => t !== p)];
  const entries = order.map((t) => ({ t, ids: [...F.assign].filter(([, x]) => x === t).map(([w]) => w) }));
  const ps = planStance(entries); if (ps) return ps;
  const list = stanceList(entries[0].t); if (!list || !list.length) return null;
  let best = null;
  for (const c of list) { const n = entries[0].ids.filter((w) => (c.out || []).includes(w)).length; if (best == null || n < best.n) best = { c, n }; }
  return { twist: best.c.flip ? 0 : best.c.twist, flip: !!best.c.flip };
}
// a target's stances as a first target (the plan's own numbers), else as the preview gives them now
function stanceList(t) { const F = S.fire; return (F && F.full && F.full.get(t)) || (((F && F.pvt.get(t)) || {}).req || {}).twists || null; }
// the planned weapons a stance leaves unable to fire at target `t`
function stanceOut(t, st) {
  const list = stanceList(t), m = list && list.find((x) => x.twist === (st.flip ? x.twist : st.twist) && !!x.flip === !!st.flip);
  return m ? m.out || [] : [];
}
// The plan answers ONLY the questions that follow straight on from its own answers (`at` = the last question it answered; the engine numbers
// every question it asks). The engine asks "another target?" only while the unit has weapons left to split, so a plan that used every weapon
// gets no such question: without this check the plan stayed behind and answered that unit's NEXT target question, a turn later, with "hold
// fire" on its own (the owner's bugs B10 and B15, 2026-11-22: "skip TAG ended my firing phase"; fixed 2026-11-24).
function scriptLive(r) {
  const sc = S.script;
  if (sc && sc.unit === r.unit && !r.error && S.seq === sc.at + 1) return true;
  S.script = null; return false;
}
// when the engine asks the declaration while Fire! is playing the plan, the page answers it from the plan
function scriptDecl(r) {
  const sc = S.script; if (!sc || !scriptLive(r)) return false;
  const e = sc.entries[sc.i];
  if (!e || e.t !== r.target) { S.script = null; return false; }
  sc.i++; sc.at = S.seq; send({ weapons: e.ids, charge: e.charge, aim: e.aim, ...(e.aimed ? { aimed: e.aimed } : {}), ...(e.flip ? { flip: true } : e.twist != null ? { twist: e.twist } : {}) }); return true;
}
// THE FIRING ARCS (the owner, 2026-11-27: "the active unit's firing arc dividing lines should be clearly marked on the map"): four lines from the
// active unit's hex along the grid rays at 60 and 120 degrees either side of where its torso faces (Core p.102: front 120 degrees, each side 60,
// rear 120), solid white between front and sides, amber between sides and rear; with a torso twist picked, the lines turn with it
const COMPASS = ["N", "NE", "SE", "S", "SW", "NW"], NB_OF = { N: 4, NE: 5, SE: 0, S: 1, SW: 2, NW: 3 };   // neighbours(l)[NB_OF[facing]] is the hex that way
function torsoIdx(u) { const pl = plannedStance(u); return (COMPASS.indexOf(u.facing) + (pl ? (pl.flip ? 0 : pl.twist) : u.twist || 0) + 12) % 6; }
// The four arc borders now run ALONG THE HEX EDGES, a zig-zag between the hexes of two sectors (the owner, 2026-12-06: "zig-zag that follows the hex
// borders"). A hex's sector comes from the angle of its centre against where the torso faces; a hex exactly on a ray belongs to the sector
// nearer the front, so the line runs on the outer side of the ray's hexes.
const ARC_SQ3 = Math.sqrt(3);
const flatXY = (l) => { const [c, r] = parse(l); return [1.5 * c, ARC_SQ3 * (r + (c % 2 === 0 ? 0.5 : 0))]; };   // a hex's centre on a flat sheet (neighbours() has the parity)
// the sector of hex `l` seen from `from` with the torso facing index `f` (0 = N, clockwise): 0 front, 1 right side, 2 right rear... as |delta|
// of the angle: "front" |d|<=60, "side" <=120, "rear" beyond; sign gives the side (+ = right)
function sectorOf(from, l, f) {
  const [x0, y0] = flatXY(from), [x1, y1] = flatXY(l), ang = Math.atan2(x1 - x0, -(y1 - y0)) * 180 / Math.PI;      // 0 = north, clockwise
  let d = ((ang - f * 60 + 540) % 360) - 180; const e = 0.5;
  const m = Math.abs(d), k = m <= 60 + e ? "F" : m <= 120 + e ? "S" : "R";
  return k === "F" ? "F" : k + (d > 0 ? "r" : "l");
}
// the hex-edge segment (a path piece) of hex `l` towards neighbour index `i`: corners i and i+1 of its outline (neighbours() is in that order).
// ON THE GROUND LAYER (the owner, 2026-12-16: "The firing arc zig zags should stay on the ground layer of the map rather then be displayed on top of
// terrain... They should still be visible under terrain"): in 3D every edge is drawn at the board's ground level (level 0), not on its tile's top, so
// the zig-zag stays one connected line across level changes; the overlay draws over the tabletop, so the line shows through hills and buildings.
function edgePath(l, i) {
  const q = HP(l, 1, -MV.top(l)).split(" "), a = q[i].split(","), b = q[(i + 1) % 6].split(",");
  return a[0] === "0" && a[1] === "0" ? "" : `M${a[0]},${a[1]}L${b[0]},${b[1]}`;
}
// every edge between a hex where `inA(l)` holds and a board hex where it does not (a closed outline of the set, drawn on the set's side)
function boundaryPath(labels, inA) {
  let d = "";
  for (const l of labels) { if (!inA(l)) continue; const nb = neighbours(l); for (let i = 0; i < 6; i++) if (S.board.hexes[nb[i]] && !inA(nb[i])) d += edgePath(l, i); }
  return d;
}
function drawArcLines(layer) {
  const u = activeUnit(); if (!u || !u.hex || !S.board) return;
  const f = torsoIdx(u), sw = lsc(u.hex), near = Object.keys(S.board.hexes).filter((l) => l !== u.hex && dist(u.hex, l) <= 30), sec = new Map(near.map((l) => [l, sectorOf(u.hex, l, f)]));
  // THE LINES END WHERE THE WEAPONS DO (the owner, 2026-12-06): an edge is drawn only while a weapon that can bear on a hex either side of it (any twist or
  // arm flip it may declare) reaches it with its LONG range; with no weapon list (no declaration yet) the line runs on as before
  const ws = ((S.decl && S.decl.rows) || []).filter((w) => w.ranges).map((w) => ({ r: w.ranges.long, a: new Set(w.arc_twist || []) }));
  const reach = (a, b) => !ws.length || ws.some((w) => (w.a.has(a) || w.a.has(b)) && Math.min(dist(u.hex, a), dist(u.hex, b)) <= w.r);
  // front | side: white; side | rear: amber (as the straight lines were); each border is the edges between the two sectors, left and right
  for (const [inner, outer, col] of [[["F"], ["Sr", "Sl"], "#fff"], [["Sr", "Sl"], ["Rr", "Rl"], "#ffb000"]]) {
    let d = "";
    for (const l of near) { if (!inner.includes(sec.get(l))) continue; const nb = neighbours(l); for (let i = 0; i < 6; i++) if (outer.includes(sec.get(nb[i])) && reach(l, nb[i])) d += edgePath(l, i); }
    if (d) el("path", { d, fill: "none", stroke: col, "stroke-width": 2.2 * sw, "stroke-opacity": ".8", "stroke-linejoin": "round", "stroke-linecap": "round", "pointer-events": "none" }, layer);
  }
}
// THE MANUAL TORSO TWIST (the owner, 2026-11-27): an amber arrow on the active unit's hex for each hexside it may twist to; tap one to twist that way
// for this turn's fire (the answer carries `twist`), tap it again for the automatic choice. The weapons that could not fire then are greyed.
// THE TWIST IS THE UNIT'S, NOT THE SHOT'S (the owner, 2026-12-12: "It is a state that exists regardless of weapons fire"):
// - the arrows are there FROM THE START of the unit's fire: they come from any target the screen has numbers for, not only the one in view (a first
//   target in view with no shot left the screen with no arrows until a shot was set up);
// - a secondary target keeps the twist or flip the first declaration made (the engine offers no other, p.64 / p.62): the arrows show that stance, black,
//   and take no new one, where they showed the body's own facing as if the twist had gone.
function twistReq() {
  const D = S.decl, F = S.fire, all = [];
  if (D && D.req && D.req.twists) all.push(D.req);
  if (F) for (const id of [primaryOf(), F.tcur, ...F.pvt.keys()]) { const e = id != null && F.pvt.get(id); if (e && e.req && e.req.twists) all.push(e.req); }
  return all.find((r) => !r.secondary && r.twists.length > 1) || all[0] || null;
}
// the stance the unit's fire is planned with now: what the person picked on the arrows, else what the unit already declared this turn
const stanceNow = (u) => (UI.flip ? { twist: 0, flip: true } : UI.twist != null ? { twist: UI.twist, flip: false } : fireStance() || { twist: u.twist || 0, flip: !!u.flip });
const twistLocked = (q) => !!(S.req && S.req.secondary) || !q.twists.some((t) => t.twist !== (q.twists[0] || {}).twist || t.flip !== (q.twists[0] || {}).flip);
function stanceText(st) { if (PT.stands(activeUnit())) { const d = PT.turretDir(activeUnit()); return d ? `Turret to ${d}` : "Turret ahead"; } return st.flip ? "Arms flipped" : st.twist ? `Torso twisted ${st.twist > 0 ? "right" : "left"}` : "Torso facing ahead"; }
function drawTwistArrows(layer) {
  const u = activeUnit(), q = twistReq(); if (!u || !u.hex || !q) return;
  // THE SAME ARROWS AS THE TURN ARROWS (the owner, 2026-12-01: "They should be using the same style of arrow used for facing changes"): one for each way the
  // torso may point, amber; the black one is where the torso points now. Tap another to twist that way for this turn's fire (the answer carries `twist`);
  // tap the body's facing, when the torso is twisted, for the automatic choice again.
  const f0 = COMPASS.indexOf(u.facing), byFacing = {}, outOf = {}, st = stanceNow(u), locked = twistLocked(q);
  const cur = COMPASS[(f0 + (st.flip ? 0 : st.twist) + 12) % 6];
  const says = () => toast(locked ? `${stanceText(st)}: it stands for the rest of this turn's fire` : UI.twist == null && !UI.flip ? `${stanceText(st)} (automatic: the shot picks the best twist)` : stanceText(st));
  if (!locked) for (const tw of q.twists) { if (tw.flip) continue; const f = COMPASS[(f0 + tw.twist + 12) % 6]; if (!(f in byFacing)) { byFacing[f] = tw.twist; outOf[f] = tw.out || []; } }
  arrowRing(layer, u.hex, Object.keys(byFacing), cur, () => "#ffb000", (f) => {
    // tapping the body's facing goes back to automatic, unless the automatic stance is the twisted one shown: then it holds the torso ahead
    const t = byFacing[f], auto = UI.twist == null && !UI.flip; UI.twist = t === 0 && !(auto && (st.twist || st.flip)) ? null : t; UI.flip = false;   // one or the other a turn (Core p.61)
    toast(PT.stands(u) ? `${UI.twist == null ? "Turret: automatic" : UI.twist === 0 ? "Turret ahead" : `Turret to ${f}`}${UI.twist != null && outOf[f].length ? ` (${outOf[f].length} weapon${outOf[f].length > 1 ? "s" : ""} cannot bear)` : ""}` : UI.twist == null ? "Torso: automatic" : UI.twist === 0 ? "Torso facing ahead" : `Torso twisted ${UI.twist > 0 ? "right" : "left"}${outOf[f].length ? ` (${outOf[f].length} weapon${outOf[f].length > 1 ? "s" : ""} cannot bear)` : ""}`); redraw();
  }, true, says);
  // THE ARM-FLIP ARROW, pointing to the unit's REAR (the owner, 2026-12-12), when the unit may flip; once declared it is shown, and stands
  const fl = q.twists.find((x) => x.flip);
  if (locked) { if (st.flip) flipArrow(layer, u, true, says, Object.keys(byFacing)); return; }
  if (fl) flipArrow(layer, u, UI.flip || !!st.flip, () => { UI.flip = !UI.flip; if (UI.flip) UI.twist = null; toast(UI.flip ? `Arms flipped${fl.out.length ? ` (${fl.out.length} weapon${fl.out.length > 1 ? "s" : ""} cannot bear)` : ""}` : "Arms: automatic"); redraw(); }, Object.keys(byFacing));
}
// THE ARM-FLIP ARROW (Core p.62): a STRAIGHT arrow in the ring of twist arrows, pointing at the unit's REAR, the way flipped arms point (the owner,
// 2026-12-12: the curved arrow that swept round from the front read as "some sort of weird arrow indicating turningness ... should be removed"; what he
// asked for is "the arrow pointed to the rear", with the FLIP flag showing when it is pushed). No twist points to the rear, so it cannot be taken for
// one. Amber like the twist arrows (a choice to make); black with a white edge once chosen, like the arrow of the way the unit faces now. Tap it to
// flip (it clears a twist: one or the other a turn, p.61), tap again to put it away. `taken`: the facings other arrows of the ring already use.
function flipArrow(layer, u, on, onPick, taken) {
  const hex = u.hex, s = sc(hex), rear = COMPASS[(COMPASS.indexOf(u.facing) + 3) % 6], d = DIR[rear] || DIR.S, n = [-d[1], d[0]];
  const p0 = P(hex, 0, 0), p1 = P(hex, 1, 0), rpx = Math.hypot(p1[0] - p0[0], p1[1] - p0[1]) || 1, m = Math.max(1, Math.min(6, 38 / rpx));
  // the same triangle as the twist arrows (arrowRing's `shape`), a little inside them should a twist ever point to the rear too
  const k = (taken || []).includes(rear) ? 0.7 : 1, tipR = (0.78 + 0.32 * m) * k, baseR = 0.78 * k;
  const tip = P(hex, d[0] * tipR, d[1] * tipR), c1 = P(hex, d[0] * baseR + n[0] * 0.26 * m, d[1] * baseR + n[1] * 0.26 * m), c2 = P(hex, d[0] * baseR - n[0] * 0.26 * m, d[1] * baseR - n[1] * 0.26 * m), tap = P(hex, d[0] * 0.95 * k, d[1] * 0.95 * k);
  const fill = on ? "#000" : "#ffb000", edge = on ? "#fff" : "#000";
  const g = el("g", { "data-arrow": "flip", style: "cursor:pointer" }, layer);
  el("circle", { cx: tap[0], cy: tap[1], r: R * 0.5 * s, fill: "transparent" }, g);
  el("polygon", { points: `${tip} ${c1} ${c2}`, fill, stroke: edge, "stroke-width": 1.4 * s, "stroke-linejoin": "round" }, g);
  const t = el("title", {}, g); t.textContent = on ? "Arms flipped: tap to put them back" : "Flip the arms";
  g.addEventListener("click", (e) => { e.stopPropagation(); onPick(); });
}
// the twist and arm flip the person has picked for the unit firing now, before the engine has them (the TAG step's stance, or the fire screen's arrows)
function plannedStance(u) {
  if (!u || !S.req || (activeUnit() || {}).id !== u.id) return null;
  if (S.req.kind === "tag") { const st = tagStanceNow(); return st ? { twist: st.flip ? 0 : st.twist, flip: !!st.flip } : null; }
  if (S.req.kind === "target") return fireStance();   // the twist picked by hand, else the one the plan will take
  if (S.req.kind !== "declaration") return null;
  return UI.flip ? { twist: 0, flip: true } : UI.twist != null ? { twist: UI.twist, flip: false } : null;
}
const plannedFlip = (u) => !!(plannedStance(u) || {}).flip;
// THE WAY THE TORSO FACES (the owner, 2026-12-16: "When a mech torso twists the sprite on top should change its facing to match"): the twist picked
// for the shot being planned, else the one the engine has, turned from the legs' facing. The sprite on the base turns with it; the base and its
// front stripes stay with the legs.
function torsoFacing(u) {
  const f = COMPASS.indexOf(u.facing); if (f < 0) return u.facing;
  const pl = plannedStance(u), tw = pl && !pl.flip ? pl.twist : u.twist || 0;
  return COMPASS[(f + tw + 12) % 6];
}
// THE TO-HIT BOX AND THE RANGE BOX (the owner, 2026-11-27): the white to-hit number of an enemy sits on the RIGHT side of its placard, with the
// current range from the active unit in a box beside it. The to-hit box goes dim and dashed when the weapon in focus (or, with none in focus, every
// weapon) cannot reach that enemy, so a long shot no longer looks like a live one. Tap it for the line items, as before.
function drawTnPill(layer, u, x, y, k, cardH) {
  const F = S.fire, D = S.decl, w = D && D.rows.find((q) => q.id === D.focus), e = F.pvt.get(u.id), req = e && e.req, cur = u.id === F.tcur, me = activeUnit();
  let tn = null, live = false;
  // one of the person's own units (the owner, 2026-12-12): the same two boxes, the base number a shot at it would need and the range from the active unit;
  // never dim, and a tap only opens the math (a friend is not a target)
  const fr = !req && F.friends && F.friends.get(u.id);
  if (fr) { tn = fr.base_tn; live = true; }
  // the BASE number, before any weapon's range band or own modifier (the owner, 2026-11-28: with a short-range weapon in focus the box looked as if
  // no shot was possible); it dims only when no weapon at all can reach that enemy
  if (req) { tn = req.base_tn; live = req.weapons.some((q) => q.in_range && q.tn != null); }
  // two light boxes stacked on the placard's right edge, to-hit on top and range below (the owner, 2026-11-28: "Anchor them to the right side of the
  // placard in a top/bottom configuration. They should be as bright as the units name, or use a light background to make them pop")
  const bw = 30 * k, gap = 2 * k, bh = Math.max(11 * k, (cardH - gap) / 2), dim = live ? "1" : ".6";
  const g = el("g", { style: "cursor:pointer", "data-tn-pill": u.id, opacity: dim }, layer);
  el("rect", { x, y, width: bw, height: bh, rx: 3 * k, fill: "#f4f7fa", stroke: cur ? "#ffb000" : "#0c0f13", "stroke-width": (cur ? 2 : 1.2) * k, "stroke-dasharray": live ? "" : `${3 * k} ${2 * k}` }, g);
  const tx = el("text", { x: x + bw / 2, y: y + bh / 2 + 4 * k, "text-anchor": "middle", "font-size": 12 * k, "font-weight": 800, fill: tn == null ? "#667" : "#0c0f13", "pointer-events": "none" }, g); tx.textContent = tn == null ? "-" : tn + "+";
  g.addEventListener("click", (ev) => { ev.stopPropagation(); if (fr) { UI.tnFriend = u.id; openInsp("To-hit", null, null, "a to-hit number"); return; } UI.tnFriend = null; if (u.id !== F.tcur) setTcur(u.id); else openInsp("To-hit", null, null, "a to-hit number"); });
  if (me && me.hex && u.hex) {
    const d = dist(me.hex, u.hex), ry = y + bh + gap, rb = el("g", { opacity: dim, "pointer-events": "none" }, layer);
    el("rect", { x, y: ry, width: bw, height: bh, rx: 3 * k, fill: "#cfe4f7", stroke: "#0c0f13", "stroke-width": 1.2 * k }, rb);
    const rt = el("text", { x: x + bw / 2, y: ry + bh / 2 + 3.6 * k, "text-anchor": "middle", "font-size": 10.5 * k, "font-weight": 800, fill: "#0c0f13" }, rb); rt.textContent = d + "h";
    const tt = el("title", {}, rb); tt.textContent = `${d} hex${d === 1 ? "" : "es"} from ${me.name}`;
  }
}
function drawTargets(layer) {
  const F = S.fire, D = S.decl, w = D && D.rows.find((x) => x.id === D.focus), T = fireTotals();
  for (const t of S.req.enemies) {
    const u = unit(t.id); if (!u || !u.hex) continue;
    const s = sc(u.hex), cur = F && t.id === F.tcur;
    el("polygon", { points: HP(u.hex, 0.95), fill: "#e07468", "fill-opacity": cur ? ".35" : ".18", stroke: "#e07468", "stroke-width": (cur ? 3.5 : 2) * s, "pointer-events": "none" }, layer);
    const e = F && F.pvt.get(t.id), req = e && e.req; let tn = null;
    if (req) tn = w ? (req.weapons.find((q) => q.id === w.id) || {}).tn : req.base_tn;
    if (F) { // the to-hit pill and the range box now sit on the enemy's placard (drawTnPill, called from drawUnits)
      const n = T.per.get(t.id);
      if (n) { const [cx, cy] = P(u.hex, -0.55, -0.8, MV.unitHeight()); el("circle", { cx, cy, r: 8 * s, fill: "#e07468", stroke: "#000", "stroke-width": 1 * s, "pointer-events": "none" }, layer); const nt = el("text", { x: cx, y: cy + 3.5 * s, "text-anchor": "middle", "font-size": 10 * s, "font-weight": 700, fill: "#000", "pointer-events": "none" }, layer); nt.textContent = n.n; }
    }
  }
}
// the number to hit, line by line (the pill beside a weapon, a target or in the info bar opens it)
const RANGE_MOD = { short: 0, medium: 2, long: 4 };
// RANGE RINGS (the owner, 2026-12-06): the weapon in focus no longer darkens or tints the map. Each range bracket is OUTLINED along the outer edge of its
// outermost hexes (a zig-zag on the hex borders), in MegaMek's colours (GUIPreferences: minimum range red 255,100,100; short 100,255,100; medium
// 80,200,80; long 60,150,60; the colour-blind palette keeps its own). The outline is drawn only where the weapon can bear (its arc, with the twist
// it may declare); the weapon's own arc border is a white zig-zag (dashed where it needs a twist or an arm flip). The darkening is now the
// line-of-sight shade (`drawLosShade`).
const MM_RANGE = { min: "#ff6464", short: "#64ff64", medium: "#50c850", long: "#3c963c" };
function drawRings(layer) {
  const FV = S.decl;
  if (!O.rings || !FV) return;
  const me = unit(S.req.unit), w = FV.rows.find((x) => x.id === FV.focus);
  if (!me || !me.hex || !w || !w.ranges) return;
  const rg = w.ranges, col = O.cvd ? { ...BAND(), min: "#888" } : MM_RANGE, sw = lsc(me.hex);
  // ARTILLERY (the owner, 2026-12-21: "artillery needs its 6 hex minimum range and its 17 hex near range marked on the map when selected"): an Arrow IV
  // has no range table, its bands are the close shot's (minimum 6, near 7-17) and the distant shot beyond (`long` 999, the engine's DISTANT_REACH), so only the
  // two edges are outlined. A shot at a hex carries no arc, so there the whole board counts as in arc.
  const art = rg.long > 200, hasArc = !!(w.arc_twist && w.arc_twist.length);
  const inNow = new Set(art && !hasArc ? Object.keys(S.board.hexes) : w.arc || []), inTwist = new Set(art && !hasArc ? Object.keys(S.board.hexes) : w.arc_twist || []), all = Object.keys(S.board.hexes).filter((l) => l !== me.hex && inTwist.has(l));
  const brackets = art ? [["short", rg.short]] : [["long", rg.long], ["medium", rg.medium], ["short", rg.short]];
  // the minimum-range ring: every hex at a distance of the minimum or less carries the penalty (the book's rule: minimum - distance + 1, so the hex AT the
  // minimum is still penalised), so the ring goes round the hex at distance `min` (the owner, 2026-12-06: it had left that hex out)
  if (rg.min) brackets.push(["min", rg.min]);
  for (const [band, n] of brackets) {
    if (!(n >= 1)) continue;
    const d = boundaryPath(all, (l) => dist(me.hex, l) <= n && inTwist.has(l));
    // a dark underlay so the darker greens (long range above all) still show on green ground (the owner, 2026-12-06: no line was seen at long range's edge)
    if (d) el("path", { d, fill: "none", stroke: "#000", "stroke-opacity": ".55", "stroke-width": 4.6 * sw, "stroke-linejoin": "round", "stroke-linecap": "round", "pointer-events": "none" }, layer);
    if (d) el("path", { d, fill: "none", stroke: col[band], "stroke-width": 2.4 * sw, "stroke-linejoin": "round", "stroke-linecap": "round", "pointer-events": "none" }, layer);
  }
  // the weapon's own arc: the edges between a hex it can bear on and one it cannot, within its longest range
  const within = Object.keys(S.board.hexes).filter((l) => l !== me.hex && dist(me.hex, l) <= (art ? rg.short : rg.long) + 1);
  const arcNow = art && !hasArc ? "" : boundaryPath(within, (l) => inNow.has(l)), arcAny = art && !hasArc ? "" : boundaryPath(within, (l) => inTwist.has(l));
  if (arcAny) el("path", { d: arcAny, fill: "none", stroke: "#fff", "stroke-width": 2 * sw, "stroke-linejoin": "round", "pointer-events": "none" }, layer);
  if (arcNow && arcNow !== arcAny) el("path", { d: arcNow, fill: "none", stroke: "#fff", "stroke-width": 1.4 * sw, "stroke-dasharray": `${4 * sw} ${3 * sw}`, "pointer-events": "none" }, layer);   // the arc as it stands: the edge of what needs a twist
  if (O.cvd) for (const [band, n] of brackets) { if (band === "min") continue; const h = Object.keys(S.board.hexes).find((l) => dist(me.hex, l) === n && inTwist.has(l)); if (!h) continue; const [x, y] = at(h); const t = el("text", { x, y: y + 3 * sw, "text-anchor": "middle", "font-size": 9 * sw, "font-weight": 700, fill: col[band], "pointer-events": "none" }, layer); t.textContent = band[0].toUpperCase(); }
}
// LINE-OF-SIGHT SHADE (the owner, 2026-12-06): every hex the active unit cannot see is darkened. The engine answers `los_from` for a hex; while a
// move is planned the origin is the LAST WAYPOINT placed (else the unit's own hex), so the shade follows the route being drawn.
function losOrigin() {
  const u = activeUnit(); if (!u || !u.hex || !S.req || !O.los) return null;
  const k = S.req.kind;
  if (moving()) return { unit: u.id, hex: S.way && S.way.length ? S.way[S.way.length - 1] : u.hex };
  if (["declaration", "target", "physical", "tag", "device"].includes(k)) return { unit: u.id, hex: u.hex };
  return null;
}
function drawLosShade(layer) {
  const o = losOrigin(); if (!o) return;
  const key = `${o.unit}:${o.hex}`;
  // answers already had for this question are used again (code review E11: the trace covers every hex of the board, and a route drawn back and
  // forth asked again for the same waypoints); the board does not change while one question waits
  if (!S.losCache || S.losCache.seq !== S.seq) S.losCache = { seq: S.seq, m: new Map() };
  if ((!S.losFor || S.losFor.key !== key) && S.losCache.m.has(key)) S.losFor = { key, unit: o.unit, set: S.losCache.m.get(key) };
  if (!S.losFor || S.losFor.key !== key) {
    if (S.losAsk !== key) {
      S.losAsk = key; const seq = S.seq;
      query({ q: "los_from", unit: o.unit, hex: o.hex }).then((r) => { if (S.losAsk !== key || seq !== S.seq) return; S.losFor = { key, unit: o.unit, set: r && r.los ? new Set(r.los) : null }; if (S.losFor.set && S.losCache.seq === seq) { if (S.losCache.m.size > 64) S.losCache.m.clear(); S.losCache.m.set(key, S.losFor.set); } drawMap(); }, () => { S.losAsk = null; });
    }
  }
  const seen = S.losFor && S.losFor.unit === o.unit ? S.losFor.set : null;      // the last answer for this unit stays up until the new one arrives (no flash)
  if (!seen) return;
  // ONE PATH for all the shaded hexes, those on screen only (the owner's third report, 2026-12-16: about 1000 shade polygons made again with every 3D
  // frame cost up to 173 ms a frame on his laptop). One fill for the whole path, so where two shaded hexes overlap in 3D the shade is not doubled.
  const vb = svg.viewBox.baseVal, W = vb.width, H = vb.height; let d = "";
  for (const label of Object.keys(S.board.hexes)) { if (seen.has(label)) continue; const [x, y] = P(label, 0, 0); if (x < -80 || y < -80 || x > W + 80 || y > H + 80) continue; d += "M" + HP(label, 0.98).trim().split(/\s+/).join("L") + "Z"; }
  if (d) el("path", { d, fill: "#000", "fill-opacity": ".45", "pointer-events": "none" }, layer);
}
// the dashes of the shot line, in screen pixels (the owner, 2026-12-06: 5 4 was too small to see; 8 to 10 to start with; the one place to tune it)
const SHOT_DASH = "10 6";
// the line from the attacker to the target with the range on it
function drawShotLine(layer, from, to, range) {
  const a = unit(from), t = tgtOf(to); if (!a || !t || !a.hex || !t.hex) return;
  const on = S.fire ? [...S.fire.assign.values()].includes(to) : S.decl && S.decl.sel.size > 0;
  // a hex target is outlined on the map (it has no placard)
  if (t.isHex) el("polygon", { points: HP(t.hex, 0.95), fill: "#e07468", "fill-opacity": on ? ".30" : ".15", stroke: "#e07468", "stroke-width": 3 * lsc(t.hex), "pointer-events": "none" }, layer);
  // THE LINE LIES ON THE GROUND AND KEEPS ITS LOOK (the owner, 2026-12-06: the dashes changed size, and the line seemed to rise off the ground, with the
  // camera's angle and distance): both ends are at table level (height 0, not the unit's base height), and the width and dashes are fixed screen
  // pixels, not scaled by the perspective of the two hexes (the label still scales)
  const s = (sc(a.hex) + sc(t.hex)) / 2, [x1, y1] = at(a.hex, 0), [x2, y2] = at(t.hex, 0);
  el("line", { x1, y1, x2, y2, stroke: "#e07468", "stroke-width": on ? 2.6 : 2, "stroke-opacity": on ? "1" : ".7", "stroke-dasharray": on ? "" : SHOT_DASH, "pointer-events": "none" }, layer);
  const mx = (x1 + x2) / 2, my = (y1 + y2) / 2, txt = String(range ?? "") + "h", g = el("g", { "data-mine": -1, style: "cursor:pointer" }, layer);
  el("rect", { x: mx - (4 + txt.length * 3.5) * s, y: my - 8 * s, width: (8 + txt.length * 7) * s, height: 16 * s, rx: 8 * s, fill: "#000", stroke: "#e07468", "stroke-width": 1.2 * s }, g);
  const tx = el("text", { x: mx, y: my + 4 * s, "text-anchor": "middle", "font-size": 11 * s, "font-weight": 700, fill: "#fff", "pointer-events": "none" }, g); tx.textContent = txt;
}
// FIRE AS IT IS DECLARED (the owner, 2026-12-03: "attack arrows should start filling the board as units fire"): every question carries the fire declared
// so far this phase, both sides', with the weapons and their target numbers, never rolls or results (those wait until every unit has declared).
// The list is the engine's; the plan this page is playing for a unit that has not finished declaring keeps its arrow until the engine lists it.
function syncDeclared(list, hexList) {
  const keep = UI.mine.filter((m) => S.script && m.aid === S.script.unit && !list.some((x) => x.a === m.aid));
  // fire at hexes comes as its own list (the owner, 2026-12-12: arrows, numbers and the full math for attacks at hexes too); each weapon carries its parts
  const hexes = (hexList || []).map((x) => ({ a: (unit(x.a) || {}).name || "", aid: x.a, t: "hex " + x.hex, tid: "hex:" + x.hex, w: x.w.map((y) => ({ n: y.name, tn: y.tn, parts: y.parts })) }));
  UI.mine = list.map((x) => ({ a: (unit(x.a) || {}).name || "", aid: x.a, t: (tgtOf(x.t) || {}).name || "", tid: x.t, w: x.w.map((y) => ({ n: y.name, tn: y.tn, parts: y.parts })) })).concat(hexes, keep);
}
// FAINT MOVED-PATH LINES (the owner, 2026-12-12): every unit that moved this turn keeps the line of its move, brighter when it is the one selected
function drawMoved(layer) {
  const focus = new Set([(activeUnit() || {}).id, UI.last && UI.last.kind === "unit" ? UI.last.id : -1]);
  for (const u of S.units) {
    if (u.destroyed || !u.route || u.route.length < 2 || !u.moved) continue;
    const pts = [...u.route.filter((h) => S.board.hexes[gnd(h)]), ...(u.hex && u.route[u.route.length - 1] !== u.hex ? [u.hex] : [])].map((h) => at(h, 0));
    if (pts.length < 2) continue;
    const hi = focus.has(u.id), col = O.cvd ? teamColour(u) : u.team !== S.myTeam ? "#e07468" : "#8fd1ff";
    el("polyline", { points: pts.map((p) => p.join(",")).join(" "), fill: "none", stroke: col, "stroke-width": hi ? 3 : 1.8, "stroke-opacity": hi ? ".8" : ".28", "stroke-linejoin": "round", "stroke-dasharray": hi ? "" : "5 4", "pointer-events": "none" }, layer);
  }
}
// the attacks declared in this phase stay on the field (Section 14, K2): muted, unless the attacker or the target is the one selected
function drawMyAttacks(layer) {
  const focus = new Set([(activeUnit() || {}).id, UI.last && UI.last.kind === "unit" ? UI.last.id : -1, S.fire ? S.fire.tcur : -1]);
  UI.mine.forEach((m, i) => {
    const A = unit(m.aid), T = tgtOf(m.tid); if (!A || !T || !A.hex || !T.hex) return;
    const hi = focus.has(m.aid) || focus.has(m.tid), s = (sc(A.hex) + sc(T.hex)) / 2, [x1, y1] = at(A.hex, 0), [x2, y2] = at(T.hex, 0), col = hi ? "#ffd400" : A.team !== S.myTeam ? "#e07468" : "#ffffff";
    // a declared attack's arrow is wider than the plan's, with a dark edge, and its box holds the number of weapons alone (the owner, 2026-12-16: the box
    // with the to-hit number covered the Atlas's torso twist arrow; "Simplify the attack arrow's box to just the number of weapons in the attack. Make the
    // attack arrows of previously declared attacks a bit wider."). The weapons and their numbers are a tap (or a long press) on it.
    const g = el("g", { "data-mine": i, style: "cursor:pointer" }, layer);
    el("line", { x1, y1, x2, y2, stroke: "#000", "stroke-width": 5.6, "stroke-opacity": hi ? ".5" : ".2", "pointer-events": "none" }, g);
    el("line", { x1, y1, x2, y2, stroke: col, "stroke-width": 3.6, "stroke-opacity": hi ? ".85" : ".35", "pointer-events": "none", "data-mine-line": i }, g);
    const mx = (x1 + x2) / 2, my = (y1 + y2) / 2, txt = String(m.w.length);
    el("rect", { x: mx - (6 + txt.length * 3) * s, y: my - 8 * s, width: (12 + txt.length * 6) * s, height: 16 * s, rx: 8 * s, fill: "#000", "fill-opacity": hi ? ".85" : ".5", stroke: col, "stroke-opacity": hi ? "1" : ".5", "stroke-width": 1.2 * s, "data-mine-box": i }, g);
    const tx = el("text", { x: mx, y: my + 4 * s, "text-anchor": "middle", "font-size": 10 * s, "font-weight": 700, fill: "#fff", "fill-opacity": hi ? "1" : ".5", "pointer-events": "none" }, g); tx.textContent = txt;
  });
}
function drawAim(layer) {
  if (!S.decl) return;
  for (const [wid, hex] of Object.entries(S.decl.aim)) { const s = sc(hex), [x, y] = at(hex); el("circle", { cx: x, cy: y, r: R * 0.6 * s, fill: "none", stroke: "#e07468", "stroke-width": 2.5 * s, "stroke-dasharray": `${4 * s} ${3 * s}`, "pointer-events": "none" }, layer); el("circle", { cx: x, cy: y, r: 3 * s, fill: "#e07468", "pointer-events": "none" }, layer); }
  if (S.decl.aimFor) for (const label of MV.order(Object.keys(S.board.hexes))) { const p = el("polygon", { points: HP(label), fill: "transparent", style: "cursor:crosshair", "data-aimhex": label }, layer); p.addEventListener("click", () => setAim(label)); }
}
HANDLERS.declaration = (r) => {
  S.sel = r.unit;
  if (scriptDecl(r)) return;
  S.decl = { req: r, rows: r.weapons, sel: new Set(), aim: {}, charge: new Set(r.weapons.filter((w) => w.charge).map((w) => w.name)), focus: (r.weapons.find((w) => w.in_range) || r.weapons[0] || {}).id, aimFor: null, bin: null, strike: 0, groups: [] };
  UI.last = isHexKey(r.target) ? { kind: "hex", l: hexOfKey(r.target) } : { kind: "unit", id: r.target };
  if (r.target_hex) MV.centreOn(r.target_hex);      // the selected target is the centre, at the camera's own angle and distance (the owner, 2026-12-05)
};
// ---- the numbers of the fire phase
const oddsOf = (tn) => { if (tn == null) return null; let n = 0; for (let a = 1; a <= 6; a++) for (let b = 1; b <= 6; b++) if (a + b >= tn) n++; return n / 36; };
const wDamage = (w) => (w.damage || (w.ev != null && oddsOf(w.tn) ? w.ev / oddsOf(w.tn) : 0) || 0);
function heatIfFired() { const D = S.decl, r = D.req, h = S.fire ? fireTotals().heat : [...D.sel].reduce((a, id) => a + ((D.rows.find((w) => w.id === id) || {}).heat || 0), 0); return Math.max(0, r.heat + r.move_heat + (r.other_heat || 0) + h - r.dissipation); }
function declSheet() { if (S.fire) syncAssign(); redraw(); }
// the Strike button: the weapons worth their heat first (best damage per heat, up to a comfortable end-of-turn heat); pressed again, everything in range
// ALPHA STRIKE! (the third press): everything in range, and the torso twist that leaves the fewest weapons unable to bear
// WHAT CAN BEAR ON THE TARGET (the owner, 2026-12-01: Strike picked a rear-mounted laser with no arc on the Hunchback, Alpha Strike! took every weapon): a weapon counts
// only when the target's hex is inside its firing arc as the unit stands (`now`) or with some torso twist / arm flip (`twisted`); a row with no arc list counts
function targetHexNow() { const D = S.decl, t = S.fire ? unit(S.fire.tcur) : null; return (t && t.hex) || (D && D.req.target_hex) || null; }
function bears(w, twisted) {
  const th = targetHexNow(), list = twisted ? (w.arc_twist || w.arc) : w.arc;
  return !th || !Array.isArray(list) || list.includes(th);
}
// THE THIRD TIER'S SECONDARY TARGETS (the owner, 2026-12-01: "Third tier should look for the best secondary targets for all weapons that can't engage the primary target.
// If they don't have a firing solution they don't fire."): after the twist, every weapon the primary target did not take goes to the enemy where it is worth
// the most (expected damage, in the preview that already counts the secondary-target penalty), among those it can bear on, reach and see; a weapon with no
// such target stays off. The weapons put on a secondary target by this press are remembered, so the next press (back to Strike) takes them off again.
function dropAlphaSecondaries() { const F = S.fire; if (!F || !F.alphaSec) return; for (const id of F.alphaSec) F.assign.delete(id); F.alphaSec = null; }
async function alphaSecondaries() {
  const F = S.fire, D = S.decl; if (!F || !D) return;
  await refreshPreview(false);                                   // the primary is set now: the other targets are secondary (+1) and their rows say what each weapon can do there
  if (S.fire !== F || !S.decl) return;
  const th = UI.twist != null, taken = new Set(F.assign.keys()), picked = new Set(), others = S.req.enemies.map((e) => e.id).filter((t) => t !== F.tcur);
  F.alphaSec = new Set();
  for (const w of S.decl.rows) {
    if (taken.has(w.id) || w.jammed || S.decl.charge.has(w.name)) continue;
    let best = null;
    for (const t of others) {
      const e = F.pvt.get(t), tu = unit(t); if (!e || !e.req || !tu || !tu.hex) continue;
      const row = e.req.weapons.find((x) => x.id === w.id); if (!row || !row.in_range || row.tn == null || row.jammed) continue;
      const ar = F.arcs[w.id] || {}, list = th ? (ar.arc_twist || ar.arc) : ar.arc;
      if (Array.isArray(list) && !list.includes(tu.hex)) continue;       // no arc on that one
      const v = row.ev || 0; if (!best || v > best.v || (v === best.v && row.tn < best.tn)) best = { t, v, tn: row.tn };
    }
    if (best) { F.assign.set(w.id, best.t); F.alphaSec.add(w.id); picked.add(best.t); }
  }
  if (picked.size) { for (const t of picked) if (!F.order.includes(t)) F.order.push(t); toast(`Alpha Strike!!!: ${F.alphaSec.size} weapon${F.alphaSec.size > 1 ? "s" : ""} on ${picked.size} other target${picked.size > 1 ? "s" : ""}`); }
  redraw();
}
// the torso twist that costs the fewest weapons that could reach the target (null: no twists on offer)
function bestTwist() {
  const D = S.decl; if (!D || !D.req.twists) return null;
  const usable = D.rows.filter((w) => w.in_range && !w.jammed && bears(w, true)), lost = (tw) => usable.filter((w) => tw.out.includes(w.id)).length;
  return D.req.twists.filter((t) => !t.flip).reduce((a, t) => (a == null || lost(t) < lost(a) ? t : a), null);
}
// Strike tiers 1 and 2 pick the weapons that bear on the target WITHOUT a twist. When none does (the target is off the front of the arms and torso)
// they did nothing and only the third tier fired (the owner, 2026-12-05: "Strike Tier 1 and 2 did nothing"): now they use the best twist, as tier 3 does
function strikeTwisted(level) {
  const D = S.decl, best = bestTwist(); if (!D || !best) return false;
  UI.twist = best.twist !== 0 ? best.twist : null; UI.flip = false;
  strikePick(level, new Set(best.out));
  if (D.sel.size) toast(`No weapon bears on this target without turning the ${PT.stands(activeUnit()) ? "turret" : "torso"}: the strike uses the best way`);
  return D.sel.size > 0;
}
function alphaTwist() {
  const D = S.decl; if (!D || !D.req.twists) return;
  const usable = D.rows.filter((w) => w.in_range && !w.jammed && bears(w, true));
  const best = bestTwist();
  UI.twist = best && best.twist !== 0 ? best.twist : null; UI.flip = false;
  D.sel.clear(); for (const w of usable) if (!(best && best.out.includes(w.id)) && !assignedElsewhere(w)) D.sel.add(w.id);
}
function strikePick(level, twistOut) {
  const D = S.decl, r = D.req, usable = D.rows.filter((w) => w.in_range && !w.jammed && bears(w, !!twistOut) && !(twistOut && twistOut.has(w.id)) && !D.charge.has(w.name) && !assignedElsewhere(w));
  D.sel.clear();
  if (level === 1) { usable.forEach((w) => D.sel.add(w.id)); return; }
  // heat the unit would end the turn with: NOT clamped at zero until the end, so spare heat sinks absorb weapon heat (the owner, 2026-12-01 P18 item 14:
  // the old clamp threw spare dissipation away, so an Asymptote with room to spare picked 2 of its 4 medium lasers)
  let net = r.heat + r.move_heat + (r.other_heat || 0) - r.dissipation;
  for (const w of usable.slice().sort((a, b) => (b.ev || 0) / ((b.heat || 0) + 0.5) - (a.ev || 0) / ((a.heat || 0) + 0.5))) { if ((w.heat || 0) === 0 || Math.max(0, net + w.heat) <= 8) { D.sel.add(w.id); net += w.heat || 0; } }
}
async function setWeapons(extra) {
  const D = S.decl; if (!D) return;
  const aim = {}; for (const [k, v] of Object.entries(D.aim)) aim[k] = v;
  if (S.fire) {   // before the target is chosen: the settings belong to the unit; the answer is the whole preview again
    const F = S.fire, seq = S.seq, p = primaryOf(), keepSel = new Set(D.sel);
    const r = await query({ q: "set", unit: F.unit, target: F.tcur, hexes: F.hexes, ...(p != null ? { primary: p } : {}), charge: [...D.charge], aim, ...(S.aim ? { aimed: { [F.tcur]: S.aim.loc } } : {}), ...extra });
    if (seq !== S.seq || S.fire !== F) return;
    if (r.error) { D.req.error = r.error; declSheet(); return; }
    ingest(r); fireRebuild();
    for (const id of keepSel) { const w = S.decl && S.decl.rows.find((x) => x.id === id); if (!w || !w.in_range) S.decl && S.decl.sel.delete(id); else S.decl.sel.add(id); }
    declSheet(); return;
  }
  const r = await query({ q: "set", unit: D.req.unit, charge: [...D.charge], aim, ...extra });
  if (r.error) { D.req.error = r.error; declSheet(); return; }
  D.rows = r.weapons; for (const id of [...D.sel]) { const w = D.rows.find((x) => x.id === id); if (!w || !w.in_range) D.sel.delete(id); }
  declSheet();
}
function setAim(hex) { const D = S.decl; if (!D || !D.aimFor) return; D.aim[D.aimFor] = hex; D.aimFor = null; setWeapons({}); }

HANDLERS.physical = (r) => {
  S.sel = r.unit; { const o = physOpts().map((x) => x.target), m = meddleAim("target", o); if (m != null) S.phys.target = m; }
  const id = physTarget(), t = tgtOf(id); UI.last = t && t.isHex ? { kind: "hex", l: t.hex } : { kind: "unit", id };
  if (t && t.hex) MV.centreOn(t.hex);
};

// ---- end phase (switches that matter for the expected heat)
HANDLERS.end_phase = (r) => {
  S.sel = r.unit;
  const e = r.equipment, h = r.heat;
  const jam = (e.jammed || []).map((j) => `<label class="sw"><input type="checkbox" data-act="sw-unjam" data-name="${esc(j.name)}" ${j.unjam ? "checked" : ""}> Try to clear the jam on ${esc(j.name)} next turn</label>`).join("");
  // asked about cooling only when heat nobody could plan for (outside heat, a new engine hit) arrived after the firing phase began and
  // pushes the unit above its heat tolerance (the owner, 2026-12-09); otherwise the Flush flag in the firing phase is the place to choose
  const surprise = h.unforeseen > 0 && h.projected > h.tolerance && !h.flushed;
  sheet(`<h3>${esc(r.name)}: before the Heat Phase</h3>${errLine(r)}${surprise ? `<div class="msg"><b class="warnt">Unexpected heat: +${h.unforeseen}</b> this turn. Expected heat at the end of the turn: <b class="${h.projected >= 14 ? "err" : "warnt"}">${h.projected}</b>, above your tolerance of ${h.tolerance}.</div>
    ${e.coolant.pods ? coolantRow(e) : ""}${e.radical.has ? radicalRow(e) : ""}` : ""}
    ${jam}
    ${powerRow(e)}
    <div class="row"><button class="go" data-act="end-go">Continue</button></div>`);
};
// VOLUNTARY SHUTDOWN (Core p.105; engine pass 2026-11-24): shut down in this End Phase; a 'Mech shut down by choice stays down until
// its player asks for a restart in a later End Phase (heat checks apply).
function powerRow(e) {
  const p = e.power; if (!p) return "";
  if (p.shutdown && p.by_choice) return `<div class="sw"><label>Shut down by choice</label><button class="sm ${p.request === "on" ? "go" : ""}" data-act="sw-power" data-v="${p.request === "on" ? "" : "on"}">${p.request === "on" ? "&#10003; Restart this End Phase" : "Restart this End Phase"}</button></div>`;
  if (p.shutdown) return "";
  return `<div class="sw"><label>Power plant</label><button class="sm ${p.request === "off" ? "go" : ""}" data-act="sw-power" data-v="${p.request === "off" ? "" : "off"}">${p.request === "off" ? "&#10003; Shut down this End Phase" : "Shut down this End Phase"}</button></div>`;
}
