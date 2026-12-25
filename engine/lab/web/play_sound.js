"use strict";
// BATTLEROM play page: SOUNDS (the owner, 2026-12-16). "sounds needs to be a background element. Its best if its not noticed, it just provides audio
// feedback that something is happening." The events he named:
//   select   - selecting an object ("Basic feedback that you have clicked an object"; 2026-12-17: "in some respects its a sound that should play
//              whenever "Last" changes"): every tap on the map (a unit, a hex, a lit hex, a target's box, an attack line), in every phase, and any
//              control whose press changes the Last line (a unit chip, a pick in the inspector)
//   reselect - "add a different sound for clicking the same hex a second time": the same unit or hex tapped again on the map, same question
//   press    - every other button (2026-12-17: "Other buttons did not have sound, such as the tabs in the wings"): tabs, Commit, Undo, Menu...
//   toggle - "Switch being flipped for a button that toggles. (Like selecting a weapon in the weapons grid)": the weapon and physical-attack boxes,
//            the jump and stand-up toggles, the Menu's on / off items. A switch turned on clicks up, turned off clicks down.
//   step   - "Walking sound (I personally think a bass drum type sound) It activates ever hex the unit moves into"
//   turn   - "muted version when it spends a tick changing facing"
//   jump   - "Rocket and thump sound for jumping": the rocket while the jump's arc is drawn, then the landing thump
// Movement sounds come from the playback's hooks (play_playback.js PB.footstep / PB.turnstep / PB.jumpstart), so every move shown on the map, the
// person's own and the other side's, sounds the same; a page that skips or is far behind plays no sound for what it skips.
//
// THE SOUNDS ARE LISTED IN `sounds/sounds.json` (below): most are the blank placeholder until real clips arrive; the menu clicks, the jump and the
// explosions are made in the browser by Web Audio (SND_SYNTH).
//
// QUIET AND SPARING: low volume by default (Menu, Sound), one Sound switch to mute everything, each sound at most once per short gap (a fast unit's
// hops or 4x playback do not pile up), at most a few at once, nothing while the page is hidden. The page checks (Playwright) play no sound.
// A sound must never stop the game: every call is wrapped.
// THE SOUND LIST IS DATA (the owner, 2026-12-21: "Swapping out one sound file for another shouldn't really require full checks. Its kind of the same thing as loading
// a different mech"): `sounds/sounds.json` names every event's clip and its gain, rate and gap, and what engine records play it; the clips are files beside it.
// The page loads it when it starts (SND.manReady) and every clip when the audio unlocks. An event with `synth` is made in the browser by SND_SYNTH below (the menu
// clicks, the facing tick, the jump, the locked explosions); one whose file does not load plays nothing (never the wrong sound). The blank clip is the placeholder.
const SND_DIR = "sounds/";
const SND_VOICES = 6;                         // at most this many sounds at once
const SND_LEVELS = ["10", "25", "50", "75", "100"];   // the Menu's volume steps, percent
const SND = {
  on: pref("snd", "0") === "1",               // the Menu's Sound switch (saved on this device); OFF until turned on (the owner, 2026-12-25: "Sound Default off. Volume 50%")
  // percent, saved. The key is "sndv2" since 2026-12-21 (the owner: at 100 % in the game and 66 % on his computer the sound was loud enough; the old default, 25 %, played at
  // 6 % of full level because the level was squared; "Might start it off at 50%. Gives room for people to go louder or quieter."): a page that only ever had the old default
  // starts at 50, which plays at the level he found loud enough (sndLevel); a level chosen under the new key stays
  vol: SND_LEVELS.includes(pref("sndv2", "50")) ? pref("sndv2", "50") : "50",
  allowed: !navigator.webdriver,              // the page checks run silent
  ctx: null, master: null, bufs: {}, last: {}, voices: 0,
  man: { events: {} }, manReady: null,   // the sound list (sounds.json) and the promise of it
  seq: 0,                                     // counts every call of sndPlay (played or not): a press that already made its own sound makes no other
  tap: null,                                  // the last map tap: {key, seq} (S.seq: the same question), for `reselect`
};
// the sound list, read at once (a small file), and every clip it names, decoded when the audio starts (the browser allows that only after a touch)
SND.manReady = fetch(SND_DIR + "sounds.json").then((r) => (r.ok ? r.json() : Promise.reject(r.status))).then((m) => { SND.man = m; sndLoadClips(); }).catch(() => { /* no list: only the synthesized sounds play */ });
function sndLoadClips() {
  if (!SND.ctx || !SND.man.events) return;
  const files = new Set(Object.values(SND.man.events).map((e) => e.file).filter(Boolean));
  for (const f of files) if (!(f in SND.bufs)) { SND.bufs[f] = null; fetch(SND_DIR + f).then((r) => (r.ok ? r.arrayBuffer() : Promise.reject(r.status))).then((b) => SND.ctx.decodeAudioData(b)).then((buf) => { SND.bufs[f] = buf; }).catch(() => { delete SND.bufs[f]; /* that event is silent */ }); }
}
// the browser lets a page make sound only after a touch or a click on it: the first one starts the audio (and loads any files)
function sndUnlock() {
  if (!SND.allowed) return;
  try {
    if (!SND.ctx) {
      const AC = window.AudioContext || window.webkitAudioContext; if (!AC) { SND.allowed = false; return; }
      SND.ctx = new AC(); SND.master = SND.ctx.createGain(); sndLevel();
      // a limiter after the master (above the 50 % step the explosions and a footstep together can pass full scale): it only acts near the top, so quiet sounds are untouched
      const lim = SND.ctx.createDynamicsCompressor(); lim.threshold.value = -3; lim.knee.value = 0; lim.ratio.value = 20; lim.attack.value = 0.002; lim.release.value = 0.1;
      SND.master.connect(lim); lim.connect(SND.ctx.destination);
      sndLoadClips();
    }
    if (SND.ctx.state !== "running") { const p = SND.ctx.resume(); if (p && p.catch) p.catch(() => { /* the next touch tries again */ }); }   // "suspended", and iOS's "interrupted" (a call, the lock screen)
  } catch (e) { SND.allowed = false; }
}
document.addEventListener("pointerdown", sndUnlock, true);
document.addEventListener("keydown", sndUnlock, true);
// the master volume: percent squared, so the low steps are really low (the ear hears loudness on a log scale)
// 50 % = the full level the owner found loud enough (gain 1); below it the percent squared (the low steps really low: 25 % = 0.25, 10 % = 0.04); above it up to twice that at
// 100 % (the limiter after the master keeps the loudest sounds from clipping)
function sndLevel() { if (SND.master) { const v = +SND.vol; SND.master.gain.value = SND.on ? (v <= 50 ? Math.pow(v / 50, 2) : 1 + (v - 50) / 50) : 0; } }
function sndSet(on) { SND.on = on; setPref("snd", on ? "1" : "0"); sndLevel(); }
function sndNextVol() { SND.vol = SND_LEVELS[(SND_LEVELS.indexOf(SND.vol) + 1) % SND_LEVELS.length]; setPref("sndv2", SND.vol); sndLevel(); }
// PLAY ONE SOUND by name; `x` = {ms: a jump's flight time}. Dropped (never queued) when muted, hidden, too soon after the same sound, or too many play.
function sndPlay(name, x = {}) {
  SND.seq++;
  try {
    if (!SND.allowed || !SND.on || !SND.ctx || SND.ctx.state !== "running" || document.hidden) return;
    const now = performance.now();
    // a voice whose end never came (the context was stopped under it) must not take the place for good: with none played for 3 s, the count starts again
    if (SND.voices >= SND_VOICES && now - (SND.any || 0) > 3000) SND.voices = 0;
    const ev = SND.man.events[name] || {};
    if (now - (SND.last[name] || -1e9) < (ev.gap_ms || 40) || SND.voices >= SND_VOICES) return;
    SND.any = now;
    SND.last[name] = now;
    const t = SND.ctx.currentTime + 0.005, out = SND.ctx.createGain(); out.connect(SND.master);
    let end;
    if (ev.file) {
      const buf = SND.bufs[ev.file]; if (!buf) return;   // not loaded (yet, or at all): silent
      const s = SND.ctx.createBufferSource(); s.buffer = buf; s.playbackRate.value = (ev.rate || 1) * (x.rate || 1); const g = (ev.gain != null ? ev.gain : 1) * (x.gain != null ? x.gain : 1); out.gain.value = g; s.connect(out);
      // `dur_ms`: only the first part of the clip plays (the facing tick is the start of the footstep), faded out over its last 40 ms so it does not click
      if (ev.dur_ms) { const d = ev.dur_ms / 1000; out.gain.setValueAtTime(g, t + Math.max(0, d - 0.04)); out.gain.linearRampToValueAtTime(0.0001, t + d); s.start(t, 0, d); } else s.start(t);
      end = s;
    } else if (SND_SYNTH[name]) end = SND_SYNTH[name](SND.ctx, out, t, x);
    else return;
    SND.voices++; end.onended = () => { SND.voices = Math.max(0, SND.voices - 1); try { out.disconnect(); } catch (e) { /* gone */ } };
  } catch (e) { /* a sound must never stop the game */ }
}
// ---- the placeholder sounds (Web Audio). Each builds its nodes into `out` at time `t` and returns the node whose end frees the voice.
// a short tone with a fast attack and an exponential fall
function sndTone(c, out, t, { type = "sine", f0, f1 = f0, dur, peak, atk = 0.003 }) {
  const o = c.createOscillator(), g = c.createGain(); o.type = type;
  o.frequency.setValueAtTime(f0, t); o.frequency.exponentialRampToValueAtTime(f1, t + dur);
  g.gain.setValueAtTime(0.0001, t); g.gain.exponentialRampToValueAtTime(peak, t + atk); g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
  o.connect(g); g.connect(out); o.start(t); o.stop(t + dur + 0.02); return o;
}
// white noise through a filter, its gain shaped by `shape(g, t)`
function sndNoise(c, out, t, dur, filter, shape) {
  const n = Math.ceil(c.sampleRate * dur), buf = c.createBuffer(1, n, c.sampleRate), d = buf.getChannelData(0);
  for (let i = 0; i < n; i++) d[i] = Math.random() * 2 - 1;
  const s = c.createBufferSource(), g = c.createGain(); s.buffer = buf;
  s.connect(filter); filter.connect(g); g.connect(out); shape(g, t); s.start(t); s.stop(t + dur); return s;
}
// THE FOOTFALL OF A VERY LARGE MACHINE (the owner, 2026-12-20: "Sounds the mechs make need to portray the scale of what are very large weapons of war"):
// a deep sine falling to a rumble that rings out for a quarter second or more, a low-passed noise crunch of ground and plate, and a short metallic
// clank on top; `k` scales it: pitch (lower is bigger), gain, length (a turn is a muted, shorter step, a landing a heavy, long one)
function sndThump(c, out, t, k) {
  const L = 0.3 * k.len, lp = c.createBiquadFilter(), bp = c.createBiquadFilter();
  sndTone(c, out, t, { f0: 70 * k.pitch, f1: 24 * k.pitch, dur: L, peak: 0.95 * k.gain });
  sndTone(c, out, t, { f0: 42 * k.pitch, f1: 20 * k.pitch, dur: L * 1.5, peak: 0.45 * k.gain });
  lp.type = "lowpass"; lp.frequency.value = 520;
  sndNoise(c, out, t, L * 0.8, lp, (g) => { g.gain.setValueAtTime(0.0001, t); g.gain.exponentialRampToValueAtTime(0.5 * k.gain, t + 0.008); g.gain.exponentialRampToValueAtTime(0.0001, t + L * 0.8); });
  bp.type = "bandpass"; bp.frequency.value = 1100; bp.Q.value = 3;
  return sndNoise(c, out, t, 0.06, bp, (g) => { g.gain.setValueAtTime(0.0001, t); g.gain.exponentialRampToValueAtTime(0.16 * k.gain, t + 0.003); g.gain.exponentialRampToValueAtTime(0.0001, t + 0.06); });
}
// A SWITCH OR A RELAY (the owner, 2026-12-20: the player's own actions need "a more mechanical industrial/military controls sound"): a click is a very
// short high noise tick through a band filter (the contact) with a tiny tone under it (the lever's body); a clunk is the same with a low knock (a relay
// or a heavy toggle seating). `f`: the click's pitch; `knock`: the low part's frequency, 0 for none; `peak`: its loudness
function sndClick(c, out, t, { f = 3000, knock = 0, peak = 0.3, dur = 0.014 }) {
  const bp = c.createBiquadFilter(); bp.type = "bandpass"; bp.frequency.value = f; bp.Q.value = 1.4;
  let end = sndNoise(c, out, t, dur + 0.01, bp, (g) => { g.gain.setValueAtTime(0.0001, t); g.gain.exponentialRampToValueAtTime(peak, t + 0.0015); g.gain.exponentialRampToValueAtTime(0.0001, t + dur); });
  sndTone(c, out, t, { type: "triangle", f0: f * 0.45, f1: f * 0.3, dur: dur * 1.2, peak: peak * 0.5 });
  if (knock) end = sndTone(c, out, t + 0.004, { type: "sine", f0: knock, f1: knock * 0.5, dur: 0.07, peak: peak * 1.3 });
  return end;
}
const SND_SYNTH = {
  // a tap: a crisp switch contact
  select: (c, out, t) => sndClick(c, out, t, { f: 3400, peak: 0.28 }),
  // the same thing again: a double contact, the second a little lower
  reselect: (c, out, t) => { sndClick(c, out, t, { f: 3000, peak: 0.22 }); return sndClick(c, out, t + 0.05, { f: 2400, peak: 0.22 }); },
  // a plain button: a relay clunk, quieter than a toggle
  press: (c, out, t) => sndClick(c, out, t, { f: 2200, knock: 150, peak: 0.24 }),
  // a toggle switch thrown UP: the lever's click, then the heavy seat; DOWN: the seat first, then a lighter click, lower all through
  toggle_on: (c, out, t) => { sndClick(c, out, t, { f: 3600, peak: 0.26 }); return sndClick(c, out, t + 0.035, { f: 1800, knock: 210, peak: 0.24 }); },
  toggle_off: (c, out, t) => { sndClick(c, out, t, { f: 1800, knock: 150, peak: 0.24 }); return sndClick(c, out, t + 0.035, { f: 2800, peak: 0.2 }); },
  land: (c, out, t) => sndThump(c, out, t, { pitch: 0.75, gain: 1.25, len: 2.2 }),
  // the jump jets: A LAUNCH, NOT A BOTTLE ROCKET (the owner, 2026-12-20: "deeper, more rumbly (Think Saturn 5, not a bottle rocket)"): a low, sustained roar
  // (noise held under 180 Hz, swelling slowly, with a sub tone beneath), and a rough crackle in the low mids that stutters (noise through 520 Hz whose gain
  // an oscillator chops about 31 times a second); no hiss and no whistle above that. `ms`, the flight's length, at most 1.5 s
  rocket: (c, out, t, x) => {
    const dur = Math.max(0.4, Math.min(1.5, (x.ms || 800) / 1000));
    const swell = (g, peak) => { g.gain.setValueAtTime(0.0001, t); g.gain.exponentialRampToValueAtTime(peak, t + dur * 0.35); g.gain.setValueAtTime(peak, t + dur * 0.7); g.gain.exponentialRampToValueAtTime(0.0001, t + dur); };
    sndTone(c, out, t, { f0: 38, f1: 46, dur, peak: 0.55, atk: dur * 0.3 });
    const lo = c.createBiquadFilter(); lo.type = "lowpass"; lo.frequency.value = 180; lo.Q.value = 0.7;
    sndNoise(c, out, t, dur, lo, (g) => swell(g, 0.95));
    const mid = c.createBiquadFilter(); mid.type = "lowpass"; mid.frequency.value = 520;
    const chop = c.createGain(); chop.gain.value = 0.5;
    const lfo = c.createOscillator(); lfo.type = "square"; lfo.frequency.value = 31; const depth = c.createGain(); depth.gain.value = 0.5; lfo.connect(depth); depth.connect(chop.gain); lfo.start(t); lfo.stop(t + dur + 0.02);
    return sndNoise(c, out, t, dur, mid, (g) => { swell(g, 0.35); try { g.disconnect(); } catch (e) { /* re-routed through the chopper */ } g.connect(chop); chop.connect(out); });
  },
  // THE EXPLOSIONS (placeholders, the owner, 2026-12-19: look and sound are ours to pick): a big blast is a low boom with a noise crack that
  // rumbles out; a ripple is a few staggered small pops; a mine is the same pops, lower and duller
  // the size of a big blast is its radius in hexes `x.n` (the engine's BLAST event; artillery 0 or 1 with splash, a booby trap 3): bigger is longer
  // (the animation's length, play_playback.js `pbBlastLen`), lower, and louder, with a second deep sine under it for the low end
  // A WHUMP, NOT A RAP (the owner, 2026-12-20: "more of a 'Whump' sound than a 'Rap' sound"): all body and no crack. Two deep sines sweep down under a soft
  // attack (about 40 ms: the push of air, not a click), a low-passed rumble of noise swells and dies away below 200 Hz, and nothing above that is let through
  blast_big: (c, out, t, x) => {
    const n = Math.max(0, x.n || 0), L = 1 + 0.25 * n, lo = 1 / (1 + 0.12 * n);
    sndTone(c, out, t, { f0: 95 * lo, f1: 30 * lo, dur: 1.0 * L, peak: 1, atk: 0.04 });
    sndTone(c, out, t, { f0: 56 * lo, f1: 22 * lo, dur: 1.3 * L, peak: 0.6 + 0.06 * n, atk: 0.05 });
    const f = c.createBiquadFilter(); f.type = "lowpass"; f.Q.value = 0.7; f.frequency.setValueAtTime(220 * lo, t); f.frequency.exponentialRampToValueAtTime(50, t + 1.1 * L);
    return sndNoise(c, out, t, 1.2 * L, f, (g) => { const pk = Math.min(1, 0.7 + 0.06 * n); g.gain.setValueAtTime(0.0001, t); g.gain.exponentialRampToValueAtTime(pk, t + 0.06); g.gain.exponentialRampToValueAtTime(0.0001, t + 1.2 * L); });
  },
  // a ripple: PB_RIPPLE_N short pops PB_RIPPLE_GAP of the blast's length apart, each a little different (play_playback.js: the animation's bursts)
  blast_ripple: (c, out, t) => {
    let end = t; const gap = PB_RIPPLE_GAP * PB_BLAST_MS.ripple / 1000;
    for (let i = 0; i < PB_RIPPLE_N; i++) {
      const at = t + i * gap, f = 1 + ((i * 37) % 7) / 14;
      sndTone(c, out, at, { f0: 240 * f, f1: 80, dur: 0.07, peak: 0.4 });
      const lp = c.createBiquadFilter(); lp.type = "lowpass"; lp.frequency.value = 1800;
      end = sndNoise(c, out, at, 0.06, lp, (g) => { g.gain.setValueAtTime(0.0001, at); g.gain.exponentialRampToValueAtTime(0.35, at + 0.004); g.gain.exponentialRampToValueAtTime(0.0001, at + 0.06); });
    }
    return end;
  },
  // A BUILDING COMING DOWN: a long grinding rumble that swells and settles, with masonry knocks through it; `n`, its levels, lengthens it
  collapse: (c, out, t, x) => {
    const L = 1.2 + 0.15 * Math.max(0, (x.n || 1) - 1);
    sndTone(c, out, t, { f0: 52, f1: 24, dur: L, peak: 0.7, atk: 0.12 });
    for (let i = 0; i < 7; i++) { const at = t + 0.18 + i * L * 0.1 + ((i * 37) % 5) / 100, bp = c.createBiquadFilter(); bp.type = "bandpass"; bp.frequency.value = 260 + (i * 97) % 420; bp.Q.value = 2; sndNoise(c, out, at, 0.12, bp, (g) => { g.gain.setValueAtTime(0.0001, at); g.gain.exponentialRampToValueAtTime(0.5, at + 0.006); g.gain.exponentialRampToValueAtTime(0.0001, at + 0.12); }); }
    const f = c.createBiquadFilter(); f.type = "lowpass"; f.frequency.value = 380;
    return sndNoise(c, out, t, L * 1.2, f, (g) => { g.gain.setValueAtTime(0.0001, t); g.gain.exponentialRampToValueAtTime(0.85, t + L * 0.35); g.gain.exponentialRampToValueAtTime(0.0001, t + L * 1.2); });
  },
  blast_mine: (c, out, t) => {
    let end = t;
    for (let i = 0; i < 3; i++) { const at = t + i * 0.13; end = sndTone(c, out, at, { f0: 90, f1: 30, dur: 0.32, peak: 0.7 }); }
    return end;
  },
};
// the playback's movement hooks (play_playback.js): a hex entered steps (a jump's landing thumps), a facing tick is the muted step, a jump's arc roars
// NO WEAPON SOUNDS (the owner, 2026-12-21: "we should probably remove weapon sounds. Keeping AE explosions still. The missile and energy weapon sounds are just too
// bad"): the hook `PB.attackSound` (play_playback.js) stays, empty, until he picks sounds from the list of events (INTEGRATION__BACKLOG.md, sound list)
// The step's voice comes from its entry in the sound list (the owner, 2026-12-21): `weight` (lighter units higher in rate and softer: a `heavy_t` unit plays the clip as
// recorded, a `light_t` one at `light_rate` and `light_gain`), `far` (more hexes in the move: faster by `rate_per_hex` a hex, up to `cap`), `alternate` (every second step:
// `rate` and `gain` times).
function sndStepVoice(e, o = (SND.man.events.walk_step || {})) {
  let rate = 1, gain = 1;
  const w = o.weight; if (w) { const k = Math.min(1, Math.max(0, ((+e.tons || 60) - w.light_t) / (w.heavy_t - w.light_t))); rate *= w.light_rate + (1 - w.light_rate) * k; gain *= w.light_gain + (1 - w.light_gain) * k; }
  if (o.far) rate *= 1 + Math.min(o.far.cap, o.far.rate_per_hex * Math.max(0, (e.hexes || 1) - 1));
  if (o.alternate && e.n % 2 === 0) { rate *= o.alternate.rate; gain *= o.alternate.gain; }
  return { rate, gain };
}
PB.footstep = (e) => (e.jump ? sndPlay("land") : sndPlay("walk_step", sndStepVoice(e)));
// ENGINE RECORDS THAT PLAY A SOUND (the list's `on`): the playback calls this with each step's records (play_playback.js); a record plays the first event whose
// `on` has its kind (and `ok`, when the entry gives it). The explosions have their own hook (PB.blast) and are not played here.
function sndEvents(events) {
  for (const e of events || []) {
    if (e.k === "BLAST") continue;
    for (const [name, ev] of Object.entries(SND.man.events)) if (ev.on && ev.on.some((o) => o.k === e.k && (o.ok === undefined || o.ok === !!e.ok))) { sndPlay(name); break; }
  }
}
PB.turnstep = () => sndPlay("turn");
PB.collapse = (e) => sndPlay("collapse", { n: e.n });
PB.jumpstart = (e) => sndPlay("rocket", { ms: e.ms });
PB.blast = (e) => sndPlay("blast_" + (e.style === "ripple" || e.style === "mine" ? e.style : "big"), { n: e.n });
// the Menu's on / off items that click like a switch (play_controls.js `act`); Sound itself plays its own, once it is on
const SND_MENU_TOGGLES = new Set(["cvd", "rings", "los", "help", "labels", "atk", "fx", "dbg", "ids", "view3d"]);

