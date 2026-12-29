// THE STATIC PICTURE OF A 'MECH (the owner, 2026-12-25: "a static unit preview image to the view unit, and configure unit windows, with the Edit Warbook button near it. The editor can open up its own
// window"): the unit's 3D model (unit_models.js, or the look saved for it in the warbook) drawn once and kept as a picture; the 3D code is loaded when the first one is asked for.
// UnitPreview.html(id) is the place for it, UnitPreview.fill(root, {name, tons, colour, text}) draws it and wires its button. text: the unit's file, handed to the warbook, so an edited or an added unit opens too.
const UnitPreview = (function () {
  "use strict";
  const W = 200, H = 220, kept = new Map(); let loading = null, stage = null;
  const script = (src) => new Promise((ok, bad) => { const s = document.createElement("script"); s.src = src; s.onload = ok; s.onerror = () => bad(new Error("could not load " + src)); document.head.appendChild(s); });
  const load = () => loading || (loading = (async () => { if (!window.THREE) await script("three.min.js"); if (!window.UNIT_MODELS) await script("unit_models.js"); if (!window.UnitFigs) await script("unit_figs.js"); })().catch((e) => { loading = null; throw e; }));
  // one renderer for every picture
  function shoot(key, colour) {
    const T = window.THREE;
    if (!stage) { const r = new T.WebGLRenderer({ alpha: true, antialias: true, preserveDrawingBuffer: true }), scene = new T.Scene(), sun = new T.DirectionalLight(0xffffff, 0.85); r.setPixelRatio(2); r.setSize(W, H, false); sun.position.set(5, 12, 9); scene.add(new T.AmbientLight(0xffffff, 0.55), sun); stage = { r, scene, cam: new T.PerspectiveCamera(24, W / H, 1, 200) }; }
    const col = new T.Color(colour), paint = new T.MeshLambertMaterial({ vertexColors: true, color: new T.Color(0xffffff).lerp(col, 0.3) }), ink = new T.LineBasicMaterial({ color: 0x14181d, transparent: true, opacity: 0.7 });
    const g = new T.Group(); for (const p of window.UnitFigs.shapes(key)) { const q = new T.Group(); q.position.set(...p.at); q.add(new T.Mesh(p.g, paint), new T.LineSegments(p.e, ink)); g.add(q); }
    // from ahead and a little above, as near as shows all of it
    const box = new T.Box3().setFromObject(g), mid = box.getCenter(new T.Vector3()), size = box.getSize(new T.Vector3()), far = Math.max(size.y * 1.12, Math.hypot(size.x, size.z) * 0.92 * H / W) / 2 / Math.tan(12 * Math.PI / 180) + size.z / 3, a = 28 * Math.PI / 180, up = 12 * Math.PI / 180;
    stage.cam.position.set(mid.x + Math.sin(a) * Math.cos(up) * far, mid.y + Math.sin(up) * far, mid.z + Math.cos(a) * Math.cos(up) * far); stage.cam.lookAt(mid);
    stage.scene.add(g); stage.r.render(stage.scene, stage.cam); stage.scene.remove(g); paint.dispose(); ink.dispose();
    return stage.r.domElement.toDataURL("image/png");
  }
  // the picture of the unit called `name`, as a data address; null when it has no model (or this browser no 3D)
  async function picture(name, colour) {
    try { await load(); const key = await window.UnitFigs.ready(name); if (!key) return null; const id = key + colour; if (!kept.has(id)) kept.set(id, shoot(key, colour)); return kept.get(id); } catch (e) { return null; }
  }
  const plain = (s) => String(s).toLowerCase().replace(/[^a-z0-9]/g, "");
  // the warbook in a window of its own, one for each unit
  function edit(u) {
    try { localStorage.setItem("warbook_open", JSON.stringify({ name: u.name, text: u.text || "" })); } catch (e) { /* it opens by the name alone */ }
    window.open("warbook.html?unit=" + encodeURIComponent(u.name) + "&colour=" + encodeURIComponent(u.colour), "warbook_" + plain(u.name), "popup,width=1180,height=800");
  }
  const html = () => `<div class="unit-pic"><span class="unit-pic-at" role="img"></span><button type="button" class="btn small" data-warbook title="Change how this 'Mech looks on the 3D board">Edit Warbook</button></div>`;
  function fill(root, u) {
    const at = root.querySelector(".unit-pic-at"); if (!at) return; u = { ...u, colour: u.colour || "#8a97a5" };
    at.setAttribute("aria-label", "Picture of the " + u.name); root.querySelector("[data-warbook]").addEventListener("click", () => edit(u));
    const put = async () => { const src = await picture(u.name, u.colour); if (at.isConnected) at.innerHTML = src ? `<img src="${src}" alt="" width="${W}" height="${H}">` : `<span class="note">No picture</span>`; };
    const id = window.UnitFigs && window.UNIT_MODELS && window.UnitFigs.keyOf(u.name) + u.colour; if (id && kept.has(id)) at.innerHTML = `<img src="${kept.get(id)}" alt="" width="${W}" height="${H}">`; else put();
    at.redo = put;
  }
  // a look saved in the warbook shows at once in the windows that are open
  window.addEventListener("unit-looks", () => { for (const k of [...kept.keys()]) if (k.startsWith("own:")) kept.delete(k); document.querySelectorAll(".unit-pic-at").forEach((e) => e.redo && e.redo()); });
  return { html, fill, picture };
})();
