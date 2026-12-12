// The relay's reconnect rooms (P31): a joined room lives on, the host's token buys a new offer, the old reply is forgotten, a stale reply is refused.
import { route, Room } from "../online_relay/handler.js";
import assert from "node:assert/strict";
const rooms = new Map(); let t = 0;
const roomFor = (c) => { if (!rooms.has(c)) { const m = new Map(); rooms.set(c, new Room({ get: async (k) => m.get(k), put: async (k, v) => void m.set(k, v), delete: async (k) => void m.delete(k) }, () => t)); } return rooms.get(c); };
const call = async (method, path, body) => { const r = await route(new Request("http://x" + path, { method, body: body ? JSON.stringify(body) : undefined }), roomFor, Math.random); return [r.status, await r.json()]; };
const [s0, j0] = await call("POST", "/room", { offer: "O0" });
assert.equal(s0, 200); assert.ok(j0.token && j0.code);
const { code, token } = j0;
assert.deepEqual((await call("GET", "/room/" + code))[1], { offer: "O0", gen: 0 });
const [sa, ja] = await call("POST", `/room/${code}/answer`, { answer: "A0", gen: 0 });
assert.equal(sa, 200); assert.ok(ja.guest, "the first reply gives the guest its secret");
const guest = ja.guest;
assert.equal((await call("POST", `/room/${code}/offer`, { offer: "O1", token: "wrong" }))[0], 403, "a wrong token is refused");
t = 60 * 60 * 1000;   // an hour into the game: the room is still there
assert.deepEqual((await call("POST", `/room/${code}/offer`, { offer: "O1", token }))[1], { gen: 1 });
assert.equal((await call("GET", `/room/${code}/answer`))[0], 404, "the old reply is forgotten");
assert.equal((await call("POST", `/room/${code}/answer`, { answer: "Ax", gen: 0 }))[0], 409, "a reply to the old offer is refused");
assert.equal((await call("POST", `/room/${code}/answer`, { answer: "Ay", gen: 1 }))[0], 403, "a reply without the guest's secret is refused (a third player, the host's second tab)");
assert.equal((await call("POST", `/room/${code}/answer`, { answer: "Az", gen: 1, guest: "WRONG" }))[0], 403);
assert.deepEqual(await call("POST", `/room/${code}/answer`, { answer: "A1", gen: 1, guest }), [200, { ok: true }]);
assert.deepEqual((await call("GET", `/room/${code}/answer`))[1], { answer: "A1", gen: 1 });
// REJOIN: both players close everything; the room waits for them. Half an hour later (and many hours later, if a page touched it) it is still there
t += 30 * 60 * 1000;
assert.equal((await call("GET", "/room/" + code))[0], 200, "both gone half an hour: the room is still there");
assert.equal((await call("POST", `/room/${code}/touch`, { token: "WRONG" }))[0], 403, "a touch needs a secret");
assert.deepEqual(await call("POST", `/room/${code}/touch`, { guest }), [200, { gen: 1, joined: true }]);
t += 20 * 3600 * 1000;
assert.deepEqual(await call("POST", `/room/${code}/touch`, { token }), [200, { gen: 1, joined: true }], "touched 20 hours on: still there");
t += 20 * 3600 * 1000;
assert.deepEqual((await call("POST", `/room/${code}/offer`, { offer: "O2", token }))[1], { gen: 2 }, "the host comes back the next day: a new offer");
assert.deepEqual(await call("POST", `/room/${code}/answer`, { answer: "A2", gen: 2, guest }), [200, { ok: true }], "and the guest takes its seat again");
t += 25 * 3600 * 1000;
assert.equal((await call("GET", "/room/" + code))[0], 404, "a room nobody used for a day is gone");
assert.equal((await call("POST", `/room/${code}/touch`, { token }))[0], 404, "and a touch cannot bring it back");
// a room nobody joined is gone after 15 minutes, as before
const [, k] = await call("POST", "/room", { offer: "Z" });
t += 16 * 60 * 1000;
assert.equal((await call("GET", "/room/" + k.code))[0], 404);
console.log("RELAY RECONNECT OK");