// ---- WHICH SOUND A PRESS MAKES (2026-12-17). A press that played nothing of its own (a switch, a weapon box...) plays, once it has been handled:
// `select` when it changed the Last line, else `press`. A tap on the map plays `select`, or `reselect` for the same unit or hex as the last map tap.
const sndLastKey = () => { const L = typeof UI !== "undefined" && UI.last; return L ? L.kind + ":" + (L.kind === "unit" ? L.id : L.l) : ""; };
// play_controls.js `act`: called before the press is handled; returns the function to call after it
function sndBefore(t, kind) {
  const s0 = SND.seq, l0 = sndLastKey();
  return () => { try {
    if (!t || t.disabled || kind === "long") return;   // a long press opens the inspector: its own sound is the select of what it shows, if any
    setTimeout(() => { if (SND.seq === s0) sndPlay(sndLastKey() !== l0 && UI.last ? "select" : "press"); }, 0);   // after any work the press set off
  } catch (e) { /* never stops the game */ } };
}
// play_map.js: a click on the map (not a drag): which unit or hex it hit, then the sound once every handler of the click has run
function sndMapTap(e) {
  try {
    const s0 = SND.seq, el = e.target.closest && e.target.closest("[data-unit],[data-tn-pill],[data-hex],[data-reach],[data-deploy],[data-aimhex],[data-stop],[data-arrow],[data-arrow-now],[data-atk],[data-mine]");
    const d = el ? el.dataset : {}, uid = d.unit != null ? d.unit : d.tnPill;
    const hx = el ? (d.hex || d.reach || d.deploy || d.aimhex || d.stop) : MV.is3d() ? MV.hexAt(e.clientX, e.clientY) : null;
    const key = uid != null ? "u" + uid : hx ? "h" + hx : el ? JSON.stringify(d) : null; if (!key) return;
    const again = !!SND.tap && SND.tap.key === key && SND.tap.seq === S.seq; SND.tap = { key, seq: S.seq };
    setTimeout(() => { if (SND.seq === s0) sndPlay(again ? "reselect" : "select"); }, 0);
  } catch (err) { /* never stops the game */ }
}
// the buttons outside that press system (the playback bar, the zoom and tilt buttons): `press`, unless the click made a sound of its own
document.addEventListener("click", (e) => { try {
  const b = e.target.closest && e.target.closest("button"); if (!b || b.disabled || b.closest("[data-act]") || b.closest("svg")) return;
  const s0 = SND.seq; setTimeout(() => { if (SND.seq === s0) sndPlay("press"); }, 0);
} catch (err) { /* never stops the game */ } }, true);
