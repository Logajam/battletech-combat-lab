// THE 'MECH BUILDER IN THE BROWSER: tools/lowpoly_hashed.py word for word (a body from a name's hash and a unit, or from a person's own recipe), and tools/lowpoly_clash.py (which parts stand in each other).
// The Python is the original: change both, then run `python -I tools/lowpoly_warbook.py check`, which builds every unit both ways and compares every part.
// Needs window.MECH_BLOCKS (blocks.js, written by lowpoly_warbook.py). PRIVATE, like the rest of the art tools.
(function () {
  "use strict";
  const B = (typeof window !== "undefined" ? window : globalThis).MECH_BLOCKS, { DARK, MID, PALE } = B.tones, O = B.options;
  const rad = Math.PI / 180, r4 = (v) => Math.round(v * 1e4) / 1e4, title = (n) => n.replace(/_[^_]*$/, "");

  // ---- the hash: sha256, as Python's hashlib
  const K = [], H0 = [];
  { let n = 2; const prime = (x) => { for (let i = 2; i * i <= x; i++) if (x % i === 0) return false; return true; };
    while (K.length < 64) { if (prime(n)) { const f = (x) => ((x - Math.floor(x)) * 4294967296) | 0; if (H0.length < 8) H0.push(f(Math.sqrt(n))); K.push(f(Math.cbrt(n))); } n++; } }
  const sha = (text) => {
    const b = new TextEncoder().encode(text), n = ((b.length + 8) >> 6) + 1, w = new DataView(new ArrayBuffer(n * 64)), h = H0.slice(), W = new Int32Array(64), rot = (x, k) => (x >>> k) | (x << (32 - k));
    b.forEach((v, i) => w.setUint8(i, v)); w.setUint8(b.length, 128); w.setUint32(n * 64 - 4, b.length * 8);
    for (let o = 0; o < n * 64; o += 64) {
      for (let i = 0; i < 64; i++) W[i] = i < 16 ? w.getInt32(o + i * 4) : (W[i - 16] + (rot(W[i - 15], 7) ^ rot(W[i - 15], 18) ^ (W[i - 15] >>> 3)) + W[i - 7] + (rot(W[i - 2], 17) ^ rot(W[i - 2], 19) ^ (W[i - 2] >>> 10))) | 0;
      let [a, c, d, e, f, g, p, q] = h;
      for (let i = 0; i < 64; i++) { const t = (q + (rot(f, 6) ^ rot(f, 11) ^ rot(f, 25)) + ((f & g) ^ (~f & p)) + K[i] + W[i]) | 0, u = ((rot(a, 2) ^ rot(a, 13) ^ rot(a, 22)) + ((a & c) ^ (a & d) ^ (c & d))) | 0;
        q = p; p = g; g = f; f = (e + t) | 0; e = d; d = c; c = a; a = (t + u) | 0; }
      [a, c, d, e, f, g, p, q].forEach((v, i) => { h[i] = (h[i] + v) | 0; });
    }
    return h.map((v) => (v >>> 0).toString(16).padStart(8, "0")).join("");
  };
  const plain = (s) => [...String(s).toLowerCase()].filter((c) => /[\p{L}\p{N}]/u.test(c)).join("");
  const key = (ch, q) => parseInt(sha(plain(ch) + "|" + q).slice(0, 2), 16);
  const pick = (ch, q, list) => { const seen = {}; let best = null; for (const o of list) { seen[o] = (seen[o] || 0) + 1; const s = sha(plain(ch) + "|" + q + "|" + o + "|" + seen[o]); if (!best || s > best[0]) best = [s, o]; } return best[1]; };
  const vary = (ch, q, spread) => (key(ch, q + " size") / 127.5 - 1) * spread;

  // ---- a unit file (.mtf) read as the builder needs it
  const LOCS = B.locs;
  function parse(text) {
    const u = { chassis: "?", model: "", config: "Biped", mass: 50, weapons: [], jets: [], crits: {} }; let loc = null, listing = false; const lines = text.split(/\r?\n/);
    if (!/chassis:/i.test(text)) { const f = lines.slice(0, 3).map((x) => x.trim()); u.chassis = f[1] || "?"; u.model = f[2] || ""; }
    for (const line of lines) {
      const s = line.trim(), low = s.toLowerCase(), i = s.indexOf(":"), k = (i < 0 ? s : s.slice(0, i)).toLowerCase(), v = i < 0 ? "" : s.slice(i + 1).trim(), where = (x) => x.toLowerCase().replace("(r)", "").trim();
      if (["chassis", "model", "config"].includes(k) && i >= 0) u[k] = v;
      else if (k === "mass" && i >= 0) u.mass = Math.trunc(parseFloat(v));
      else if (k === "weapons" && i >= 0) listing = true;
      else if (low.endsWith(":") && low.slice(0, -1) in LOCS) { loc = LOCS[low.slice(0, -1)]; listing = false; }
      else if (listing && s.includes(",")) { const f = s.split(",").map((x) => x.trim()), at = f.findIndex((x) => where(x) in LOCS);
        if (at > 0) { const t = f.slice(0, at).join(","), m = /^(\d+) (?=[A-Za-z])/.exec(t), nm = t.slice(m ? m[0].length : 0).replaceAll("(R)", "").trim(); for (let q = m ? +m[1] : 1; q > 0; q--) u.weapons.push([LOCS[where(f[at])], nm, low.includes("(r)")]); } }
      else if (loc && s && i < 0) { (u.crits[loc] = u.crits[loc] || []).push(s); if (/jump jet|jumpjet/.test(low) && !u.jets.includes(loc)) u.jets.push(loc); }
    }
    return u;
  }
  const kindOf = (name) => { const n = name.toLowerCase(), any = (...l) => l.some((k) => n.includes(k));
    return any("lrm", "srm", "mrm", "streak", "atm", "mml", "rocket", "thunderbolt") ? "missile" : any("ac/", "autocannon", "ppc", "gauss", "large laser", "lb ", "ultra", "rotary", "rifle") ? "gun" : "small"; };

  // ---- the looks a name rolls: this object is the whole recipe
  const plansFor = (config) => (/quad/i.test(config) ? ["pod", "box_body", "shell"] : ["humanoid", "pod", "hood", "turret", "shell"]);
  function look(u, body) {                                                      // body: this body type in place of the rolled one (the warbook's menu)
    const ch = u.chassis, cfg = u.config.toLowerCase(), m = (Math.min(100, Math.max(20, u.mass)) - 20) / 80, quad = cfg.includes("quad"), plan = body || pick(ch, "plan", quad ? ["pod", "pod", "box_body"] : O.plan), v = { ...B.rest, plan, quad, tripod: cfg.includes("tripod"), m };
    v.bird = key(ch, "legs") % 100 < (plan === "humanoid" ? 25 : 55);
    v.body = pick(ch, "body", O.body[plan]); v.head = pick(ch, "head", O.head[plan]);
    for (const q of ["foot", "thigh", "shin", "upper_arm", "hips", "gun", "hand", "pad"]) v[q] = pick(ch, q, O[q]);
    v.kit = pick(ch, "kit", plan === "humanoid" ? O.kit : O.kit_low.filter((k) => k !== "pads" || !quad));
    if (cfg === "lam") v.kit = "fins";
    v.hip_y = { humanoid: 5.2, pod: 5.9, hood: 6.2, turret: 5.3, box_body: 5.6, shell: 7.6 }[plan] - 0.5 * m + vary(ch, "hip", 0.3);
    v.hw = { humanoid: 1.25, pod: 1.05, hood: 1.9, turret: 1.55, box_body: 1.2, shell: 2.6 }[plan] + 0.75 * m + vary(ch, "width", 0.22);
    v.deep = { humanoid: 0.8, pod: 2.0, hood: 1.9, turret: 1.5, box_body: 2.3, shell: 2.8 }[plan] + 0.45 * m + vary(ch, "depth", 0.15);
    v.leg = 0.36 + 0.36 * m + vary(ch, "leg", 0.05); v.arm = 0.29 + 0.22 * m + vary(ch, "arm", 0.04); v.head_h = 1.15 - 0.15 * m + vary(ch, "head", 0.12);
    if (plan === "shell") Object.assign(v, B.shell);
    return v;
  }

  // ---- solids: a convex part is its points and its flat faces. A block's faces are found once; stretching, turning and mirroring keep them
  const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]], cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]], dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
  const facesOf = new WeakMap();
  function hull(p) {                                                             // every plane through three points with all the others on one side of it
    if (facesOf.has(p)) return facesOf.get(p);
    const out = [], n = p.length, twice = p.map((a, i) => p.findIndex((b) => Math.hypot(...sub(a, b)) < 1e-9) < i);      // (a mirrored block may list its middle points twice)
    for (let i = 0; i < n; i++) if (!twice[i]) for (let j = i + 1; j < n; j++) if (!twice[j]) for (let k = j + 1; k < n; k++) {
      if (twice[k]) continue;
      let q = cross(sub(p[j], p[i]), sub(p[k], p[i])); const l = Math.hypot(...q); if (l < 1e-9) continue; q = q.map((x) => x / l);
      let up = false, dn = false; const on = []; for (let t = 0; t < n && !(up && dn); t++) { const d = dot(q, sub(p[t], p[i])); if (d > 1e-5) up = true; else if (d < -1e-5) dn = true; else if (!twice[t]) on.push(t); }
      if (up && dn || on[0] !== i || out.some((f) => i in f.set && j in f.set && k in f.set)) continue;
      const c = [0, 1, 2].map((a) => on.reduce((s, t) => s + p[t][a], 0) / on.length), e = sub(p[on[0]], c), g = cross(q, e);
      let f = on.map((t) => [Math.atan2(dot(sub(p[t], c), g), dot(sub(p[t], c), e)), t]).sort((a, b) => a[0] - b[0]).map((x) => x[1]);
      f = f.filter((t, a) => { const u = p[f[(a + f.length - 1) % f.length]], w = p[f[(a + 1) % f.length]]; return Math.hypot(...cross(sub(p[t], u), sub(w, p[t]))) > 1e-7; });      // points in the middle of an edge
      out.push(Object.assign(f, { set: Object.fromEntries(on.map((t) => [t, 1])) }));
    }
    facesOf.set(p, out); return out;
  }
  class Part {
    constructor(name, pts, tone, asm, joint, role, count, faces) { Object.assign(this, { name, pts, tone, asm, joint, role: role || "", count: count || 1, faces }); }
    get planes() {                                                               // [nx, ny, nz, d]: inside is n.q <= d
      if (!this._p) { const c = this.mid; this._p = this.faces.map((f) => { let n = [0, 0, 0]; f.forEach((a, i) => { const p = this.pts[a], q = this.pts[f[(i + 1) % f.length]]; n = [n[0] + (p[1] - q[1]) * (p[2] + q[2]), n[1] + (p[2] - q[2]) * (p[0] + q[0]), n[2] + (p[0] - q[0]) * (p[1] + q[1])]; });
        const l = Math.hypot(...n) || 1; n = n.map((x) => x / l); if (dot(n, sub(this.pts[f[0]], c)) < 0) n = n.map((x) => -x); return [...n, dot(n, this.pts[f[0]])]; }); }
      return this._p;
    }
    get mid() { if (!this._m) this._m = [0, 1, 2].map((a) => this.pts.reduce((s, p) => s + p[a], 0) / this.pts.length); return this._m; }
    get lo() { if (!this._lo) this._lo = [0, 1, 2].map((a) => Math.min(...this.pts.map((p) => p[a]))); return this._lo; }
    get hi() { if (!this._hi) this._hi = [0, 1, 2].map((a) => Math.max(...this.pts.map((p) => p[a]))); return this._hi; }
    has(p, slack = 0) { for (const n of this.planes) if (n[0] * p[0] + n[1] * p[1] + n[2] * p[2] > n[3] - slack) return false; return true; }
    // how far it reaches along an axis through a point (sign 1 up, -1 down); null = the line misses it
    reach(axis, p, sign) { let hi = Infinity, lo = -Infinity; for (const n of this.planes) { const d = n[3] - (n[0] * p[0] + n[1] * p[1] + n[2] * p[2]) + n[axis] * p[axis], k = n[axis]; if (k > 1e-9) hi = Math.min(hi, d / k); else if (k < -1e-9) lo = Math.max(lo, d / k); else if (d < -1e-7) return null; } return lo >= hi - 1e-7 ? null : sign > 0 ? hi : lo; }
  }
  const turned = (p, c, deg) => { const a = deg * rad, y = p[1] - c[1], z = p[2] - c[2]; return [p[0], c[1] + y * Math.cos(a) - z * Math.sin(a), c[2] + y * Math.sin(a) + z * Math.cos(a)]; };
  const BOX = [["box", [], 0]]; for (const x of [-1, 1]) for (const y of [0, 1]) for (const z of [-1, 1]) BOX[0][1].push([x, y, z]);
  const place = (shape, lo, hi, c = [0, 0, 0], deg = 0, flip = false) => shape.map(([name, pts, tone]) => [name, pts.map(([x, y, z]) => turned([(lo[0] + hi[0]) / 2 + (flip ? -x : x) * (hi[0] - lo[0]) / 2, lo[1] + y * (hi[1] - lo[1]), (lo[2] + hi[2]) / 2 + z * (hi[2] - lo[2]) / 2], c, -deg)), tone, hull(pts)]);
  const limbs = {}, limb = (n) => { if (!limbs[n]) { const s = B.blocks.limb[n], ys = s.flatMap((q) => q[1].map((p) => p[1])), lo = Math.min(...ys), hi = Math.max(...ys); limbs[n] = s.map(([a, p, t]) => [a, p.map(([x, y, z]) => [x, (y - lo) / (hi - lo), z]), t]); } return limbs[n]; };

  class Build {
    constructor() { this.parts = []; this.piv = {}; this.solids = {}; }
    add(name, pts, tone, asm, joint, role, count, host, faces) { pts = pts.map((p) => p.map(r4)); const q = new Part(name, pts, tone, asm, joint, role, count, faces || hull(pts)); this.parts.push(q); if (host) (this.solids[host] = this.solids[host] || []).push(q); return q; }
    shape(preset, lo, hi, asm, joint, { c, deg, flip, host } = {}) { for (const [n, p, t, f] of place(preset, lo, hi, c, deg, flip)) this.add(n, p, t, asm, joint, n === "visor" || n === "canopy" ? "canopy" : null, 0, host, f); }
    box(name, lo, hi, tone, asm, joint, { role, count, c, deg, host } = {}) { for (const [, p, , f] of place(BOX, lo, hi, c, deg)) this.add(name, p, tone, asm, joint, role, count, host, f); }
    pin(name, a, b, r, asm, joint) { const ax = Math.abs(b[0] - a[0]) > Math.abs(b[1] - a[1]) ? 0 : 1; this.box(name, a.map((v, i) => Math.min(v, b[i]) - (i === ax ? 0 : r)), a.map((v, i) => Math.max(v, b[i]) + (i === ax ? 0 : r)), MID, asm, joint); }
    joint(name, c, up) { this.piv[name] = { centre: c.map(r4), parent: up || "pelvis" }; }
    topAt(host, x, z) { const ys = this.solids[host].map((q) => q.reach(1, [x, 0, z], 1)).filter((y) => y !== null); return ys.length ? Math.max(...ys) : null; }
  }

  // the front (sign 1) or back (-1) of some solids as a grid of depths, to find a FREE place for a weapon
  const STEP = 0.07;
  class Relief {
    constructor(host, cover, sign, steep = 0.17) {
      const v = host.flatMap((q) => q.pts), mn = (a) => Math.min(...v.map((p) => p[a])), mx = (a) => Math.max(...v.map((p) => p[a])), x0 = mn(0), x1 = mx(0), y0 = mn(1), y1 = mx(1);
      this.cx = Math.abs(x0 + x1) < 0.05 ? 0 : (x0 + x1) / 2; const k = Math.trunc(Math.max(x1 - this.cx, this.cx - x0) / STEP + 1e-6) + 1;
      this.x = Array.from({ length: 2 * k + 1 }, (_, i) => this.cx + (i - k) * STEP); this.y = Array.from({ length: Math.ceil((y1 - y0) / STEP - 1e-6) }, (_, i) => y0 + i * STEP); this.nx = this.x.length; this.ny = this.y.length; this.sign = sign;
      this.laid = new Uint8Array(this.nx * this.ny); this.z = this.depth(host); this.free = Uint8Array.from(this.z, (z) => (z > -Infinity ? 1 : 0));
      const z = Float64Array.from(this.z, (q) => (q > -Infinity ? q : 0)), bad = [];       // a step from one plate to another behind it is an edge: nothing is laid across it
      for (let i = 0; i < this.nx; i++) for (let j = 0; j < this.ny; j++) { const a = i * this.ny + j; if (i + 1 < this.nx && Math.abs(z[a + this.ny] - z[a]) > steep || j + 1 < this.ny && Math.abs(z[a + 1] - z[a]) > steep) bad.push(a); }
      for (const a of bad) this.free[a] = 0;
      if (cover.length) { const c = this.depth(cover); for (let a = 0; a < c.length; a++) if (c[a] > this.z[a] - 0.02) this.free[a] = 0; }
    }
    depth(solids) { const out = new Float64Array(this.nx * this.ny).fill(-Infinity);
      for (const q of solids) this.x.forEach((x, i) => { if (x < q.lo[0] - 1e-6 || x > q.hi[0] + 1e-6) return; this.y.forEach((y, j) => { if (y < q.lo[1] - 1e-6 || y > q.hi[1] + 1e-6) return; const z = q.reach(2, [x, y, 0], this.sign); if (z !== null) out[i * this.ny + j] = Math.max(out[i * this.ny + j], Math.round(z * this.sign * 1e6) / 1e6); }); });
      return out; }
    take(x, y, w, h) { this.x.forEach((a, i) => { if (Math.abs(a - x) < w + STEP) this.y.forEach((b, j) => { if (Math.abs(b - y) < h + STEP) { this.free[i * this.ny + j] = 0; this.laid[i * this.ny + j] = 1; } }); }); }
    tip() { let a = 0; for (let i = 1; i < this.z.length; i++) if (this.z[i] > this.z[a]) a = i; return [this.x[Math.floor(a / this.ny)], this.y[a % this.ny], this.z[a], this.z[a], 0.36]; }      // the outermost point, for something small: the last resort on a body too thin for any flat place
    seat(x, y, w, h, side = 0) {
      for (const scale of [1, 0.8, 0.62, 0.48, 0.36]) {
        const kw = Math.max(1, Math.ceil(w * scale / STEP)), kh = Math.max(1, Math.ceil(h * scale / STEP)); let best = null; if (2 * kw + 1 > this.nx || 2 * kh + 1 > this.ny) continue;
        for (let i = kw; i < this.nx - kw; i++) { if (side && !((this.x[i] - this.cx) * side > 0.04)) continue;
          next: for (let j = kh; j < this.ny - kh; j++) { let lo = Infinity, hi = -Infinity;
            for (let a = i - kw; a <= i + kw; a++) for (let b = j - kh; b <= j + kh; b++) { const q = a * this.ny + b; if (!this.free[q]) continue next; const z = this.z[q]; if (z < lo) lo = z; if (z > hi) hi = z; }
            if (!(hi - lo < 0.42)) continue; const cost = Math.round((Math.hypot(this.x[i] - x, this.y[j] - y) + 1.2 * (hi - lo)) * 1e6) / 1e6; if (!best || cost < best[0]) best = [cost, this.x[i], this.y[j], lo, hi]; } }
        if (best) { this.take(best[1], best[2], w * scale, h * scale); return [...best.slice(1), scale]; }
      }
      return null;
    }
  }

  function tripodLegs(b, v, lw, hy, ay, fh) {
    const by = ay + (hy - ay) * 0.56, hip = [0, hy, 1.45], bend = [0, by, 1.6], knee = [0, by, 3.15 + 0.5 * v.m], ankle = [0, ay, 3.3 + 0.6 * v.m], F = B.blocks;
    for (const [sd, turn] of [["C", 0], ["L", 120], ["R", -120]]) {
      const asm = "leg_" + sd, first = b.parts.length, a = turn * rad, to = (p) => [p[0] * Math.cos(a) + p[2] * Math.sin(a), p[1], p[2] * Math.cos(a) - p[0] * Math.sin(a)];
      b.joint("hip_" + sd, to(hip)); b.joint("knee_" + sd, to(knee), "hip_" + sd); b.joint("ankle_" + sd, to(ankle), "knee_" + sd);
      b.box("beam", [-0.32, hy - 0.22, 0], [0.32, hy + 0.3, hip[2] + 0.1], MID, "pelvis", null);
      for (const [block, j, c, d, w, pad] of [[v.thigh, "hip_", hip, bend, lw, [0.4, lw * 0.8]], ["straight", "hip_", bend, knee, lw * 0.78, [0.1, lw * 0.5]], [v.shin, "knee_", knee, ankle, lw * 1.04, [lw * 0.9, -0.1]]]) {
        const ln = Math.hypot(...sub(c, d)), deg = Math.atan2(d[2] - c[2], c[1] - d[1]) / rad;
        b.shape(limb(block), [-w, c[1] - ln - pad[1], c[2] - w * 1.12], [w, c[1] + pad[0], c[2] + w * 1.12], asm, j + sd, { c, deg, flip: sd === "R" }); }
      b.pin("knee_axle", [-lw * 1.12, knee[1], knee[2]], [lw * 1.12, knee[1], knee[2]], lw * 0.5, asm, "knee_" + sd); b.pin("ankle_ball", [0, ay - 0.35, ankle[2]], [0, ay + 0.42, ankle[2]], lw * 0.42, asm, "ankle_" + sd);
      const wide = 1.35 * lw, ln = 1.5 * (lw + 0.28); b.shape(F.foot[v.foot], [-wide, 0, ankle[2] - ln * 0.8], [wide, fh, ankle[2] + ln], asm, "ankle_" + sd);
      for (let i = first; i < b.parts.length; i++) { const q = b.parts[i]; b.parts[i] = new Part(q.name, q.pts.map((p) => to(p).map(r4)), q.tone, q.asm, q.joint, q.role, q.count, q.faces); }
      b.solids["shin" + sd] = b.parts.slice(first).filter((q) => q.joint === "knee_" + sd);
    }
  }

  const cmp = (a, b) => { for (let i = 0; i < a.length; i++) if (a[i] !== b[i]) return a[i] < b[i] ? -1 : 1; return 0; }, ORDER = { gun: 0, missile: 1, small: 2 };
  // the 'Mech of a unit; v = its looks (a person's own recipe), else what its name rolls
  function build(u, v) {
    v = v || look(u); const b = new Build(), F = B.blocks, crown = 10 - (v.plan === "humanoid" ? v.head_h - 0.14 : v.plan === "pod" || v.plan === "box_body" ? 0.35 : 0), hy = Math.min(v.hip_y, crown - 1.54), hw = v.hw, dp = v.deep, aw = v.arm, m = v.m; let lw = v.leg;
    const roomy = v.plan === "humanoid" || v.plan === "turret", hipX = Math.max(lw + 0.22, hw * (roomy ? 0.58 : 0.8)) * v.stance, waist = hy + 0.62, inner = Math.max(0.3, hipX - lw + 0.12);
    b.joint("waist_turn", [0, waist, 0]); b.shape(F.hips[v.hips], [-inner, hy - 0.42, -0.62 - 0.2 * m], [inner, waist - 0.08, 0.62 + 0.2 * m], "pelvis", null);
    let legs = [["L", 1, 0], ["R", -1, 0]]; const still = v.quad || v.tripod, back = still ? 0 : v.hip_z, up = still ? 0 : v.hip_up, fore = still ? 0 : v.foot_z, topY = hy + up;
    if (back || up) b.box("beam", [-0.4, hy - 0.2, Math.min(back - 0.3, -0.3)], [0.4, topY + 0.25, Math.max(back + 0.3, 0.3)], MID, "pelvis", null);
    if (v.quad) { const reach = Math.max(dp * 0.68, 1.1 + 1.5 * (lw * 0.82 + 0.28)); legs = [["FL", 1, reach], ["FR", -1, reach], ["RL", 1, -reach], ["RR", -1, -reach]]; lw *= 0.82; b.box("beam", [-0.4, hy - 0.2, -reach - 0.3], [0.4, hy + 0.3, reach + 0.3], MID, "pelvis", null); }
    else if (v.tripod) legs = [];
    const fh = 0.72 + 0.3 * m, ay = fh + 0.06; if (v.tripod) tripodLegs(b, v, lw * 0.9, hy, ay, fh);
    for (const [sd, sx, at] of legs) {
      const asm = "leg_" + (sd.length === 1 ? sd : sx > 0 ? "L" : "R"), x = sx * hipX, hz = at + back, az = at + (v.bird ? 0.15 : -0.05) + fore, kz = at + (v.bird ? -0.85 : 0.14) + (back + fore) / 2 + v.knee_z, hip = [x, topY, hz], knee = [x, ay + (topY - ay) * ((v.bird ? 0.5 : 0.48) + v.knee_h), kz], ankle = [x, ay, az];
      b.joint("hip_" + sd, hip); b.joint("knee_" + sd, knee, "hip_" + sd); b.joint("ankle_" + sd, ankle, "knee_" + sd); b.pin("hip_axle", [0, topY, hz], [x, topY, hz], 0.22, "pelvis", null);
      for (const [slot, j, c, d, w, pad] of [["thigh", "hip_", hip, knee, lw, [0.36, 0.16]], ["shin", "knee_", knee, ankle, lw * 1.04, [0.12, -0.1]]]) {
        const ln = Math.hypot(...sub(c, d)), deg = Math.atan2(d[2] - c[2], c[1] - d[1]) / rad;
        b.shape(limb(v[slot]), [x - w, c[1] - ln - pad[1], c[2] - w * 1.12], [x + w, c[1] + pad[0], c[2] + w * 1.12], asm, j + sd, { c, deg, flip: sx < 0, host: slot + sd }); }
      b.pin("knee_axle", [x - lw * 1.12, knee[1], knee[2]], [x + lw * 1.12, knee[1], knee[2]], lw * 0.5, asm, "knee_" + sd); b.pin("ankle_ball", [x, ay - 0.35, az], [x, ay + 0.42, az], lw * 0.42, asm, "ankle_" + sd);
      const wide = Math.min(({ three_toe: 1.6, ski: 1.35, dome: 1.4, block: 1.35 }[v.foot] || 1.22) * lw * v.foot_size, hipX - 0.04), ln = (v.foot === "dome" || v.foot === "block" ? 1.5 : 1.75) * (lw + 0.28) * v.foot_size;
      if (v.sig === "kneecaps") b.shape(F.extra.kneecap, [x - lw * 0.9, knee[1] - 0.5, knee[2] + lw * 0.45], [x + lw * 0.9, knee[1] + 0.5, knee[2] + lw * 1.5], asm, "knee_" + sd);
      b.shape(F.foot[v.foot], [x - wide, 0, az - ln * (v.foot === "three_toe" ? 0.95 : 0.72)], [x + wide, fh, az + ln], asm, "ankle_" + sd, { flip: sx < 0 });
    }
    // the body and the head
    const W = "waist_turn", hh = v.head_h; let low = waist + 0.02, top = crown;
    const hood = v.plan === "hood"; if (v.quad) top = Math.min(top, low + 2.6 + 0.4 * m); const down = Math.max(0, top - low - Math.max(0.9, (top - low) * v.body_h)); top -= down;      // pressed flat from above, down onto the hips
   
    b.shape(F.body[v.body], [-hw, low, -dp * (hood ? 0.95 : 1)], [hw, top, dp * (hood ? 1.1 : 1)], "torso", W, { host: "body" }); b.pin("waist_post", [0, waist - 0.5, 0], [0, low + 0.58, 0], 0.5, "torso", W);
    const head = F.head[v.head], H = top - low;
    if (v.plan === "humanoid") { const w = hh * 0.52; b.joint("neck", [0, top, 0], W); b.pin("neck_post", [0, top - 0.5, 0], [0, top + 0.4, 0], 0.24, "torso", W); b.shape(head, [-w, top - 0.02, -w * 1.05], [w, 10 - down, w * 1.15], "head", "neck", { host: "head" }); }
    else if (v.plan === "turret") b.shape(head, [-hw * 0.62, low + H * 0.7, dp * 0.2], [hw * 0.62, low + H * 0.84, dp * 1.02], "head", W, { host: "head" });
    else if (hood) { b.box("core", [-hw * 0.45, low, -dp * 0.7], [hw * 0.45, low + H * 0.6, dp * 0.1], MID, "torso", W, { host: "body" }); b.shape(head, [-hw * 0.36, low + 0.16, -0.1], [hw * 0.36, low + H * 0.5, dp * 0.95], "head", W, { host: "head" }); }
    else if (v.plan === "shell") { const y0 = low + H * 0.4, y1 = low + H * 0.55, zs = b.solids.body.map((q) => q.reach(2, [0, y0, 0], 1)).filter((z) => z !== null), z1 = (zs.length ? Math.max(...zs) : dp * 0.8) + 0.12; b.shape(head, [-hw * 0.32, y0, z1 - 1.15], [hw * 0.32, y1, z1], "head", W, { host: "head" }); }
    else if (v.plan === "pod") b.shape(head, [-hw * 0.42, top - 0.32, -dp * 0.1], [hw * 0.42, top + 0.34, dp * 0.62], "head", W, { host: "head" });
    else { const y0 = low + H * 0.42, y1 = low + H * 0.95; let z0 = dp * 0.85; for (const y of [y0 + 0.2, (y0 + y1) / 2]) for (const q of b.solids.body) { const z = q.reach(2, [0, y, 0], 1); if (z !== null) z0 = Math.min(z0, z - 0.25); } b.shape(head, [-0.55, y0, z0], [0.55, y1, z0 + 1.4], "head", W, { host: "head" }); }
    // the arms
    const rideR = 0.3 + 0.2 * m, ride = Math.max(hw * 0.62, (v.plan === "humanoid" ? hh * 0.68 : hw * 0.42) + rideR + 0.03), byLoc = new Map();
    for (const [loc, nm, rear] of u.weapons) { if (!byLoc.has(loc)) byLoc.set(loc, new Map()); const g = byLoc.get(loc), k = nm + "|" + rear; if (!g.has(k)) g.set(k, { nm, rear, n: 0 }); g.get(k).n++; }
    const sy = Math.max(low - 0.1, low + H * (v.plan === "humanoid" ? 0.74 : v.plan === "shell" ? 0.3 : 0.6) + v.shoulder), sz = (v.plan === "pod" || hood ? -dp * 0.2 : 0) + v.shoulder_z;
    if (!v.quad && (v.shoulder || v.shoulder_z || v.tilt)) { b.box("shoulder_axle", [-0.3, Math.min(sy, low + 0.45) - 0.15, Math.min(sz, 0) - 0.15], [0.3, Math.max(sy, low + 0.45) + 0.15, Math.max(sz, 0) + 0.15], MID, "torso", W); b.pin("shoulder_axle", [-hw * 0.3, sy, sz], [hw * 0.3, sy, sz], 0.25, "torso", W); }
    for (const [sd, sx] of v.quad ? [] : [["L", 1], ["R", -1]]) {
      const loc = sd + "A", asm = "arm_" + sd, guns = [...(byLoc.get(loc) || new Map()).values()].sort((p, q) => cmp([ORDER[kindOf(p.nm)], p.nm], [ORDER[kindOf(q.nm)], q.nm])); byLoc.delete(loc);
      const crits = u.crits[loc] || [], hand = crits.includes("Hand Actuator"), kind = guns.length ? kindOf(guns[0].nm) : null, isGun = (e) => O.gun.includes(e);
      const end = hand || !(guns.length || crits.length) ? v.hand : kind === "gun" ? v.gun : kind === "missile" ? "rack" : "sleeve", fw = aw * (end !== "gun" && (O.gun.slice(0, -1).includes(end) || end === "rack") ? 1.25 : 1.1) * v.hand_size, hangs = !isGun(end) && end !== "rack" && v.lift < 20;
      let x = hw + aw + 0.1; if (v.plan !== "humanoid" && hangs) x = Math.max(x, hipX + lw * 1.04 + fw * (end === "hand" ? 1.4 : 1) + 0.04);
      if ((v.plan === "humanoid" || v.plan === "pod") && v.kit !== "fins") x = Math.max(x, ride + rideR + aw * 1.08);
      x = (x + v.arms_out) * sx;
      const sh = [x, sy, sz], el = [x, sy - (1.45 + 0.2 * (1 - m)) * v.arm_len, sz - 0.12], deg = (isGun(end) || end === "rack" ? 90 : 38) + v.lift, ln = (isGun(end) ? 2.3 : end === "rack" ? 1.7 : 1.75) * v.arm_len * v.fore_len, j = "elbow_" + sd, S = "shoulder_" + sd;
      b.joint(S, sh, W); b.joint(j, el, S); b.pin("shoulder_axle", [sx * hw * 0.3, sh[1], sh[2]], sh, 0.25, "torso", W);
      b.shape(limb(v.upper_arm), [x - aw, el[1] - 0.1, sh[2] - aw * 1.15], [x + aw, sy + 0.42, sh[2] + aw * 1.15], asm, S, { c: sh, flip: sx < 0 });
      if (v.kit === "pads") { const p = x - sx * aw * 1.08, q = x + sx * aw * 1.6; b.shape(F.extra[v.pad], [Math.min(p, q), sy - 0.3, sh[2] - aw * 1.65], [Math.max(p, q), sy + 0.56, sh[2] + aw * 1.65], asm, S, { flip: sx < 0 }); }
      b.pin("elbow_axle", [x - aw * 0.9, el[1], el[2]], [x + aw * 0.9, el[1], el[2]], aw * 0.6, asm, j);
      const lo = [x - fw, el[1] - ln, el[2] - fw], hi = [x + fw, el[1] + aw * 0.7, el[2] + fw], role = (g) => "weapon:" + loc + ":" + g.nm;
      if (end === "rack") { b.shape(F.forearm.hex_pod, lo, hi, asm, j, { c: el, deg, flip: sx < 0 }); const g = guns.shift(); b.box("weapon", [x - fw * 0.55, lo[1] - 0.03, el[2] - fw * 0.7], [x + fw * 0.55, lo[1] + 0.1, el[2] + fw * 0.7], DARK, asm, j, { role: role(g), count: g.n, c: el, deg }); }
      else for (const [n, p, t, f] of place(F.forearm[end], lo, hi, el, deg, sx < 0)) { if (n === "bore" && guns.length) { const g = guns.shift(); b.add("weapon", p, t, asm, j, role(g), g.n, null, f); } else b.add(n, p, t, asm, j, null, 0, null, f); }
      if (v.sig === "spikes") for (const dz of [-0.35, 0.35]) b.shape(F.extra.spike, [x - aw * 0.4, sy + 0.05, sh[2] + dz * aw - aw * 0.4], [x + aw * 0.4, sy + 1.25, sh[2] + dz * aw + aw * 0.4], asm, S);
      else if (["hatchet", "axe", "saw"].includes(v.sig) && sx < 0) { const e = turned([x, el[1] - ln * (O.more_hands.includes(end) ? 0.5 : 0.88), el[2]], el, -deg); b.shape(F.extra[v.sig === "axe" ? "axe_double" : v.sig], [x - aw * 0.4, e[1] - 2.4, e[2] - 0.75], [x + aw * 0.4, e[1] + 0.2, e[2] + 0.75], asm, j, { c: e, deg: 105 }); }
      else if (v.sig === "shield" && sx > 0) b.shape(F.extra.shield, [x - fw - 0.35, el[1] - ln * 1.05, el[2] - 0.95], [x + fw + 0.35, el[1] + 0.95, el[2] + 0.95], asm, j, { c: el, deg });
      const out4 = Array(4).fill(fw / Math.max(1, v.hand_size) - Math.max(0, aw - 0.55) * 0.9);                                              // the others lie along the forearm, outside first, then on top, then below
      guns.forEach((g, i) => { const r = { gun: 0.17, missile: 0.2, small: 0.1 }[kindOf(g.nm)] * (0.8 + 0.4 * m), out = out4[i % 4] + r * 0.5; out4[i % 4] = out + r;
        const [ox, oz] = [[sx * out, fw * 0.35], [0, out], [sx * out, -fw * 0.45], [0, -out]][i % 4], y1 = el[1] - 0.15, y0 = el[1] - ln * (O.hands.includes(end) ? 0.72 : 0.9), at = { c: el, deg };
        b.box("gun_tube", [x + ox - r, y0, el[2] + oz - r], [x + ox + r, y1, el[2] + oz + r], MID, asm, j, at);
        b.box("weapon", [x + ox - r * 0.65, y0 - 0.05, el[2] + oz - r * 0.65], [x + ox + r * 0.65, y0 + 0.1, el[2] + oz + r * 0.65], DARK, asm, j, { ...at, role: role(g), count: g.n }); });
    }
    // what stands on the body first; the weapons then look for a free place
    const rank = (g) => [g.rear ? 1 : 0, ORDER[kindOf(g.nm)], g.nm], sorted = (loc) => [...(byLoc.get(loc) || new Map()).values()].sort((p, q) => cmp(rank(p), rank(q))); let cover = b.parts.filter((q) => q.name === "shoulder_axle");
    for (const [loc, side] of [["LT", 1], ["RT", -1]]) {
      const g = sorted(loc).find((q) => kindOf(q.nm) === "gun" && !q.rear); if (!g || !["humanoid", "pod"].includes(v.plan) || v.kit === "fins" || v.quad) continue;
      const rest = b.topAt("body", side * (ride - rideR * 0.6), 0); if (rest === null) continue;
      byLoc.get(loc).delete(g.nm + "|" + g.rear); const r = rideR, first = b.parts.length, gx = side * ride, gy = Math.min(top, rest) - r * 0.3, fore = Math.max(1.3, dp + 0.35);
      b.shape(F.extra.gun_box, [gx - r, gy - r, -Math.max(1, dp * 0.8)], [gx + r, gy + r, fore], "torso", W); b.box("weapon", [gx - r * 0.55, gy - r * 0.55, fore - 0.1], [gx + r * 0.55, gy + r * 0.55, fore + 0.03], DARK, "torso", W, { role: "weapon:" + loc + ":" + g.nm, count: g.n });
      cover = cover.concat(b.parts.slice(first)); }
    const first = b.parts.length;
    if (v.kit === "fins") for (const sx of [1, -1]) { const x0 = sx * hw * 0.55, y0 = low + H * 0.62, up = H * 0.38; b.add("fin", [[-0.05, 0, -0.2], [0.08, 0, -0.2], [-0.05, 0, -dp - 0.3], [0.08, 0, -dp - 0.3], [0.55, up + 0.75, -dp - 0.5], [0.62, up + 0.7, -dp - 0.5], [0.55, up + 0.75, -dp * 0.5 - 0.4], [0.62, up + 0.7, -dp * 0.5 - 0.4]].map(([dx, dy, z]) => [x0 + sx * dx, y0 + dy, z]), PALE, "torso", W); }
    else if (v.kit === "ears") { const w = hh * 0.52, y = top + hh * 0.42; b.box("ear", [-w * 1.3, y - 0.2, -0.24], [w * 1.3, y + 0.2, 0.2], MID, "head", "neck"); }
    else if (v.kit === "crest") b.shape(F.extra.crest, [-0.11, 9.7 - down, -0.55], [0.11, 10.35 - down, 0.45], "head", "neck");
    else if (v.kit === "pack") { const zs = [...new Relief(b.solids.body, [], -1).z].filter((z) => z > -Infinity).sort((p, q) => p - q), n = zs.length, z = -(n % 2 ? zs[(n - 1) / 2] : (zs[n / 2 - 1] + zs[n / 2]) / 2); b.box("pack", [-hw * 0.5, low + H * 0.35, z - 0.42], [hw * 0.5, low + H * 0.92, z + 0.5], MID, "torso", W, { host: "body" }); }
    else if (v.kit === "antenna") { const x = hw * 0.4 * (key(u.chassis, "antenna side") % 2 ? 1 : -1), blocked = (ax, az) => cover.concat(b.solids.head).some((q) => [-0.05, 0.05].some((i) => [-0.05, 0.05].some((k) => q.reach(1, [ax + i, 0, az + k], 1) !== null)));
      for (const [ax, az] of [[x, -0.3], [-x, -0.3], [x, -dp * 0.55], [-x, -dp * 0.55], [0, -dp * 0.55], [0, -dp * 0.75]]) { const y = b.topAt("body", ax, az); if (y === null || blocked(ax, az)) continue; b.box("antenna", [ax - 0.035, y - 0.4, az - 0.035], [ax + 0.035, top + 1.15, az + 0.035], MID, "torso", W, { role: "antenna" }); break; } }
    if (v.sig === "wings") for (const sx of [1, -1]) { const p = []; for (const [wx, y, z] of [[hw * 0.35, low + H * 0.6, -dp * 0.5], [hw + 2.3, low + H * 0.85, -dp - 1.2]]) for (const wy of [y, y + 0.16]) for (const wz of [z, z - 0.9]) p.push([sx * wx, wy, wz]); b.add("wing", p, PALE, "torso", W); }
    else if (v.sig === "dish") { const dy = b.topAt("body", -hw * 0.5, -dp * 0.35) || b.topAt("body", 0, 0) || top, x = -hw * 0.5, z = -dp * 0.35; b.box("mast", [x - 0.08, dy - 0.45, z - 0.08], [x + 0.08, dy + 0.75, z + 0.08], MID, "torso", W); b.shape(F.extra.dish, [x - 0.75, dy + 0.3, z], [x + 0.75, dy + 1.7, z + 0.4], "torso", W); }
    if (v.kit !== "pack" || v.sig === "wings" || v.sig === "dish") cover = cover.concat(b.parts.slice(first).filter((q) => q.name !== "pack"));
    // jump jets, then the weapons
    const GLASS = ["visor", "canopy", "nose_hole", "mouth", "eye_rim", "pupil"], glass = b.solids.head.filter((q) => GLASS.includes(q.name)), skull = b.solids.head.filter((q) => !GLASS.includes(q.name)), maps = {};
    const relief = (host, sign) => (maps[host + sign] = maps[host + sign] || (host === "head" ? new Relief(skull, glass.concat(v.kit === "ears" || v.kit === "crest" ? cover : []), sign) : new Relief(b.solids[host], host === "body" ? cover.concat(b.solids.head) : [], sign)));
    const LEG = { LL: "L", RL: "R", FLL: "FL", FRL: "FR", RLL: "RL", RRL: "RR", CL: "C" }, atLeg = (g) => ["shin" + g, "leg_" + (g === "C" ? "C" : g.endsWith("R") ? "R" : "L"), "knee_" + g];
    for (const loc of [...u.jets].sort()) {
      const leg = LEG[loc]; let s = 0.16 + 0.08 * m, px, py, host, asm, j;
      if (leg) { const c = b.piv["knee_" + leg].centre, a = b.piv["ankle_" + leg].centre; px = c[0]; py = (c[1] + a[1]) / 2; [host, asm, j] = atLeg(leg); }
      else if (["LT", "RT", "CT"].includes(loc)) { px = { LT: 0.42, RT: -0.42, CT: 0 }[loc] * hw; py = low + H * 0.42; [host, asm, j] = ["body", "torso", W]; } else continue;
      const bare = () => new Relief(b.solids[host], [], -1, 9), got = relief(host, -1).seat(px, py, s * 1.3, s * 1.4, { LT: 1, RT: -1 }[loc] || 0) || bare().seat(px, py, s * 1.3, s * 1.4) || bare().tip();
      let z0, z1, f; [px, py, z0, z1, f] = got; s *= f; z0 = -z0; z1 = -z1;
      b.box("jet_pack", [px - s * 1.3, py - s * 1.4, z1 - 0.26], [px + s * 1.3, py + s * 1.4, z0 + 0.12], MID, asm, j); b.box("jet", [px - s, py - s * 1.4 - 0.08, z1 - 0.22], [px + s, py - s * 1.4 + 0.1, z1 - 0.02], DARK, asm, j, { role: "jumpjet:" + loc });
    }
    for (const loc of byLoc.keys()) {
      let leg = LEG[loc]; const side = { LT: 1, RT: -1 }[loc] || 0; if (v.quad && (leg === "L" || leg === "R")) leg = "R" + leg;
      const [host, asm, j] = leg ? atLeg(leg) : loc === "HD" && skull.length ? ["head", "head", v.plan === "humanoid" ? "neck" : W] : ["body", "torso", W];
      for (const g of sorted(loc)) {
        const kd = kindOf(g.nm), f = g.rear ? -1 : 1; let size = { gun: 0.2, missile: 0.27, small: 0.11 }[kd] * (0.85 + 0.4 * m), px, py;
        if (leg) { const c = b.piv["knee_" + leg].centre; px = c[0]; py = c[1] * 0.62 + 0.3; }
        else if (loc === "HD") { size = Math.min(size, 0.13); const ys = b.solids.head.flatMap((q) => q.pts.map((p) => p[1])), y0 = Math.min(...ys), y1 = Math.max(...ys); px = 0; py = skull.length ? y0 + (y1 - y0) * 0.2 : y0 - 0.2; }
        else { px = side * hw * 0.5; py = low + H * (side ? 0.62 : 0.36); }
        let hgt = size * (kd === "missile" ? 1.25 : 1), got = relief(host, f).seat(px, py, size, hgt, side) || (host === "head" ? relief("body", f).seat(px, py, size, hgt) : null);
        if (!got) { const k = host + f + "steep"; if (!maps[k]) { maps[k] = new Relief(b.solids[host], host === "body" ? cover.concat(b.solids.head) : [], f, 0.5); relief(host, f).laid.forEach((t, i) => { if (t) maps[k].free[i] = 0; }); } got = maps[k].seat(px, py, size, hgt) || new Relief(b.solids[host], [], f).seat(px, py, size, hgt) || new Relief(b.solids[host], [], f, 9).seat(px, py, size, hgt) || new Relief(b.solids[host], [], f).tip(); }
        let z0, z1, scale; [px, py, z0, z1, scale] = got; size *= scale; hgt *= scale; [z0, z1] = [f * (z0 - 0.06), f * (z1 + (kd !== "missile" ? 0.2 : 0.05))].sort((p, q) => p - q);
        b.box("weapon", [px - size, py - hgt, z0], [px + size, py + hgt, z1], DARK, asm, j, { role: "weapon:" + loc + ":" + g.nm, count: g.n });
      }
    }
    if (v.tilt || v.body_z) {                                                    // the finished top half, nose down and moved along; the arms move with it but hang as they did
      const mid = [0, (low + top) / 2, 0], on = (p) => [p[0], p[1], p[2] + v.body_z].map(r4);
      b.parts = b.parts.map((q) => { if (!q.joint || /^(pelvis|hip_|knee_|ankle_)/.test(q.joint) || q.name === "waist_post") return q; const t = (q.joint === W || q.joint === "neck") && q.name !== "shoulder_axle"; return new Part(q.name, q.pts.map((p) => on(t ? turned(p, mid, v.tilt) : p)), q.tone, q.asm, q.joint, q.role, q.count, q.faces); });
      for (const [k, p] of Object.entries(b.piv)) if (/^(shoulder_|elbow_|neck)/.test(k)) p.centre = on(k === "neck" ? turned(p.centre, mid, v.tilt) : p.centre);
    }
    return { unit: u.chassis, model: u.model, mass: u.mass, pivots: b.piv, parts: b.parts, recipe: v };
  }

  // ---- the board's pieces (tools/lowpoly_web.py `pieces_of`): the parts of each moving joint as triangles
  const MOVES = B.moves, UNIT = 2000, b64 = (a) => { const y = new Uint8Array(a.buffer, a.byteOffset, a.byteLength); let s = ""; for (let i = 0; i < y.length; i += 4096) s += String.fromCharCode(...y.subarray(i, i + 4096)); return btoa(s); };
  function pieces(mech) {
    const hind = (j) => (j && mech.pivots.hip_RL ? j.replace(/_R([LR])$/, "_$1") : j && mech.pivots.wrist_L ? j.replace(/^(shoulder|elbow|wrist)_/, (_, n) => ({ shoulder: "hip_F", elbow: "knee_F", wrist: "ankle_F" })[n]) : j), piv = {}, tris = {}, tones = {}; for (const [k, p] of Object.entries(mech.pivots)) piv[hind(k)] = { centre: p.centre, parent: mech.pivots.wrist_L && k.startsWith("shoulder_") ? "pelvis" : hind(p.parent) };
    const mover = (j) => { while (j && !MOVES.includes(j)) j = piv[j].parent; return j || "pelvis"; }; for (const k of MOVES) { tris[k] = []; tones[k] = []; }
    for (const s of mech.parts) { const k = mover(hind(s.joint)); for (const f of s.faces) for (let i = 1; i < f.length - 1; i++) { let a = s.pts[f[0]], b = s.pts[f[i]], d = s.pts[f[i + 1]]; const n = cross(sub(b, a), sub(d, a)); if (Math.hypot(...n) < 1e-9) continue; if (dot(n, sub(a, s.mid)) < 0) [b, d] = [d, b]; tris[k].push(...a, ...b, ...d); tones[k].push(Math.round(255 * (s.tone || 0.8))); } }
    return MOVES.filter((k) => k === "pelvis" || piv[k]).map((k) => { const c = piv[k] ? piv[k].centre : [0, 0, 0]; return [k, piv[k] ? mover(piv[k].parent) : null, c, b64(Int16Array.from(tris[k], (v, i) => Math.round((v - c[i % 3]) * UNIT))), b64(Uint8Array.from(tones[k]))]; });
  }
  const triangles = (mech) => mech.parts.reduce((s, p) => s + p.faces.reduce((t, f) => t + f.length - 2, 0), 0);

  // ---- which parts stand in each other (tools/lowpoly_clash.py), standing and in two strides with the torso turned: [[kind, part, part, how much, pose]]
  const JOINTS = /axle|post|ankle_ball|beam|joint|^core|mast/, FIXED = /^(fin|gun_box|weapon|pack|antenna|pad|ear|crest|jet|jet_pack|visor|canopy|head|rack|gun_tube|spike|dish|lamp|wing)/;
  function clashes(mech) {
    const piv = mech.pivots, groupOf = (j) => { while (j && !/waist_turn$|shoulder_|hip_/.test(j)) j = piv[j] ? piv[j].parent : null; return j || "pelvis"; }, out = new Map(), note = (kind, a, b, x, pose) => { const k = [kind, ...[a, b].sort()].join("|"); if (!out.has(k) || x > out.get(k)[3]) out.set(k, [kind, ...[a, b].sort(), x, pose]); };
    const body = mech.parts.filter((s) => !JOINTS.test(s.name)), grp = new Map(mech.parts.map((s) => [s, groupOf(s.joint)]));
    const label = (s) => { const g = grp.get(s), j = s.joint || ""; return s.role.startsWith("weapon") ? "weapon" : s.asm === "head" && !/^(ear|crest)/.test(s.name) ? "head" : FIXED.test(s.name) || s.name.startsWith("hip") ? s.name : g === "waist_turn" ? "body" : g === "pelvis" ? "hips" : g.startsWith("shoulder") ? "arm" : j.startsWith("ankle") ? "foot" : j.startsWith("knee") ? "shin" : "thigh"; };
    const names = new Map(body.map((s) => [s, label(s)])), vol = (s) => { if (s._v === undefined) { let n = 0; for (let i = 0; i < 343; i++) if (s.has([0, 1, 2].map((a) => s.lo[a] + ((Math.trunc(i / 7 ** a) % 7) + 0.5) / 7 * (s.hi[a] - s.lo[a])))) n++; s._v = Math.max(1e-6, n / 343 * [0, 1, 2].reduce((p, a) => p * (s.hi[a] - s.lo[a]), 1)); } return s._v; };
    const shared = (a, b) => { const lo = [0, 1, 2].map((i) => Math.max(a.lo[i], b.lo[i])), d = [0, 1, 2].map((i) => Math.min(a.hi[i], b.hi[i]) - lo[i]); if (d.some((x) => x <= 1e-3)) return 0; let n = 0; for (let i = 0; i < 343; i++) { const p = [0, 1, 2].map((k) => lo[k] + ((Math.trunc(i / 7 ** k) % 7) + 0.5) / 7 * d[k]); if (a.has(p) && b.has(p)) n++; } return n / 343 * d[0] * d[1] * d[2]; };
    const posed = (s, tw, st) => { const g = grp.get(s); if (!tw && !st || g === "pelvis") return s; let f;
      if (g === "waist_turn" || g.startsWith("shoulder_")) { const c = piv.waist_turn.centre, a = tw * rad; f = (p) => { const x = p[0] - c[0], z = p[2] - c[2]; return [c[0] + x * Math.cos(a) + z * Math.sin(a), p[1], c[2] - x * Math.sin(a) + z * Math.cos(a)]; }; }
      else if (!piv.hip_C) { const sd = { L: 1, R: -1, FL: -1, FR: 1, RL: 1, RR: -1 }[g.slice(4)], c = piv[g].centre; f = (p) => turned(p, c, -(g.length === 5 ? 30 : 12) * sd * st); } else return s;
      const q = new Part(s.name, s.pts.map(f), s.tone, s.asm, s.joint, s.role, s.count, s.faces); q._v = vol(s); return q; };
    for (const [pose, tw, st] of [["standing", 0, 0], ["stride", 60, 1], ["stride", -60, -1]]) { const now = body.map((s) => [posed(s, tw, st), grp.get(s), names.get(s)]);
      for (let i = 0; i < now.length; i++) for (let j = i + 1; j < now.length; j++) { const [a, ga, pa] = now[i], [b, gb, pb] = now[j]; if (ga === gb || a.lo.some((v, k) => v >= b.hi[k] || b.lo[k] >= a.hi[k])) continue; if (pa !== pb && /^(thigh|hips)$/.test(pa) && /^(thigh|hips)$/.test(pb)) continue;
        const x = shared(a, b), y = x / Math.min(vol(a), vol(b)); if (x > 0.02 && y > 0.06) note("THROUGH", pa, pb, y, pose); } }
    const pairs = ["gun_box|weapon", "gun_tube|weapon", "rack|weapon", "jet|jet_pack", "head|weapon", "crest|head", "ear|head", "gun_tube|rack"], seat = /^(body|pack|arm|shin|thigh|foot)$/;
    for (let i = 0; i < body.length; i++) for (let j = i + 1; j < body.length; j++) { const a = body[i], b = body[j], pa = names.get(a), pb = names.get(b); if (grp.get(a) !== grp.get(b) || pa === pb && pa !== "weapon" || seat.test(pa) || seat.test(pb) || pairs.includes([pa, pb].sort().join("|"))) continue; const x = shared(a, b), y = x / Math.min(vol(a), vol(b)); if (x > 0.002 && y > 0.06) note("CROWD", pa, pb, y, "standing"); }
    // a weapon's mouth or the glass inside another part, or right behind one
    for (const s of body) { const g = ["visor", "canopy", "glass"].includes(s.name); if (!s.role.startsWith("weapon") && !g) continue; const c = s.mid, others = mech.parts.filter((o) => o !== s && !(g && o.asm === "head") && !(!g && o.role.startsWith("weapon") && grp.get(o) === grp.get(s) && o.mid.every((v, i) => Math.abs(v - c[i]) < 1e-6))); let seen = 0;
      for (const n of s.planes) { if (n[2] <= 0.35 && g) continue; const q = s.pts.filter((p) => Math.abs(dot(p, n) - n[3]) < 1e-6), mid = [0, 1, 2].map((a) => q.reduce((t, p) => t + p[a], 0) / q.length); let bad = 0; for (const t of [0.02, 0.2, 0.5]) for (const p of q) { const at = mid.map((v, a) => v + (p[a] - v) * 0.6 + n[a] * t); if (others.some((o) => o.has(at, 1e-6))) bad++; } seen = Math.max(seen, 1 - bad / (3 * q.length)); }
      if (seen < 0.5) { const inside = others.find((o) => o.has(c)) || others.reduce((p, o) => (sub(o.mid, c).reduce((t, x) => t + Math.abs(x), 0) < sub(p.mid, c).reduce((t, x) => t + Math.abs(x), 0) ? o : p)); note("HIDDEN", g ? "glass" : "weapon", names.get(inside) || inside.name, 1 - seen, "standing"); } }
    return [...out.values()];
  }

  const api = { kit: { Part, hull, r4 }, tones: B.tones, variants: B.variants || {}, hull, parse, look, build, pieces, clashes, triangles, plansFor, plain, options: O, blocks: B.blocks, ready: B.ready, rest: B.rest, shell: B.shell, sigs: B.sigs, sliders: B.sliders, menus: B.menus };
  if (typeof module !== "undefined" && module.exports) module.exports = api; else window.MechBuild = api;
})();
