// ONLINE PLAY RELAY, the logic (P6; Daniel, 2026-12-01: "those codes are long and annoying"). Used by worker.js (Cloudflare) and dev_server.js (tests).
//
// WHAT IT IS: a tiny SIGNALLING mailbox, nothing more. The host's page leaves its (long) connection code here and gets back a SHORT room code
// (5 characters, no look-alikes); the guest types the short code, fetches the host's code, and leaves its reply; the host's page picks the
// reply up. Then the two browsers talk directly (WebRTC) and this server is not used again. No game data passes through it, nothing is kept
// after 15 minutes, there are no accounts and no logs of what was said.
//
//   POST /room             {offer}  -> {code}        the host opens a room
//   GET  /room/CODE                 -> {offer}       the guest reads the host's code (404 once it has expired)
//   POST /room/CODE/answer {answer} -> {ok: true}    the guest leaves its reply
//   GET  /room/CODE/answer          -> {answer}      the host polls for it (404 until there is one)
//
// RECONNECT (P31; Daniel, 2026-12-10: "Go for automatic reconnect"): when a game's link drops, the SAME room is used again so nobody types a thing.
// The host's first POST also returns a secret `token` its page keeps. To reconnect, the host leaves a NEW offer with that token; the room counts
// the offers (`gen`), forgets the old reply and lives on for a game's length (GAME_TTL_MS from the last use). The guest polls the room until
// `gen` is higher than the one it joined, then leaves its reply for that `gen`.
//   POST /room/CODE/offer  {offer, token}  -> {gen}         the host's new offer for a reconnect (403 with the wrong token)
//   GET  /room/CODE                        -> {offer, gen}  (gen 0 is the first offer)
//   POST /room/CODE/answer {answer, gen}   -> {ok: true}    (409 if `gen` is not the room's latest)
//   GET  /room/CODE/answer                 -> {answer, gen}
export const ALPHABET = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789";   // no I, O, 0 or 1
export const TTL_MS = 15 * 60 * 1000;
export const GAME_TTL_MS = 3 * 60 * 60 * 1000;   // a room that has been joined lives this long from its last use (a game is longer than a handshake)
export const MAX_BYTES = 16 * 1024;

// a random number in [0, 1) from the platform's secure generator (code review S11: the host's reconnect token must not be guessable);
// Math.random only where there is none
export function secureRandom() {
  const c = globalThis.crypto;
  if (!c || !c.getRandomValues) return Math.random();
  return c.getRandomValues(new Uint32Array(1))[0] / 4294967296;
}

export function newCode(rand) {
  let c = "";
  for (let i = 0; i < 5; i++) c += ALPHABET[Math.floor(rand() * ALPHABET.length)];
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
  async offer() { const r = await this._live(); return r ? { offer: r.offer, gen: r.gen } : null; }
  // the host's new offer for a reconnect: only with the token the room gave it; the old reply is forgotten
  async reoffer(arg) {
    const r = await this._live();
    if (!r) return null;
    if (!r.token || arg.token !== r.token) return false;
    r.offer = arg.offer; r.gen += 1; r.answer = null; r.answerGen = null; r.at = this.now();
    await this.s.put("room", r);
    return { gen: r.gen };
  }
  // `arg` = {answer, gen}: one reply for each offer
  async setAnswer(arg) {
    const r = await this._live();
    if (!r || r.answer !== null || (arg.gen !== undefined && arg.gen !== r.gen)) return false;
    r.answer = arg.answer; r.answerGen = r.gen; r.joined = true; r.at = this.now();
    await this.s.put("room", r);
    return true;
  }
  async answer() { const r = await this._live(); return r && r.answer !== null ? { answer: r.answer, gen: r.answerGen } : null; }
}

const CORS = { "access-control-allow-origin": "*", "access-control-allow-methods": "GET, POST, OPTIONS", "access-control-allow-headers": "content-type", "cache-control": "no-store" };
const json = (obj, status) => new Response(JSON.stringify(obj), { status: status || 200, headers: { ...CORS, "content-type": "application/json" } });

// `roomFor(code)` gives an object with the Room methods (create, offer, setAnswer, answer), each async.
export async function route(request, roomFor, rand) {
  if (request.method === "OPTIONS") return new Response(null, { status: 204, headers: CORS });
  const path = new URL(request.url).pathname.replace(/\/+$/, "");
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
    for (let i = 0; i < 30; i++) {
      const code = newCode(rand || secureRandom);
      const token = newCode(rand || secureRandom) + newCode(rand || secureRandom) + newCode(rand || secureRandom);   // the host's secret for reconnecting
      if (await roomFor(code).create({ offer: b.offer, token })) return json({ code, token });
    }
    return json({ error: "no free room code, try again" }, 503);
  }
  const m = /^\/room\/([A-Za-z0-9]{4,8})(\/answer|\/offer)?$/.exec(path);
  if (!m) return json({ error: "not found" }, 404);
  const code = m[1].toUpperCase(), room = roomFor(code);
  if (!m[2] && request.method === "GET") { const o = await room.offer(); return o ? json(o) : json({ error: "no such room (it may have expired)" }, 404); }
  if (m[2] === "/offer" && request.method === "POST") {
    const b = await body();
    if (!b || typeof b.offer !== "string" || !b.offer || typeof b.token !== "string") return json({ error: "no offer" }, 400);
    const r = await room.reoffer({ offer: b.offer, token: b.token });
    return r === null ? json({ error: "no such room (it may have expired)" }, 404) : r === false ? json({ error: "wrong token" }, 403) : json(r);
  }
  if (m[2] === "/answer" && request.method === "POST") {
    const b = await body();
    if (!b || typeof b.answer !== "string" || !b.answer) return json({ error: "no answer" }, 400);
    return (await room.setAnswer({ answer: b.answer, gen: typeof b.gen === "number" ? b.gen : undefined })) ? json({ ok: true }) : json({ error: "no such room, it already has a reply, or the offer has changed" }, 409);
  }
  if (m[2] === "/answer" && request.method === "GET") { const a = await room.answer(); return a ? json(a) : json({ error: "no reply yet" }, 404); }
  return json({ error: "not found" }, 404);
}
