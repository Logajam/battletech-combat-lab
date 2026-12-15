// The relay's logic on this computer (node online_relay/dev_server.js [port]): for the browser tests and for trying the page without Cloudflare.
import http from "node:http";
import { route, Room, memoryGuard } from "./handler.js";

const rooms = new Map();
const roomFor = (code) => {
  if (!rooms.has(code)) { const m = new Map(); rooms.set(code, new Room({ get: async (k) => m.get(k), put: async (k, v) => void m.set(k, v), delete: async (k) => void m.delete(k) })); }
  return rooms.get(code);
};
const guard = memoryGuard();   // the guess limit, as on Cloudflare (every request here comes from one address)
const server = http.createServer(async (req, res) => {
  const chunks = [];
  for await (const c of req) chunks.push(c);
  const body = chunks.length ? Buffer.concat(chunks) : undefined;
  const r = await route(new Request("http://relay" + req.url, { method: req.method, body: ["GET", "HEAD", "OPTIONS"].includes(req.method) ? undefined : body }), roomFor, Math.random, guard);
  res.writeHead(r.status, Object.fromEntries(r.headers));
  res.end(Buffer.from(await r.arrayBuffer()));
});
server.listen(+process.argv[2] || 0, "127.0.0.1", () => console.log("RELAY " + server.address().port));
