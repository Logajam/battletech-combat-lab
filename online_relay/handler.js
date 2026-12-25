// ONLINE PLAY RELAY, the logic (P6; the owner, 2026-12-01: "those codes are long and annoying"). Used by worker.js (Cloudflare) and dev_server.js (tests).
//
// WHAT IT IS: a tiny SIGNALLING mailbox, nothing more. The host's page leaves its (long) connection code here and gets back a SHORT room code
// (5 characters, no look-alikes); the guest types the short code, fetches the host's code, and leaves its reply; the host's page picks the
// reply up. Then the two browsers talk directly (WebRTC) and this server is not used again. No game data passes through it, nothing is kept
// after 15 minutes (a game's room: a day after its last use), there are no accounts and no logs of what was said.
//
//   POST /room             {offer}  -> {code}        the host opens a room
//   GET  /room/CODE                 -> {offer}       the guest reads the host's code (404 once it has expired)
//   POST /room/CODE/answer {answer} -> {ok: true}    the guest leaves its reply
//   GET  /room/CODE/answer          -> {answer}      the host polls for it (404 until there is one)
//
// RECONNECT (P31; the owner, 2026-12-10: "Go for automatic reconnect"): when a game's link drops, the SAME room is used again so nobody types a thing.
// The host's first POST also returns a secret `token` its page keeps. To reconnect, the host leaves a NEW offer with that token; the room counts
// the offers (`gen`), forgets the old reply and lives on for a game's length (GAME_TTL_MS from the last use). The guest polls the room until
// `gen` is higher than the one it joined, then leaves its reply for that `gen`.
//   POST /room/CODE/offer  {offer, token}  -> {gen}         the host's new offer for a reconnect (403 with the wrong token)
//   GET  /room/CODE                        -> {offer, gen}  (gen 0 is the first offer)
//   POST /room/CODE/answer {answer, gen}   -> {ok: true}    (409 if `gen` is not the room's latest)
//   GET  /room/CODE/answer                 -> {answer, gen}
//
// REJOIN (the owner, 2026-12-12: "Real trick is to have both players disconnect at the same time and still reconnect 30 minutes later"): a joined room
// lives a DAY from its last use, and a page that is open keeps it alive (`touch`), so both players can close everything and come back much later.
// The FIRST reply gives the guest its own secret (`guest`); every later reply must carry it, so only the player who joined can take the guest's seat
// again (a third person with the room code, or the host's own second tab, cannot).
//   POST /room/CODE/answer {answer, gen: 0}         -> {ok: true, guest}   the first reply: the guest's secret comes back
//   POST /room/CODE/answer {answer, gen, guest}     -> {ok: true}          a later one (403 without the right secret)
//   POST /room/CODE/touch  {token | guest}          -> {gen, joined}       "this game is still being played": the room's day starts again (403 / 404)
//
// GUESS LIMIT (paranoia check F2; the owner, 2026-12-15: "What's a good guess limit and how do we decide?"). Room codes are 5 characters (32^5, about
// 33.5 million; 7 for a few hours on 2026-12-15, then back to 5, the owner: "we're not protecting anything important, just
// discouraging casual interlopers"). Once a guest has joined, the room's two codes are read only with a secret: the host's reply poll carries
// `?t=TOKEN`, the guest's reconnect poll `?g=GUEST` (a GET with no custom header, so no extra CORS request). The only reads open to anyone with the
// room code are a waiting room's offer and its first reply, for 15 minutes. Those go past a GUARD per network address (`guard(ip)`, a Durable
// Object on Cloudflare): every room code that turns out wrong is a MISS; GUARD_MISSES misses inside GUARD_WINDOW_MS lock that address out for
// GUARD_LOCK_MS, doubling with each lock (up to GUARD_LOCK_MAX_MS) and forgotten after GUARD_FORGET_MS without one. A locked address gets 429.
// A request that brings a secret skips the check (it cannot read anything without the right one) but a wrong one still counts as a miss.
//   GET  /room/CODE?g=GUEST | ?t=TOKEN  -> {offer, gen}   a joined room's offer: only with a secret
//   GET  /room/CODE/answer?t=TOKEN      -> {answer, gen}  the reply: only with the host's token
//
// WATCHERS (the owner, 2026-12-15: "you can have players without forces watch a game between humans as well. This means the game needs to accept
// starting with more players then there are teams"; 2026-12-16: "Build it."). A room has up to MAX_WATCHERS watch SEATS besides the guest's. The
// WATCHER makes the offer (the host does not know it is there); the host's page looks for seats waiting for a reply and answers each. The watcher's
// own secret (`watcher`) is needed to read its reply or to leave a new offer (a reconnect); the host's token is needed to list the seats and answer.
//   POST /room/CODE/watch              {offer}                  -> {seat, watcher}   a watcher takes a seat (the guess limit applies, as for a guest)
//   POST /room/CODE/watch/N/offer      {offer, watcher}         -> {gen}             the watcher's new offer for a reconnect (403 with the wrong secret)
//   GET  /room/CODE/watch?t=TOKEN                               -> {seats: [{seat, offer, gen}]}   the seats whose latest offer has no reply yet
//   POST /room/CODE/watch/N/answer     {answer, gen, token}     -> {ok: true}        the host's reply (409 if `gen` is not the seat's latest)
//   GET  /room/CODE/watch/N/answer?w=WATCHER                    -> {answer, gen}     the watcher polls for it (404 until there is one)
export const ALPHABET = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789";   // no I, O, 0 or 1
export const TTL_MS = 15 * 60 * 1000;
export const GAME_TTL_MS = 24 * 60 * 60 * 1000;   // a room that has been joined lives this long from its last use or touch (a game can stop overnight)
export const MAX_BYTES = 16 * 1024;
export const CODE_LEN = 5, SECRET_LEN = 15, MAX_WATCHERS = 8;
// A WATCH SEAT NOBODY USES IS GIVEN TO THE NEXT WATCHER (code review 2026-12-17: seats were never freed, a watcher who reloaded took a new one, and after
// 8 the room had no place for a watcher for a day). A seat is idle when the host has not answered it for WATCH_UNANSWERED_MS, or has answered it and
// nothing has come to the relay for it (no reconnect offer, no poll) for WATCH_IDLE_MS. A full room hands the oldest idle seat on, in place, so seat
// numbers stay; its `gen` goes on rising so the host (which answers a seat only once per `gen`) sees a new offer.
export const WATCH_UNANSWERED_MS = 15 * 60 * 1000, WATCH_IDLE_MS = 30 * 60 * 1000;
export const GUARD_MISSES = 5, GUARD_WINDOW_MS = 60 * 1000, GUARD_LOCK_MS = 60 * 1000, GUARD_LOCK_MAX_MS = 60 * 60 * 1000, GUARD_FORGET_MS = 60 * 60 * 1000;

