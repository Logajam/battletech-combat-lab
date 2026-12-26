// BATTLEROM IN THE BROWSER, the page's end. lab.js asks every question of `window.LAB_WASM.api(name, body)` (the same
// names and answers as the desktop Lab's server, engine/lab/src/main.rs); this file answers them without a server:
//   - the unit and board lists and files are static files (catalog.json, data.pack.gz), loaded once; those of every unit that is not a plain 'Mech
//     are files of their own (catalog_units.json, units.pack.gz), fetched only when the page or a setup asks for one;
//   - the batch's statistics are kept by one instance of the engine module, the coordinator (its `push` / `results`), in a
//     worker of its own (code review E10, 2026-12-11: it used to run on the page itself, so adding up a big batch's lines
//     could hold up the page);
//   - the battles are played by workers, one instance of the module each: by default every core but a quarter of them
//     (`autoThreads`), so the visitor's other programs keep room to run.
// So the visitor's own computer does all the work; the host only serves files.
"use strict";

(function () {
  const dec = new TextDecoder();
  const cores = Math.max(1, Math.min(navigator.hardwareConcurrency || 2, 16));
  // How many workers play at once. 0 (the default) = automatic: every core but a quarter of them, at least one left free
  // (the owner, 2026-11-17: another program crashed when a run took every cycle; a web page cannot lower its own priority,
  // so it leaves cores free instead). A number typed in is used as it is, up to the core count. Same rule as the desktop
  // Lab's `runs::threads_for`.
  // "Full power" (the owner, 2026-11-17) = every core, whatever was typed.
  const autoThreads = (asked, full) => (full ? cores : asked > 0 ? Math.min(asked, cores) : Math.max(1, cores - Math.max(1, Math.floor(cores / 4))));
  let loading = null;                  // promise of {module, catalog, defaults, pack, coord}
  let S = null;                        // what it resolved to
  let equipmentList = null;            // the unit editor's equipment catalogue, asked of the module once

  const status = (t) => { const el = document.getElementById("status"); if (el) el.textContent = t; };

  // every file's place in the unpacked data block: name -> [offset, length]
  function indexPack(buf) {
    const view = new DataView(buf), bytes = new Uint8Array(buf), index = new Map();
    let at = 0;
    while (at + 4 <= buf.byteLength) {
      const nl = view.getUint32(at, true); at += 4;
      const name = dec.decode(bytes.subarray(at, at + nl)); at += nl;
      const cl = view.getUint32(at, true); at += 4;
      index.set(name, [at, cl]); at += cl;
    }
    return { bytes, index, text: (name) => { const e = index.get(name); return e ? dec.decode(bytes.subarray(e[0], e[0] + e[1])) : null; } };
  }

  // the data block: data.pack.gz, or data.pack.b64.txt (the same bytes as base64) for a host that will not serve .gz files
  async function loadPack(get, name, plain) {
    let gz;
    try {
      gz = (await get(name)).body;
    } catch (e) {
      const b64 = await (await get(plain)).text();
      gz = new Response(Uint8Array.from(atob(b64.trim()), (c) => c.charCodeAt(0))).body;
    }
    // a host may already have undone the compression on the way (a Content-Encoding header): only gzip data (1f 8b) is decompressed
    const buf = await new Response(gz).arrayBuffer();
    const head = new Uint8Array(buf, 0, 2);
    if (head[0] !== 0x1f || head[1] !== 0x8b) return buf;
    return new Response(new Blob([buf]).stream().pipeThrough(new DecompressionStream("gzip"))).arrayBuffer();
  }

  const get = (u) => fetch(u).then((r) => { if (!r.ok) throw new Error(u + ": " + r.status); return r; });
  function init() {
    if (!loading) loading = (async () => {
      status("Loading the engine and the unit list...");
      const [module, catalog, defaults, packBuf] = await Promise.all([
        get("battlerom.wasm?v=6888e878").then((r) => WebAssembly.compileStreaming ? WebAssembly.compileStreaming(r) : r.arrayBuffer().then(WebAssembly.compile)),
        get("catalog.json?v=6888e878").then((r) => r.json()),
        get("defaults.json?v=6888e878").then((r) => r.text()),
        loadPack(get, "data.pack.gz?v=6888e878", "data.pack.b64.txt?v=6888e878"),
      ]);
      const pack = indexPack(packBuf);
      const coord = await makeCoord(module);
      await coord.call("files", { defaults });
      S = { module, catalog, defaults, pack, coord };
      return S;
    })();
    return loading;
  }

  // the other unit types (vehicles, infantry, battle armor, ProtoMechs, QuadVees and Land-Air 'Mechs): their list and their files, fetched once
  let others = null;                   // promise of {units, pack}
  function loadOthers() {
    if (!others) others = Promise.all([get("catalog_units.json?v=6888e878").then((r) => r.json()), loadPack(get, "units.pack.gz?v=6888e878", "units.pack.b64.txt?v=6888e878")])
      .then(([c, buf]) => (S.others = { units: c.units, pack: indexPack(buf) })).catch((e) => { others = null; throw e; });
    return others;
  }
  const textOf = (id) => S.pack.text(id) ?? (S.others ? S.others.pack.text(id) : null);
  // before anything reads a setup's files: does it name a unit of the other list?
  async function ready(setup) { if (setup && [...idsOf(setup)].some((id) => /\.(blk|mtf)$/i.test(id) && textOf(id) == null)) await loadOthers().catch(() => {}); }

  // ------------------------------------------------------------ the coordinator
  // One instance of the module in its own worker (worker.js "call") that keeps the batches' statistics and checks setups.
  // call(name, request) -> a promise of the module's answer. The worker answers in the order the calls are sent, so a
  // `push` is counted before a `progress` sent after it. If the module stops (a panic), the answer is {error} and the
  // worker starts a fresh instance (the runs it kept are gone).
  async function makeCoord(module) {
    const w = new Worker("worker.js?v=6888e878");
    let n = 0;
    const waiting = new Map();
    w.onmessage = (e) => { const r = waiting.get(e.data.id); waiting.delete(e.data.id); if (r) r(e.data); };
    const ask = (cmd, body) => new Promise((resolve) => { const id = ++n; waiting.set(id, resolve); w.postMessage({ id, cmd, ...body }); });
    const ok = await ask("init", { module });
    if (ok.error) throw new Error(ok.error);
    return {
      async call(name, request) {
        const r = await ask("call", { name, request: request || {} });
        return r.error ? { error: r.error } : r.answer;
      },
    };
  }

  // ------------------------------------------------------------ workers
  class Player {
    constructor() {
      this.worker = new Worker("worker.js?v=6888e878");
      this.n = 0; this.waiting = new Map();
      this.worker.onmessage = (e) => { const w = this.waiting.get(e.data.id); this.waiting.delete(e.data.id); if (w) w(e.data); };
    }
    ask(cmd, body, transfer) {
      return new Promise((resolve) => { const id = ++this.n; this.waiting.set(id, resolve); this.worker.postMessage({ id, cmd, ...body }, transfer || []); });
    }
    static async start() { const p = new Player(); await p.ask("init", { module: S.module }); return p; }
    // Cancel (the owner, 2026-11-17: "a way to stop a run in the middle"): a battle inside the engine cannot be interrupted, so
    // the worker is ended on the spot and every question still waiting on it answers {stopped: true}; a new one is started
    // for the next run.
    stop() { this.worker.terminate(); for (const w of this.waiting.values()) w({ stopped: true }); this.waiting.clear(); }
  }
  const players = [];
  async function getPlayers(n) {
    while (players.length < n) players.push(await Player.start());
    return players.slice(0, n);
  }
  // Replays have workers of their own. Several questions at once (the mass replay; the owner, 2026-12-25: "I think its replaying them 1 at a time in the
  // browser") each get an idle one, up to READERS: every core the runs would use, but no more than six, since each holds a whole engine.
  const READERS = Math.min(autoThreads(0, false), 6);
  const readers = [];     // {player: a promise of its Player, busy: questions out}
  const reader = () => {
    let r = readers.find((x) => !x.busy);
    if (!r && readers.length < READERS) readers.push(r = { player: Player.start(), busy: 0 });
    return r || readers.reduce((a, b) => (b.busy < a.busy ? b : a));
  };
  const getHistorian = () => (readers[0] || reader()).player;
  // the extra ones end once they are idle; the first stays for single replays
  async function releaseReaders() { for (let i = readers.length - 1; i > 0; i--) if (!readers[i].busy) { const [r] = readers.splice(i, 1); (await r.player).stop(); } }

  // ------------------------------------------------------------ what a setup needs
  function idsOf(setup) {
    const ids = new Set();
    for (const t of setup.teams || []) for (const u of t.units || []) if (u.unit) ids.add(u.unit);
    const b = setup.board;
    if (typeof b === "string") ids.add(b);
    else if (b) { (b.grid || []).flat().forEach((x) => ids.add(x)); (b.playlist || []).forEach((x) => (typeof x === "string" ? [x] : (x.grid || []).flat()).forEach((y) => ids.add(y))); }
    return ids;
  }
  function filesFor(setup) {
    const files = {};
    for (const id of idsOf(setup)) { const t = textOf(id); if (t != null) files[id] = t; }
    return files;
  }

  // ------------------------------------------------------------ batches
  const setups = new Map();    // run id -> setup (for replays)
  let job = null;              // the batch being played

  // KEPT is a run from the browser's storage that goes on (kept_runs.js): {run: its record, sims: the battles it has}
  async function runBatch(runId, setup, files, kept) {
    const total = Math.max(1, Math.min(100000, setup.battles || 20));
    const n = Math.min(autoThreads(setup.threads, setup.full_power), total);
    const mine = { runId, next: 1, cancelled: false, buf: { lines: [], crashed: [] }, t0: performance.now() };
    const had = new Set(kept ? kept.sims : []), before = kept ? kept.run.seconds : 0;
    mine.record = kept ? { ...kept.run, finished: false, cancelled: false } : null; mine.stored = kept ? kept.run.stored : 0; mine.crashes = kept ? [...kept.run.crashed] : [];
    job = mine;
    const flush = (finished) => {
      const { lines, crashed } = mine.buf;
      if (!lines.length && !crashed.length && !finished) return;
      mine.buf = { lines: [], crashed: [] };
      mine.crashes.push(...crashed);
      return S.coord.call("push", { run: runId, lines, crashed, finished, seconds: finished ? (performance.now() - mine.t0) / 1000 : undefined });
    };
    const timer = setInterval(() => flush(false), 200);
    // KEEPING IT: after 10 seconds, then every half minute, the battles since the last time are written to the browser's storage
    let keeping = Promise.resolve();
    const keep = (over) => (keeping = keeping.then(() => keepNow(mine, setup, total, before, over)));
    const first = kept ? 0 : setTimeout(() => keep(), K ? K.times.first : 1e9), again = setInterval(() => keep(), K ? K.times.again : 1e9);
    if (kept) mine.free = kept.free;
    try {
      const ws = await getPlayers(n);
      mine.players = ws;
      await Promise.all(ws.map((w) => w.ask("prepare", { defaults: S.defaults, files, setup })));
      await Promise.all(ws.map(async (w) => {
        while (!mine.cancelled && mine.next <= total) {
          const sim = mine.next++;
          if (had.has(sim)) continue;
          const r = await w.ask("play", { sim });
          if (r.stopped || mine.cancelled) break;      // cancelled: a battle cut off in the middle is not counted
          if (r.error) { mine.buf.crashed.push({ sim, seed: "", crashed: r.error }); continue; }
          (r.crash ? mine.buf.crashed : mine.buf.lines).push(r.line);
        }
      }));
    } finally {
      clearInterval(timer); clearTimeout(first); clearInterval(again);
      await flush(true);
      if (job === mine) job = null;
      await keep(true);
      if (mine.free) mine.free();
    }
  }

  // writes what is new of the batch MINE; OVER = it has ended. A run shorter than 10 seconds is never written. A browser that refuses (storage off or
  // full) is said once, in `progress`, and not asked again
  const K = window.KEPT_RUNS;        // the play page has none: it runs no batches
  async function keepNow(mine, setup, total, before, over) {
    if (!K || mine.keepError || (over && !mine.record)) return;
    try {
      if (!mine.record) {
        mine.record = { key: Date.now().toString(36) + Math.random().toString(36).slice(2, 7), setup, battles: total, build: (await S.coord.call("build", {})).build, stored: 0, pieces: 0, seconds: 0, crashed: [], finished: false, cancelled: false };
        if (!mine.free) mine.free = await K.hold(mine.record.key);
      }
      for (;;) {
        const p = await S.coord.call("piece", { run: mine.runId, from: mine.stored });
        if (p.error) throw new Error(p.error);
        const more = p.to > p.from, last = p.to - p.from < 500;
        Object.assign(mine.record, { stored: p.to, pieces: mine.record.pieces + (more ? 1 : 0), seconds: before + (performance.now() - mine.t0) / 1000, crashed: mine.crashes,
          finished: !!over && last && !mine.cancelled, cancelled: !!over && last && mine.cancelled });
        await K.save(mine.record, more ? p.piece : null);
        mine.stored = p.to;
        if (last) break;
      }
      mine.keptAt = Date.now();
      if (over) await K.tidy();
    } catch (e) { mine.keepError = String((e && e.message) || e); }
  }

  // a kept run opened again: as it stands (GO_ON false), or played on from there. Only the build that began it may go on with it: another build may
  // play the same battle differently, and one run must not mix the two
  async function openKept(key, goOn) {
    if (goOn && job && !job.cancelled) return { error: "A batch is already running. Cancel it, or wait for it to finish, before going on with another." };
    if (goOn && estimating) return { error: "An estimate is being made with the workers: try again in a moment." };
    const free = goOn ? await K.hold(key) : () => {};
    if (!free) return { error: "This run is being played in another tab." };
    const no = (error) => { free(); return { error }; };
    const kept = await K.read(key);
    if (!kept) return no("That run is no longer in this browser.");
    const { run, pieces } = kept, setup = run.setup;
    await ready(setup);
    const files = filesFor(setup);
    if (goOn && (await S.coord.call("build", {})).build !== run.build) return no("BattleROM was updated since this run began, and its battles may now play out differently. Open what it has, or start a new run.");
    await S.coord.call("files", { files });
    if (!goOn) {
      const r = await S.coord.call("load_run", { file: { battlerom_run: 1, setup, crashed: run.crashed, seconds: run.seconds, lines: [], pieces } });
      if (!r.error) setups.set(r.run, setup);
      return r;
    }
    const r = await S.coord.call("run", { setup });
    if (r.error) return no(r.error);
    const put = await S.coord.call("add_pieces", { run: r.run, pieces, crashed: run.crashed, seconds: run.seconds });
    if (put.error) return no(put.error);
    const { sims } = await S.coord.call("sims", { run: r.run });
    if (estimating || (job && !job.cancelled)) { await S.coord.call("cancel", { run: r.run }); return no("The workers were taken by another run a moment ago: try again."); }
    setups.set(r.run, setup);
    runBatch(r.run, setup, files, { run, sims, free });
    return { run: r.run, setup };
  }

  // seconds a batch would take, from a few test battles played side by side now
  // THE WORKER POOL HAS ONE USER AT A TIME (code review 2026-12-17): a worker keeps ONE prepared setup, so an estimate (its own setup and seed)
  // or a second batch preparing the same workers while a batch plays would swap the batch's setup under it, and its remaining battles would be
  // played, and counted, on the wrong setup. `poolBusy` says which one holds the pool; the other is refused in words.
  let estimating = false;
  async function estimate(setup) {
    if (job) return { error: "A batch is running: its workers cannot also play test battles. Estimate again when it has finished, or cancel it." };
    if (estimating) return { error: "An estimate is already being made." };
    estimating = true;
    try { return await estimate1(setup); } finally { estimating = false; }
  }
  async function estimate1(setup) {
    const files = filesFor(setup);
    await S.coord.call("files", { files });
    const check = await S.coord.call("run", { setup });          // the setup's mistakes, in words (the run is not used)
    if (check.error) return check;
    await S.coord.call("cancel", { run: check.run });
    const total = Math.max(1, setup.battles || 20);
    const threads = autoThreads(setup.threads, setup.full_power);
    const pilots = Math.max(1, Math.min(threads, 4));
    const ws = await getPlayers(pilots);
    const started = performance.now();
    const times = await Promise.all(ws.map(async (w, i) => {
      await w.ask("prepare", { defaults: S.defaults, files, setup: { ...setup, seed: 0xC0FFEE } });
      const r = await w.ask("play", { sim: 1000 + i });
      return r.line && r.line.seconds != null ? r.line.seconds : 0;
    }));
    const per = times.reduce((a, b) => a + b, 0) / times.length;
    return { seconds: per * Math.ceil(total / threads), per_battle: per, threads, pilot_battles: pilots, pilot_seconds: (performance.now() - started) / 1000 };
  }

  // ------------------------------------------------------------ replays
  const replays = new Map();
  async function historyOf(req) {
    const key = JSON.stringify(req);
    if (replays.has(key)) return replays.get(key);
    let setup;
    if (req.run != null) { setup = setups.get(req.run); if (!setup) return { error: "no such run" }; }
    else setup = req.setup;
    const r = reader();
    r.busy++;
    let record;
    try { record = await (await r.player).ask("history", { defaults: S.defaults, files: filesFor(setup), request: { setup, sim: req.sim || 1, seed: req.seed } }); }
    finally { r.busy--; }
    replays.clear();
    if (!record.error) replays.set(key, record);
    return record;
  }

  // ------------------------------------------------------------ BattleROM: a battle with a person in it
  // One Web Worker plays the battle (playworker.js) and sleeps while the person thinks; this side keeps what the desktop
  // Lab's server keeps (engine/core/src/play_session.rs `Game`): the question waiting, its number, the end, and the query
  // being answered, and answers play_poll / play_answer / play_query in the same words. The shared buffer needs the
  // page to be cross-origin isolated (coi.js), so without it Play says so.
  const games = new Map();
  let nextGame = 1;   // a counter, not the count: a closed game's number is never given to a new game (code review S5)
  const humanTeams = (setup) => (setup.teams || []).filter((t) => t.bot === "human").map((t) => t.name);
  // a person's team as a bot team (the person answers in its place); a person's team with no units only watches, and is left out (play_session.rs `take_human_teams`)
  const asBots = (setup) => ({ ...setup, teams: (setup.teams || []).filter((t) => t.bot !== "human" || (t.units || []).length).map((t) => (t.bot === "human" ? { ...t, bot: "gladiator" } : t)) });

  class PlayGame {
    constructor(id, setup, seed, resume, sim) {
      this.id = id; this.seq = 0; this.pending = null; this.end = null; this.failed = null; this.waiters = []; this.outbox = []; this.qwait = null; this.qsent = 0; this.qgot = 0; this.qn = 0;
      this.feed = [];   // the replay steps as they happened (spectator playback): play_poll's "feed_from" asks for those after it
      this.sab = new SharedArrayBuffer(8 + (1 << 20));
      this.ctl = new Int32Array(this.sab, 0, 2); this.data = new Uint8Array(this.sab, 8);
      this.worker = new Worker("playworker.js?v=6888e878");
      this.worker.onmessage = (e) => {
        const m = e.data;
        if (m.ev === "post") { this.seq++; this.pending = m.request; }
        else if (m.ev === "feed") this.feed.push(m.item);
        else if (m.ev === "qreply") {
          // the engine answers queries in the order they were sent: a reply is the answer to query number ++qgot, and only the
          // query still waiting for that number takes it (a reply to a query that timed out is dropped, code review S2)
          this.qgot++;
          if (this.qwait && this.qn === this.qgot) { this.qwait(m.reply); this.qwait = null; }
        }
        else if (m.ev === "done") this.end = m.end;
        else if (m.ev === "failed") { this.failed = m.error; if (this.qwait) { this.qwait({ error: m.error, crashed: true }); this.qwait = null; } }
        const w = this.waiters; this.waiters = []; w.forEach((f) => f());
      };
      this.worker.postMessage({ cmd: "start", module: S.module, defaults: S.defaults, files: filesFor(setup), setup, seed, sab: this.sab, resume: resume || null, sim: sim || 1 });
    }
    // a message for the sleeping worker; one at a time: the next goes in once the worker has taken the last
    send(msg) { this.outbox.push(msg); this.pump(); }
    pump() {
      if (!this.outbox.length || this.dead) return;   // a closed game's worker is gone: nothing will ever take what is waiting
      if (Atomics.load(this.ctl, 0) !== 0) { setTimeout(() => this.pump(), 5); return; }
      const msg = this.outbox.shift(), bytes = new TextEncoder().encode(JSON.stringify(msg));
      if (bytes.length > this.data.length) {
        // too long for the shared buffer (code review S12): not sent. A query gets an error; an answer stops the game with one
        if (msg.k === "q") { this.qgot++; if (this.qwait && this.qn === this.qgot) { this.qwait({ error: "that request is too long for the engine" }); this.qwait = null; } }
        else { this.failed = "an answer was too long for the engine (" + bytes.length + " bytes)"; const w = this.waiters; this.waiters = []; w.forEach((f) => f()); }
        if (this.outbox.length) setTimeout(() => this.pump(), 5);
        return;
      }
      this.data.set(bytes); Atomics.store(this.ctl, 1, bytes.length); Atomics.store(this.ctl, 0, 1); Atomics.notify(this.ctl, 0);
      if (this.outbox.length) setTimeout(() => this.pump(), 5);
    }
    state() {
      if (this.failed) return { state: "failed", error: this.failed };
      if (this.end) return { state: "done", end: this.end };
      if (this.pending) return { state: "pending", seq: this.seq, request: this.pending };
      return null;
    }
    // with `from` (a number), also the replay steps fed after the first `from`; a new step ends the wait too (the desktop Lab's `poll_feed`)
    poll(waitMs, from) {
      const fresh = () => from != null && this.feed.length > from;
      const out = (r) => (from == null ? r : { ...r, feed: this.feed.slice(from), feed_from: from });
      const now = this.state();
      if (now || fresh()) return Promise.resolve(out(now || { state: "waiting" }));
      return new Promise((resolve) => {
        const t = setTimeout(() => { this.waiters = this.waiters.filter((f) => f !== wake); resolve(out({ state: "waiting" })); }, waitMs);
        const wake = () => {
          if (!this.state() && !fresh()) { this.waiters.push(wake); return; }
          clearTimeout(t); resolve(out(this.state() || { state: "waiting" }));
        };
        this.waiters.push(wake);
      });
    }
    answer(seq, answer) {
      if (!this.pending || this.seq !== seq) return { error: "that question is not the one waiting" };
      this.pending = null;
      this.send({ k: "a", v: answer });
      return { ok: true };
    }
    query(q) {
      if (!this.pending || this.qwait || this.failed || this.end || this.dead) return Promise.resolve({ error: "no question is waiting" });
      return new Promise((resolve) => {
        const t = setTimeout(() => { this.qwait = null; resolve({ error: "the engine did not answer" }); }, 15000);   // 15 s (was 60): every look-up waits behind this one
        this.qwait = (r) => { clearTimeout(t); resolve(r); };
        this.qn = ++this.qsent;
        this.send({ k: "q", v: q });
      });
    }
  }

  // a batch cannot be played by a person (the desktop Lab's `no_human`)
  const noHuman = (setup) => {
    const t = (setup.teams || []).find((x) => x.bot === "human");
    return t ? { error: `Team ${t.name || "?"} is set to Human: a person plays it, so it cannot be run as a simulation. Use Play, or set the team to a bot.` } : null;
  };

  // the setup's mistakes, in words (the same check a batch's run makes), with the Human teams as bots
  async function playCheck(setup, resume) {
    if (!humanTeams(setup).length && !resume) return { error: "No team is set to Human. Set one team's bot to Human, then press Play." };
    const plain = asBots(setup);
    await S.coord.call("files", { files: filesFor(plain) });
    const r = await S.coord.call("run", { setup: plain });
    if (r.error) return r;
    await S.coord.call("cancel", { run: r.run });
    return { ok: true };
  }

  async function playStart(setup, seedAsked, resume, sim) {
    if (!window.crossOriginIsolated || typeof SharedArrayBuffer === "undefined") {
      // an app's built-in browser (Messenger and the like, coi.js): the notice with the way to the phone's own browser comes up again
      if (window.BTINAPP) { window.BTINAPP.notice(); return { error: `Battles can't run inside ${window.BTINAPP.app}'s built-in browser. Open BattleROM in your phone's own browser (Chrome, Safari or your usual one) to play.` }; }
      return { error: "Playing needs a browser that allows this site's service worker (it gives the page the shared memory the battle waits in). Reload the page once; if this stays, try another browser, or use the desktop Lab." };
    }
    const bad = await playCheck(setup, resume);
    if (bad.error) return bad;
    const seed = (seedAsked || setup.seed || 0) || (Math.floor(Math.random() * 0xFFFFFFFF) + 1);
    const id = nextGame++;
    games.set(id, new PlayGame(id, setup, seed, resume, sim));
    const colours = {};
    for (const t of setup.teams || []) if (t.name && t.colour) colours[t.name] = t.colour;
    return { game: id, seed, colours };
  }

  // ------------------------------------------------------------ the api
  async function api(name, body) {
    await init();
    await ready(body && (body.setup || (body.file && body.file.setup)));
    switch (name) {
      case "info": return { ...S.catalog.info, vehicles: JSON.parse(S.defaults).VEHICLES === true, ...(await S.coord.call("build", {})), cores, project: "", missing_data: false };
      case "list_units": return { units: body && body.others ? [...S.catalog.units, ...(await loadOthers()).units] : S.catalog.units };
      case "list_boards": return { boards: S.catalog.boards };
      case "board": { const text = S.pack.text(body.id); return text == null ? { error: "no board " + body.id } : { id: body.id, text }; }
      case "estimate": return noHuman(body.setup) || estimate(body.setup);
      case "run": {
        if (noHuman(body.setup)) return noHuman(body.setup);
        if (estimating) return { error: "An estimate is being made with the workers: try again in a moment." };
        if (job && !job.cancelled) return { error: "A batch is already running. Cancel it, or wait for it to finish, before starting another." };
        const files = filesFor(body.setup);
        await S.coord.call("files", { files });
        const r = await S.coord.call("run", { setup: body.setup });
        if (r.error) return r;
        // the checks above came before two awaits: look again, since another run may have taken the pool meanwhile
        if (estimating || (job && !job.cancelled)) { await S.coord.call("cancel", { run: r.run }); return { error: "The workers were taken by another run a moment ago: press Run again." }; }
        setups.set(r.run, body.setup);
        runBatch(r.run, body.setup, files);     // plays on in the workers; the page polls `progress`
        return r;
      }
      case "cancel": {
        if (job && job.runId === body.run) {
          job.cancelled = true;
          for (const w of job.players || []) { w.stop(); const i = players.indexOf(w); if (i >= 0) players.splice(i, 1); }
        }
        return await S.coord.call("cancel", body);
      }
      case "progress": {
        const r = await S.coord.call(name, body);
        return job && job.runId === body.run ? { ...r, kept_at: job.keptAt || null, keep_error: job.keepError || null } : r;
      }
      case "kept_runs": return { runs: K ? await K.list().catch(() => []) : [] };
      case "kept_open": return K ? openKept(body.key, !!body.go_on) : { error: "no kept runs here" };
      case "kept_drop": if (K) await K.drop(body.key); return { ok: true };
      case "results": case "rows": return await S.coord.call(name, body);
      case "save_run": return await S.coord.call("save_run", body);
      case "load_run": {
        const f = body.file;
        if (f && f.setup) await S.coord.call("files", { files: filesFor(f.setup) });
        const r = await S.coord.call("load_run", body);
        if (!r.error) setups.set(r.run, f.setup);
        return r;
      }
      case "history": return historyOf(body);
      case "play_check": return await playCheck(body.setup);
      case "play_start": return await playStart(body.setup, body.seed, body.resume, body.sim);
      // the page left the game (code review S5): its worker and shared memory are let go
      case "play_close": { const g = games.get(body.game); if (g) { g.dead = true; g.outbox = []; g.worker.terminate(); games.delete(body.game); } return { ok: true }; }
      case "play_poll": case "play_answer": case "play_query": {
        const g = games.get(body.game);
        if (!g) return { error: "no such game (the page was reloaded?)" };
        if (name === "play_poll") return g.poll(Math.min(body.wait_ms || 25000, 60000), body.feed_from);
        if (name === "play_answer") return g.answer(body.seq, body.answer);
        return g.query(body.query);
      }
      case "add_unit": return { error: "Adding your own unit files is not available in the browser version yet." };
      // the unit sheet and editor: the file text comes from the data block, the engine's reading and the equipment list from the module
      case "unit_text": { let text = textOf(body.id); if (text == null) { await loadOthers().catch(() => {}); text = textOf(body.id); } return text == null ? { error: "no unit " + body.id } : { id: body.id, text }; }
      case "unit_eval": return (await getHistorian()).ask("eval", { defaults: S.defaults, text: body.text });
      case "equipment_list": return equipmentList || (equipmentList = await S.coord.call("equipment_list", {}));
      default: return { error: "unknown request '" + name + "'" };
    }
  }

  async function replayHtml(req) {
    await init();
    const rec = await historyOf(req);
    if (rec.error) return rec;
    const h = await getHistorian();
    return (await h.ask("page", { request: { record: rec } })).html;
  }

  window.LAB_WASM = { api, replayHtml, readers: READERS, releaseReaders };
})();
