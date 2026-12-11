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
assert.equal((await call("POST", `/room/${code}/answer`, { answer: "A0", gen: 0 }))[0], 200);
assert.equal((await call("POST", `/room/${code}/offer`, { offer: "O1", token: "wrong" }))[0], 403, "a wrong token is refused");
t = 60 * 60 * 1000;   // an hour into the game: the room is still there
assert.deepEqual((await call("POST", `/room/${code}/offer`, { offer: "O1", token }))[1], { gen: 1 });
assert.equal((await call("GET", `/room/${code}/answer`))[0], 404, "the old reply is forgotten");
assert.equal((await call("POST", `/room/${code}/answer`, { answer: "Ax", gen: 0 }))[0], 409, "a reply to the old offer is refused");
assert.equal((await call("POST", `/room/${code}/answer`, { answer: "A1", gen: 1 }))[0], 200);
assert.deepEqual((await call("GET", `/room/${code}/answer`))[1], { answer: "A1", gen: 1 });
t += 4 * 3600 * 1000;
assert.equal((await call("GET", "/room/" + code))[0], 404, "a room nobody used for hours is gone");
// a room nobody joined is gone after 15 minutes, as before
const [, k] = await call("POST", "/room", { offer: "Z" });
t += 16 * 60 * 1000;
assert.equal((await call("GET", "/room/" + k.code))[0], 404);
console.log("RELAY RECONNECT OK");
