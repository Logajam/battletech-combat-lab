// REJOIN (the owner, 2026-12-12): the connection layer's own parts of a rejoin, without a browser. online.js runs here against the relay's own logic
// (online_relay/handler.js, a clock this test moves). What a page that came back needs: the moves it sent are put back and sent again from where the
// other side stands; a side that holds more of our moves than we kept is SAID, not hidden; the room is touched to keep it, and a room the relay no
// longer has stops the tries (an older relay, with no /touch, does not count as gone). The full two-browser rejoin is tests/check_web_online.py.
import { route, Room } from "../online_relay/handler.js";
import assert from "node:assert/strict";
import fs from "node:fs";
import vm from "node:vm";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
let t = 0;
const rooms = new Map();
const roomFor = (c) => { if (!rooms.has(c)) { const m = new Map(); rooms.set(c, new Room({ get: async (k) => m.get(k), put: async (k, v) => void m.set(k, v), delete: async (k) => void m.delete(k) }, () => t)); } return rooms.get(c); };
let oldRelay = false;   // an older relay: no /touch
const fetchStub = async (url, opts) => {
  const req = new Request(url, { method: opts.method, body: opts.body });
  if (oldRelay && /\/touch$/.test(new URL(url).pathname)) return new Response(JSON.stringify({ error: "not found" }), { status: 404 });
  return route(req, roomFor, Math.random);
};
const store = new Map();
const window = {};
const ctx = vm.createContext({
  window, console, setTimeout, clearTimeout, setInterval, clearInterval, TextEncoder, TextDecoder, URLSearchParams, Blob, Response,
  btoa, atob, AbortController, Uint8Array, JSON, Math, Date, Promise, Error, String, Number, Array, Object,
  location: { search: "?relay=http://relay" },
  localStorage: { getItem: (k) => (store.has(k) ? store.get(k) : null), setItem: (k, v) => store.set(k, String(v)), removeItem: (k) => store.delete(k) },
  fetch: fetchStub,
});
vm.runInContext(fs.readFileSync(path.join(here, "../engine/lab/web/online.js"), "utf8"), ctx);
const OnlinePeer = window.OnlinePeer;
const call = async (method, p, body) => { const r = await route(new Request("http://relay" + p, { method, body: body ? JSON.stringify(body) : undefined }), roomFor, Math.random); return [r.status, await r.json()]; };

// a room as a real game leaves it: the host opened it, the guest joined (and got its secret)
const [, open] = await call("POST", "/room", { offer: "O0" });
const [, joined] = await call("POST", `/room/${open.code}/answer`, { answer: "A0", gen: 0 });
assert.ok(joined.guest);

