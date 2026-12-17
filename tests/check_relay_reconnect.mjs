// The relay's reconnect rooms (P31): a joined room lives on, the host's token buys a new offer, the old reply is forgotten, a stale reply is refused.
// And the guess limit (2026-12-15): 5-character codes, a joined room read only with a secret, 5 wrong codes a minute per address, a growing lockout.
import { route, Room, memoryGuard, CODE_LEN } from "../online_relay/handler.js";
import assert from "node:assert/strict";
const rooms = new Map(); let t = 0;
const roomFor = (c) => { if (!rooms.has(c)) { const m = new Map(); rooms.set(c, new Room({ get: async (k) => m.get(k), put: async (k, v) => void m.set(k, v), delete: async (k) => void m.delete(k) }, () => t)); } return rooms.get(c); };
const guard = memoryGuard(() => t);
const call = async (method, path, body, ip) => {
  const r = await route(new Request("http://x" + path, { method, headers: { "cf-connecting-ip": ip || "10.0.0.1" }, body: body ? JSON.stringify(body) : undefined }), roomFor, Math.random, guard);
  return [r.status, await r.json()];
};
const [s0, j0] = await call("POST", "/room", { offer: "O0" });
assert.equal(s0, 200); assert.ok(j0.token && j0.code);
const { code, token } = j0;
assert.equal(code.length, CODE_LEN); assert.equal(CODE_LEN, 5);
assert.deepEqual((await call("GET", "/room/" + code))[1], { offer: "O0", gen: 0 }, "a waiting room's offer is open to its code");
assert.equal((await call("GET", `/room/${code}/answer`))[0], 404, "the reply poll needs the host's token");
assert.deepEqual(await call("GET", `/room/${code}/answer?t=${token}`), [404, { error: "no reply yet" }]);
const [sa, ja] = await call("POST", `/room/${code}/answer`, { answer: "A0", gen: 0 });
assert.equal(sa, 200); assert.ok(ja.guest, "the first reply gives the guest its secret");
const guest = ja.guest;
assert.equal((await call("GET", "/room/" + code))[0], 404, "a joined room's offer: not without a secret");
assert.equal((await call("GET", `/room/${code}?g=WRONG`))[0], 404, "nor with a wrong one");
assert.deepEqual((await call("GET", `/room/${code}?g=${guest}`))[1], { offer: "O0", gen: 0 }, "the guest's secret reads it");
assert.deepEqual((await call("GET", `/room/${code}?t=${token}`))[1], { offer: "O0", gen: 0 }, "and so does the host's");
assert.equal((await call("POST", `/room/${code}/offer`, { offer: "O1", token: "wrong" }))[0], 403, "a wrong token is refused");
t = 60 * 60 * 1000;   // an hour into the game: the room is still there
assert.deepEqual((await call("POST", `/room/${code}/offer`, { offer: "O1", token }))[1], { gen: 1 });
assert.deepEqual(await call("GET", `/room/${code}/answer?t=${token}`), [404, { error: "no reply yet" }], "the old reply is forgotten");
assert.equal((await call("POST", `/room/${code}/answer`, { answer: "Ax", gen: 0 }))[0], 409, "a reply to the old offer is refused");
assert.equal((await call("POST", `/room/${code}/answer`, { answer: "Ay", gen: 1 }))[0], 403, "a reply without the guest's secret is refused (a third player, the host's second tab)");
assert.equal((await call("POST", `/room/${code}/answer`, { answer: "Az", gen: 1, guest: "WRONG" }))[0], 403);
assert.deepEqual(await call("POST", `/room/${code}/answer`, { answer: "A1", gen: 1, guest }), [200, { ok: true }]);
assert.deepEqual((await call("GET", `/room/${code}/answer?t=${token}`))[1], { answer: "A1", gen: 1 });
assert.equal((await call("GET", `/room/${code}/answer?t=WRONG`))[0], 404, "a wrong token reads no reply");
// REJOIN: both players close everything; the room waits for them. Half an hour later (and many hours later, if a page touched it) it is still there
t += 30 * 60 * 1000;
assert.equal((await call("GET", `/room/${code}?g=${guest}`))[0], 200, "both gone half an hour: the room is still there");
assert.equal((await call("POST", `/room/${code}/touch`, { token: "WRONG" }))[0], 403, "a touch needs a secret");
assert.deepEqual(await call("POST", `/room/${code}/touch`, { guest }), [200, { gen: 1, joined: true }]);
t += 20 * 3600 * 1000;
assert.deepEqual(await call("POST", `/room/${code}/touch`, { token }), [200, { gen: 1, joined: true }], "touched 20 hours on: still there");
t += 20 * 3600 * 1000;
assert.deepEqual((await call("POST", `/room/${code}/offer`, { offer: "O2", token }))[1], { gen: 2 }, "the host comes back the next day: a new offer");
assert.deepEqual(await call("POST", `/room/${code}/answer`, { answer: "A2", gen: 2, guest }), [200, { ok: true }], "and the guest takes its seat again");
t += 25 * 3600 * 1000;
assert.equal((await call("GET", `/room/${code}?g=${guest}`))[0], 404, "a room nobody used for a day is gone");
assert.equal((await call("POST", `/room/${code}/touch`, { token }))[0], 404, "and a touch cannot bring it back");
// a room nobody joined is gone after 15 minutes, as before
const [, k] = await call("POST", "/room", { offer: "Z" });
t += 16 * 60 * 1000;
assert.equal((await call("GET", "/room/" + k.code))[0], 404);

