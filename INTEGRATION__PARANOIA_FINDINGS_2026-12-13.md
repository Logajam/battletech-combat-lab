# Paranoia check: findings (2026-12-13)

The owner, 2026-12-02: "Harden everything we can against malicious intent. We're probably good, but... it's called paranoia for a reason."
Scope: `INTEGRATION__BATTLEROM_UI.md` Section 12. This is a READ of the code as it stands (Soon plan Batch 5, item 2), written for the owner to read
before more is built. Nothing here is a proof of safety: it lists what was looked at, what was found, and what was changed. "Fixed" means a change
in this branch; "Open" means found and not changed (a decision, a relay redeploy, or a larger piece of work).

## Summary

| # | Finding | Severity | State |
|---|---------|----------|-------|
| F1 | No Content Security Policy on any page | Medium | Open (needs a careful trial: the pages use inline scripts, workers, blobs and WebAssembly) |
| F2 | The relay's room code (5 characters, 32 letters and digits = 33.5 million) has no guess limit, and a room's offer can be read by anyone who has the code | Medium | Open (relay change + redeploy: only when asked) |
| F3 | Two inflate calls had no size limit (an online play code, a MekBay design): a small "zip bomb" could freeze or crash the tab | Medium | FIXED (limits: 256 KB for a play code, 16 MB for a design) |
| F4 | A message from the other online player had no size limit | Low | FIXED (8 MB cap, non-text dropped) |
| F5 | The Mordel key and the MekBay id are also copied into IndexedDB records (`mordel-try`, `mordel-list:mine`, `mekbay-*`) next to the copy in local storage | Low | Open (a tidy-up: keep the secret in ONE place) |
| F6 | The online dice seed is the two players' numbers combined and is known to both machines, so a modified page on one side could foresee every roll | Low (by design) | Open (a known limit of a two-player game with no referee; recorded in the Trust pop-up) |
| F7 | Secret declarations (Batch 5 item 4) need commit-then-reveal or the other machine can peek | Design | Handled in item 4 |
| F8 | No `cargo audit` is installed here, so Rust crates were not scanned for known vulnerabilities | Unknown | Open (needs the tool and network access to the advisory list) |

## What was looked at, and what was found

1. **Text from outside shown on a page.** The pages build HTML from templates with an `esc()` function. A scan for template pieces that carry names,
   labels, messages or errors without `esc()` found no place where outside text (a unit or force name from a file, Mordel.Net or MekBay; an online
   opponent's team name) lands in `innerHTML` unescaped: the hits were in `textContent`, `toast()` (which uses `textContent`) or log lines. This was a
   pattern search plus a read of the highest-risk lines (the Mordel and MekBay entries in `custom_units.js`, the opponent's names in `lab_online.js`),
   not a line-by-line read of every template: treat it as "no problem found", not "none exists".
2. **Files and messages that are parsed.** Saved games, the opponent's messages and the setup are read with `JSON.parse` inside `try` (a bad file
   is dropped, never thrown at the page). The size cap on an opponent's message is new (F4). The engine reads a unit file through a parser that
   returns an error for a bad `.mtf`; the Lab's `unit_eval` wraps it in `catch_unwind`, so a panic is an error answer, not a hang. Not tested here:
   a deliberately hostile `.mtf` of enormous size.
3. **Decompression.** Two places inflate data from outside: an online play code (`online.js` `unpack`) and a MekBay design (`custom_units.js`
   `inflateB64`). Neither had a limit: the MekBay size check came AFTER inflating, which is exactly the "zip bomb" the plan feared (F3). Both now read
   the stream in pieces and stop past the limit.
4. **Secrets.** The Mordel key is sent only in an `X-API-Key` header to `mordel.net` (never in an address). The MekBay id is sent over MekBay's own
   WebSocket (`wss://mekbay.com/ws`). `lab_log.js` writes only whether each is set (a yes or no), not the value. The bug report (`bug_report.js`) does
   not read local storage. Both secrets ARE duplicated into IndexedDB records (F5).
5. **The network.** The page talks to: its own site, `mordel.net`, `mekbay.com`, the relay (`play.battlerom.com`), and two STUN servers
   (Cloudflare and Google: they see the player's address, as in any peer-to-peer game). There is NO Content Security Policy, so nothing stops a
   script from talking to another host if one were ever injected (F1). The relay: codes come from the platform's secure generator; a room lives 15
   minutes until joined and a day after; messages are capped at 16 KB; but there is no limit on guesses, and the room's offer (which contains the
   host's network addresses) can be read by anyone who tries the code before the guest does (F2). The first reply wins the guest seat, so a guesser
   could take the seat; the host would see the wrong opponent and could stop.
6. **The pages' own surface.** `window.open` is used only for the Lab's own play page and the Report link (with `rel="noopener"`). The online game
   needs the opener on purpose. No `eval`, `new Function` or `document.write` anywhere. Three.js is vendored (no third-party script). The service
   worker (`coi-sw.js`) exists to make the page cross-origin isolated on a plain static host.
7. **Supply chain and housekeeping.** Crates were not scanned (F8). `tools/third_party_licenses.py` covers licences only. Owed by the owner, not code:
   replace the Mordel key that was pasted in the chat on 2026-12-01, and delete the earlier Cloudflare API token.

## Changed in this branch

- `online.js`: `inflateCapped` (play codes over 256 KB inflated are refused), message cap `MAX_MSG` (8 MB).
- `custom_units.js`: `inflateB64` refuses a design over 16 MB inflated.

## Suggested next steps (the owner's call)

1. F2 first: a per-address guess limit and a short lock after repeated misses at the relay, and a longer code (7 characters is about 34 billion).
   The relay is only redeployed when asked.
2. F1: add a Content Security Policy as a `<meta>` tag and run every browser check against it; allow `wasm-unsafe-eval`, blob workers and the hosts
   listed above.
3. F5: keep each secret in local storage only.
