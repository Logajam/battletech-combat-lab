"""
tests/check_web_csp.py - THE PAGES' CONTENT SECURITY POLICY (2026-12-17 hardening, the owner: "Add hardening to prevent being hijacked").

    python tests/check_web_csp.py

index.html and play.html each carry a meta Content-Security-Policy (GitHub Pages cannot send headers). Checked here:
  1. static: both pages have the policy, no inline <script> block, no inline event handler (onclick= and the like), no javascript: link;
     the policy has script-src without 'unsafe-inline' / 'unsafe-eval', object-src 'none', base-uri 'none';
  2. in the browser: each page loads, runs its start-up and (the Lab) opens its tabs with NO securitypolicyviolation event and no page error,
     so the policy never blocks something the page needs;
  3. the page's own scripts cannot be made to run from text: an injected <img onerror=...> and inline <script> do nothing.
Exit code 0 = passed; 77 when node / Playwright / the Lab server are not to be had.
"""
import os, re, shutil, socket, subprocess, sys

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ENGINE = os.path.join(REPO, "engine")
WEBSRC = os.path.join(ENGINE, "lab", "web")
LAB = os.path.join(ENGINE, "target", "release", "combatlab")

NODE = r"""
const { chromium } = require('playwright');
const PORT = +process.argv[2];
const out = []; const ok = (c, m) => out.push((c ? 'PASS ' : 'FAIL ') + m);
(async () => {
  const b = await chromium.launch();
  for (const page_ of ['index.html', 'play.html', 'warbook.html']) {
    const page = await (await b.newContext({ viewport: { width: 1000, height: 700 } })).newPage();
    const errs = [], viol = [];
    page.on('pageerror', (e) => errs.push(String(e)));
    await page.exposeFunction('__viol', (m) => viol.push(m));
    await page.addInitScript(() => document.addEventListener('securitypolicyviolation', (e) => window.__viol(e.violatedDirective + ' ' + e.blockedURI)));
    await page.goto(`http://127.0.0.1:${PORT}/${page_}`);
    await page.waitForTimeout(2500);
    if (page_ === 'index.html') for (const t of await page.$$('.tabs button, nav button')) { try { await t.click({ timeout: 1000 }); await page.waitForTimeout(150); } catch (e) { /* hidden */ } }
    // injected markup must not run: an inline script and an onerror handler
    await page.evaluate(() => { window.__ran = 0; const d = document.createElement('div'); d.innerHTML = '<img src="x:x" onerror="window.__ran=1"><script>window.__ran=2<\/script>'; document.body.appendChild(d); });
    await page.waitForTimeout(400);
    const ran = await page.evaluate(() => window.__ran);
    ok(errs.length === 0, page_ + ': no page error ' + errs.join(' | '));
    ok(ran === 0, page_ + ': injected markup did not run (ran=' + ran + ')');
    // the only violations are the injected handler (script-src-attr) and the injected picture's address (img-src x): the page itself breaks no rule
    ok(viol.length >= 1 && viol.every((v) => v === 'script-src-attr inline' || v === 'img-src x'), page_ + ': the page itself breaks no rule: ' + JSON.stringify(viol));
    await page.context().close();
  }
  console.log(out.join('\n')); await b.close();
})().catch((e) => { console.log(out.join('\n')); console.log('FAIL script: ' + e); process.exit(1); });
"""


def static():
    bad = []
    for f in ("index.html", "play.html", "warbook.html"):
        h = open(os.path.join(WEBSRC, f), encoding="utf-8").read()
        m = re.search(r'<meta http-equiv="Content-Security-Policy" content="([^"]*)"', h)
        if not m:
            bad.append(f + ": no Content-Security-Policy meta tag"); continue
        pol = m.group(1)
        scr = re.search(r"script-src ([^;]*)", pol)
        if not scr or "'unsafe-inline'" in scr.group(1) or "'unsafe-eval'" in scr.group(1):
            bad.append(f + ": script-src missing or allows inline / eval")
        for need in ("object-src 'none'", "base-uri 'none'"):
            if need not in pol:
                bad.append(f + ": policy lacks " + need)
        if re.search(r"<script(?![^>]*\bsrc=)[^>]*>", h):
            bad.append(f + ": has an inline <script> block")
        if re.search(r"\son(click|error|load|change|input|submit|mouse\w*|key\w*)\s*=", h):
            bad.append(f + ": has an inline event handler")
        if "javascript:" in h:
            bad.append(f + ": has a javascript: link")
    return bad


def main():
    bad = static()
    for b in bad:
        print("FAIL", b)
    if not bad:
        print("PASS static: both pages carry the policy, no inline script, handler or javascript: link")
    if not shutil.which("node") or not os.path.exists(LAB):
        print("SKIPPED browser half: no node or no combatlab build"); return 1 if bad else 77
    s = socket.socket(); s.bind(("127.0.0.1", 0)); port = s.getsockname()[1]; s.close()
    proc = subprocess.Popen([LAB, "--no-browser", "--port", str(port), "--web", WEBSRC], stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    try:
        if "running" not in proc.stdout.readline():
            print("FAIL: combatlab did not start"); return 1
        import tempfile
        d = tempfile.mkdtemp(); js = os.path.join(d, "c.js"); open(js, "w").write(NODE)
        env = dict(os.environ, NODE_PATH=subprocess.run(["npm", "root", "-g"], capture_output=True, text=True).stdout.strip())
        q = subprocess.run(["node", js, str(port)], capture_output=True, text=True, env=env, timeout=240)
        print(q.stdout.strip()); print(q.stderr.strip()[-600:])
        return 0 if q.returncode == 0 and "FAIL" not in q.stdout and not bad else 1
    finally:
        proc.kill()


if __name__ == "__main__":
    sys.exit(main())
