# BattleROM public release plan: Friday 2026-12-25

The owner, 2026-12-14: "go ahead and get an actual plan set up that we can follow." Goal: BattleROM public on 12/25.
Built from his todo list (2026-12-14, in chat), his answers to the suggested additions, and what is open in `INTEGRATION__BACKLOG.md`.
This file is the plan; finished items still go to the Change Record and leave the backlog as usual.

## Standing rules for this plan

- BattleROM PRs merge without asking once every check passes. Publishing the site and redeploying the relay are still asked first.
- Assume players know the BattleTech rules: no rules help text, only how-to for the program's controls. Grey out illegal actions.
- Cost rule (the owner): "if a task starts to eat the normal weekly compute pause it and let me know." Every session checks usage between steps.
- Bot BEHAVIOUR is its own category and is not in this release. Items below that show the bots' thinking only read what the bots
  already decide; they do not change how bots decide.

## Budgets

| Name | What it is | Use it for |
|---|---|---|
| Duet | Claude Duet credit, weekly, ends 2027-01-09. About $6 left this week (12/14) | Planning, small doc and repo chores, report-only checks |
| Sub 1, Sub 2 | The two standard subscriptions (Claude Code sessions) | Building features on branches; browser checks |
| Spare | $1000 of spare usage credits | Heavy review (Fable or Opus) and the biggest feature batch, so the subscriptions' weekly limits are not hit |
| Free CI | GitHub Actions on the private repo: 2,000 minutes a month on GitHub Free, 3,000 on Pro | Running the Playwright checks on every PR (see Batch B) |

Weights: Light = an hour or two of one session. Medium = most of a day. Heavy = several days.

## Answers behind the plan

**Keys (from `INTEGRATION__PARANOIA_FINDINGS_2026-12-13.md`, item 7).** Neither secret is in the code, the repo or the site. The Mordel key is
the owner's own Mordel.Net API key, pasted into a chat on 2026-12-01; that chat is the only copy outside his browser, and whoever could read it
could act on his Mordel.Net account through its API. The Cloudflare item is the short-lived "Edit Cloudflare Workers" token he gave through the
secure form for the first relay deploy (Change Record, line about `battlerom-relay`), to be deleted afterwards; if it still exists and has not
expired, whoever held it could replace the relay. Both are a minute of housekeeping on his accounts (regenerate the key on Mordel.Net; delete the
old token in Cloudflare), low risk, not release blockers. The release item that matters is F2: the room code has no guess limit (Batch A).

**Web address.** From the repo (this thread could not reach DNS): the game is published at `https://logajam.github.io/battletech-combat-lab/`
(gh-pages of the public repo, no custom domain). `play.battlerom.com` is the relay Worker only (`online_relay/wrangler.toml`), not the game.
`battlerom.com` is registered on the owner's Cloudflare account and, as far as the repo shows, points nowhere yet. To do (Batch A):
serve the game at `battlerom.com` (GitHub Pages custom domain: a `CNAME` file in gh-pages from `publish_web_lab.py`, Cloudflare DNS records for
the apex and `www`, HTTPS on), update README and the in-app links, and note for beta players that saved games and linked accounts live per
address, so they do not follow from the github.io address. The relay already allows any origin, so the move needs no relay change.

**Relay limits (Cloudflare docs, read 2026-12-14).** Workers Free: 100,000 requests a day, reset at midnight UTC; past it Cloudflare returns
error 1027 (or bypasses the Worker if the route "fails open"). 10 ms CPU per request. Durable Objects on Free: 100,000 requests a day,
13,000 GB-s a day, 5 million SQLite rows read and 100,000 written a day, 5 GB stored. Only connection set-up goes through the relay (the game
itself is browser to browser); the Change Record's estimate is 5 to 100 requests a game, so roughly 1,000 to 20,000 games a day before the
limit. Traffic is unknown, so the plan meters instead of guessing (Batch A).
Sources: https://developers.cloudflare.com/workers/platform/limits/ and https://developers.cloudflare.com/durable-objects/platform/pricing/

**Rules calls.** Soon-plan calls A to G are all answered (PR 462, plan Part 5). No rules calls are open.

## Batches

### Batch 0. This plan (Mon 12/14, Duet, Light). Done.

### Batch A. Release safety and the address (Tue 12/15 to Wed 12/16, Sub 1, Medium)
STATUS 12/15: A1 done (CR-RELGUARD; relay redeploy waits on the site publish and the owner's session). A2 partly done (no preflights, slower
host poll); hidden-tab pause, per-room cap and the request-count test still open. A4: names done (CR-NAMES), DNS steps in
INTEGRATION__BATTLEROM_DOMAIN.md for the owner's session.

