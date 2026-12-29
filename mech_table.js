// A DRAWN MODEL FROM ITS TABLE OF SIZES, in the browser: tools/lowpoly_sheet.py (`table`, `study`, `build`, `three_legs`) and tools/lowpoly_generic.py (`build`) together. The owner, 2026-12-25:
// "the warbook should be able to show the values used to make the models, and then be able to modify them." 
// The Python is the original: change both, then run `python -I tools/lowpoly_warbook.py check_tables`, which compares every kept model with what comes out here. PRIVATE.
(function () {
  "use strict";
  const M = typeof module !== "undefined" && module.exports ? require("./mech_build.js") : window.MechBuild, { Part, hull, r4 } = M.kit, F = M.blocks, { DARK, MID, PALE } = M.tones;
  const rad = Math.PI / 180, ASIDE = 10, SIDES = [["L", 1], ["R", -1]], copy = (x) => JSON.parse(JSON.stringify(x)), at = (ps) => [[0, 1, 2].map((i) => Math.min(...ps.map((p) => p[i]))), [0, 1, 2].map((i) => Math.max(...ps.map((p) => p[i])))];
  const corners = ([lo, hi]) => { const o = []; for (const x of [lo[0], hi[0]]) for (const y of [lo[1], hi[1]]) for (const z of [lo[2], hi[2]]) o.push([x, y, z]); return o; }, points = (b) => (b.length === 2 ? corners(b) : b);
  const turned = (p, c, deg) => { const a = deg * rad, y = p[1] - c[1], z = p[2] - c[2]; return [p[0], c[1] + y * Math.cos(a) - z * Math.sin(a), c[2] + y * Math.sin(a) + z * Math.cos(a)]; };

  // ---- the blocks: some have other corners in the drafts (six-sided drums) or on a tight budget; a missile rack is made to its name, rack_<face>_<rows>
  const circle = [...Array(8).keys()].map((k) => [Math.cos(Math.PI * (k + 0.5) / 4), 0.5 + 0.5 * Math.sin(Math.PI * (k + 0.5) / 4)]);
  const FACES = { square: [[-1, 0], [1, 0], [1, 1], [-1, 1]], hex: [[-1, 0.5], [-0.55, 1], [0.55, 1], [1, 0.5], [0.55, 0], [-0.55, 0]], round: circle, tri: [[-1, 0], [1, 0], [0.2, 1], [-0.2, 1]], trap: [[-1, 0], [1, 0], [1, 0.3], [0.6, 1], [-0.6, 1], [-1, 0.3]], pod: [[-1, 0], [1, 0], [1, 0.66], [0.6, 1], [-0.6, 1], [-1, 0.66]], vee: [[-0.6, 0], [0.6, 0], [1, 0.7], [1, 1], [-1, 1], [-1, 0.7]] };
  const RACK = new RegExp("^rack_(" + Object.keys(FACES).join("|") + ")_([0-9]{1,8})$"), racks = new Map();
  function rack(name, tube) {
    const key = name + tube; if (racks.has(key)) return racks.get(key);
    const [, face, rows] = RACK.exec(name), n = [...rows].map(Number), cw = 1.66 / Math.max(1, ...n), ch = 0.86 / n.length, [bx, by] = face === "pod" ? [0.7, 0.62] : [1, 1], out = [["rack", FACES[face].flatMap(([x, y]) => [[x * bx, y * by, -1], [x, y, 1]]), PALE]];
    n.forEach((k, i) => { for (let j = 0; j < k; j++) { const x = (j - (k - 1) / 2) * cw, y = 0.93 - (i + 0.5) * ch; out.push(["tube_mouth", [...Array(tube).keys()].map((q) => [x + 0.4 * cw * Math.cos(2 * Math.PI * (q + 0.5) / tube), y + 0.4 * ch * Math.sin(2 * Math.PI * (q + 0.5) / tube), 1.04]).concat([[x, y, 0.8]]), DARK]); } });
    racks.set(key, out); return out;
  }
  function block(kind, name, how) {
    if (kind === "extra" && RACK.test(name)) return rack(name, how.tube);
    const lib = name.startsWith("leg_") ? "limb" : name.startsWith("foot_") ? "foot" : { thigh: "limb", shin: "limb", upper_arm: "limb", forearm_L: "forearm", forearm_R: "forearm" }[kind] || kind, n = name.replace(/^(leg|foot)_/, ""), other = M.variants[how.round + "_" + how.tube];
    const b = (!how.fingers && M.variants.no_fingers?.[lib]?.[n]) || (other && other[lib] && other[lib][n]) || F[lib][n]; if (!b) throw new Error("no block " + lib + " " + n);
    return b;
  }
  const known = (kind, name) => { try { return typeof name === "string" && !!block(kind, name, { round: 8, tube: 6, fingers: true }); } catch (e) { return false; } };

  // ---- the table as the builder reads it: a four-legged one's front legs stand in the arms' slots, a three-legged one's leg is built aside
  function read(raw) {
    const t = copy(raw), J = t.joints; t.no_joint = t.no_joint || []; t.arm_guns = t.arm_guns || {}; t.rods = t.rods || [];
    if (t.quad) { const f = t.forms; f.forearm_L = f.forearm_R = "leg_" + f.front_shin; f.upper_arm = f.front_thigh; t.limbs.upper_arm = t.limbs.front_thigh; t.limbs.forearm = t.limbs.front_shin;
      const order = {}; for (const k in J) if (!k.startsWith("front_")) order[k] = J[k]; for (const [a, b] of [["shoulder", "front_hip"], ["elbow", "front_knee"], ["wrist", "front_ankle"]]) order[a] = J[b]; t.joints = order;
      t.extras = [["front_foot", "foot_" + f.front_foot, t.boxes.front_foot, "arm", "wrist", null, "both"], ...t.extras]; }
    if (t.tripod) { for (const k of ["hip", "bend", "knee", "ankle"]) t.joints[k][0] += ASIDE; for (const b of [t.boxes.foot, ...t.extras.filter((e) => e[3] === "leg").map((e) => e[2])]) for (const p of b) p[0] += ASIDE; t.no_joint = [...t.no_joint, "hip"]; }
    return t;
  }
  // a plain box for every slot and part, and the joints
  function study(t) {
    const J = t.joints, parts = [], piv = {}, UP = { elbow: "shoulder_", knee: "hip_", ankle: "knee_", bend: "hip_", wrist: "elbow_" };
    for (const k of Object.keys(J).filter((k) => !/_[LR]$/.test(k))) for (const [sd, sx] of /^(shoulder|elbow|wrist|hip|bend|knee|ankle)$/.test(k) ? [["_L", 1], ["_R", -1]] : [["", 1]]) { const c = J[k + sd] || J[k]; piv[k + sd] = { centre: [c[0] * sx, c[1], c[2]], parent: UP[k] ? UP[k] + sd[1] : k === "neck" || k === "shoulder" ? "waist_turn" : "pelvis" }; }
    for (const [n, up] of [["neck_nod", "neck"], ["ankle_out_L", "ankle_L"], ["ankle_out_R", "ankle_R"]]) piv[n] = { centre: piv[up].centre, parent: up };
    const add = (id, pts, asm, joint, role, sx = 1) => parts.push({ id, pts: pts.map(([x, y, z]) => [x * sx, y, z]), asm, joint: joint || null, role: role || "" });
    const limb = (a, b, [w, d, up, down]) => { const ln = Math.hypot(...a.map((v, i) => v - b[i])), deg = Math.atan2(b[2] - a[2], a[1] - b[1]) / rad; return corners([[a[0] - w, a[1] - ln - down, a[2] - d], [a[0] + w, a[1] + up, a[2] + d]]).map((p) => turned(p, a, -deg)); };
    const fixed = (j) => j === "waist_turn" || j === "neck_nod", still = (a) => a === "torso" || a === "head", two = (e) => !e[6] || e[6] === "both";
    for (const [sd, sx] of SIDES) {
      for (const [slot, a, b, asm] of [["thigh", "hip", "knee", "leg"], ["shin", "knee", "ankle", "leg"], ["upper_arm", "shoulder", "elbow", "arm"]]) add(slot + "_" + sd, limb(J[slot === "thigh" && J.bend ? "bend" : a], J[b], t.limbs[slot]), asm + "_" + sd, a + "_" + sd, "", sx);
      add("foot_" + sd, corners(t.boxes.foot), "leg_" + sd, "ankle_out_" + sd, "", sx);
      if (t.quad) add("forearm_" + sd, limb(J.elbow, J.wrist, t.limbs.forearm), "arm_" + sd, "elbow_" + sd, "", sx);
      else { const [w, d, back, ln] = t.forearms[sd], e = J["elbow_" + sd] || J.elbow; add("forearm_" + sd, corners([[e[0] - w, e[1] - d, e[2] - back], [e[0] + w, e[1] + d, e[2] + ln]]), "arm_" + sd, "elbow_" + sd, t.arm_guns[sd], sx); }
      for (const e of t.extras) if (two(e)) add(e[0] + "_" + sd, points(e[2]), still(e[3]) ? e[3] : e[3] + "_" + sd, fixed(e[4]) ? e[4] : e[4] + "_" + sd, e[5] && sd === "R" ? e[5].replaceAll("weapon:L", "weapon:R") : e[5], sx);
    }
    for (const e of t.extras) if (!two(e)) { const mid = e[6] === "C"; add(e[0] + "_" + e[6], points(e[2]), mid || still(e[3]) ? e[3] : e[3] + "_" + e[6], mid || fixed(e[4]) ? e[4] : e[4] + "_" + e[6], e[5]); }
    add("hips", corners(t.boxes.hips), "pelvis"); add("body", corners(t.boxes.body), "torso", "waist_turn"); add("head", corners(t.boxes.head), "head", "neck_nod");
    for (const [n, b, asm, j, role] of t.marks) add(n, corners(b), asm, j, role || (t.measured_from.startsWith("draft") ? "mouth:" + n : ""));
    t.rods.forEach(([a, b], i) => add("rod_" + i, [a, b].flatMap((p) => [-0.03, 0.03].flatMap((dx) => [-0.04, 0.04].map((dz) => [p[0] + dx, p[1], p[2] + dz]))), "head", "neck_nod", "antenna"));
    return { piv, raw: parts };
  }

  const BONE = { foot: ["ankle_out", null, "leg"], shin: ["knee", "ankle", "leg"], thigh: ["hip", "knee", "leg"], hips: [null, null, "pelvis"], body: ["waist_turn", null, "torso"], head: ["neck_nod", null, "head"], upper_arm: ["shoulder", "elbow", "arm"], forearm_L: ["elbow", "wrist", "arm"], forearm_R: ["elbow", "wrist", "arm"] };
  function build(rawTable, how) {
    const t = read(rawTable), { piv, raw } = study(t), hidden = [...how.no_joint, ...(t.tripod ? ["hip"] : [])], parts = [], carried = [], none = t.no_upper_arm || "";
    const extras = [...t.extras.map((e) => ({ form: e[1], pre: e[0], both: !e[6] || e[6] === "both", turn: e[7] })), ...t.rods.map((_, i) => ({ form: "fin", pre: "rod_" + i })), ...t.marks.filter((m) => /(tube|pack)$/.test(m[0])).map((m) => ({ form: "box", pre: m[0] }))];
    const skip = [...t.extras.map((e) => e[0]), ...t.marks.map((m) => m[0]), "rod_"], slots = {};
    for (const k in BONE) { if (t.no_arms && /arm/.test(k)) continue; const id = /^(foot|shin|thigh|upper_arm)$/.test(k) ? k + "_L" : k, s = raw.find((q) => q.id === id); if (s && !skip.some((p) => id.startsWith(p))) slots[k] = s.pts; }
    const racked = extras.filter((e) => e.form.startsWith("rack")).map((e) => e.pre + "_"), guns = {}; for (const sd of ["L", "R"]) guns[sd] = (raw.find((p) => p.role.startsWith("weapon:" + sd + "A:") && !racked.some((r) => p.id.startsWith(r))) || {}).role;
    const add = (name, pts, tone, asm, joint, role, faces) => parts.push(new Part(name, pts.map((p) => p.map(r4)), tone, asm, joint || null, role, 1, faces || hull(pts)));
    const place = (shape, lo, hi, c, deg, flip) => shape.map(([n, pts, tone]) => [n, pts.map(([x, y, z]) => turned([(lo[0] + hi[0]) / 2 + (flip ? -x : x) * (hi[0] - lo[0]) / 2, lo[1] + y * (hi[1] - lo[1]), (lo[2] + hi[2]) / 2 + z * (hi[2] - lo[2]) / 2], c, -deg)), tone, hull(pts)]);
    const over = (shape, f) => shape.map(([n, p, tone, fs]) => [n, p.map(f), tone, fs]), mirror = ([x, y, z]) => [-x, y, z];
    for (const slot in slots) {
      const [j0, j1, asm] = BONE[slot], side = slot.endsWith("_R") ? "R" : "L", arm = slot.startsWith("forearm"), sfx = asm === "leg" || asm === "arm" ? "_" + side : "", a = j0 && piv[(slot === "thigh" && piv.bend_L ? "bend" : j0) + sfx], b = j1 && piv[j1 + sfx];
      const c = a ? a.centre : [0, 0, 0], deg = !a ? 0 : b ? Math.atan2(b.centre[2] - c[2], -(b.centre[1] - c[1])) / rad : arm ? 90 : 0, form = t.forms[slot], fist = arm && form === "fist";
      let shape = place(block(slot, form, how), ...at(slots[slot].map((p) => turned(p, c, deg))), c, deg);
      if (b && /thigh|shin|arm/.test(slot)) { const d = b.centre.map((v, i) => v - c[i]), s = Math.atan2(d[0], Math.hypot(d[1], d[2])); shape = over(shape, (q) => { const p = turned(q, c, deg), x = p[0] - c[0], y = p[1] - c[1]; return turned([c[0] + x * Math.cos(s) - y * Math.sin(s), c[1] + x * Math.sin(s) + y * Math.cos(s), p[2]], c, -deg); }); }
      for (const sd of asm === "leg" || slot === "upper_arm" ? ["L", "R"] : asm === "arm" ? [side] : [""]) {
        if (slot === "upper_arm" && none.includes(sd)) continue;
        let j = j0 && (sd ? j0 + "_" + sd : j0); if (j && !piv[j]) j = "waist_turn";
        let sh = !sd || sd === side ? shape : over(shape, mirror); if (sd === "R" && fist) sh = over(sh, ([x, y, z]) => [2 * c[0] - x, y, z]);
        const gun = arm ? guns[sd] : ""; for (const [n, p, tone, fs] of sh) { const mine = n === "bore" && gun && !carried.includes(gun); add(n, p, tone, asm + (sd ? "_" + sd : ""), j, n === "visor" || n === "canopy" ? "canopy" : mine ? gun : "", fs); if (mine) carried.push(gun); }
      }
    }
    // the joints: a plain drum across each, a post at the waist and the neck
    for (const [sd, sx] of SIDES) for (const [j, asm, slot, k, n] of [["knee", "leg", "shin", 0.62, 6], ["ankle", "leg", "shin", 0.5, 4], ["elbow", "arm", "upper_arm", 0.6, 4], ["shoulder", "arm", "body", 0, 4], ["hip", "leg", "thigh", 0, 4]]) {
      const p = piv[j + "_" + sd]; if (!p || !slots[slot] || hidden.includes(j)) continue;
      const c = p.centre, [lo, hi] = at(slots[slot]), w = (hi[0] - lo[0]) / 2 * k, r = Math.min(0.45, Math.min(hi[2] - lo[2], hi[0] - lo[0]) * 0.24), xs = k ? [c[0] - w, c[0] + w] : [c[0] + sx * (j === "shoulder" ? 0.3 : 0), c[0] - sx * (j === "shoulder" ? 1.2 : Math.abs(c[0]) * 0.75)].sort((q, s) => q - s);
      add({ knee: "knee_axle", ankle: "ankle_ball", elbow: "elbow_axle", shoulder: "shoulder_axle", hip: "hip_axle" }[j], xs.flatMap((x) => [...Array(n).keys()].map((i) => [x, c[1] + r * (j === "ankle" ? 1.5 : 1) * Math.cos(2 * Math.PI * (i + 0.5) / n), c[2] + r * Math.sin(2 * Math.PI * (i + 0.5) / n)])), MID, ...(k ? [asm + "_" + sd, j + "_" + sd] : j === "shoulder" ? ["torso", "waist_turn"] : ["pelvis", null]));
    }
    for (const [j, r, h] of [["waist_turn", 0.62, 0.5], ["neck", 0.3, 0.5]]) if (piv[j] && !hidden.includes(j)) { const c = piv[j].centre; add(j.split("_")[0] + "_post", [c[1] - h, c[1] + h].flatMap((y) => [...Array(6).keys()].map((i) => [c[0] + r * Math.sin(Math.PI * (i + 0.5) / 3), y, c[2] + r * Math.cos(Math.PI * (i + 0.5) / 3)])), MID, "torso", "waist_turn"); }
    // the parts of its own, each in its box
    const last = {}; for (const s of raw) last[s.id] = s; const midX = (s) => s.pts.reduce((q, p) => q + p[0], 0) / s.pts.length;
    for (const e of extras) { const found = raw.filter((s) => s.id.startsWith(e.pre)); for (const sx of e.both ? [1, -1] : [0]) {
      const g = found.filter((s) => !sx || midX(s) * sx > 0); if (!g.length) continue; const [lo, hi] = at(g.flatMap((s) => s.pts)), { joint, asm } = last[g[0].id];
      if (e.form === "fin") { const size = (s) => { const [p, q] = at(s.pts); return Math.hypot(...p.map((v, i) => v - q[i])); }, big = g.reduce((p, q) => (size(q) > size(p) ? q : p)); add("fin", big.pts, PALE, last[big.id].asm, joint); continue; }
      const right = (lo[0] + hi[0]) / 2 < -0.05, role = e.form.startsWith("rack") ? g[0].role : ""; let mouth = role;
      for (let [n, p, tone, fs] of place(block("extra", e.form, how), lo, hi, [0, 0, 0], 0, right)) {
        if (e.turn) { const c = lo.map((v, i) => (v + hi[i]) / 2), [up, out, lean] = e.turn.map((v) => v * rad), s = right ? -1 : 1; p = p.map((q) => { let x = (q[0] - c[0]) * s, y = q[1] - c[1], z = q[2] - c[2]; [y, z] = [y * Math.cos(up) + z * Math.sin(up), z * Math.cos(up) - y * Math.sin(up)]; [x, z] = [x * Math.cos(out) + z * Math.sin(out), z * Math.cos(out) - x * Math.sin(out)]; [x, y] = [x * Math.cos(lean) + y * Math.sin(lean), y * Math.cos(lean) - x * Math.sin(lean)]; return [c[0] + x * s, c[1] + y, c[2] + z]; }); }
        const mine = n === "tube_mouth" && mouth; add(n, p, tone, asm, joint, mine ? mouth : "", fs); if (mine) mouth = ""; }
      if (role) carried.push(role); } }
    // weapons and jets: a dark face each, where the gun is
    const fronts = extras.filter((e) => /^(gun_box|snout)$/.test(e.form)).map((e) => at(raw.filter((s) => s.id.startsWith(e.pre)).flatMap((s) => s.pts))), seen = new Set();
    for (const s of raw) { const role = s.role; if (!/^(weapon|jumpjet|mouth:)/.test(role) || role.startsWith("jumpjet") && seen.has(role)) continue; seen.add(role); if (carried.includes(role)) { carried.splice(carried.indexOf(role), 1); continue; }
      let [lo, hi] = at(s.pts); for (const [a, b] of fronts) if ([0, 1].every((i) => a[i] < (lo[i] + hi[i]) / 2 && (lo[i] + hi[i]) / 2 < b[i])) hi[2] = b[2];
      if (role.includes("RM") && s.asm === "torso" && t.forms.body !== "pod" && !(t.racks_stay ?? t.quad)) hi[2] = Math.max(hi[2], at(slots.body)[1][2] + 0.04);
      lo = lo.map((v) => v - 0.012); hi = hi.map((v) => v + 0.012); if (!/Rear|rear|jet/.test(s.id)) lo[2] = hi[2] - (s.asm === "torso" ? 0.6 : 0.3);
      for (const [, p, tone, fs] of place(block("extra", /RM|MML|jumpjet/.test(role) ? "plate" : "bore", how), lo, hi, [0, 0, 0], 0)) role.startsWith("mouth:") ? add("mouth", p, tone, s.asm, s.joint, "", fs) : add(role.includes("weapon") ? "weapon" : "jet", p, tone, s.asm, s.joint, role, fs); }
    const m = { unit: t.unit, mass: t.mass, pivots: piv, parts }; if (t.tripod) threeLegs(m, t.leg_turn || { L: 60, R: -60, C: 180 }); delete piv.bend_L; delete piv.bend_R;
    for (const [sd, deg] of Object.entries(t.arms_out || {})) { const e = t.joints.elbow, sx = sd === "L" ? 1 : -1, c = Math.cos(deg * sx * rad), s = Math.sin(deg * sx * rad), x0 = e[0] * sx; m.parts = m.parts.map((q) => (q.joint !== "elbow_" + sd ? q : again(q, q.pts.map(([x, y, z]) => [r4(x0 + (x - x0) * c + (z - e[2]) * s), y, r4(e[2] - (x - x0) * s + (z - e[2]) * c)])))); }
    return m;
  }
  const again = (q, pts, asm = q.asm, joint = q.joint) => new Part(q.name, pts, q.tone, asm, joint, q.role, q.count, q.faces);
  function threeLegs(m, turns) {
    const to = ([x, y, z], sx, deg) => { const a = deg * rad, u = x - sx * ASIDE; return [r4(u * Math.cos(a) + z * Math.sin(a)), y, r4(z * Math.cos(a) - u * Math.sin(a))]; }, third = (s) => (s && s.endsWith("_L") ? s.slice(0, -1) + "C" : s), parts = [], piv = {};
    for (const q of m.parts) { if (q.asm === "leg_L") parts.push(again(q, q.pts.map((p) => to(p, 1, turns.C)), "leg_C", third(q.joint))); const sd = q.asm.slice(-1); parts.push(/^leg_[LR]$/.test(q.asm) ? again(q, q.pts.map((p) => to(p, sd === "L" ? 1 : -1, turns[sd]))) : q); }
    for (const [k, v] of Object.entries(m.pivots)) { if (k.startsWith("bend")) continue; if (!/^(hip|knee|ankle)/.test(k)) { piv[k] = v; continue; } for (const s of k.endsWith("_L") ? ["L", "C"] : ["R"]) { const nm = s === "C" ? third : (x) => x; piv[nm(k)] = { centre: to(v.centre, s === "R" ? -1 : 1, turns[s]), parent: nm(v.parent) }; } }
    m.parts = parts; m.pivots = piv;
  }
  const api = { build, known, faces: Object.keys(FACES), RACK };
  if (typeof module !== "undefined" && module.exports) module.exports = api; else window.MechTable = api;
})();
