# battlerom.com: serving the game at its own name (Batch A4, prepared 2026-12-15)

The owner, 2026-12-15: "We'll probably initially point it at the current live repo, but change that to the BattleROM repo as we decide we have a
stable release. Then keep the current live repo as the experimental build."

Now: the game is at https://logajam.github.io/battletech-combat-lab/ (gh-pages of the public repo Logajam/battletech-combat-lab). The relay is
at play.battlerom.com (a Cloudflare Worker custom domain, so the battlerom.com zone is on the owner's Cloudflare account). The bare name and
www point nowhere as far as the repo shows. These steps need the Cloudflare key, which only the owner's Claude Code session holds. A Duet thread
cannot reach the Cloudflare API or GitHub's Pages settings from its sandbox.

## Steps (in this order)

1. **Cloudflare DNS, zone battlerom.com.** The token must allow Zone > DNS > Edit for battlerom.com (a Workers-only token does not).
   First list what is there and leave `play` alone:
   `curl -s -H "Authorization: Bearer $CF_TOKEN" "https://api.cloudflare.com/client/v4/zones?name=battlerom.com"` (the zone id), then
   `GET /zones/$ZONE/dns_records`. Remove any old apex or www record that would clash (parking, redirect). Then add, every one **DNS only
   (proxied: false)**, so GitHub can issue the HTTPS certificate:
   - `A battlerom.com` to 185.199.108.153, 185.199.109.153, 185.199.110.153, 185.199.111.153
   - `AAAA battlerom.com` to 2606:50c0:8000::153, 2606:50c0:8001::153, 2606:50c0:8002::153, 2606:50c0:8003::153
   - `CNAME www` to logajam.github.io
2. **GitHub Pages custom domain** on the public repo:
   `gh api -X PUT repos/Logajam/battletech-combat-lab/pages -f cname=battlerom.com`. GitHub checks the DNS and asks Let's Encrypt for a
   certificate (minutes, sometimes an hour). When `gh api repos/Logajam/battletech-combat-lab/pages` shows `"https_certificate": {"state":
   "approved"...}`, run `gh api -X PUT repos/Logajam/battletech-combat-lab/pages -F https_enforced=true`.
   Optional but advised: verify the domain for the account (GitHub Settings > Pages > Verified domains; a TXT record
   `_github-pages-challenge-logajam` in the same zone), so no other GitHub account can claim it.
3. **Keep it across publishes.** `tools/publish_web_lab.py` replaces the whole gh-pages branch, which would drop the CNAME file GitHub writes.
   Set `SITE_DOMAIN = "battlerom.com"` there (one line, a normal PR) so every publish writes it, then publish the site once (ask the owner first).
4. **Check:** https://battlerom.com/ loads the game; https://logajam.github.io/battletech-combat-lab/ redirects to it; www.battlerom.com
   reaches it; an online game connects (the relay allows any origin, so no relay change).

## What players notice
- The old address keeps working (GitHub redirects it).
- A browser keeps saved settings, custom units and an unfinished online game per site address, so what a beta player saved at the github.io
  address does not show at battlerom.com. Before release that is only testers; say so in the release notes if it matters.

## Later: the stable repo
When a release is stable, a new public repo (for example Logajam/battlerom) gets its own gh-pages, the custom domain moves to it (remove it from
battletech-combat-lab first: a name can be on one Pages site at a time), and battletech-combat-lab goes back to its github.io address as the
experimental build. `publish_web_lab.py` then needs a second target (repo and SITE_DOMAIN per target).