PENDING FOR THE NEXT PUBLISH AND RELAY UPDATE (12/15, the owner: "I'd drop it back down to 5 characters ... Just a minor change to impliment the next
time we update everything"): room codes back to 5 characters (CR-ROOM5, on main). The relay makes the codes, so the length changes with whichever
relay deploy comes next; the page takes a code of any length, and the Trust panel's "five characters" goes live with the next site publish.
The lockout stays as built; counting a guess on arrival (guesses sent at once slip a few past the 5-a-minute limit) was declined.

1. Room-code guess limit (paranoia F2): per-address limit and a short lock after repeated misses at the relay; 5-character codes (7 briefly on 12/15).
2. Connection metering: stop relay polling while the tab is hidden; a hard cap on tries per room; back off on errors; no relay call until a
   player actually opens an online game; consider limiting CORS to the site's own addresses. A test that counts relay requests per game.
3. Decide the route's fail mode (fail closed shows an error page; our pages should catch it and say "online play is busy, try later").
4. The web address (see above): custom domain on GitHub Pages, links updated.
5. Paranoia F5 (keep each secret in local storage only) if time allows; F1 (Content Security Policy) after release unless trivial.
- Needs the owner: OK to redeploy the relay; the Cloudflare DNS step (his Claude Code session holds the Cloudflare key; a DNS-scoped token or
  his own two clicks); the key housekeeping above.

### Batch B. Automated checks (Tue 12/15 to Thu 12/17, Sub 2, Medium)
STATUS 12/15: B1 workflow added (CR-NAMES). The $0 spending limit is a GitHub billing setting this session cannot reach.
1. A GitHub Actions workflow that runs `tests/run_checks.py --full` (Rust, WASM, the existing Playwright website checks) on every PR. This
   fixes the gap that Duet threads cannot run browsers, and runs on free CI minutes instead of a paid plan. Needs the owner: OK to use Actions
   minutes and a spending limit of $0 so it stops rather than bills.
2. A seeded release smoke set: start a game from the front page, move, fire, physical, heat roll pop-up, end turn, save and load, replay,
   report button, online host and join (two browser contexts against a local relay), at desktop and phone sizes (touch emulation).
3. Headless bot-vs-bot runner on fixed seeds as a regression guard (reuses the reference battles).
- Real-device items that automation cannot cover (the owner, on the freeze days): Messenger in-app browser on a phone, a tap test of the
  heat pop-up, a real two-device online game.

### Batch C. Front page and polish (Wed 12/16 to Sat 12/19, Sub 1 after Batch A, Medium-Heavy)
1. Streamline the front page: from landing to an active match in as few taps as possible (a "Quick game" with a sensible default force and
   map; setup stays one tap away).
2. Hex background behind the BRM logo and the homepage widget.
3. Abbreviation consistency pass across logs, cards and tooltips (one table of shorthand, then a sweep).
4. Basic UI sounds: click, snap, confirm, attention; mute toggle (saved), burst throttling; off by default on first visit is worth a thought.
5. UI polish: mobile and desktop layout, drawers, logs, small rough edges (pull from the backlog's play-page list).

### Batch D. Bot vs bot spectator (Wed 12/16 to Sun 12/20, Spare, Heavy)
1. Spectator mode: both teams bots, the person watches. Depends on: the engine's "observer seat" (listed as not built in the backlog), or
   driving the play page with two bot seats. No bot behaviour change.
2. Paced playback: step, pause, slower speeds (also the Viewer's missing playback speed).
3. Situational awareness: target arcs, range and heat, movement and line of sight cues, and why a bot picked its action. The "why" depends
   on the bots exposing their reasons at each decision point (`INTEGRATION__BOTS.md`, backlog Section 6); where a decision point gives no
   reason today, show what it chose and leave the reason for the bot work after release.
- Runs on spare credits so the subscriptions keep their weekly room for Batches A to C.

### Batch E. Review and rules accuracy (Thu 12/17 to Mon 12/21, Spare, Medium-Heavy)
1. The higher-level-model review of everything marked "REVIEW PENDING" in the Change Record since 12/11 (soon-plan batches 1 to 5, rejoin,
   twist, help text, Nemesis pods, ammo windows). Report first, the owner decides on fixes, fixes go in before the freeze.
2. Rules accuracy pass on edge cases in movement, combat resolution and the current-turn evaluation, against the rules library.
3. Open bugs that need the owner's saved game (homing turn returns to the same unit; Arrow IV ammo list): fix if he can send a save, else
   list as known issues.

### Freeze. Tue 12/22: no new features after this
- 12/22: full check run (CI), fix only what breaks. Release candidate published to the real address (asked first). Relay redeployed if
  Batch A changed it (asked first).
- 12/22 to 12/23: the owner's real-device pass (above). Known issues filed as GitHub issues, linked from the report button and README.
- 12/23: record the demo video. A scripted Playwright run can capture a clean bot-vs-bot match and the key features as video; the owner can
  also record by hand. Sub 1, Light.
- 12/24: YouTube upload: title, description, timestamps, repo and site links drafted for the owner; he publishes (a public post).
- 12/25: final publish, release.

**Video is skipped** (the owner, 2026-12-24: "we're skipping video related items"): the demo video, the YouTube draft and the upload are out.
Later the same day he is considering a release trailer again ("Willing to post later in the day if it seems feasible."). How to build it: `reference_art/trailer/RELEASE_TRAILER_HOWTO.md` (private, not built yet).

## Where it stands (Wed 12/16, 15:45Z)
- Done: A1 guess limit, A2/A3 metering, A4 names and battlerom.com (CR-DOMAIN, every publish writes the CNAME); B1 CI on GitHub Actions (green,
  about 25 min a run; slow-runner timing still fails a website check now and then); C2 hex logo and installable app (CR-HEXLOGO); C3 abbreviations
  (CR-ABBREV); D1 watching a bots' battle (CR-WATCH); D2 paced playback (Pause, Step, 0.5x to 4x); D3 in part (placards, arcs, CR-PLACARD2).
  Site published 12/16 13:34Z from main 65f28198. Relay redeployed 12/16 (version fc71352f, per the owner's session); it must hold main's
  online_relay as of 823fa432 for the 5-character codes (CR-ROOM5) and the watch seats (CR-WATCH).
- Release focus (the owner, 12/16): "human interaction, program stability, and accurate implementation of the rules. And most of that is the
  human interaction side of things."
- C1 changed (the owner, 12/15, project file battlerom/batch-c-fiddly-bits-2026-12-15.md): no one-tap Quick game. Setup is required, it is
  prefilled, and holding Run replays the last game against a bot. What is left of C1: a more balanced default prefill.
- D3 bots' "why" (and heat maps) is OUT for release (the owner, 12/16: "wasn't planning on worrying about that yet"). Batch D is then done
  apart from polish: D1 watching and D2 paced playback are in, and the D3 cues that stay (arcs, placards) are in. Bot behaviour (Hydra and
  the rest) is not in any batch; it stays in the backlog for after release.
- Open before the freeze: C1 balanced default prefill; C4 sounds (only the hooks, `PB.footstep`, `PB.attackSound`); C5 polish (the play
  page, phone and desktop); B2 smoke set; E1 review of 45 REVIEW PENDING entries since 12/11 (11 of them 12/15-16); E2 rules pass.
- Not in the batches yet: the move to a BattleROM repo for the public release (the owner, 12/15: point battlerom.com at it once a release is
  stable, keep this repo's site as the experimental build), with the About page cleaned up for it. About a day's work; best done 12/21-12/22
  so the release candidate is published from the new repo.
- Cut first if short: C4 sounds, then B2 down to start/move/fire/online on CI. Keep C5 polish, E1 review, E2 rules and the repo move:
  they are the release focus.

## Day by day

| Day | Work | Budget |
|---|---|---|
| Mon 12/14 | This plan | Duet |
| Tue 12/15 | A1 guess limit, A2 metering; B1 CI workflow | Sub 1, Sub 2 |
| Wed 12/16 | A3, A4 address; B2 smoke set; C1 front page starts; D1 spectator starts | Sub 1, Sub 2, Spare |
| Thu 12/17 | C1, C2; B3; D1; E1 review starts | Sub 1, Sub 2, Spare |
| Fri 12/18 | C3 abbreviations, C4 sounds; D2 playback; E1 | Sub 1, Spare |
| Sat 12/19 | C5 polish; D3 awareness; E2 rules pass | Sub 1, Sub 2, Spare |
| Sun 12/20 | D3; E fixes the owner approved | Spare, Sub 2 |
| Mon 12/21 | Catch-up; E fixes; last features merged | Sub 1, Sub 2 |
| Tue 12/22 | FREEZE. Full checks, release candidate | Sub 1 or Duet (new week) |
| Wed 12/23 | Real-device pass (the owner); demo video | Sub 1 |
| Thu 12/24 | YouTube draft; known issues filed | Duet |
| Fri 12/25 | Release | Duet |

If something slips, cut in this order: C4 sounds, D3 "why" reasons, C3 abbreviations, D2 slower speeds. A1, A2, A4 and B are not cut.
(12/16: D3 "why" is out, C3 and D2 are done; see Where it stands.)

## After release (stays in the backlog)
Content Security Policy (F1), crate scan (F8), sealed fire declarations online (true commit-then-reveal, backlog), bot behaviour work
(B8b, teaching bots the new person choices), the Lab crashed-battle replay, asynchronous play, REC layer IndexedDB, the research items.