// 1. a page that came back: its kept moves are put back, and the other side's `sync` gets only the ones it lacks
{
  const p = new OnlinePeer();
  const sent = [];
  p.dc = { readyState: "open", send: (x) => sent.push(JSON.parse(x)) };
  p.restore({ code: open.code, role: "host", gen: 0, token: open.token }, [{ t: "g", n: 0, a: 1 }, { t: "g", n: 1, q: { q: "x" } }, { t: "g", n: 2, a: 2 }]);
  assert.equal(p.outbox.length, 3);
  p._in({ t: "sync", have: 1 });
  assert.deepEqual(sent.map((e) => e.n), [1, 2], "only the moves the other side lacks are sent again");
  p.sendGame({ a: 3 });
  assert.equal(p.outbox[3].n, 3, "the next move carries on the numbering");
  // 2. the other side holds MORE of our moves than this browser kept: said, not hidden (and nothing is sent)
  const said = []; p.on((m) => said.push(m));
  sent.length = 0;
  p._in({ t: "sync", have: 9 });
  assert.deepEqual(said.filter((m) => m.t === "ahead").map((m) => [m.have, m.mine]), [[9, 4]]);
  assert.equal(sent.length, 0);
}
// 3. touch: the host's token and the guest's secret keep the room; the relay's word that it is gone stops everything
{
  const h = new OnlinePeer(), g = new OnlinePeer();
  h.restore({ code: open.code, role: "host", gen: 0, token: open.token }, []);
  g.restore({ code: open.code, role: "guest", gen: 0, guest: joined.guest }, []);
  t += 30 * 60 * 1000;                                  // both away half an hour
  assert.equal(await h.touch(), true); assert.equal(await g.touch(), true);
  t += 23 * 3600 * 1000;                                // touched: the room lives a day from now
  assert.equal(await h.touch(), true, "a touched room is still there 23 hours on");
  const noSecret = new OnlinePeer(); noSecret.restore({ code: open.code, role: "guest", gen: 0 }, []);
  assert.equal(await noSecret.touch(), false, "a guest with no secret does not touch");
  assert.equal(noSecret.roomGone, false, "and is not told the room is gone");
  oldRelay = true;
  assert.equal(await h.touch(), false); assert.equal(h.roomGone, false, "an older relay without /touch does not make the room gone");
  oldRelay = false;
  t += 25 * 3600 * 1000;                                // nobody for a day
  const gone = []; h.on((m) => { if (m.t === "room-gone") gone.push(m); });
  assert.equal(await h.touch(), false);
  assert.equal(h.roomGone, true); assert.equal(gone.length, 1, "a room that is gone is said once");
  assert.equal(h.retry(), false, "Reconnect through a gone room is not tried: the connect window is what is left");
  const wrong = new OnlinePeer(); wrong.restore({ code: "ZZZZZ", role: "host", gen: 0, token: "nope" }, []);
  await wrong.touch(); assert.equal(wrong.roomGone, true);
}
// 4. a room change is handed to the lobby (which keeps it in the browser)
{
  const p = new OnlinePeer(); let seen = null;
  p.onRoom = (r) => { seen = r; };
  p.restore({ code: "ABCDE", role: "guest", gen: 2, guest: "S" }, []);
  p.room.gen = 3; p._roomChanged();
  assert.equal(seen && seen.gen, 3);
}
// 5. RETRY SCHEDULE (the owner, 2026-12-15): fast for 2 minutes, slower to 5, occasional to 15, then nothing; a finished game not at all.
{
  const R = OnlinePeer.RETRY, MIN = 60 * 1000;
  assert.equal(JSON.stringify(R.map((w) => w.until)), JSON.stringify([2 * MIN, 5 * MIN, 15 * MIN])); assert.equal(OnlinePeer.GAME_AUTO_MS, 15 * MIN); assert.equal(OnlinePeer.AUTO_MS, 5 * MIN);
  assert.ok(R[0].host < R[1].host && R[1].host < R[2].host && R[0].guest < R[1].guest && R[1].guest <= R[2].guest, "each window asks less often");
  // the requests one page sends in a game's 15 minutes when the other side never comes back (a host's offer, then its reply polls; the guest's looks)
  const count = (role) => { let n = 0, t = 0; for (const w of R) { while (t < w.until) { if (role === "host") { n++; const polls = Math.round(w.offer / w.host); n += polls; t += polls * w.host; } else { n++; t += w.guest; } } } return n; };
  const host = count("host"), guest = count("guest");
  assert.ok(host < 200 && guest < 200, `a game's 15 minutes of tries: host ${host}, guest ${guest}`);
  console.log(`RETRY SCHEDULE 15 minutes, then nothing: host ${host} requests, guest ${guest}`);
  // a finished game's page does not reconnect by itself
  const p = new OnlinePeer(); p.room = { code: "ABCDEFG", role: "host", gen: 0, token: "T" }; p.afterGame = true;
  let started = false; p._auto = () => { started = true; }; p.state = "open"; p.setState("closed");
  assert.equal(started, false, "a lost link after the game is over is not tried again by itself");
}
console.log("ONLINE REJOIN OK");
