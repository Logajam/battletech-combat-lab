// ONLINE PLAY RELAY on Cloudflare Workers (see handler.js for what it does and README.md for how to put it online).
import { route, Room, TTL_MS } from "./handler.js";

// one Durable Object per room code: the room's memory, which a plain Worker cannot keep between requests
export class RoomDO {
  constructor(state) { this.state = state; this.room = new Room(state.storage); }
  async fetch(request) {
    const { m, arg } = await request.json();
    if (m === "create") await this.state.storage.setAlarm(Date.now() + TTL_MS + 60000);   // the room is wiped after its time
    return Response.json(await this.room[m](arg));
  }
  async alarm() { await this.state.storage.deleteAll(); }
}

const viaObject = (stub) => new Proxy({}, { get: (_, m) => async (arg) => (await stub.fetch("https://room/", { method: "POST", body: JSON.stringify({ m, arg }) })).json() });

export default {
  async fetch(request, env) {
    return route(request, (code) => viaObject(env.ROOMS.get(env.ROOMS.idFromName(code))), Math.random);
  },
};