// The guard's rule, on its own so the tests and the Durable Object share it. `v` = {misses: [times], lockUntil, strikes, lastStrike}.
export const guardFresh = () => ({ misses: [], lockUntil: 0, strikes: 0, lastStrike: 0 });
export function guardCheck(v, now) { return v.lockUntil > now ? { locked: true, retry: Math.ceil((v.lockUntil - now) / 1000) } : { locked: false }; }
// returns [the new state or null when nothing changed, the verdict]. `cfg` = {n, win, lock, lockMax, forget}: how many events inside the window lock the
// address, for how long (doubling with each lock up to lockMax) and how long a clean spell is needed to be forgiven. Wrong room codes use GUESS_RULE.
export const GUESS_RULE = { n: GUARD_MISSES, win: GUARD_WINDOW_MS, lock: GUARD_LOCK_MS, lockMax: GUARD_LOCK_MAX_MS, forget: GUARD_FORGET_MS };
// ROOM CREATION LIMITS (audit 2026-12-17: only wrong codes were limited, so one script could create rooms without end and use up the free plan's daily
// cap for everyone): one address may start 12 rooms an hour (the 13th, n below, is refused) (a household starts one or two; the lock lasts 15 minutes, doubling to 2 hours), and the
// whole relay MAKE_ALL an hour (a lock of 5 minutes, up to 30). The same lock-out shape as the guess limit, in the same Durable Object.
export const MAKE_EACH_RULE = { n: 13, win: 60 * 60 * 1000, lock: 15 * 60 * 1000, lockMax: 2 * 60 * 60 * 1000, forget: 2 * 60 * 60 * 1000 };
export const MAKE_ALL_RULE = { n: 3001, win: 60 * 60 * 1000, lock: 5 * 60 * 1000, lockMax: 30 * 60 * 1000, forget: 60 * 60 * 1000 };
export const RULES = { miss: GUESS_RULE, make: MAKE_EACH_RULE, makeAll: MAKE_ALL_RULE };
export function guardMiss(v, now, cfg) {
  const r = cfg || GUESS_RULE;
  if (v.lockUntil > now) return [null, guardCheck(v, now)];
  const misses = v.misses.filter((t) => now - t < r.win).concat(now);
  if (misses.length < r.n) return [{ ...v, misses }, { locked: false }];
  const strikes = now - v.lastStrike > r.forget ? 1 : v.strikes + 1;
  const n = { misses: [], strikes, lastStrike: now, lockUntil: now + Math.min(r.lock * 2 ** (strikes - 1), r.lockMax) };
  return [n, guardCheck(n, now)];
}
// an in-memory guard (the local dev server and the tests); on Cloudflare a Durable Object per address keeps the same state
export function memoryGuard(now) {
  const by = new Map(), clock = now || Date.now;
  const hit = (key, rule) => { const [n, out] = guardMiss(by.get(key) || guardFresh(), clock(), rule); if (n) by.set(key, n); return out; };
  return (ip) => ({
    check: async () => guardCheck(by.get(ip) || guardFresh(), clock()),
    miss: async () => hit(ip, GUESS_RULE),
    make: async () => hit("make:" + ip, MAKE_EACH_RULE),       // one address starting a room (ip is "*all*" for the whole relay: makeAll)
    makeAll: async () => hit("makeAll:" + ip, MAKE_ALL_RULE),
  });
}

