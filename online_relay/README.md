# Online play relay (signalling only)

Gives the two players of an online game a SHORT room code (5 characters) instead of two long pasted codes. It only passes the two connection
codes between the browsers; game moves go directly between the players. A room nobody joined is gone after 15 minutes; a game's room a day after
its last use (an open game page touches it now and then), so both players can close everything and come back later (REJOIN, 2026-12-12). GPL v3 or later like the rest of the project.

Files: `handler.js` (the logic), `worker.js` (Cloudflare Worker + Durable Object), `wrangler.toml` (its settings), `dev_server.js` (the same logic as a
local server, used by `tests/check_web_online.py`).

## Putting it online (one time, free plan is enough)

1. Install Node, then in this folder: `npx wrangler login` (opens the browser, log in to the Cloudflare account that owns battlerom.com).
2. `npx wrangler deploy` prints an address such as `https://battlerom-relay.YOURNAME.workers.dev`.
3. Optional, a nicer name: in the Cloudflare dashboard open the Worker, Settings, Domains and Routes, add the custom domain `play.battlerom.com`.
4. Tell Claude the address; it goes into `engine/lab/web/online.js` (`DEFAULT_RELAY`) and the site is published again.

Updating it: `npx wrangler deploy` again in this folder. For the guess limit (2026-12-15) publish the site FIRST and deploy the relay after: the new page
sends the secrets the new relay asks for (an older relay ignores them), while the old page's reply polls carry no secret, so the new relay would treat
each one as a wrong code.

Try it without Cloudflare: `node online_relay/dev_server.js 8787`, then open the Lab with `index.html?relay=http://127.0.0.1:8787`.

## What it sees

The host's connection code and the guest's reply (they contain the two computers' network addresses, as any video call does): a room nobody joined
for up to 15 minutes, a game's room for a day after its last use.
It does not see names, units, moves or dice. A room code is 5 characters from a 32-letter alphabet (about 33.5 million codes); a code only works once (one guest). Once the guest has joined, the room's codes are read only with the host's or the guest's secret. Each network address may give 5 wrong room codes a minute; the 5th locks it out for a minute, then 2, 4, 8 ... up to an hour, forgotten after an hour with no lockout (the GuardDO Durable Object, one per address that has guessed wrong).
