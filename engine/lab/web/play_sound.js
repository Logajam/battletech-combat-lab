"use strict";
// BATTLEROM play page: SOUNDS (Daniel, 2026-12-16). "sounds needs to be a background element. Its best if its not noticed, it just provides audio
// feedback that something is happening." The events he named:
//   click  - selecting an object ("Basic feedback that you have clicked an object"): a tap on a unit or a hex on the map, a unit chip in the strip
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
  // click: "sounds/click.ogg", toggle_on: "sounds/toggle_on.ogg", toggle_off: "sounds/toggle_off.ogg", step: "sounds/step.ogg", turn: "sounds/turn.ogg",
  // rocket: "sounds/rocket.ogg", land: "sounds/land.ogg",
};
// each sound's shortest gap (ms) from the last time it played: closer calls are dropped, not queued
const SND_GAP = { click: 40, toggle_on: 40, toggle_off: 40, step: 60, turn: 60, rocket: 150, land: 60 };
const SND_VOICES = 6;                         // at most this many sounds at once
const SND_LEVELS = ["10", "25", "50", "75", "100"];   // the Menu's volume steps, percent
const SND = {
  on: pref("snd", "1") === "1",               // the Menu's Sound switch (saved on this device)
  vol: SND_LEVELS.includes(pref("sndv", "25")) ? pref("sndv", "25") : "25",   // percent, saved
  allowed: !navigator.webdriver,              // the page checks run silent
  ctx: null, master: null, bufs: {}, last: {}, voices: 0,
};
// the browser lets a page make sound only after a touch or a click on it: the first one starts the audio (and loads any files)
function sndUnlock() {
  if (!SND.allowed) return;
  try {
    if (!SND.ctx) {
      const AC = window.AudioContext || window.webkitAudioContext; if (!AC) { SND.allowed = false; return; }
      SND.ctx = new AC(); SND.master = SND.ctx.createGain(); SND.master.connect(SND.ctx.destination); sndLevel();
      for (const [k, url] of Object.entries(SND_FILES)) if (url) fetch(url).then((r) => (r.ok ? r.arrayBuffer() : Promise.reject(r.status)))
        .then((b) => SND.ctx.decodeAudioData(b)).then((buf) => { SND.bufs[k] = buf; }).catch(() => { /* the placeholder stays */ });
    }
    if (SND.ctx.state === "suspended") SND.ctx.resume();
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
  try {
    if (!SND.allowed || !SND.on || !SND.ctx || SND.ctx.state !== "running" || document.hidden) return;
    const now = performance.now(); if (now - (SND.last[name] || -1e9) < (SND_GAP[name] || 40) || SND.voices >= SND_VOICES) return;
    SND.last[name] = now;
    const t = SND.ctx.currentTime + 0.005, out = SND.ctx.createGain(); out.connect(SND.master);
    let end;
    if (SND.bufs[name]) { const s = SND.ctx.createBufferSource(); s.buffer = SND.bufs[name]; s.connect(out); s.start(t); end = s; }
    else end = (SND_SYNTH[name] || SND_SYNTH.click)(SND.ctx, out, t, x);
    SND.voices++; end.onended = () => { SND.voices = Math.max(0, SND.voices - 1); try { out.disconnect(); } catch (e) { /* gone */ } };
  } catch (e) { /* a sound must never stop the game */ }
}
// ---- the placeholder sounds (Web Audio). Each builds its nodes into `out` at time `t` and returns the node whose end frees the voice.
// a short tone with a fast attack and an exponential fall
function sndTone(c, out, t, { type = "sine", f0, f1 = f0, dur, peak }) {
  const o = c.createOscillator(), g = c.createGain(); o.type = type;
  o.frequency.setValueAtTime(f0, t); o.frequency.exponentialRampToValueAtTime(f1, t + dur);
  g.gain.setValueAtTime(0.0001, t); g.gain.exponentialRampToValueAtTime(peak, t + 0.003); g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
  o.connect(g); g.connect(out); o.start(t); o.stop(t + dur + 0.02); return o;
}
// white noise through a filter, its gain shaped by `shape(g, t)`
function sndNoise(c, out, t, dur, filter, shape) {
  const n = Math.ceil(c.sampleRate * dur), buf = c.createBuffer(1, n, c.sampleRate), d = buf.getChannelData(0);
  for (let i = 0; i < n; i++) d[i] = Math.random() * 2 - 1;
  const s = c.createBufferSource(), g = c.createGain(); s.buffer = buf;
  s.connect(filter); filter.connect(g); g.connect(out); shape(g, t); s.start(t); s.stop(t + dur); return s;
}
// the bass-drum thump of a step: a low sine falling in pitch, with a soft knock on top; `k` scales it (a turn is a muted step, a landing a heavy one)
function sndThump(c, out, t, k) {
  sndTone(c, out, t, { type: "triangle", f0: 220 * k.pitch, f1: 120 * k.pitch, dur: 0.03, peak: 0.12 * k.gain });
  return sndTone(c, out, t, { f0: 95 * k.pitch, f1: 42 * k.pitch, dur: 0.22 * k.len, peak: 0.9 * k.gain });
}
const SND_SYNTH = {
  click: (c, out, t) => sndTone(c, out, t, { type: "triangle", f0: 1900, f1: 1500, dur: 0.035, peak: 0.25 }),
  toggle_on: (c, out, t) => { sndTone(c, out, t, { type: "square", f0: 1100, dur: 0.018, peak: 0.08 }); return sndTone(c, out, t + 0.03, { type: "square", f0: 1650, dur: 0.022, peak: 0.1 }); },
  toggle_off: (c, out, t) => { sndTone(c, out, t, { type: "square", f0: 1650, dur: 0.018, peak: 0.08 }); return sndTone(c, out, t + 0.03, { type: "square", f0: 1100, dur: 0.022, peak: 0.1 }); },
  step: (c, out, t) => sndThump(c, out, t, { pitch: 1, gain: 1, len: 1 }),
  turn: (c, out, t) => sndThump(c, out, t, { pitch: 1.15, gain: 0.35, len: 0.6 }),
  land: (c, out, t) => sndThump(c, out, t, { pitch: 0.85, gain: 1.2, len: 1.4 }),
  // the jump jets: filtered noise that swells and fades over the flight (`ms`, at most 1.5 s)
  rocket: (c, out, t, x) => {
    const dur = Math.max(0.25, Math.min(1.5, (x.ms || 800) / 1000)), f = c.createBiquadFilter(); f.type = "bandpass"; f.Q.value = 0.8;
    f.frequency.setValueAtTime(500, t); f.frequency.linearRampToValueAtTime(900, t + dur * 0.3); f.frequency.linearRampToValueAtTime(400, t + dur);
    return sndNoise(c, out, t, dur, f, (g) => { g.gain.setValueAtTime(0.0001, t); g.gain.exponentialRampToValueAtTime(0.35, t + dur * 0.25); g.gain.setValueAtTime(0.35, t + dur * 0.6); g.gain.exponentialRampToValueAtTime(0.0001, t + dur); });
  },
};
// the playback's movement hooks (play_playback.js): a hex entered steps (a jump's landing thumps), a facing tick is the muted step, a jump's arc roars
PB.footstep = (e) => sndPlay(e.jump ? "land" : "step");
PB.turnstep = () => sndPlay("turn");
PB.jumpstart = (e) => sndPlay("rocket", { ms: e.ms });
// the Menu's on / off items that click like a switch (play_controls.js `act`); Sound itself plays its own, once it is on
const SND_MENU_TOGGLES = new Set(["cvd", "rings", "los", "help", "labels", "atk", "fx", "dbg", "ids", "view3d"]);