// a random number in [0, 1) from the platform's secure generator (code review S11: the host's reconnect token must not be guessable);
// Math.random only where there is none
export function secureRandom() {
  const c = globalThis.crypto;
  if (!c || !c.getRandomValues) return Math.random();
  return c.getRandomValues(new Uint32Array(1))[0] / 4294967296;
}

export function newCode(rand, n) {
  let c = "";
  for (let i = 0; i < (n || CODE_LEN); i++) c += ALPHABET[Math.floor(rand() * ALPHABET.length)];
  return c;
}

// One room's memory: `storage` has async get / put / delete (a Durable Object's storage, or a Map wrapper in tests).
export class Room {
  constructor(storage, now) { this.s = storage; this.now = now || Date.now; }
  async _live() {
    const r = await this.s.get("room");
    if (r && this.now() - r.at > (r.joined ? GAME_TTL_MS : TTL_MS)) { await this.s.delete("room"); return null; }
    return r || null;
  }
  // `arg` = {offer, token}
  async create(arg) { if (await this._live()) return false; await this.s.put("room", { offer: arg.offer, token: arg.token, gen: 0, answer: null, answerGen: null, joined: false, at: this.now() }); return true; }
  // `arg` = {token, guest}: a joined room's offer is read only with a secret; one that is brought must be right (else null, as if no room)
  async offer(arg) {
    const r = await this._live();
    if (!r) return null;
    const a = arg || {}, has = a.token !== undefined || a.guest !== undefined;
    const ok = (r.token && a.token === r.token) || (r.guest && a.guest === r.guest);
    if ((has || r.joined) && !ok) return null;
    return { offer: r.offer, gen: r.gen };
  }
  // the host's new offer for a reconnect: only with the token the room gave it; the old reply is forgotten
  async reoffer(arg) {
    const r = await this._live();
    if (!r) return null;
    if (!r.token || arg.token !== r.token) return false;
    r.offer = arg.offer; r.gen += 1; r.answer = null; r.answerGen = null; r.at = this.now();
    await this.s.put("room", r);
    return { gen: r.gen };
  }
  // `arg` = {answer, gen, guest, newGuest}: one reply for each offer. The first reply makes the guest's secret (`newGuest`, from `route`); a later
  // one must bring it back. Returns false (refused), "denied" (wrong secret) or {guest} (the secret, on the first reply only)
  async setAnswer(arg) {
    const r = await this._live();
    if (!r) return "none";
    if (r.answer !== null || (arg.gen !== undefined && arg.gen !== r.gen)) return false;
    if (r.guest && arg.guest !== r.guest) return "denied";
    const first = !r.guest && !!arg.newGuest;
    if (first) r.guest = arg.newGuest;
    r.answer = arg.answer; r.answerGen = r.gen; r.joined = true; r.at = this.now();
    await this.s.put("room", r);
    return first ? { guest: r.guest } : {};
  }
  // a player whose game is still going says so: the room's time starts again. Only with the host's token or the guest's secret
  async touch(arg) {
    const r = await this._live();
    if (!r) return null;
    const ok = (r.token && arg.token === r.token) || (r.guest && arg.guest === r.guest);
    if (!ok) return false;
    r.at = this.now();
    await this.s.put("room", r);
    return { gen: r.gen, joined: !!r.joined };
  }
  // ---- WATCH SEATS (the module comment, WATCHERS). `r.watch` is a list of {offer, gen, answer, answerGen, secret}; a seat's number is its place.
  // a watcher takes a seat: null = no room, false = the room is full; else {seat, watcher}
  async watchSit(arg) {
    const r = await this._live();
    if (!r) return null;
    r.watch = r.watch || [];
    const now = this.now();
    let seat;
    if (r.watch.length < MAX_WATCHERS) {
      seat = r.watch.length;
      r.watch.push({ offer: arg.offer, gen: 0, answer: null, answerGen: null, secret: arg.secret, at: now });
    } else {
      const idle = (w) => now - (w.at || 0) > (w.answer === null ? WATCH_UNANSWERED_MS : WATCH_IDLE_MS);
      let oldest = -1;
      r.watch.forEach((w, i) => { if (idle(w) && (oldest < 0 || (w.at || 0) < (r.watch[oldest].at || 0))) oldest = i; });
      if (oldest < 0) return false;
      seat = oldest;
      r.watch[seat] = { offer: arg.offer, gen: r.watch[seat].gen + 1, answer: null, answerGen: null, secret: arg.secret, at: now, era: (r.watch[seat].era || 0) + 1 };
    }
    if (r.joined) r.at = now;   // a watcher keeps a GAME's room alive; it does not stretch a waiting room's 15 minutes
    await this.s.put("room", r);
    return { seat, watcher: arg.secret };
  }
  // the watcher's new offer (a reconnect): null = no such seat, false = the wrong secret
  async watchReoffer(arg) {
    const r = await this._live(), w = r && r.watch && r.watch[arg.seat];
    if (!w) return null;
    if (arg.secret !== w.secret) return false;
    w.offer = arg.offer; w.gen += 1; w.answer = null; w.answerGen = null; w.at = this.now(); r.at = this.now();
    await this.s.put("room", r);
    return { gen: w.gen };
  }
  // the host lists the seats waiting for a reply: null = no room or the wrong token
  async watchList(arg) {
    const r = await this._live();
    if (!r || !r.token || (arg || {}).token !== r.token) return null;
    return { seats: (r.watch || []).map((w, seat) => ({ seat, offer: w.offer, gen: w.gen, era: w.era || 0, waiting: w.answer === null })).filter((w) => w.waiting).map(({ seat, offer, gen, era }) => ({ seat, offer, gen, era })) };
  }
  // the host's reply to a seat's latest offer: null = no room or seat, false = the wrong token, "old" = not the seat's latest offer (or answered)
  async watchSetAnswer(arg) {
    const r = await this._live(), w = r && r.watch && r.watch[arg.seat];
    if (!w) return null;
    if (!r.token || arg.token !== r.token) return false;
    if (w.answer !== null || arg.gen !== w.gen) return "old";
    w.answer = arg.answer; w.answerGen = w.gen; w.at = this.now(); r.at = this.now();
    await this.s.put("room", r);
    return {};
  }
  // the watcher reads the host's reply: null = no seat or the wrong secret; {wait: true} = no reply yet
  async watchAnswer(arg) {
    const r = await this._live(), w = r && r.watch && r.watch[arg.seat];
    if (!w || arg.secret !== w.secret) return null;
    return w.answer !== null ? { answer: w.answer, gen: w.answerGen } : { wait: true };
  }
  // only with the host's token: null = no room or the wrong token; {wait: true} = no reply yet
  async answer(arg) {
    const r = await this._live();
    if (!r || !r.token || (arg || {}).token !== r.token) return null;
    return r.answer !== null ? { answer: r.answer, gen: r.answerGen } : { wait: true };
  }
}

