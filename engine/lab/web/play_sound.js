"use strict";
// BATTLEROM play page: SOUNDS (Daniel, 2026-12-16). "sounds needs to be a background element. Its best if its not noticed, it just provides audio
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
// THE SOUNDS ARE PLACEHOLDERS for now: each is made on the spot by the browser's Web Audio (no files, nothing to license). Daniel picks the real ones
// from a list of free sounds; to swap one in, put the file in the `sounds/` folder next to this page and name it in SND_FILES below (the build tools'
// file lists need the folder too). A file that does not load leaves the placeholder playing.
//
// QUIET AND SPARING: low volume by default (Menu, Sound), one Sound switch to mute everything, each sound at most once per short gap (a fast unit's
// hops or 4x playback do not pile up), at most a few at once, nothing while the page is hidden. The page checks (Playwright) play no sound.
// A sound must never stop the game: every call is wrapped.
const SND_FILES = {
  // select: "sounds/select.ogg", reselect: "sounds/reselect.ogg", press: "sounds/press.ogg", toggle_on: "sounds/toggle_on.ogg", toggle_off: "sounds/toggle_off.ogg", step: "sounds/step.ogg", turn: "sounds/turn.ogg",
  // rocket: "sounds/rocket.ogg", land: "sounds/land.ogg",
};
// THE FOOTSTEP IS A RECORDING (the owner, 2026-12-21: the synthesized candidates were "way too high pitched and old school synth"; this one he approved): one heavy step,
// 0.51 s, mono, MP3, cut from a Freesound Community "huge distant explosion" (Pixabay Content License; CREDITS.md), low-passed at 2.5 kHz and loudness-normalized (about -12 LUFS).
// Kept inside this file as base64 so no build list, server or cache needs to know a new file; decoded once when the audio starts.
const SND_STEP_B64 = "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";
// each sound's shortest gap (ms) from the last time it played: closer calls are dropped, not queued
const SND_GAP = { select: 40, reselect: 40, press: 40, toggle_on: 40, toggle_off: 40, step: 60, turn: 60, rocket: 150, land: 60, blast_big: 200, blast_ripple: 200, blast_mine: 200 };
const SND_VOICES = 6;                         // at most this many sounds at once
const SND_LEVELS = ["10", "25", "50", "75", "100"];   // the Menu's volume steps, percent
const SND = {
  on: pref("snd", "1") === "1",               // the Menu's Sound switch (saved on this device)
  vol: SND_LEVELS.includes(pref("sndv", "25")) ? pref("sndv", "25") : "25",   // percent, saved
  allowed: !navigator.webdriver,              // the page checks run silent
  ctx: null, master: null, bufs: {}, last: {}, voices: 0,
  seq: 0,                                     // counts every call of sndPlay (played or not): a press that already made its own sound makes no other
  tap: null,                                  // the last map tap: {key, seq} (S.seq: the same question), for `reselect`
};
// the browser lets a page make sound only after a touch or a click on it: the first one starts the audio (and loads any files)
function sndUnlock() {
  if (!SND.allowed) return;
  try {
    if (!SND.ctx) {
      const AC = window.AudioContext || window.webkitAudioContext; if (!AC) { SND.allowed = false; return; }
      SND.ctx = new AC(); SND.master = SND.ctx.createGain(); SND.master.connect(SND.ctx.destination); sndLevel();
      try { const raw = atob(SND_STEP_B64), u8 = new Uint8Array(raw.length); for (let i = 0; i < raw.length; i++) u8[i] = raw.charCodeAt(i);
        SND.ctx.decodeAudioData(u8.buffer).then((buf) => { SND.bufs.step = buf; }).catch(() => { /* the synthesized step stays */ }); } catch (e) { /* the synthesized step stays */ }
      for (const [k, url] of Object.entries(SND_FILES)) if (url) fetch(url).then((r) => (r.ok ? r.arrayBuffer() : Promise.reject(r.status)))
        .then((b) => SND.ctx.decodeAudioData(b)).then((buf) => { SND.bufs[k] = buf; }).catch(() => { /* the placeholder stays */ });
    }
    if (SND.ctx.state !== "running") { const p = SND.ctx.resume(); if (p && p.catch) p.catch(() => { /* the next touch tries again */ }); }   // "suspended", and iOS's "interrupted" (a call, the lock screen)
  } catch (e) { SND.allowed = false; }
}
document.addEventListener("pointerdown", sndUnlock, true);
document.addEventListener("keydown", sndUnlock, true);
// the master volume: percent squared, so the low steps are really low (the ear hears loudness on a log scale)
function sndLevel() { if (SND.master) SND.master.gain.value = SND.on ? Math.pow(+SND.vol / 100, 2) : 0; }
function sndSet(on) { SND.on = on; setPref("snd", on ? "1" : "0"); sndLevel(); }
function sndNextVol() { SND.vol = SND_LEVELS[(SND_LEVELS.indexOf(SND.vol) + 1) % SND_LEVELS.length]; setPref("sndv", SND.vol); sndLevel(); }
// PLAY ONE SOUND by name; `x` = {ms: a jump's flight time}. Dropped (never queued) when muted, hidden, too soon after the same sound, or too many play.
function sndPlay(name, x = {}) {
  SND.seq++;
  try {
    if (!SND.allowed || !SND.on || !SND.ctx || SND.ctx.state !== "running" || document.hidden) return;
    const now = performance.now();
    // a voice whose end never came (the context was stopped under it) must not take the place for good: with none played for 3 s, the count starts again
    if (SND.voices >= SND_VOICES && now - (SND.any || 0) > 3000) SND.voices = 0;
    if (now - (SND.last[name] || -1e9) < (SND_GAP[name] || 40) || SND.voices >= SND_VOICES) return;
    SND.any = now;
    SND.last[name] = now;
    const t = SND.ctx.currentTime + 0.005, out = SND.ctx.createGain(); out.connect(SND.master);
    let end;
    if (SND.bufs[name]) { const s = SND.ctx.createBufferSource(); s.buffer = SND.bufs[name]; if (x.rate) s.playbackRate.value = x.rate; if (x.gain != null) out.gain.value = x.gain; s.connect(out); s.start(t); end = s; }
    else end = (SND_SYNTH[name] || SND_SYNTH.select)(SND.ctx, out, t, x);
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
  step: (c, out, t) => sndThump(c, out, t, { pitch: 1, gain: 1, len: 1 }),
  turn: (c, out, t) => sndThump(c, out, t, { pitch: 1.1, gain: 0.4, len: 0.6 }),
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
  blast_mine: (c, out, t) => {
    let end = t;
    for (let i = 0; i < 3; i++) { const at = t + i * 0.13; end = sndTone(c, out, at, { f0: 90, f1: 30, dur: 0.32, peak: 0.7 }); }
    return end;
  },
};
// the playback's movement hooks (play_playback.js): a hex entered steps (a jump's landing thumps), a facing tick is the muted step, a jump's arc roars
// NO WEAPON SOUNDS (the owner, 2026-12-21: "we should probably remove weapon sounds. Keeping AE explosions still. The missile and energy weapon sounds are just too
// bad"): the hook `PB.attackSound` (play_playback.js) stays, empty, until he picks sounds from the list of events (INTEGRATION__BACKLOG.md, sound list)
// The step: lighter units sound lighter (a 100-ton unit plays the clip as recorded, a 20-ton one 30 % faster in rate, so higher, at half the gain), a unit moving more hexes
// steps faster (up to +30 %), and every other step is a little higher (+5 %) and softer (x 0.85), left foot and right foot (the owner, 2026-12-21).
function sndStepVoice(e) {
  const w = Math.min(1, Math.max(0, ((+e.tons || 60) - 20) / 80)), far = Math.min(0.3, 0.02 * Math.max(0, (e.hexes || 1) - 1)), right = e.n % 2 === 0;
  return { rate: (1.3 - 0.3 * w) * (1 + far) * (right ? 1.05 : 1), gain: (0.5 + 0.5 * w) * (right ? 0.85 : 1) };
}
PB.footstep = (e) => (e.jump ? sndPlay("land") : sndPlay("step", sndStepVoice(e)));
PB.turnstep = () => sndPlay("turn");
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
