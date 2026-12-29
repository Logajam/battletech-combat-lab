"use strict";
// BATTLEROM play page: THE PERFORMANCE RECORDER (the owner, 2026-12-16, after the frame rate fell to 1 while he watched two bots: "Could we add such
// a thing to watch a game and generate a report on whats going on? Then give the report to you?"). Menu > Troubleshooting > Record performance
// starts it; the same item stops it and shows the report, to copy or download (bug_report.js `copy` / `download`) and hand back to Claude.
//
// WHAT IT MEASURES, while it records (nothing at all while it does not: the wrappers below are put in at start and taken out at stop):
//   - every frame's length (a requestAnimationFrame loop of its own) and the page's own work done in it, by name: the map's marks (drawMap), the
//     panels (chrome), the whole redraw, the 3D view's render and its WebGL draw call, the battle report, the playback's steps, the questions;
//   - a HEARTBEAT: a timer due every 50 ms, and how late it fires. A frame that is long while the heartbeat is on time means the page's thread was
//     free and the browser was waiting on drawing (the graphics chip, or the browser's own layout and paint); a late heartbeat means the page's
//     thread was busy (its scripts, layout, garbage collection);
//   - a GRAPHICS PROBE every 2 s: right after one 3D draw, the time to read back one pixel, which waits until the graphics chip has finished the
//     frame (it slows that one frame a little: it is said in the report);
//   - every second: frames, the worst frame, the heartbeat, the page's element count, the map overlay's marks, the 3D draw calls and triangles;
//   - markers: questions asked, steps fed by the engine, playback actions, page errors.
// WHAT IT LEAVES OUT: names of teams, units' names, room codes, the page's query. The report names the build, the browser, the system, the
// screen and the graphics chip (bug_report.js `facts`), which describe the program and the device, not the player.
(function () {
  const WRAP = ["redraw", "drawMap", "chrome", "syncTabletop", "drawUnits", "drawSelCard", "drawDebug", "renderReport", "feedLog", "buildMap", "pbApply"];
  const LABEL = { redraw: "redraw (everything)", drawMap: "map marks (drawMap)", chrome: "panels (chrome)", syncTabletop: "3D units sync", drawUnits: "unit marks",
    drawSelCard: "unit card", drawDebug: "debug info box", renderReport: "battle report", feedLog: "report lines", buildMap: "map build", pbApply: "playback step",
    take: "question set-up", "tt.render": "3D render (camera, units, draw)", "gl.draw": "3D draw call (WebGL)", pbTake: "engine steps received",
    "tt.buildStatic": "3D board rebuild", "tt.buildProps": "3D trees and rocks rebuild", "tt.buildUnits": "3D units rebuild" };
  const THREE_WRAP = { render: "tt.render", buildStatic: "tt.buildStatic", buildProps: "tt.buildProps", buildUnits: "tt.buildUnits" };
  const MAX_FRAMES = 60000, MAX_MARKS = 400;
  let R = null;            // the recording: null when none was made
  let orig = {};           // the wrapped functions' originals, to put back
  let cur = {}, depth = 0; // this frame's work by name (ms) and the nesting of the wrapped calls
  let topMs = 0;           // this frame's page work, the outermost wrapped calls only (no double count)
  let newProg = 0;         // this frame's new shader programs (each one is compiled by the graphics driver, which can take long)
  const progSeen = new WeakSet();

  const now = () => performance.now();
  const sinceStart = () => (R ? now() - R.t0 : 0);
  const fmtT = (ms) => { const s = ms / 1000, m = Math.floor(s / 60); return m ? `${m}m${(s - m * 60).toFixed(1).padStart(4, "0")}s` : `${s.toFixed(1)}s`; };
  const r1 = (x) => Math.round(x * 10) / 10;
  const most = (arr) => arr.reduce((a, b) => (b > a ? b : a), 0);
  const pct = (arr, p) => { if (!arr.length) return 0; const a = Float64Array.from(arr).sort(); return a[Math.min(a.length - 1, Math.floor(p * (a.length - 1) + 0.5))]; };

  function span(name, fn) {
    const w = function () {
      const t = now(); depth++;
      try { return fn.apply(this, arguments); } finally {
        depth--; const d = now() - t;
        cur[name] = (cur[name] || 0) + d; if (!depth) topMs += d;
        if (R) { R.tot[name] = (R.tot[name] || 0) + d; R.calls[name] = (R.calls[name] || 0) + 1; }
      }
    };
    w.__perfOrig = fn; return w;
  }
  function mark(text) { if (!R) return; R.marks.push([sinceStart(), text]); if (R.marks.length > MAX_MARKS) R.marks.shift(); }

  // ---- the state of the page, in a few words (no names)
  function state() {
    if (typeof S === "undefined") return "loading";
    if (S.over) return "battle over";
    const pb = typeof PB !== "undefined" ? PB : null;
    if (pb && pb.busy) return pb.paused ? "playback paused" : pb.track ? "playback, camera following" : "playback, camera still";
    if (S.req) return "a question waits for the player";
    return "waiting on the engine";
  }

  // ---- the 3D view's renderer (mapview.js `three`): its render and its draw call are wrapped while recording
  let three = null, threeR = null;
  // the automatic quality (tabletop.js) can swap the renderer for a new one (smoothing off): the per-second sample hooks the new one too
  function hookThree() {
    const V = typeof MV !== "undefined" && MV.three ? MV.three() : null;
    if (V !== three) { unhookThree(); three = V; if (!V) return; for (const [k, n] of Object.entries(THREE_WRAP)) if (typeof V[k] === "function") V[k] = span(n, V[k]); }
    if (!V || V.renderer === threeR) return;
    if (threeR && threeR.__perfRd) { threeR.render = threeR.__perfRd; delete threeR.__perfRd; }
    const rr = (threeR = V.renderer), rd = (rr.__perfRd = rr.render);
    rr.render = span("gl.draw", function (scene, camera) {
      rd.call(rr, scene, camera);
      // the shader programs this draw had to build: a rebuilt scene whose materials need new programs waits for the driver to compile them
      const ps = rr.info.programs; if (ps) for (const pr of ps) if (!progSeen.has(pr)) { progSeen.add(pr); if (R && R.progReady) newProg++; }
      if (R) R.progReady = true;   // the programs that were there when the recording began are not counted
      // THE GRAPHICS PROBE: once every 2 s, wait for this frame to be drawn by reading one pixel back
      if (R && now() - R.probeAt > 2000) {
        R.probeAt = now();
        try { const gl = rr.getContext(), px = new Uint8Array(4), t = now(); gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px); R.probe.push(now() - t); } catch (e) { /* no probe on this browser */ }
      }
    });
  }
  function unhookThree() {
    if (threeR && threeR.__perfRd) { threeR.render = threeR.__perfRd; delete threeR.__perfRd; }
    threeR = null;
    if (!three) return;
    for (const k of Object.keys(THREE_WRAP)) if (three[k] && three[k].__perfOrig) three[k] = three[k].__perfOrig;
    three = null;
  }
  // the 3D quality level (tabletop.js qInfo), as a line of the report
  function quality(V) {
    if (!V || !V.qInfo) return "";
    const q = V.qInfo();
    return `level ${q.level + 1} of ${q.of}${q.level === 0 ? " (best picture)" : q.level === q.of - 1 ? " (lowest picture)" : ""}: 1 is the best, ${q.of} the lowest (pixel ratio ${r1(q.ratio)}, antialias ${q.aa ? "on" : "off"})`;
  }

  // ---- the frame loop, the heartbeat and the per-second sample
  function frame(t) {
    if (!R) return;
    const dt = t - R.last; R.last = t;
    if (R.frames.length < MAX_FRAMES) R.frames.push({ t: t - R.t0, dt, js: topMs, w: cur, s: state(), np: newProg });
    else R.dropped++;
    if (newProg) { R.progs += newProg; if (dt > 250) R.progSlow += newProg; }
    cur = {}; topMs = 0; newProg = 0;
    R.sec.n++; if (dt > R.sec.worst) R.sec.worst = dt;
    requestAnimationFrame(frame);
  }
  function beat() {
    if (!R) return;
    const t = now(), late = Math.max(0, t - R.beatDue);
    R.lags.push(late); if (late > R.sec.lag) R.sec.lag = late;
    if (late > 250) mark(`page thread busy: the 50 ms timer came ${Math.round(late)} ms late`);
    R.beatDue = t + 50; R.beatT = setTimeout(beat, 50);
  }
  function sample() {
    if (!R) return;
    hookThree();
    if (three && three.q) for (const c of three.q.changes) if (c.t > R.qSeen) { R.qSeen = c.t; mark(`3D quality to level ${c.to + 1} (${c.why})`); }
    const app = document.getElementById("app"), info = three && three.lastInfo, mem = threeR && threeR.info ? threeR.info : null;
    const marks = (typeof gDyn !== "undefined" && gDyn ? gDyn.childElementCount : 0) + (typeof gTop !== "undefined" && gTop ? gTop.childElementCount : 0);
    R.secs.push({ t: sinceStart(), n: R.sec.n, worst: R.sec.worst, lag: R.sec.lag, nodes: app ? app.getElementsByTagName("*").length : 0, marks,
      calls: info ? info.calls : null, tris: info ? info.triangles : null, s: state(), hidden: document.hidden,
      gpu: mem ? `${mem.programs ? mem.programs.length : "?"}/${mem.memory.geometries}/${mem.memory.textures}` : null });
    R.sec = { n: 0, worst: 0, lag: 0 };
    const errs = window.BUGREPORT ? BUGREPORT.errors() : [];
    for (const e of errs) if (e.at > R.errAt) { R.errAt = e.at; mark("page error: " + e.text.slice(0, 160)); }
  }

  function wrapAll() {
    for (const n of WRAP) if (typeof window[n] === "function" && !window[n].__perfOrig) { orig[n] = window[n]; window[n] = span(n, window[n]); }
    if (typeof window.pbTake === "function" && !window.pbTake.__perfOrig) {
      const f = (orig.pbTake = window.pbTake);
      const w = function (p) {
        if (p && Array.isArray(p.feed) && p.feed.length) {
          const kinds = {}; for (const it of p.feed) { const k = (it.step && it.step.k) || "?"; kinds[k] = (kinds[k] || 0) + 1; }
          const turn = p.feed.map((it) => it.step && it.step.turn).filter((x) => x != null).pop();
          let size = 0; try { size = JSON.stringify(p.feed).length; } catch (e) { /* not measured */ }
          mark(`engine sent ${p.feed.length} step(s): ${Object.entries(kinds).map(([k, n]) => `${k} ${n}`).join(", ")}${turn != null ? `, turn ${turn}` : ""}, ${Math.round(size / 1024)} KB`);
        }
        return f.apply(this, arguments);
      };
      w.__perfOrig = f; window.pbTake = w;
    }
    if (typeof window.take === "function" && !window.take.__perfOrig) {
      const f = (orig.take = window.take);
      window.take = span("take", function (r) { mark(`question: ${(r && r.kind) || "?"}`); return f.apply(this, arguments); });
    }
  }
  function unwrapAll() {
    for (const n of Object.keys(orig)) window[n] = orig[n];
    orig = {}; unhookThree();
  }

  function start() {
    if (R && R.on) return;
    const t = now();
    R = { on: true, t0: t, last: t, end: 0, qSeen: performance.now(), frames: [], dropped: 0, lags: [], secs: [], marks: [], tot: {}, calls: {}, progs: 0, progSlow: 0, progReady: false, probe: [], probeAt: 0, sec: { n: 0, worst: 0, lag: 0 },
      beatDue: t + 50, errAt: Date.now() };
    cur = {}; topMs = 0; depth = 0; newProg = 0;
    R.startState = settings();
    wrapAll(); hookThree();
    mark("recording started: " + state());
    requestAnimationFrame((t2) => { if (R) { R.last = t2; requestAnimationFrame(frame); } });
    R.beatT = setTimeout(beat, 50);
    R.secT = setInterval(sample, 1000);
    addEventListener("visibilitychange", onVis);
  }
  function onVis() { mark(document.hidden ? "the page was hidden (another tab or window)" : "the page is shown again"); }
  function stop() {
    if (!R || !R.on) return;
    sample(); mark("recording stopped: " + state());
    R.on = false; R.end = now(); clearTimeout(R.beatT); clearInterval(R.secT); removeEventListener("visibilitychange", onVis);
    unwrapAll();
    R.text = report();
    const keep = R; R = null; last = keep;
  }
  let last = null;   // the last finished recording

  // ---- what the page was set to (no names)
  function settings() {
    const o = typeof O !== "undefined" ? O : {}, pb = typeof PB !== "undefined" ? PB : {};
    const V = typeof MV !== "undefined" && MV.three ? MV.three() : null;
    let gl = "";
    if (V) {
      try { const g = V.renderer.getContext(), a = g.getContextAttributes() || {}, b = V.renderer.getDrawingBufferSize(new THREE.Vector2()); gl = `3D canvas ${b.x}x${b.y} pixels (pixel ratio ${r1(V.renderer.getPixelRatio())}), antialias ${a.antialias ? "on" : "off"}, ${V.renderer.info.programs ? V.renderer.info.programs.length : "?"} shader programs, ${V.renderer.info.memory.geometries} geometries, ${V.renderer.info.memory.textures} textures`; } catch (e) { gl = "3D canvas unreadable"; }
    }
    const b = typeof S !== "undefined" && S.board ? `${S.board.width}x${S.board.height} hexes` : "no board yet";
    return { view: typeof MV !== "undefined" && MV.is3d && MV.is3d() ? "3D tabletop" : "flat map", gl, board: b, units: typeof S !== "undefined" ? (S.units || []).filter((u) => u.hex && !u.destroyed).length : 0,
      watch: !!pb.watch, online: typeof ONL !== "undefined" && !!ONL, speed: pb.speed, follow: pb.follow, dbg: !!o.dbg, ids: !!o.ids, fx: !!o.fx, los: !!o.los, look: o.look,
      log: typeof S !== "undefined" ? (S.log || []).length : 0, glName: typeof dbgGl === "function" ? dbgGl() : "", q: quality(V) };
  }

  // ---- THE REPORT: plain text, a few pages long at most, the answers first
  function report() {
    const rec = R, F = rec.frames, out = [], dur = (rec.end || now()) - rec.t0;
    const st = rec.startState, en = settings();
    out.push("BattleROM performance recording", `Recorded ${fmtT(dur)}, ${F.length} frames${rec.dropped ? ` (${rec.dropped} more not kept)` : ""}.`, "");
    // the device
    if (window.BUGREPORT) for (const [k, v] of BUGREPORT.facts()) if (["Build", "Browser", "System", "Screen", "Input", "Isolated (shared memory)"].includes(k)) out.push(`${k}: ${v}`);
    out.push(`Graphics: ${en.glName || st.glName || "unknown"}`);
    if (en.gl || st.gl) out.push(`3D: ${en.gl || st.gl}`);
    if (st.q || en.q) out.push(`3D quality (set automatically): ${st.q === en.q ? en.q : `${st.q || "?"} at the start, ${en.q || "?"} at the end`}`);
    out.push(`View: ${en.view}; board ${en.board}; ${en.units} units on the map; ${en.watch ? "watching bots" : en.online ? "online game" : "local game"}; playback speed ${en.speed}x, camera follows ${en.follow ? "on" : "off"}`,
      `Options: debug info ${en.dbg ? "on" : "off"}, widget labels ${en.ids ? "on" : "off"}, field effects ${en.fx ? "on" : "off"}, line-of-sight shade ${en.los ? "on" : "off"}, look ${en.look}`,
      `Battle report lines: ${st.log} at the start, ${en.log} at the end`, "");
    if (!F.length) { out.push("No frames were recorded."); return out.join("\n"); }

    const dts = F.map((f) => f.dt), sum = dts.reduce((a, b) => a + b, 0), js = F.reduce((a, f) => a + f.js, 0);
    const slow = F.filter((f) => f.dt > 50), slowT = slow.reduce((a, f) => a + f.dt, 0);
    out.push("FRAMES",
      `Average ${r1(F.length / (sum / 1000))} frames a second. Frame length: median ${r1(pct(dts, 0.5))} ms, 95th percentile ${r1(pct(dts, 0.95))} ms, worst ${Math.round(most(dts))} ms.`,
      `Frames over 50 ms: ${slow.length} (${Math.round(100 * slowT / sum)}% of the time). Over 250 ms: ${F.filter((f) => f.dt > 250).length}. Over 1 s: ${F.filter((f) => f.dt > 1000).length}.`);
    const lags = rec.lags;
    out.push(`Page thread (the 50 ms timer): late by median ${r1(pct(lags, 0.5))} ms, 95th percentile ${r1(pct(lags, 0.95))} ms, worst ${Math.round(most(lags))} ms; late over 100 ms ${lags.filter((x) => x > 100).length} times.`);
    if (rec.probe.length) out.push(`Graphics probe (wait for the chip to finish a 3D frame, every 2 s): median ${r1(pct(rec.probe, 0.5))} ms, worst ${Math.round(most(rec.probe))} ms (${rec.probe.length} probes).`);
    else out.push("Graphics probe: none (no 3D frame was drawn, or the browser did not allow it).");
    out.push(`New 3D shader programs built while recording: ${rec.progs}${rec.progs ? ` (${rec.progSlow} of them in frames over 250 ms)` : ""}.`);
    out.push("");

    // where the time went
    out.push("WHERE THE TIME WENT (whole recording; nested items are inside the one above them, so they do not add up)");
    const rows = Object.entries(rec.tot).sort((a, b) => b[1] - a[1]);
    for (const [k, v] of rows) out.push(`  ${(LABEL[k] || k).padEnd(34)} ${(v / 1000).toFixed(2).padStart(7)} s  ${String(Math.round(100 * v / sum)).padStart(3)}%  (${r1(v / F.length)} ms a frame, ${rec.calls[k] || 0} times)`);
    out.push(`  ${"page scripts measured, outermost".padEnd(34)} ${(js / 1000).toFixed(2).padStart(7)} s  ${String(Math.round(100 * js / sum)).padStart(3)}%`,
      `  ${"everything else".padEnd(34)} ${((sum - js) / 1000).toFixed(2).padStart(7)} s  ${String(Math.round(100 * (sum - js) / sum)).padStart(3)}%  (browser layout and paint, the graphics chip, garbage collection, unmeasured scripts, idle)`, "");

    // by state
    out.push("BY WHAT THE PAGE WAS DOING");
    const by = {};
    for (const f of F) { const b = (by[f.s] = by[f.s] || { n: 0, t: 0, dts: [], js: 0, gl: 0, map: 0 }); b.n++; b.t += f.dt; b.dts.push(f.dt); b.js += f.js; b.gl += f.w["tt.render"] || 0; b.map += f.w.drawMap || 0; }
    for (const [k, b] of Object.entries(by).sort((a, c) => c[1].t - a[1].t))
      out.push(`  ${k}: ${fmtT(b.t)}, ${r1(b.n / (b.t / 1000))} fps, median frame ${r1(pct(b.dts, 0.5))} ms, 95th ${r1(pct(b.dts, 0.95))} ms; a frame's scripts ${r1(b.js / b.n)} ms (3D render ${r1(b.gl / b.n)}, map marks ${r1(b.map / b.n)})`);
    out.push("");

    // the longest frames
    out.push("THE 12 LONGEST FRAMES (when; length; the page scripts in it; what the page was doing)");
    for (const f of F.slice().sort((a, b) => b.dt - a.dt).slice(0, 12)) {
      const parts = Object.entries(f.w).filter(([, v]) => v >= 1).sort((a, b) => b[1] - a[1]).slice(0, 5).map(([k, v]) => `${LABEL[k] || k} ${Math.round(v)}`);
      out.push(`  ${fmtT(f.t).padStart(9)}  ${String(Math.round(f.dt)).padStart(6)} ms  scripts ${Math.round(f.js)} ms${parts.length ? " (" + parts.join(", ") + ")" : ""}${f.np ? `; ${f.np} new shader programs` : ""}; ${f.s}`);
    }
    out.push("");

    // the timeline, 5 s a line
    out.push("TIMELINE (5 s a line: frames a second, worst frame, worst timer delay, page elements, map marks, 3D draw calls and triangles, 3D shader programs/geometries/textures held by the graphics chip, what the page was doing)");
    const secs = rec.secs, step = Math.max(5, Math.ceil(secs.length / 120 / 5) * 5);
    for (let i = 0; i < secs.length; i += step) {
      const g = secs.slice(i, i + step), n = g.reduce((a, s) => a + s.n, 0), sts = {}; g.forEach((s) => (sts[s.s] = (sts[s.s] || 0) + 1));
      const top = Object.entries(sts).sort((a, b) => b[1] - a[1])[0][0], l = g[g.length - 1];
      out.push(`  ${fmtT(g[0].t - 1000).padStart(9)}  ${String(r1(n / g.length)).padStart(5)} fps  worst ${String(Math.round(Math.max(...g.map((s) => s.worst)))).padStart(5)} ms  timer ${String(Math.round(Math.max(...g.map((s) => s.lag)))).padStart(5)} ms  elements ${l.nodes}  marks ${l.marks}${l.calls != null ? `  draws ${l.calls}  tris ${l.tris}` : ""}${l.gpu ? `  held ${l.gpu}` : ""}  ${top}${g.some((s) => s.hidden) ? " (page hidden)" : ""}`);
    }
    out.push("");
    out.push(`MARKERS (the last ${Math.min(rec.marks.length, MAX_MARKS)})`);
    for (const [t, m] of rec.marks) out.push(`  ${fmtT(t).padStart(9)}  ${m}`);
    return out.join("\n");
  }

  window.PERFREC = {
    start, stop,
    on: () => !!(R && R.on),
    elapsed: () => (R && R.on ? now() - R.t0 : 0),
    text: () => (R && R.on ? report() : last ? last.text : ""),
    has: () => !!last,
    fmt: fmtT,
  };
})();
