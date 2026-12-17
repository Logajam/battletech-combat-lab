// ONLINE PLAY RELAY on Cloudflare Workers (see handler.js for what it does and README.md for how to put it online).
import { route, Room, TTL_MS, GAME_TTL_MS, guardFresh, guardCheck, guardMiss, GUARD_FORGET_MS, RULES } from "./handler.js";

// one Durable Object per room code: the room's memory, which a plain Worker cannot keep between requests
export class RoomDO {
  constructor(state) { this.state = state; this.room = new Room(state.storage); }
  async fetch(request) {
    const { m, arg } = await request.json();
    const out = await this.room[m](arg);
    // the room is wiped after its time: a handshake's, or a game's once the guest has replied (each use pushes it back)
    if (m === "create" && out) await this.state.storage.setAlarm(Date.now() + TTL_MS + 60000);
    if ((m === "setAnswer" || m === "reoffer" || m === "touch" || m === "watchSit" || m === "watchReoffer" || m === "watchSetAnswer") && out && out !== "denied" && out !== "old") await this.state.storage.setAlarm(Date.now() + GAME_TTL_MS + 60000);
    return Response.json(out);
  }
  async alarm() { await this.state.storage.deleteAll(); }
}

// one Durable Object per network address that has guessed a room code: the guess limit (handler.js GUARD_*). It is made only when an address
// first gives a wrong code, and wipes itself a while after its last one.
export class GuardDO {
  constructor(state) { this.state = state; }
  async fetch(request) {
    const { m } = await request.json();
    // one state per kind: "miss" (a wrong room code; the key stays "v" so a state kept before 2026-12-17 still counts), "make" (an address starting
    // a room) and "makeAll" (the whole relay): a lock for one kind never locks another
    const key = m === "make" || m === "makeAll" ? "v:" + m : "v";
    const now = Date.now(), v = (await this.state.storage.get(key)) || guardFresh();
    if (m === "check") return Response.json(guardCheck(v, now));
    const rule = RULES[m] || RULES.miss;
    const [n, out] = guardMiss(v, now, rule);
    if (n) { await this.state.storage.put(key, n); await this.state.storage.setAlarm(Math.max(n.lockUntil, now) + rule.forget + 60000); }
    return Response.json(out);
  }
  async alarm() { await this.state.storage.deleteAll(); }
}

const viaObject = (stub) => new Proxy({}, { get: (_, m) => async (arg) => (await stub.fetch("https://room/", { method: "POST", body: JSON.stringify({ m, arg }) })).json() });

export default {
  async fetch(request, env) {
    // no `rand`: the codes and secrets come from the secure generator (handler.js secureRandom)
    return route(request, (code) => viaObject(env.ROOMS.get(env.ROOMS.idFromName(code))), undefined, (ip) => viaObject(env.GUARDS.get(env.GUARDS.idFromName("ip:" + ip))));
  },
};
