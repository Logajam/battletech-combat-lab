// ONLINE PLAY RELAY on Cloudflare Workers (see handler.js for what it does and README.md for how to put it online).
import { route, Room, TTL_MS, GAME_TTL_MS, guardFresh, guardCheck, guardMiss, GUARD_FORGET_MS } from "./handler.js";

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
    const now = Date.now(), v = (await this.state.storage.get("v")) || guardFresh();
    if (m === "check") return Response.json(guardCheck(v, now));
    const [n, out] = guardMiss(v, now);
    if (n) { await this.state.storage.put("v", n); await this.state.storage.setAlarm(Math.max(n.lockUntil, now) + GUARD_FORGET_MS + 60000); }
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