const CORS = { "access-control-allow-origin": "*", "access-control-allow-methods": "GET, POST, OPTIONS", "access-control-allow-headers": "content-type", "cache-control": "no-store",
  // HARDENING (2026-12-17): the relay only ever answers JSON, so a browser must never sniff it into something else, show it in a frame or send a referrer.
  "x-content-type-options": "nosniff", "content-security-policy": "default-src 'none'; frame-ancestors 'none'", "referrer-policy": "no-referrer" };
const json = (obj, status) => new Response(JSON.stringify(obj), { status: status || 200, headers: { ...CORS, "content-type": "application/json" } });

// `roomFor(code)` gives an object with the Room methods (create, offer, setAnswer, answer), each async. `guardFor(ip)` gives {check, miss}
// (the guess limit); without one (old tests) nothing is limited.
export async function route(request, roomFor, rand, guardFor) {
  if (request.method === "OPTIONS") return new Response(null, { status: 204, headers: CORS });
  const url = new URL(request.url), path = url.pathname.replace(/\/+$/, "");
  const q = (k) => { const v = url.searchParams.get(k); return v === null ? undefined : v; };
  const guard = guardFor ? guardFor(request.headers.get("cf-connecting-ip") || "local") : { check: async () => ({ locked: false }), miss: async () => ({ locked: false }), make: async () => ({ locked: false }), makeAll: async () => ({ locked: false }) };
  const locked = (g) => new Response(JSON.stringify({ error: "too many wrong room codes from this network: try again later", retry: g.retry }),
    { status: 429, headers: { ...CORS, "content-type": "application/json", "retry-after": String(g.retry) } });
  const tooMany = (msg, g) => new Response(JSON.stringify({ error: msg, retry: g.retry }), { status: 429, headers: { ...CORS, "content-type": "application/json", "retry-after": String(g.retry) } });
  const gone = (msg) => json({ error: msg || "no such room (it may have expired)" }, 404);
  const missed = async (msg) => { const g = await guard.miss(); return g.locked ? locked(g) : gone(msg); };
  const body = async () => {
    // a body that says it is too big is refused before it is read (code review S11); the read text is checked as well
    const said = Number(request.headers.get("content-length"));
    if (Number.isFinite(said) && said > MAX_BYTES) return null;
    const text = await request.text();
    if (text.length > MAX_BYTES) return null;
    try { return JSON.parse(text); } catch (e) { return null; }
  };
  if (request.method === "POST" && path === "/room") {
    const b = await body();
    if (!b || typeof b.offer !== "string" || !b.offer) return json({ error: "no offer" }, 400);
    // the creation limits (MAKE_*): this address first, then the whole relay (a locked address is not counted against the relay)
    const mine = await guard.make(); if (mine.locked) return tooMany("too many rooms started from this network: try again later", mine);
    const all = guardFor ? await guardFor("*all*").makeAll() : { locked: false }; if (all.locked) return tooMany("online play is very busy right now: try again in a few minutes, or use the long codes", all);
    for (let i = 0; i < 30; i++) {
      const code = newCode(rand || secureRandom);
      const token = newCode(rand || secureRandom, SECRET_LEN);   // the host's secret for reconnecting and for reading the reply
      if (await roomFor(code).create({ offer: b.offer, token })) return json({ code, token });
    }
    return json({ error: "no free room code, try again" }, 503);
  }
  const w = /^\/room\/([A-Za-z0-9]{4,8})\/watch(?:\/(\d{1,2})(\/offer|\/answer))?$/.exec(path);
  if (w) return watchRoute(w[1].toUpperCase(), w[2] === undefined ? null : +w[2], w[3] || "");
  const m = /^\/room\/([A-Za-z0-9]{4,8})(\/answer|\/offer|\/touch)?$/.exec(path);
  if (!m) return json({ error: "not found" }, 404);
  const code = m[1].toUpperCase(), room = roomFor(code);
  if (!m[2] && request.method === "GET") {
    const token = q("t"), guest = q("g");
    if (token === undefined && guest === undefined) { const g = await guard.check(); if (g.locked) return locked(g); }
    const o = await room.offer({ token, guest });
    return o ? json(o) : missed();
  }
  if (m[2] === "/offer" && request.method === "POST") {
    const b = await body();
    if (!b || typeof b.offer !== "string" || !b.offer || typeof b.token !== "string") return json({ error: "no offer" }, 400);
    const r = await room.reoffer({ offer: b.offer, token: b.token });
    return r === null ? json({ error: "no such room (it may have expired)" }, 404) : r === false ? json({ error: "wrong token" }, 403) : json(r);
  }
  if (m[2] === "/answer" && request.method === "POST") {
    const b = await body();
    if (!b || typeof b.answer !== "string" || !b.answer) return json({ error: "no answer" }, 400);
    const guest = typeof b.guest === "string" ? b.guest : undefined;
    if (guest === undefined) { const g = await guard.check(); if (g.locked) return locked(g); }
    const newGuest = newCode(rand || secureRandom, SECRET_LEN);
    const r = await room.setAnswer({ answer: b.answer, gen: typeof b.gen === "number" ? b.gen : undefined, guest, newGuest });
    if (r === "none") return missed();
    if (r === "denied") { const g = await guard.miss(); return g.locked ? locked(g) : json({ error: "this game's guest seat belongs to another player" }, 403); }
    return r ? json({ ok: true, ...r }) : json({ error: "no such room, it already has a reply, or the offer has changed" }, 409);
  }
  if (m[2] === "/touch" && request.method === "POST") {
    const b = await body();
    if (!b) return json({ error: "no body" }, 400);
    const r = await room.touch({ token: typeof b.token === "string" ? b.token : undefined, guest: typeof b.guest === "string" ? b.guest : undefined });
    return r === null ? json({ error: "no such room (it may have expired)" }, 404) : r === false ? json({ error: "wrong token" }, 403) : json(r);
  }
  if (m[2] === "/answer" && request.method === "GET") {
    const token = q("t");
    if (token === undefined) { const g = await guard.check(); if (g.locked) return locked(g); }
    const a = await room.answer({ token });
    return !a ? missed() : a.wait ? json({ error: "no reply yet" }, 404) : json(a);
  }
  return json({ error: "not found" }, 404);

  // ---- the watch seats (the module comment, WATCHERS)
  async function watchRoute(code, seat, what) {
    const room = roomFor(code);
    if (seat === null && request.method === "POST") {
      const b = await body();
      if (!b || typeof b.offer !== "string" || !b.offer) return json({ error: "no offer" }, 400);
      const g = await guard.check(); if (g.locked) return locked(g);
      const r = await room.watchSit({ offer: b.offer, secret: newCode(rand || secureRandom, SECRET_LEN) });
      return r === null ? missed() : r === false ? json({ error: "this game has no room for more watchers" }, 409) : json(r);
    }
    if (seat === null && request.method === "GET") {
      const r = await room.watchList({ token: q("t") });
      return r ? json(r) : missed();
    }
    if (what === "/offer" && request.method === "POST") {
      const b = await body();
      if (!b || typeof b.offer !== "string" || !b.offer || typeof b.watcher !== "string") return json({ error: "no offer" }, 400);
      const r = await room.watchReoffer({ seat, offer: b.offer, secret: b.watcher });
      return r === null ? json({ error: "no such seat (the game may have ended)" }, 404) : r === false ? missed("wrong secret") : json(r);
    }
    if (what === "/answer" && request.method === "POST") {
      const b = await body();
      if (!b || typeof b.answer !== "string" || !b.answer || typeof b.token !== "string" || typeof b.gen !== "number") return json({ error: "no answer" }, 400);
      const r = await room.watchSetAnswer({ seat, answer: b.answer, gen: b.gen, token: b.token });
      return r === null ? json({ error: "no such seat" }, 404) : r === false ? json({ error: "wrong token" }, 403) : r === "old" ? json({ error: "that offer has changed or has a reply" }, 409) : json({ ok: true });
    }
    if (what === "/answer" && request.method === "GET") {
      const r = await room.watchAnswer({ seat, secret: q("w") });
      return !r ? missed() : r.wait ? json({ error: "no reply yet" }, 404) : json(r);
    }
    return json({ error: "not found" }, 404);
  }
}
