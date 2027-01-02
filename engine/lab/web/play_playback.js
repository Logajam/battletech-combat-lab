"use strict";
// BATTLEROM play page: SPECTATOR PLAYBACK (the owner, 2026-12-15: "slowing down their actions to something that can be followed").
// The engine sends every replay step as it happens (play_session.rs `Link::feed`; play_poll's "feed_from"). Every move and attack (the person's own
// too, the owner 2026-12-16: "play out your own actions") is shown one at a time before the next question: a move hops its piece hex by hex along its
// route, turning where it turns; a jump is one arc; an attack, AS DECLARED, draws its line out of the attacker towards the target while the unit card
// (the selcard) lists its weapons with their to-hit numbers (what hit shows at the phase's end, as before). For the OTHER side's actions the camera
// follows (the unit, the line's tip) and goes back to where it was after each one (the owner: "Camera tilt happens every time the opponent declares an
// action, then returns to you as you plan your own action"); a person who only watches keeps following. It follows by TURNING where it stands, not
// by moving (the owner, 2026-12-16: "I want to Pan and Tilt to follow the action. What is currently happening is Dolly and Truck."): mapview.js
// `followStart`, tabletop.js `aimStart`. A bar pauses, steps, changes the speed, skips the rest, and lets the camera alone.
//
// IN DECLARATION ORDER (the owner, 2026-12-16: "Turns and thus the animation should happen when a unit declares its action. (So I fire 1. It fires 1. I
// don't fire 1. It fires 1.)"): an attack is shown from the engine's DECLARATION item (k "decl", history.rs `decl_item`), sent as each unit declares,
// before the person's next question; a unit that holds fire has one too and is shown briefly. The resolved attack steps that follow the declarations
// (k "fire", "phys") change nothing on the map and are not shown again.
//
// PACING (the owner left it to us): a hex or a turn takes 0.3 s, and one unit's whole move at most 5 s (a fast unit's hops get shorter); a jump is one
// 0.8 s hop. An attack line travels 0.05 s a hex (0.2 s at least, 0.6 s at most; the owner, 2026-12-16: "Attack draw can be faster. (Though linger
// time seems good so far.)"), then stays on screen as long as before: the linger is what the first pacing left after the line landed, 0.3 to
// 1.1 s, longer for a longer weapon list (the owner, 2026-12-16: "longer arrows should take a bit longer ... a minimum time on screen so the attacks
// list can be recognized ... max time is 2 seconds"). The speed button multiplies all of these.
const PB = {
  got: 0,            // how many fed steps this page has taken (play_poll's "feed_from")
  q: [],             // the steps not shown yet
  held: null,        // unit states of attack steps not yet put on the map (pbApply)
  hist: [],          // the steps shown, for REC while no question waits (tt_layer.js `ownRecord`); the browser build's engine page holds the same objects
  hold: false,       // REC is open on a battle that has no question to wait at: the playback stands still until it is closed
  busy: false, watch: false,
  end: null,          // a watched battle's end, once the engine has finished it (`pbAwaitEnd`): "Jump to end" lights up
  jumped: false,      // "Jump to end" was pressed: nothing more is played, `loop` shows the end
  awaiting: false,    // `pbAwaitEnd` is running
  speed: +pref("pbspeed", "1") || 1, paused: false, stepping: false, skip: false, followWatch: pref("pbfollow", "1") !== "0", followLive: pref("pbfollow_live", "1") !== "0",
  anim: null,        // the attack line being drawn: {a, b, t, fire, done, hits}
  card: null,        // the selcard's content while an attack is shown
  aim: null,         // where the following camera looks: {a, b, t} = the point t of the way from hex a to hex b (the moving piece, the line's tip)
  aimLeft: 0,        // how far the camera still has to turn to get there (degrees; screen pixels in the flat view)
  // the page checks (Playwright: navigator.webdriver) play their battles at full speed unless they ask for playback (localStorage bm_playback = 1)
  on: !navigator.webdriver || pref("playback", "") === "1",
  behind: null,      // a function: true while an online watcher's page is far behind the game (it joined late, or the link stalled): steps are not animated
  footstep: null,    // FOOTSTEP SOUND HOOK (the owner: "Eventually I'd like an audible 'Foot step' sound per hex moved"): a function({unit, hex, n, mode, jump}) called per hex (jump: a jump's landing)
  turnstep: null,    // FACING SOUND HOOK (the owner, 2026-12-16: "muted version when it spends a tick changing facing"): a function({unit, hex, mode}) per facing tick
  jumpstart: null,   // JUMP SOUND HOOK (the owner, 2026-12-16: "Rocket and thump sound for jumping"): a function({unit, from, to, mode, ms}) as a jump's arc starts
  blastSeen: new Set(), // the event numbers ("x") of the explosions already taken: a declaration's item and the step after it carry the same records, each plays once
  pend: [],          // the explosions waiting for the attack phase's end, in declaration order: {hex, style, n}
  blasts: [],        // the explosions being shown: {hex, style, n, t, seed} (t 0..1 through the blast; drawPbBlasts)
  blast: null,       // EXPLOSION SOUND HOOK (the owner, 2026-12-19: "an explosion graphic ... as well as an explosion sound"): a function({hex, style, n, ms}) as a blast starts
  wiped: null,       // the hexes the last barrage struck (pbBarrage)
  falls: [],         // the buildings shown coming down: {hex, n, t} (t 0..1; drawPbFalls)
  collapse: null,    // COLLAPSE SOUND HOOK: a function({hex, n, ms}) as a building starts to come down
  attackSound: null, // WEAPON SOUND HOOK (the owner, 2026-12-16: "accompanied by weapon sound effects someday"): a function({unit, target, weapons, fire}) as each line starts
};
const PB_HEX = 300, PB_MOVE_CAP = 5000, PB_JUMP = 800, PB_LEAD = 250, PB_SPEEDS = [0.5, 1, 2, 4];
// before an action starts, the camera turns to it: at most this long (ms at 1x), so a swing round to something behind reads as a turn, not a jump
const PB_SWING_MAX = 900;
// a unit that holds fire: its card stays this long (ms at 1x) once the camera has turned to it
const PB_HOLD = 600;
const PB_LINE_HEX = 50, PB_LINE_MIN = 200, PB_LINE_MAX = 600;
// the first pacing (its line 0.1 s a hex, 0.4 to 1.2 s; on screen 1.5 to 2 s): only its linger, the time after the line landed, is kept
const PB_OLD_LINE_HEX = 100, PB_OLD_LINE_MIN = 400, PB_OLD_LINE_MAX = 1200, PB_SHOW_MIN = 1500, PB_SHOW_MAX = 2000, PB_SHOW_WEAPON = 80;
// an attack's line time and its whole time on screen (ms at 1x) for a distance in hexes and a number of weapons
const pbAttackTimes = (hexes, weapons) => {
  const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));
  const line = clamp(hexes * PB_LINE_HEX, PB_LINE_MIN, PB_LINE_MAX), old = clamp(hexes * PB_OLD_LINE_HEX, PB_OLD_LINE_MIN, PB_OLD_LINE_MAX);
  const linger = clamp(old + 800 + weapons * PB_SHOW_WEAPON, PB_SHOW_MIN, PB_SHOW_MAX) - old;
  return { line, show: line + linger };
};
const PB_FACES = ["N", "NE", "SE", "S", "SW", "NW"];
const pbUnit = (label) => S.units.find((u) => u.name === label);
const pbHeld = () => PB.hold || (PB.paused && !PB.stepping);
const pbFrame = () => new Promise((r) => requestAnimationFrame(() => r()));
// THE FOLLOWING CAMERA: every frame of an action it turns toward PB.aim (mapview.js `follow`), at the playback's speed; returns the stop
function pbFollow() {
  let on = true, last = performance.now(); PB.aimLeft = 0;
  const tick = (now) => {
    if (!on) return;
    // never below 0: a frame's time stamp can lie before the moment the loop began, and a negative step turned the camera away without bound
    const dt = Math.max(0, Math.min(0.1, (now - last) / 1000)) * (pbHeld() ? 1 : PB.speed); last = now;
    if (PB.aim && !PB.hold) PB.aimLeft = MV.follow(PB.aim.a, PB.aim.b, PB.aim.t, dt) || 0;
    requestAnimationFrame(tick);
  };
  requestAnimationFrame(tick);
  return () => { on = false; };
}
// waits for the camera to turn to the action before it starts (at most ms of playback)
async function pbSettle(ms) {
  if (!PB.track) return;
  let done = 0, last = performance.now(); await pbFrame(); await pbFrame();
  while (done < ms && !PB.skip && PB.aimLeft > 3) { await pbFrame(); const now = performance.now(); if (!pbHeld()) done += (now - last) * PB.speed; last = now; }
}
// waits ms of playback time: longer at a slower speed, not at all when skipping, and not while paused
async function pbWait(ms) {
  let done = 0, last = performance.now();
  while (done < ms && !PB.skip) { await pbFrame(); const now = performance.now(); if (!pbHeld()) done += (now - last) * PB.speed; last = now; }
}
// DOES THE CAMERA FOLLOW? Two settings (the owner, 2026-12-20: "Follow the camera option needs to be doubled up": he turned it off to watch a bot game and it
// was off in his live game too): one for a battle being WATCHED (bots against bots, a spectator), one for the player's own games. The playback bar's
// button and the Menu's two toggles change the one that applies / the one named.
const pbFollows = () => (PB.watch ? PB.followWatch : PB.followLive);
function pbSetFollow(which, on) {
  if (which === "watch") { PB.followWatch = on; setPref("pbfollow", on ? "1" : "0"); } else { PB.followLive = on; setPref("pbfollow_live", on ? "1" : "0"); }
  if (typeof pbBar === "function" && PB.busy) pbBar(true);
}
async function pbGate() { while (PB.hold || (pbHeld() && !PB.skip)) await pbFrame(); }
// the steps of one poll; resolves when they have been shown (play_questions.js `loop` waits for it before the question or the end)
async function pbTake(p) {
  if (!p || !Array.isArray(p.feed) || p.feed_from !== PB.got) return;
  PB.got += p.feed.length;
  // ONLINE WATCHERS: the host's lobby sends the same steps on to everyone watching the game (lab_online.js `feedOut`; the guest's lobby ignores it)
  if (ONL && ONL.feedOut) { try { ONL.feedOut(p.feed); } catch (e) { console.error(e); } }
  PB.q.push(...p.feed);
  await pbDrain();
}
async function pbDrain() {
  if (PB.busy) return; PB.busy = true;
  let shown = false;
  try {
    while (PB.q.length && !PB.jumped) {
      while (PB.hold) await pbFrame();
      const it = PB.q.shift(), st = it.step || {}, behind = !!(PB.behind && PB.behind());
      // SKIP ENDS WITH ITS PHASE (the owner, 2026-12-21: "Pushed it once... the bots finished the game"). A watched bots-only game runs far ahead of its playback, so the queue
      // holds many phases (or the whole game); Skip used to stay on until the queue was empty. It now stays on only for the phase that was playing when it was pressed.
      if (st.phase != null) { const key = `${st.turn || 0}/${st.phase}`; if (PB.skip && PB.skipKey && PB.skipKey !== key) { PB.skip = false; PB.skipKey = null; } PB.curKey = key; }
      if (PB.watch && it.head && !S.board) pbBoot(it);
      const actor = st.unit ? pbUnit(st.unit) : null;
      // EVERY ACTION PLAYS, the person's own too (the owner, 2026-12-16: "Yes, play out your own actions. (I think this is more a grounding action to
      // give the game weight.)"). The camera goes to the OTHER side's actions only, and back after each one (the owner: "Camera tilt happens every
      // time the opponent declares an action, then returns to you as you plan your own action."); a watched battle has no view of its own to go back to.
      const show = PB.on && !PB.skip && !!S.board && !!actor && (st.k === "move" || st.k === "decl") && !behind;
      if (show) {
        if (!shown) { shown = true; pbBar(true); }
        PB.track = pbFollows() && (PB.watch || actor.team !== S.myTeam);
        PB.aim = null;
        const stop = PB.track ? (MV.followStart(), pbFollow()) : null;
        try {
          await pbGate();
          if (PB.watch) setPhase(`Watching · Turn ${st.turn || 0} · ${st.phase || ""}`);
          if (st.k === "move") { try { await pbMove(it); } finally { MV.figPace(0); } await pbMineBlasts(it); } else await pbDecl(it);
        } finally {
          // the camera turns back to the player's own view (a watched battle has none: it stays on the last action)
          if (stop) { stop(); MV.followEnd(!PB.watch); }
          PB.aim = null;
        }
        PB.stepping = false;
      }
      else if (PB.on && !PB.skip && !behind && S.board && st.k !== "decl") {
        // the blasts this step's events carry that no declaration showed (a booby trap, a scatter): mines go off NOW (a unit entered the hex), the rest wait
        // for the phase's end with the declared ones (the owner, 2026-12-20)
        const ev = (it.events || []).filter((e) => e.k === "BLAST" && e.w && !e.o && pbNewBlast(e)).map((e) => ({ hex: e.w, style: e.s || "big", n: e.n || 0, aim: e.a }));
        const now = ev.filter((x) => x.style === "mine");
        PB.pend.push(...ev.filter((x) => x.style !== "mine"));
        // a step that is not part of a phase's attacks (a "fire" or "phys" step is one unit's results, inside the phase) ends the phase's wait
        const end = st.k !== "fire" && st.k !== "phys" && st.k !== "move";
        const bs = [...now, ...(end ? PB.pend.splice(0) : [])];
        if (bs.length) {
          if (!shown) { shown = true; pbBar(true); }
          await pbGate();
          // the camera turns to the hex the first shell was AIMED at (the owner, 2026-12-21: "focus on the hex that was targeted rather than the explosion itself"; it is the
          // explosion's own hex when the shell did not scatter) and looks at it from near enough to see the whole of its area (the owner, 2026-12-20: the blast of
          // an Arrow IV at a distant hex was "very, very tiny": the hexes were small there and the camera was elsewhere)
          PB.track = pbFollows(); PB.aim = null;
          const stop = PB.track ? (MV.followStart(), pbFollow()) : null;
          try {
            if (stop) { PB.aim = { a: bs[0].aim || bs[0].hex, t: 0 }; await pbSettle(PB_SWING_MAX); }
            await pbBlast(bs, !end ? 0 : PB_BLAST_STAGGER);
          } finally { if (stop) { stop(); MV.followEnd(!PB.watch); } PB.aim = null; PB.track = false; }
        }
      }
      // A BUILDING THAT CAME DOWN is shown falling while it still stands on the board (pbApply changes the hex). Explosions still waiting play first: they did it.
      const falls = PB.on && !PB.skip && !behind && S.board && st.k !== "decl" ? (it.events || []).filter((e) => e.k === "BUILDING_DOWN" && e.w && pbNewBlast(e)).map((e) => ({ hex: e.w, n: e.n || 0 })) : [];
      if (falls.length) {
        if (!shown) { shown = true; pbBar(true); }
        await pbGate();
        PB.track = pbFollows(); PB.aim = null;
        const stop = PB.track ? (MV.followStart(), pbFollow()) : null;
        try {
          if (PB.pend.length) await pbBlast(PB.pend.splice(0), PB_BLAST_STAGGER);
          if (stop) { PB.aim = { a: falls[0].hex, t: 0 }; await pbSettle(PB_SWING_MAX); }
          await pbCollapse(falls);
        } finally { if (stop) { stop(); MV.followEnd(!PB.watch); } PB.aim = null; PB.track = false; }
      }
      if (!PB.skip && !behind && typeof sndEvents === "function") try { sndEvents(it.events); } catch (e) { /* a sound must never stop the game */ }
      if (PB.skip || behind) { PB.pend = []; S.strikes = (S.strikes || []).filter((k) => !k.landing); }
      pbApply(it); PB.hist.push(it);
      if (show) redraw();
    }
  } finally {
    PB.busy = false; PB.anim = null; PB.card = null; PB.skip = false; PB.skipKey = null;
    pbBar(PB.on && PB.watch && !S.over);
    if (S.board) redraw();
  }
}
// a step's units as the step left them (the next question, or the end, brings the full state). An attack is a DECLARATION (the owner, 2026-12-16):
// what it did is not shown until the phase's end (fire_end, phys_end), so a fire or physical step changes nothing on the map. A page that only
// watches has no questions: each step that changes the board brings what a question would (play_session.rs `board_state`; `takeBoard`), its
// units only those the step changed
function pbApply(it) {
  const st = it.step || {};
  if (PB.watch && it.units) takeBoard(it, true);
  else {
    // a step holds only the units that changed (history.rs): what a fire or physical step changed is held for the phase's end, not lost
    let state = {};
    if (st.k === "fire" || st.k === "phys") PB.held = { ...PB.held, ...st.state };
    else if (st.k !== "decl") { state = { ...PB.held, ...st.state }; PB.held = null; }
    S.units = S.units.map((u) => { const p = state[u.name]; return p ? { ...u, flip: false, ut: null, ...p } : u; });   // a step's unit carries `flip` only while the arms are flipped, so its absence clears the FLIP tag
    if (st.fx || PB.watch) { S.effects = st.fx || S.effects || { fires: [], mines: [], smoke: [] }; MV.setEffects(S.effects); }
  }
  if (PB.watch) pbWatchDecl(it);
  if (PB.watch && st.log && st.log.length) { feedLog(st.log); while (S.queue.length) S.shown.push(S.queue.shift().l); renderReport(); }
}
// A WATCHED BATTLE'S DECLARED FIRE (the owner, 2026-12-16: "the persistent attack lines that can be long clicked to see details of the attack are not"
// drawn): each fire declaration brings its unit's attacks as a question's "declared" would (play_session.rs `declared_json`); they stay on the board
// through the phase's results, as a player's do, and go when the next phase begins. PB.inMove: the movement phase, for the placards' TMM.
function pbWatchDecl(it) {
  const st = it.step || {};
  PB.inMove = st.k === "move";
  if (st.k === "decl" && st.of === "fire") {
    const u = pbUnit(st.unit), id = u ? u.id : -1;
    PB.dl = [...(PB.dl || []).filter((x) => x.a !== id), ...(it.declared || [])];
    PB.hl = [...(PB.hl || []).filter((x) => x.a !== id), ...(it.hex_declared || [])];
  } else if (st.k !== "fire" && st.k !== "fire_end") { PB.dl = []; PB.hl = []; }
  else return;
  syncDeclared(PB.dl, PB.hl);
}
// A GAME THAT ONLY WATCHES (the Lab's Watch: a Human team with no units): the first fed step carries the units and the board (as the replay
// mode builds them, tt_layer.js `replayBoot`)
function pbBoot(it) {
  const h = it.head, state = (it.step && it.step.state) || {};
  S.units = Object.keys(h.mechs || {}).map((label, i) => { const m = h.mechs[label];
    return { id: i, name: label, mech: m.name, team: h.teams[label], tons: m.tons, kind: m.kind, walk: 0, run: 0, jump: 0, max_heat: 30, sinks: 0, moved: null, crit_alive: {}, equipment: {}, weapons: [], ...(state[label] || {}) }; });
  fullFrom(h);
  if (it.units) takeBoard(it, true);   // the units as a question brings them: skills, MP, heat, weapons, slot names
  S.board = h.board; buildMap();
  setPhase("Watching · " + (h.team_order || []).join(" vs "));
  MV.fit(); chrome(); redraw();
}
function pbSet(label, patch) { S.units = S.units.map((u) => (u.name === label ? { ...u, ...patch } : u)); }
// A MOVE: the piece hops along the engine's route (MOVE_PATH: "HEX/S/MP", S = F forward, B backward, L / R a turn, E0-E5 entering with that facing, SL / SR / SBL / SBR
// a lateral shift); a jump has no route and is one hop
async function pbMove(it) {
  const st = it.step, me = pbUnit(st.unit), end = (st.state || {})[st.unit] || {};
  const es = (it.events || []).filter((e) => e.u === st.unit), path = es.find((e) => e.k === "MOVE_PATH"), mv = es.find((e) => e.k === "MOVE");
  const mode = (mv && mv.s) || (path && path.s) || "";
  const mines = (it.mines = it.mines || (it.events || []).filter((e) => e.k === "BLAST" && e.w && e.s === "mine").map((e) => ({ hex: e.w, n: e.n || 0, done: false })));
  let hops = [];
  if (path) {
    let f = PB_FACES.indexOf(me.facing);
    for (const e of String(path.w || "").split(/\s+/).filter(Boolean)) {
      const [hex, code] = e.split("/");
      // WALKING ON (the owner, 2026-12-24: "units face the generic direction until they reach their final hex"): the facing it comes on with, from the first hex
      if (code && code[0] === "E" && code.length === 2) f = +code[1];
      if (f >= 0 && code === "L") f = (f + 5) % 6; else if (f >= 0 && code === "R") f = (f + 1) % 6;
      hops.push({ hex, facing: f >= 0 ? PB_FACES[f] : end.facing, turn: code === "L" || code === "R" });
    }
  } else if (end.hex && end.hex !== me.hex) hops = [{ hex: end.hex, facing: end.facing, turn: false, jump: true }];
  // A PRONE UNIT THAT STANDS (the owner, 2026-12-16: "I saw a unit move while the prone tag stayed on for the movement"): the stand comes first, so the
  // PRONE flag goes before the first hop, not when the step's end state lands. A failed stand leaves it; a drop at the end comes with the end state.
  if (me.prone && es.some((e) => e.k === "STAND_ATTEMPT" && e.ok)) { pbSet(st.unit, { prone: false }); redraw(); }
  if (!hops.length) return;
  hops[hops.length - 1].facing = end.facing || hops[hops.length - 1].facing;   // a tripod's several hexsides are one entry: the end says where it faces
  PB.aim = { a: me.hex || hops[0].hex, t: 0 };
  await pbWait(PB_LEAD); await pbSettle(PB_SWING_MAX);
  const per = path ? Math.min(PB_HEX, PB_MOVE_CAP / hops.length) : PB_JUMP;
  let n = 0;
  // VEHICLES MOVE WITHOUT SOUND (the owner, 2026-12-24: "Vehicles do not stomp."): no step, facing tick or jump sound. A QuadVee is one while in vehicle form.
  const quiet = PT.driven({ ...me, ...end });
  const flown = PT.flownAt(me, end);   // a VTOL flies level: over each hex its height above the ground is worked out again (it rose and fell with every hill and roof)
  for (const h of hops) {
    if (PB.skip) return;
    MV.figPace(per / PB.speed);   // a figure walks a hex in the time the hex is shown (unit_figs.js)
    // A JUMP (the owner, 2026-12-16: jumps hop) is one arc from where it took off to where it lands, the camera along it, then the piece lands
    const jumped = !!h.jump && /jump/i.test(mode);   // an arc with no route that is not a jump (a charge's end) lands as a step
    if (h.jump && me.hex) {
      if (jumped && !quiet) pbHook(PB.jumpstart, { unit: st.unit, from: me.hex, to: h.hex, mode, ms: PB_JUMP / PB.speed });
      await pbGrow({ a: me.hex, b: h.hex, kind: "jump", id: me.id, via: pbVia(me.hex, h.hex, mv) }, PB_JUMP); PB.anim = null; if (PB.skip) return; }
    pbSet(st.unit, { hex: h.hex, facing: h.facing, ...(flown == null ? {} : { ut: { ...me.ut, level: PT.over(h.hex, flown) } }) });
    if (quiet) { /* no movement sound */ }
    else if (!h.turn) { n++; pbHook(PB.footstep, { unit: st.unit, hex: h.hex, n, mode, jump: jumped, tons: me.tons, hexes: hops.length }); }
    else pbHook(PB.turnstep, { unit: st.unit, hex: h.hex, mode });
    redraw(); PB.aim = { a: h.hex, t: 0 };
    if (!h.jump) await pbWait(per);
    // a mine goes off the moment the unit steps on it (the owner, 2026-12-20), not after the whole move
    const hit = mines.filter((m) => m.hex === h.hex && !m.done);
    if (hit.length && !PB.skip) { hit.forEach((m) => { m.done = true; }); await pbBlast(hit.map((m) => ({ hex: m.hex, style: "mine", n: m.n }))); }
  }
}
// a sound hook (play_sound.js), if one is set: it must never stop the game
function pbHook(fn, info) { if (typeof fn === "function") try { fn(info); } catch (e) { /* a sound hook must never stop the game */ } }
// A JUMP ROUND A MOUNTAIN (Core p.51: any of the shortest paths; 2027-01-01): the arc bends over the middle of the path the engine names (the MOVE
// event's `loc`, here `l`, absent for a straight one). The middle: one hex, or the two either side of it.
function pbVia(a, b, mv) {
  const over = String((mv && mv.l) || "").split(/\s+/).filter((h) => S.board.hexes[h]); if (!over.length) return null;
  const path = [a, ...over, b], n = path.length - 1;
  return [path[Math.floor(n / 2)], path[Math.ceil(n / 2)]];
}
// a line (an attack) or an arc (a jump) that grows from `a` to `b` over `ms`, the camera on its tip when it follows
async function pbGrow(anim, ms) {
  PB.anim = { t: 0, done: false, ...anim };
  let done = 0, last = performance.now();
  while (done < ms && !PB.skip) {
    await pbFrame(); const now = performance.now(); if (!pbHeld()) done += (now - last) * PB.speed; last = now;
    PB.anim.t = Math.min(1, done / ms);
    if (anim.kind === "jump") MV.figFly(anim.id, anim.a, anim.b, PB.anim.t, anim.via);
    PB.aim = { a: anim.a, b: anim.b, t: PB.anim.t };
    drawMap();
  }
  PB.anim.t = 1; PB.anim.done = true; drawMap();
}
// A DECLARATION (history.rs `decl_item`): each unit it declared on in turn, its weapons from the records it wrote as it declared; a unit that
// declared on none holds (or fired only at hexes) and is shown briefly
async function pbDecl(it) {
  const st = it.step, fire = st.of !== "phys", es = it.events || [];
  const mine = (t) => es.filter((e) => e.u === st.unit && e.o === t && (fire ? e.k === "ATTACK" : /^PHYS_/.test(e.k)));
  let shown = 0;
  for (const t of st.targets || []) {
    if (PB.skip) return;
    const shots = mine(t);
    if (shots.length) { shown++; await pbAttack(st.unit, t, shots, fire); }
  }
  if (!shown && !PB.skip) await pbHold(it);
  await pbHexBlasts(it, shown > 0);
}
// THE EXPLOSIONS (the owner, 2026-12-19: "Weapons that produce AE damage should have an explosion graphic when they go off as well as an explosion
// sound. Size should be based on the blast radius, and how the attack is delivered."). Three styles: "ripple" (airburst mortars, Apollo saturation)
// is a handful of small bursts, "mine" the same at ground level, "big" (artillery, booby traps) one blast that grows to the radius. The engine
// sends a BLAST event wherever the blast lands (a scatter lands where it landed: events.rs); a hit on a unit target has none, its ATTACK event
// is the blast, at the target's hex.
// the explosions of a phase start this far apart (ms at 1x), in declaration order, each without waiting for the one before
const PB_BLAST_STAGGER = 250;
// the smallest a hex's radius is drawn for a blast (screen pixels): a far hex in the 3D view is a few pixels wide, and an artillery strike must still be seen
const PB_BLAST_MIN_HEX = 16;
const PB_BLAST_MS = { big: 900, ripple: 800, mine: 700 };
// how long a blast lasts: a big one spreads out longer the wider it reaches (the owner, 2026-12-20: "Bigger boom takes more time to spread out"): a
// radius of n hexes adds a quarter of the base time a hex (an artillery shell with splash 1.25x, a booby trap's 3 hexes 1.75x)
const pbBlastLen = (b) => (PB_BLAST_MS[b.style] || 800) * (b.style === "big" ? 1 + 0.25 * (b.n || 0) : 1);
// a ripple is a fast run of small pops (the owner: "a fast ripple of pops to match the animation"): PB_RIPPLE_N bursts PB_RIPPLE_GAP of the blast apart;
// play_sound.js plays the same count at the same spacing
const PB_RIPPLE_N = 8, PB_RIPPLE_GAP = 0.0875;
function pbShotBlasts(shots, hex) {
  const out = [], seen = new Set();
  for (const e of shots) {
    if (!e.ok || (e.s !== "artillery" && e.s !== "homing" && e.s !== "area_effect")) continue;
    const style = e.s === "area_effect" ? "ripple" : "big";
    if (seen.has(style)) continue; seen.add(style);
    out.push({ hex, style, n: style === "big" ? 1 : 0 });
  }
  return out;
}
// a mine goes off WHEN the unit enters its hex, the one explosion that does not wait for the attack phase's end (the owner, 2026-12-20)
async function pbMineBlasts(it) {
  const bs = (it.mines || (it.events || []).filter((e) => e.k === "BLAST" && e.w && e.s === "mine").map((e) => ({ hex: e.w, n: e.n || 0, done: false }))).filter((m) => !m.done).map((m) => ({ hex: m.hex, style: "mine", n: m.n }));
  if (bs.length && !PB.skip) await pbBlast(bs);
}
// the blasts of a declaration's events that have no unit-target arrow: a hex shot (an arrow from the attacker to the hex first), a booby trap, a mine
async function pbHexBlasts(it, hadArrow) {
  const st = it.step, es = (it.events || []).filter((e) => e.k === "BLAST" && e.w && pbNewBlast(e));
  if (!es.length || PB.skip) return;
  const A = pbUnit(st.unit);
  const list = es.map((e) => ({ hex: e.w, style: e.s || "big", n: e.n || 0, by: e.u, aim: e.a }));
  // the arrow from the shooter to the first hex, as a unit shot's arrow, when the shooter fired it
  const first = list.find((x) => x.by === st.unit && A && A.hex && x.hex !== A.hex);
  if (first && st.of !== "phys") {
    const tm = pbAttackTimes(dist(A.hex, first.hex), 1);
    PB.aim = { a: A.hex, t: 0 }; await pbSettle(PB_SWING_MAX);
    await pbGrow({ a: A.hex, b: first.hex, kind: "fire" }, tm.line);
  }
  if (PB.skip) { PB.anim = null; return; }
  // the explosion waits for the phase's end (pbDrain); a mine is not one of these (it goes off in the move step)
  PB.pend.push(...list.filter((x) => x.style !== "mine").map(({ hex, style, n, aim }) => ({ hex, style, n, aim })));
  PB.anim = null;
}
// EACH EXPLOSION PLAYS ONCE (the owner, 2026-12-20: "I am fairly certain I just heard 12 explosions go off. At most 6 should of gone off."): the records a
// declaration wrote reach the page twice, in its declaration item and again in the replay step that follows (which holds every record since the last step), so the
// engine numbers each ("x") and a blast already taken is not queued again. A record with no number (an older feed) counts as new.
function pbNewBlast(e) { if (e.x == null) return true; if (PB.blastSeen.has(e.x)) return false; PB.blastSeen.add(e.x); return true; }
// the marker of a distant shot goes when its blast plays: the hex it was aimed at (the explosion's own hex when it did not scatter)
function pbStrikeLanded(b) { const h = b.aim || b.hex; const i = (S.strikes || []).findIndex((k) => k.hex === h); if (i >= 0) S.strikes.splice(i, 1); }
// plays blasts together (all start at once; a ripple's bursts are staggered inside it); resolves when the longest is over
async function pbBlast(list, gap = 0) {
  const dl = (i) => i * gap, ms = Math.max(...list.map((b, i) => dl(i) + pbBlastLen(b)));
  PB.blasts = list.map((b, i) => ({ ...b, t: 0, seed: i * 7 + 3 }));
  const sounded = new Set();
  let done = 0, last = performance.now();
  while (done < ms && !PB.skip) {
    // a blast starts when its turn comes (declaration order) and the next one does not wait for it to end
    PB.blasts.forEach((b, i) => {
      if (done >= dl(i) && !sounded.has(i)) { sounded.add(i); pbStrikeLanded(b); pbHook(PB.blast, { hex: b.hex, style: b.style, n: b.n, ms: pbBlastLen(b) / PB.speed }); }
      b.t = Math.max(0, Math.min(1, (done - dl(i)) / pbBlastLen(b)));
    });
    drawMap();
    await pbFrame(); const now = performance.now(); if (!pbHeld()) done += (now - last) * PB.speed; last = now;
  }
  PB.blasts = []; drawMap();
}
// BUILDINGS COMING DOWN (the owner, 2026-12-24): all of a step's at once, a taller one taking longer. The 3D board drops the building (tabletop.js
// `collapse`), the flat map shows dust over the hex.
const pbFallLen = (f) => 1300 + 150 * Math.max(0, (f.n || 1) - 1);
async function pbCollapse(list) {
  const ms = Math.max(...list.map(pbFallLen));
  PB.falls = list.map((f) => ({ ...f, t: 0 }));
  for (const f of list) pbHook(PB.collapse, { hex: f.hex, n: f.n, ms: pbFallLen(f) / PB.speed });
  let done = 0, last = performance.now();
  while (done < ms && !PB.skip) {
    PB.falls.forEach((f) => { f.t = Math.min(1, done / pbFallLen(f)); });
    drawMap();
    await pbFrame(); const now = performance.now(); if (!pbHeld()) done += (now - last) * PB.speed; last = now;
  }
  PB.falls.forEach((f) => { f.t = 1; }); drawMap(); PB.falls = []; drawMap();
}
function drawPbFalls(layer) {
  if (!PB.falls || !PB.falls.length) return;
  if (MV.is3d && MV.is3d()) { for (const f of PB.falls) MV.tabletop().collapse([f.hex], f.t); return; }
  for (const f of PB.falls) {
    const [cx, cy] = at(f.hex, 0); if (cx == null) continue;
    const [px] = P(f.hex, 1, 0), hr = Math.abs(px - cx) || 30, d = Math.max(0, Math.min(1, (f.t - 0.15) / 0.85));
    for (let k = 0; k < 9 && d > 0; k++) { const an = k * 2.4, out = hr * (0.2 + 0.8 * d * (0.5 + (k % 3) / 4)); el("circle", { cx: cx + Math.cos(an) * out, cy: cy + Math.sin(an) * out, r: hr * (0.2 + 0.3 * d), fill: k % 3 ? "#b3a996" : "#8f877a", "fill-opacity": 0.9 * (1 - d * d), "pointer-events": "none" }, layer); }
  }
}
// AN ATTACK, AS DECLARED (the owner, 2026-12-16: "Declarations."): the line grows out of the attacker towards the target, the camera on its tip; the
// card lists the weapons with their to-hit numbers. What hit is shown at the phase's end, as before.
async function pbAttack(a, t, shots, fire) {
  const A = pbUnit(a), T = pbUnit(t);
  if (!A || !T || !A.hex || !T.hex) return;
  PB.card = pbCardHtml(A, T, shots, fire); drawSelCard();
  const tm = pbAttackTimes(dist(A.hex, T.hex), shots.length);
  PB.aim = { a: A.hex, t: 0 }; await pbSettle(PB_SWING_MAX);
  if (typeof PB.attackSound === "function") try { PB.attackSound({ unit: a, target: t, weapons: shots.map((e) => e.w || e.k), fire }); } catch (e) { /* a sound hook must never stop the game */ }
  await pbGrow({ a: A.hex, b: T.hex, kind: fire ? "fire" : "phys" }, tm.line);
  // an area-effect hit at the target explodes at the END of the attack phase with every other explosion, not now: showing it now would give
  // the result away (the owner, 2026-12-20: "All explosion animations need to play at the end of the attack phase, for both sides")
  if (fire) PB.pend.push(...pbShotBlasts(shots, T.hex));
  if (!PB.skip) await pbWait(tm.show - tm.line);
  PB.anim = null; PB.card = null; drawSelCard();
}
// A UNIT THAT HOLDS FIRE: its turn in the declarations, so the camera turns to it and its card says so for a moment (with why, when the engine said)
async function pbHold(it) {
  const st = it.step, A = pbUnit(st.unit); if (!A || !A.hex) return;
  const why = (it.events || []).find((e) => e.k === "HOLD_FIRE" && e.u === st.unit);
  const shots = (it.events || []).filter((e) => e.k === "ATTACK" && e.u === st.unit);
  PB.card = pbHoldHtml(A, st.fired ? null : why ? why.w : "", st.fired ? shots : []); drawSelCard();
  PB.aim = { a: A.hex, t: 0 }; await pbSettle(PB_SWING_MAX);
  if (!PB.skip) await pbWait(st.fired ? pbAttackTimes(0, shots.length).show : PB_HOLD);
  PB.card = null; drawSelCard();
}
const PB_PHYS = { PHYS_CHARGE: "Charge", PHYS_DFA: "Death from above", PHYS_PUSH: "Push", PHYS_KICK: "Kick", PHYS_PUNCH: "Punch", PHYS_CLUB: "Club" };
// the card: who fires at whom, one line per weapon with its to-hit number
function pbCardHtml(A, T, shots, fire) {
  const rows = shots.map((e) => {
    const nm = fire ? tabNameFit(e.w || "") : esc(e.k === "PHYS_CLUB" && e.w ? e.w : (PB_PHYS[e.k] || e.k) + (e.k === "PHYS_PUNCH" && e.l ? ` (${e.l})` : ""));
    return `<div class="pbw"><span>${nm}</span><b>${e.tn != null ? tnText(e.tn) + "+" : ""}</b></div>`;
  }).join("");
  return `<div class="nm" style="color:${teamColour(A)}">${esc(A.name)} &rarr; ${esc(T.name)}</div><div class="sub">${esc(A.mech || "")} &rarr; ${esc(T.mech || "")}</div>${rows}`;
}
// the card of a unit that holds fire (why: the engine's reason, or none), or that fired only at hexes (its weapons)
function pbHoldHtml(A, why, shots) {
  const rows = shots.map((e) => `<div class="pbw"><span>${tabNameFit(e.w || "")}</span><b>${e.tn != null ? tnText(e.tn) + "+" : ""}</b></div>`).join("");
  const line = shots.length ? "" : `<div class="pbh">Holds fire${why ? ` · ${esc(why)}` : ""}</div>`;
  return `<div class="nm" style="color:${teamColour(A)}">${esc(A.name)}</div><div class="sub">${esc(A.mech || "")}</div>${line}${rows}`;
}
// the attack line, drawn by `drawMap` (it is drawn again on every frame and every camera move)
function drawPbLine(layer) {
  const a = PB.anim; if (!a || (typeof TT !== "undefined" && TT.past())) return;   // not over a past board (REC)
  const uh = MV.unitHeight(), [x1, y1] = at(a.a, uh), [x2, y2] = at(a.b, uh); if (x1 == null || x2 == null) return;
  const s = (sc(a.a) + sc(a.b)) / 2;
  if (a.kind === "jump") {
    // a jump: an arc bowed up the screen, drawn as far as the jump has got
    // (the curve passes halfway between its ends' middle and this point: to pass over `via` the point moves twice as far)
    const v = a.via && a.via.map((h) => at(h, uh)), bent = v && v.every((p) => p[0] != null), bx = bent ? v[0][0] + v[1][0] - x1 - x2 : 0, by = bent ? v[0][1] + v[1][1] - y1 - y2 : 0;
    const mx = (x1 + x2) / 2 + bx, my = (y1 + y2) / 2 + by - Math.max(30 * s, Math.hypot(x2 - x1, y2 - y1) * 0.35), pts = [];
    for (let i = 0; i <= 24 * a.t; i++) { const u = i / 24; pts.push(`${(1 - u) ** 2 * x1 + 2 * u * (1 - u) * mx + u * u * x2},${(1 - u) ** 2 * y1 + 2 * u * (1 - u) * my + u * u * y2}`); }
    if (pts.length < 2) return;
    el("polyline", { points: pts.join(" "), fill: "none", stroke: "#000", "stroke-opacity": ".5", "stroke-width": 6 * s, "stroke-linecap": "round", "pointer-events": "none" }, layer);
    el("polyline", { points: pts.join(" "), fill: "none", stroke: "#7fd0ff", "stroke-width": 3 * s, "stroke-dasharray": `${5 * s} ${4 * s}`, "stroke-linecap": "round", "pointer-events": "none" }, layer);
    return;
  }
  const fire = a.kind === "fire", col = fire ? "#ff5a4a" : "#ffb000", xe = x1 + (x2 - x1) * a.t, ye = y1 + (y2 - y1) * a.t;
  const line = { x1, y1, x2: xe, y2: ye, "stroke-linecap": "round", "pointer-events": "none" };
  el("line", { ...line, stroke: "#000", "stroke-opacity": ".6", "stroke-width": 8 * s }, layer);
  el("line", { ...line, stroke: col, "stroke-width": 4.5 * s, "stroke-dasharray": fire ? "" : `${3 * s} ${3 * s}` }, layer);
  el("circle", { cx: xe, cy: ye, r: 5 * s, fill: "#fff", stroke: col, "stroke-width": 2 * s, "pointer-events": "none" }, layer);
  if (a.done) el("polygon", { points: HP(a.b, 0.96, uh), fill: "none", stroke: col, "stroke-width": 3 * s, "pointer-events": "none" }, layer);
}
// the pieces of a blast at progress t (0..1), in hex radii around its hex: {dx, dz, up, r, a, ring}. dx, dz: an offset in hex radii; up: height in hex
// radii (a mine bursts from below the ground); r: radius in hex radii; a: opacity; ring: a ground ring (the shock wave) instead of a ball. One generic
// animation (the owner: "a single generic animation"), scaled by the style
function blastPieces(b) {
  const t = b.t, out = [], e = (u) => 1 - (1 - u) * (1 - u);
  if (b.style === "big") {
    const R = 1 + b.n * 1.73, g = e(Math.min(1, t * 1.15));
    // SOLID, THEN GONE (the owner, 2026-12-20: "invisible to solid, I'd rate those about a 2, and we need a 7"): the fireball holds full strength while it spreads
    // (the first 45% of its time) and fades after that, instead of fading from the first frame
    out.push({ dx: 0, dz: 0, up: 0.35 * g, r: R * g, a: t < 0.45 ? 1 : (1 - t) / 0.55, ring: false, core: 1 - t });
    out.push({ dx: 0, dz: 0, up: 0, r: R * e(Math.min(1, t * 1.4)), a: 0.9 * (1 - t), ring: true });
    return out;
  }
  const mine = b.style === "mine", n = mine ? 3 : PB_RIPPLE_N;
  for (let i = 0; i < n; i++) {
    const h = Math.sin((b.seed + i + 1) * 12.9898) * 43758.5453, f1 = h - Math.floor(h), f2 = (h * 7.1) - Math.floor(h * 7.1);
    const t0 = i * (mine ? 0.18 : PB_RIPPLE_GAP), u = (t - t0) / (mine ? 0.45 : 0.3); if (u <= 0 || u >= 1) continue;
    out.push({ dx: (f1 - 0.5) * 1.1, dz: (f2 - 0.5) * 1.1, up: mine ? -0.15 + 0.35 * e(u) : 0.2 * e(u), r: (mine ? 0.3 : 0.5) * e(u), a: 0.9 * (1 - u), ring: false, core: 1 - u });
  }
  return out;
}
// the explosions being shown, drawn by `drawMap` after the attack line: a bright ball that fades, with a ring on the ground; flat view: seen from above
function drawPbBlasts(layer) {
  if (!PB.blasts || !PB.blasts.length) return;
  for (const b of PB.blasts) {
    if (!(b.t > 0)) continue;   // not started yet (a phase's blasts start one after another)
    const [cx, cy] = at(b.hex, 0); if (cx == null) continue;
    const three = typeof MV !== "undefined" && MV.is3d && MV.is3d(), [px] = P(b.hex, 1, 0), hr = b.tied ? (three ? sc(b.hex) * R : Math.abs(px - cx)) : Math.max(PB_BLAST_MIN_HEX, Math.abs(px - cx) || sc(b.hex) * 30);
    for (const p of blastPieces(b)) {
      const x = cx + p.dx * hr, y = cy + p.dz * hr * (three ? 0.5 : 1) - (three ? p.up * hr : 0), r = Math.max(0.5, p.r * hr);
      if (p.ring) el("ellipse", { cx: x, cy: y, rx: r, ry: three ? r * 0.5 : r, fill: "none", stroke: "#ffd98a", "stroke-opacity": p.a, "stroke-width": Math.max(1.5, hr * 0.08), "pointer-events": "none" }, layer);
      else {
        el("circle", { cx: x, cy: y, r, fill: "#ff7a1a", "fill-opacity": p.a * 0.8, "pointer-events": "none" }, layer);
        el("circle", { cx: x, cy: y, r: r * 0.55, fill: "#ffd24a", "fill-opacity": p.a * 0.95, "pointer-events": "none" }, layer);
        el("circle", { cx: x, cy: y, r: r * 0.22, fill: "#fff", "fill-opacity": p.a * (p.core || 0), "pointer-events": "none" }, layer);
      }
    }
  }
}
// THE LAST BARRAGE (the owner, 2026-12-25): a LIVE game, played or watched, that ends on the turn limit is wiped off the board in its last End Phase:
// "Every hex in a flower pattern gets hit by an artillery strike dealing 10,000 damage ... Enough extra blasts are thrown in to break up the obvious
// pattern. Blasts are played in a random order ... no more then 7 seconds". "Buildings collapse animation begins when the damage from that blast is
// applied to them." It is PICTURE ONLY: the engine has closed the battle, its record and its line before the page hears of it, so no damage here can
// reach a statistic. So there is nothing to roll either: whatever a blast touches is gone. Replays and the Lab's batches have none.
// The strikes and their times are boardart.js `barrage` (shared with the mass replay); here they run in real time: the playback speed does not stretch them.
const PB_END_DRAWN = 320;      // at most this many fireballs are drawn (a huge stitched map needs thousands of strikes; every one still does its damage)
const PB_END_SOUND_GAP = 140;  // ms between two blast (or collapse) sounds: hundreds at once would only be noise
// PB.wiped: the hexes struck (null = none). A layer over the picture only: the units, the board's effects and everything read from them stay as the battle
// ended, so Go back in time, the report and a saved game see no difference (play_map.js leaves a unit on a struck hex undrawn).
async function pbBarrage(seed, ends) {
  if (!S.board || !S.board.hexes) return;
  const labels = Object.keys(S.board.hexes); if (!labels.length) return;
  while (PB.busy || PB.q.length) await new Promise((r) => setTimeout(r, 100));   // the last turn's own playback first
  PB.busy = true; PB.skip = false; PB.paused = false; PB.anim = null;
  if (typeof closeReport === "function" && typeof repOpen === "function" && repOpen()) closeReport();   // the board is the show
  PB.dl = []; PB.hl = []; syncDeclared(PB.dl, PB.hl);      // the last turn's attack lines go: what they ran between is about to
  const wiped = PB.wiped = new Set();
  const tt3 = () => (MV.is3d && MV.is3d() ? MV.tabletop() : null);
  const { SPREAD, HIT, FALL } = BoardArt.BARRAGE, plan = BoardArt.barrage(labels, seed, ends), drawn = Math.max(1, plan.length / PB_END_DRAWN);
  plan.forEach((b, i) => { b.seen = Math.floor(i / drawn) !== Math.floor((i - 1) / drawn); b.seed = i * 7 + 3; });
  const len = pbBlastLen({ style: "big", n: 1 }), end = SPREAD + HIT + FALL;
  const falling = new Map(), ground = [];   // hexes struck; buildings coming down: hex -> when it began; all the buildings met
  let done = 0, last = performance.now(), sound = -1e9, crash = -1e9;
  try {
    pbBar(true);                              // the camera stays where the player has it (the owner: "let them walk with the current camera settings")
    while (done < end && !PB.skip) {
      for (const b of plan) {
        if (!b.sounded && done >= b.from) { b.sounded = true; if (done - sound >= PB_END_SOUND_GAP) { sound = done; pbHook(PB.blast, { hex: b.hex, style: "big", n: 1, ms: len }); } }
        if (b.landed || done < b.from + HIT) continue;
        b.landed = true; const flat = [];
        for (const l of b.hit) {
          if (wiped.has(l)) continue; wiped.add(l);
          const f = S.board.hexes[l].f || {};
          if (S.board.hexes[l].b || f.building) { falling.set(l, done); ground.push(l); if (done - crash >= PB_END_SOUND_GAP) { crash = done; pbHook(PB.collapse, { hex: l, n: 1, ms: FALL }); } }
          else flat.push(l);
        }
        if (tt3()) tt3().raze(flat);          // trees, rocks and the like go with the hit; a building falls
      }
      PB.blasts = plan.filter((b) => b.seen && done > b.from && done < b.from + len).map((b) => ({ hex: b.hex, style: "big", n: 1, tied: true, seed: b.seed, t: (done - b.from) / len }));
      // a building stops short of 1 (tabletop.js would clear every building's dust there)
      PB.falls = [...falling].filter(([, from]) => done - from <= FALL + 100).map(([l, from]) => ({ hex: l, n: 1, t: Math.min(0.999, (done - from) / FALL) }));
      drawMap();
      await pbFrame(); const now = performance.now(); if (!pbHeld()) done += Math.min(100, now - last); last = now;
    }
  } finally {
    PB.blasts = []; PB.falls = []; PB.busy = false; PB.skip = false;
    // the board left behind (Skip comes here too): every hex struck, the buildings rubble, nothing burning. Not when the person has already gone back in time.
    if (PB.wiped === wiped) {
      for (const l of labels) wiped.add(l);
      const down = labels.filter((l) => S.board.hexes[l].b || (S.board.hexes[l].f || {}).building).map((l) => [l, BoardArt.groundOf(S.board.hexes[l]), 1]);
      MV.setWiped(down);                          // held over every later redraw of the battle's own effects
      if (tt3()) tt3().raze(labels.filter((l) => !down.some((d) => d[0] === l)));
    }
    pbBar(false); redraw();
  }
}
// the board as the game left it, for Go back in time
function pbBarrageUndo() {
  if (!PB.wiped) return;
  PB.wiped = null; PB.skip = PB.busy;          // still falling: stop it
  if (MV.is3d && MV.is3d()) MV.tabletop().raze(null);
  MV.setWiped(null); redraw();
}
// JUMP TO END (the owner, 2026-12-31: "Have the button. its greyed out until its ready. then it lights up."). The engine runs far ahead of a watched battle, and
// `loop` asks it for nothing while a poll's steps are being shown; so the end is asked for here, apart, by a poll that takes no steps.
async function pbAwaitEnd() {
  if (PB.on) pbBar(true);   // the button is there from the start
  while (!S.over && !PB.end) {
    await new Promise((r) => setTimeout(r, 1000));
    let p; try { p = await api("play_poll", { wait_ms: 0, feed_from: 1e9 }); } catch (e) { continue; }
    if (p.state === "done") PB.end = p.end; else if (p.state === "failed" || p.error) return;
  }
  if (!S.over && PB.on) pbBar(true);
}
function pbJumpToEnd() {
  if (!PB.end || PB.jumped) return;
  PB.jumped = true; PB.q.length = 0; PB.skip = PB.busy; PB.paused = false; PB.hold = false;   // the action being shown ends at once
}
// what playback had on the board goes with it: the end's units and effects are the last word
function pbShowEnd() {
  PB.pend = []; PB.held = null; PB.dl = []; PB.hl = []; S.strikes = []; syncDeclared(PB.dl, PB.hl);
  S.log = []; S.shown = []; S.queue = []; S.fresh = [];   // the end's log is the whole battle's
  finish(PB.end); pbBar(false); MV.fit();   // the camera was following the action: back to the whole board
}
// THE PLAYBACK BAR: pause / play, one action at a time while paused, the speed, skip the rest, jump to the end (a watched battle), and whether the camera follows
function pbBar(on) {
  let b = $("pbbar");
  if (!b) {
    b = document.createElement("div"); b.id = "pbbar"; b.className = "pbbar"; $("app").appendChild(b);
    b.addEventListener("click", (e) => {
      const k = e.target.closest("button"); if (!k || k.disabled) return;
      const a = k.dataset.pb;
      if (a === "pause") PB.paused = !PB.paused;
      else if (a === "step") PB.stepping = true;
      else if (a === "speed") { PB.speed = PB_SPEEDS[(PB_SPEEDS.indexOf(PB.speed) + 1) % PB_SPEEDS.length]; setPref("pbspeed", String(PB.speed)); }
      else if (a === "skip") { PB.skip = true; PB.skipKey = PB.curKey || null; PB.paused = false; }
      else if (a === "end") pbJumpToEnd();
      else if (a === "follow") pbSetFollow(PB.watch ? "watch" : "live", !pbFollows());
      pbBar(true);
    });
    addEventListener("resize", () => { if (!b.hidden) pbPlace(); });
  }
  b.hidden = !on; if (!on) return;
  const busy = PB.busy;
  b.innerHTML = `<button data-pb="pause"${busy ? "" : " disabled"}>${PB.paused ? "Play" : "Pause"}</button><button data-pb="step"${busy && PB.paused ? "" : " disabled"}>Step</button>`
    + `<button data-pb="speed">${PB.speed}x</button><button data-pb="skip"${busy ? "" : " disabled"}>Skip</button>`
    // not for an online watcher: its battle runs on the host's machine
    + (PB.watch && !S.watchOnline ? `<button data-pb="end"${PB.end && !PB.jumped ? ' class="go"' : " disabled"}>Jump to end</button>` : "")
    + `<button data-pb="follow" class="${pbFollows() ? "on" : ""}">Camera follows</button>`;
  pbPlace();
}
function pbPlace() {
  const b = $("pbbar"), I = UI.ins || { l: 0, r: 0, t: 0, b: 0 }, W = $("app").clientWidth; if (!b) return;
  b.style.left = (I.l + (W - I.l - I.r) / 2) + "px"; b.style.bottom = ((I.b || 0) + 4) + "px";
}
