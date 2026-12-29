// KEPT RUNS (the owner, 2026-12-22: "someone who starts a 100,000 run actually finishes it this week"): a long run is written to this browser's
// storage (IndexedDB) while it is played, so a closed tab, a restarted phone or a stopped engine costs at most the last half minute of it.
// engine.js writes and reads; the Results tab lists them (lab_results.js "kept runs"). A run is two things: its record (the setup, how far it is,
// the crashes) and its battles, as the pieces the engine hands out (engine/lab/src/run_store.rs `piece`). A piece and the record that counts it
// are written in ONE transaction, so what is read back always fits together.
"use strict";
window.KEPT_RUNS = (() => {
  const MOST = 5;                    // runs kept; past that the oldest that is over (finished or cancelled) goes, never one that was cut off
  let opening = null;
  const open = () => opening || (opening = new Promise((ok, no) => {
    const r = indexedDB.open("battlerom-runs", 1);
    r.onupgradeneeded = () => { r.result.createObjectStore("runs", { keyPath: "key" }); r.result.createObjectStore("pieces", { keyPath: ["key", "n"] }); };
    r.onsuccess = () => { r.result.onversionchange = () => { r.result.close(); opening = null; }; ok(r.result); };
    r.onerror = () => { opening = null; no(r.error); };
  }));
  const asked = (r) => new Promise((ok, no) => { r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error); });
  const piecesOf = (key) => IDBKeyRange.bound([key, 0], [key, Infinity]);
  async function write(work) {
    const t = (await open()).transaction(["runs", "pieces"], "readwrite");
    const over = new Promise((ok, no) => { t.oncomplete = () => ok(); t.onabort = t.onerror = () => no(t.error || new Error("the browser refused to store it")); });
    work(t.objectStore("runs"), t.objectStore("pieces"));
    return over;
  }
  // the runs being played now, in any tab of this browser: each holds a lock named after it, which the browser lets go when the tab does
  const lockName = (key) => "battlerom-run-" + key;
  async function playing() {
    if (!navigator.locks) return new Set();
    return new Set((await navigator.locks.query()).held.map((l) => l.name));
  }
  // takes the run's lock: a function that lets it go, or null when another tab has it
  function hold(key) {
    if (!navigator.locks) return Promise.resolve(() => {});
    return new Promise((got) => { navigator.locks.request(lockName(key), { ifAvailable: true }, (l) => (l ? new Promise((free) => got(free)) : got(null))).catch(() => got(() => {})); });
  }
  async function list() {
    const runs = await asked((await open()).transaction("runs").objectStore("runs").getAll()), now = await playing();
    return runs.map((r) => ({ ...r, playing: now.has(lockName(r.key)) })).sort((a, b) => b.at - a.at);
  }
  const drop = (key) => write((runs, pieces) => { runs.delete(key); pieces.delete(piecesOf(key)); });
  return {
    hold, list, drop,
    times: { first: 10000, again: 30000 },      // how soon a run is first written, and how often after that (ms)
    // the record as it is now, with the piece that takes it there (PIECE null: only the record changed)
    async save(record, piece) {
      await write((runs, pieces) => { if (piece) pieces.put({ key: record.key, n: record.pieces - 1, piece }); runs.put({ ...record, at: Date.now() }); });
    },
    async tidy() {
      const over = (await list()).filter((r) => !r.playing), extra = over.filter((r) => r.finished || r.cancelled).reverse();
      for (const r of extra.slice(0, Math.max(0, over.length - MOST))) await drop(r.key);
    },
    async read(key) {
      const t = (await open()).transaction(["runs", "pieces"]);
      const [run, pieces] = await Promise.all([asked(t.objectStore("runs").get(key)), asked(t.objectStore("pieces").getAll(piecesOf(key)))]);
      return run ? { run, pieces: pieces.map((p) => p.piece) } : null;
    },
  };
})();
