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
export const ALPHABET = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789";   // no I, O, 0 or 1
export const TTL_MS = 15 * 60 * 1000;
export const MAX_BYTES = 16 * 1024;

export function newCode(rand) {
  let c = "";
  for (let i = 0; i < 5; i++) c += ALPHABET[Math.floor(rand() * ALPHABET.length)];
  return c;
}

// One room's memory: `storage` has async get / put / delete (a Durable Object's storage, or a Map wrapper in tests).
export class Room {
  constructor(storage, now) { this.s = storage; this.now = now || Date.now; }
  async _live() { const r = await this.s.get("room"); if (r && this.now() - r.at > TTL_MS) { await this.s.delete("room"); return null; } return r || null; }
  async create(offer) { if (await this._live()) return false; await this.s.put("room", { offer, answer: null, at: this.now() }); return true; }
  async offer() { const r = await this._live(); return r ? r.offer : null; }
  async setAnswer(answer) { const r = await this._live(); if (!r || r.answer !== null) return false; r.answer = answer; await this.s.put("room", r); return true; }
  async answer() { const r = await this._live(); return r ? r.answer : null; }
}

const CORS = { "access-control-allow-origin": "*", "access-control-allow-methods": "GET, POST, OPTIONS", "access-control-allow-headers": "content-type", "cache-control": "no-store" };
const json = (obj, status) => new Response(JSON.stringify(obj), { status: status || 200, headers: { ...CORS, "content-type": "application/json" } });

// `roomFor(code)` gives an object with the Room methods (create, offer, setAnswer, answer), each async.
export async function route(request, roomFor, rand) {
  if (request.method === "OPTIONS") return new Response(null, { status: 204, headers: CORS });
  const path = new URL(request.url).pathname.replace(/\/+$/, "");
  const body = async () => {
    const text = await request.text();
    if (text.length > MAX_BYTES) return null;
    try { return JSON.parse(text); } catch (e) { return null; }
  };
  if (request.method === "POST" && path === "/room") {
    const b = await body();
    if (!b || typeof b.offer !== "string" || !b.offer) return json({ error: "no offer" }, 400);
    for (let i = 0; i < 30; i++) {
      const code = newCode(rand || Math.random);
      if (await roomFor(code).create(b.offer)) return json({ code });
    }
    return json({ error: "no free room code, try again" }, 503);
  }
  const m = /^\/room\/([A-Za-z0-9]{4,8})(\/answer)?$/.exec(path);
  if (!m) return json({ error: "not found" }, 404);
  const code = m[1].toUpperCase(), room = roomFor(code);
  if (!m[2] && request.method === "GET") { const o = await room.offer(); return o ? json({ offer: o }) : json({ error: "no such room (it may have expired)" }, 404); }
  if (m[2] && request.method === "POST") {
    const b = await body();
    if (!b || typeof b.answer !== "string" || !b.answer) return json({ error: "no answer" }, 400);
    return (await room.setAnswer(b.answer)) ? json({ ok: true }) : json({ error: "no such room, or it already has a reply" }, 409);
  }
  if (m[2] && request.method === "GET") { const a = await room.answer(); return a ? json({ answer: a }) : json({ error: "no reply yet" }, 404); }
  return json({ error: "not found" }, 404);
}