// THE GUESS LIMIT. Every request above came from 10.0.0.1, which has given wrong codes and secrets now and then: a fresh address for this part.
const G = "10.9.9.9", wrong = (n) => "ZZZZZZ" + "23456789"[n % 8];
const [, live] = await call("POST", "/room", { offer: "L0" }, "10.1.1.1");   // a real room, waiting for its guest
for (let i = 0; i < 4; i++) assert.equal((await call("GET", "/room/" + wrong(i), null, G))[0], 404, "a wrong code: not found");
const [s5, j5] = await call("GET", "/room/" + wrong(4), null, G);
assert.equal(s5, 429, "the 5th wrong code inside a minute locks the address out"); assert.equal(j5.retry, 60);
assert.equal((await call("GET", "/room/" + live.code, null, G))[0], 429, "locked: even the right code is not looked at");
assert.equal((await call("POST", `/room/${live.code}/answer`, { answer: "X" }, G))[0], 429, "nor a reply");
assert.equal((await call("GET", "/room/" + live.code, null, "10.2.2.2"))[0], 200, "another address is not held up");
t += 61 * 1000;
assert.equal((await call("GET", "/room/" + live.code, null, G))[0], 200, "a minute on: free again");
for (let i = 0; i < 4; i++) await call("GET", "/room/" + wrong(i), null, G);
assert.equal((await call("GET", "/room/" + wrong(5), null, G))[1].retry, 120, "the second lockout is twice as long");
t += 121 * 1000;
for (let i = 0; i < 5; i++) await call("GET", "/room/" + wrong(i), null, G);
assert.equal((await call("GET", "/room/" + wrong(1), null, G))[1].retry, 240, "then 4 minutes");
t += 2 * 3600 * 1000;
for (let i = 0; i < 4; i++) await call("GET", "/room/" + wrong(i), null, G);
assert.equal((await call("GET", "/room/" + wrong(2), null, G))[1].retry, 60, "an hour with no lockout: back to one minute");
// misses spread out (fewer than 5 inside any minute) never lock
const S = "10.8.8.8";
for (let i = 0; i < 20; i++) { assert.equal((await call("GET", "/room/" + wrong(i), null, S))[0], 404); t += 15 * 1000; }
// a guest still waiting for the host's reply is not a wrong code; a wrong guest secret is
const W = "10.7.7.7", [, live2] = await call("POST", "/room", { offer: "L1" }, W);   // (the first one has long run out)
for (let i = 0; i < 10; i++) assert.equal((await call("GET", `/room/${live2.code}/answer?t=${live2.token}`, null, W))[0], 404);
assert.equal((await call("GET", "/room/" + live2.code, null, W))[0], 200, "ten 'no reply yet' polls do not lock the host out");
// WATCHERS (2026-12-16): a watcher takes a seat with its own offer; the host lists the seats waiting for a reply and answers; only the watcher's
// secret reads the reply or leaves a new offer; a room has at most MAX_WATCHERS seats; a seat lives as long as its room.
{
  const V = "10.6.6.6", [, wr] = await call("POST", "/room", { offer: "H0" }, V);
  assert.equal((await call("POST", "/room/ZZZZ9/watch", { offer: "W0" }, V))[0], 404, "no seat in a room that is not there");
  const [ws, wj] = await call("POST", `/room/${wr.code}/watch`, { offer: "W0" }, V);
  assert.equal(ws, 200); assert.equal(wj.seat, 0); assert.ok(wj.watcher, "the watcher gets its own secret");
  assert.equal((await call("GET", `/room/${wr.code}/watch`, null, V))[0], 404, "listing the seats needs the host's token");
  assert.deepEqual((await call("GET", `/room/${wr.code}/watch?t=${wr.token}`, null, V))[1], { seats: [{ seat: 0, offer: "W0", gen: 0, era: 0 }] });
  assert.deepEqual(await call("GET", `/room/${wr.code}/watch/0/answer?w=${wj.watcher}`, null, V), [404, { error: "no reply yet" }]);
  assert.equal((await call("GET", `/room/${wr.code}/watch/0/answer?w=WRONG`, null, V))[0], 404, "a wrong secret reads nothing");
  assert.equal((await call("POST", `/room/${wr.code}/watch/0/answer`, { answer: "R0", gen: 0, token: "WRONG" }, V))[0], 403, "only the host answers");
  assert.deepEqual(await call("POST", `/room/${wr.code}/watch/0/answer`, { answer: "R0", gen: 0, token: wr.token }, V), [200, { ok: true }]);
  assert.equal((await call("POST", `/room/${wr.code}/watch/0/answer`, { answer: "R9", gen: 0, token: wr.token }, V))[0], 409, "one reply an offer");
  assert.deepEqual((await call("GET", `/room/${wr.code}/watch/0/answer?w=${wj.watcher}`, null, V))[1], { answer: "R0", gen: 0 });
  assert.deepEqual((await call("GET", `/room/${wr.code}/watch?t=${wr.token}`, null, V))[1], { seats: [] }, "an answered seat is not listed");
  // the watcher's link drops: a new offer on its seat, which the host sees and answers
  assert.equal((await call("POST", `/room/${wr.code}/watch/0/offer`, { offer: "W1", watcher: "WRONG" }, V))[0], 404, "a new offer needs the seat's secret");
  assert.deepEqual((await call("POST", `/room/${wr.code}/watch/0/offer`, { offer: "W1", watcher: wj.watcher }, V))[1], { gen: 1 });
  assert.deepEqual((await call("GET", `/room/${wr.code}/watch?t=${wr.token}`, null, V))[1], { seats: [{ seat: 0, offer: "W1", gen: 1, era: 0 }] });
  assert.equal((await call("POST", `/room/${wr.code}/watch/0/answer`, { answer: "Rx", gen: 0, token: wr.token }, V))[0], 409, "a reply to the old offer is refused");
  assert.deepEqual(await call("POST", `/room/${wr.code}/watch/0/answer`, { answer: "R1", gen: 1, token: wr.token }, V), [200, { ok: true }]);
  // the guest's seat is not touched by the watchers
  assert.ok((await call("POST", `/room/${wr.code}/answer`, { answer: "G0", gen: 0 }, V))[1].guest, "the guest still joins");
  for (let i = 1; i < 8; i++) assert.equal((await call("POST", `/room/${wr.code}/watch`, { offer: "W" + i }, V))[1].seat, i);
  assert.equal((await call("POST", `/room/${wr.code}/watch`, { offer: "W8" }, V))[0], 409, "eight watchers at most");
  t += 20 * 3600 * 1000;
  assert.deepEqual((await call("GET", `/room/${wr.code}/watch/0/answer?w=${wj.watcher}`, null, V))[1], { answer: "R1", gen: 1 }, "a seat lives as long as its game's room");
  // A FULL ROOM HANDS ON AN IDLE SEAT (review 2026-12-17): the seats are 20 hours idle, so a new watcher takes the oldest in place, its gen goes on rising
  // (the host answers a seat once per gen), and the old watcher's secret no longer reads anything
  const [ns, nj] = await call("POST", `/room/${wr.code}/watch`, { offer: "WN" }, V);
  assert.equal(ns, 200); assert.equal(nj.seat, 0, "the oldest idle seat is the one handed on");
  assert.deepEqual((await call("GET", `/room/${wr.code}/watch?t=${wr.token}`, null, V))[1].seats.find((x) => x.seat === 0), { seat: 0, offer: "WN", gen: 2, era: 1 });
  assert.equal((await call("GET", `/room/${wr.code}/watch/0/answer?w=${wj.watcher}`, null, V))[0], 404, "the old watcher's secret reads nothing now");
  // seats in use are not taken: a room whose seats were all touched a minute ago is full
  for (let i = 1; i < 8; i++) await call("POST", `/room/${wr.code}/watch/${i}/offer`, { offer: "X" + i, watcher: "?" }, V);
}
// a waiting room (nobody has joined) is not kept alive by watchers
{
  const V = "10.7.7.7", before = t, [, wr] = await call("POST", "/room", { offer: "H1" }, V);
  t = before + 10 * 60 * 1000; await call("POST", `/room/${wr.code}/watch`, { offer: "W0" }, V);
  t = before + 16 * 60 * 1000;
  assert.equal((await call("GET", `/room/${wr.code}`, null, V))[0], 404, "a watcher does not stretch a waiting room's 15 minutes");
}
// HARDENING (2026-12-17): every answer, a refusal and the preflight included, carries the browser-safety headers
for (const [method, path] of [["POST", "/room"], ["GET", "/room/NOPE0"], ["OPTIONS", "/room"]]) {
  const r = await route(new Request("http://x" + path, { method, headers: { "cf-connecting-ip": "10.9.9.9" }, body: method === "POST" ? JSON.stringify({ offer: "O" }) : undefined }), roomFor, Math.random, guard);
  assert.equal(r.headers.get("x-content-type-options"), "nosniff", method + " " + path + ": nosniff");
  assert.match(r.headers.get("content-security-policy"), /frame-ancestors 'none'/, method + " " + path + ": CSP");
  assert.equal(r.headers.get("referrer-policy"), "no-referrer", method + " " + path + ": referrer policy");
}
// ROOM CREATION LIMITS (audit 2026-12-17): an address may start 12 rooms an hour, the 13th is refused with a wait; other addresses and wrong-code
// guessing are not affected; the lock ends by itself; the whole relay has its own cap
{
  const V = "10.20.0.1", other = "10.20.0.2", start = t;
  for (let i = 0; i < 12; i++) assert.equal((await call("POST", "/room", { offer: "M" + i }, V))[0], 200, "room " + (i + 1) + " is allowed");
  const [s13, j13] = await call("POST", "/room", { offer: "M13" }, V);
  assert.equal(s13, 429, "the 13th room in an hour is refused"); assert.ok(j13.retry > 0 && /rooms/.test(j13.error), "it says to wait: " + JSON.stringify(j13));
  assert.equal((await call("POST", "/room", { offer: "O" }, other))[0], 200, "another address is not affected");
  assert.equal((await call("GET", "/room/NOPE1", null, V))[0], 404, "the locked address can still look for a code (the guess limit is separate)");
  t = start + 16 * 60 * 1000;
  assert.equal((await call("POST", "/room", { offer: "again" }, V))[0], 200, "the lock ends by itself");
}
{
  const gl = memoryGuard(() => t), rl = (ip) => ip;   // the whole-relay cap, on its own guard
  let last = 0; for (let i = 0; i < 3001; i++) last = (await gl("*all*").makeAll()).locked ? 1 : 0;
  assert.equal(last, 1, "the 3001st room of the hour locks the whole relay");
}
console.log("RELAY RECONNECT OK");
