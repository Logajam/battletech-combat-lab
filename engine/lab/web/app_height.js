// Shared by index.html and play.html. Moved out of an inline <script> on 2026-12-17 so the pages' content security policy needs no inline-script exception.
// THE PAGE'S HEIGHT FROM THE WINDOW ITSELF (the owner, 2026-12-16: opened from the home screen icon, "the bottom of the screen is out of bounds.
// Rotating to landscape and back fixes it"): a full-screen app's window can settle to its final size after the page has laid itself out, and the
// browser's viewport units (100dvh) keep the first size until a rotation. --app-h is the window's real height, measured again on every resize,
// rotation and return to the page, and a few times while the app settles after it opens; the layout's heights use it (100dvh until it is set).
(function () {
  let last = 0;
  const fit = (nudge) => {
    const h = Math.round(window.innerHeight || document.documentElement.clientHeight || 0); if (!h || h === last) return;
    const first = !last; last = h; document.documentElement.style.setProperty("--app-h", h + "px");
    if (nudge && !first) window.dispatchEvent(new Event("resize"));   // the page's own layout code listens for resize; a quiet change gets one
  };
  fit(false);
  addEventListener("resize", () => fit(false)); addEventListener("orientationchange", () => setTimeout(() => fit(true), 300)); addEventListener("pageshow", () => fit(true));
  document.addEventListener("visibilitychange", () => { if (!document.hidden) fit(true); });
  if (window.visualViewport) visualViewport.addEventListener("resize", () => fit(true));
  if (window.matchMedia) for (const m of ["fullscreen", "standalone"]) { const q = matchMedia("(display-mode: " + m + ")"); if (q.addEventListener) q.addEventListener("change", () => fit(true)); }
  if (window.ResizeObserver) new ResizeObserver(() => fit(true)).observe(document.documentElement);
  for (const ms of [0, 100, 300, 700, 1500, 3000]) setTimeout(() => fit(true), ms);
})();
// Also shared by both pages: a commander's name for the Team window's Commander list and REC's Teams tab (the owner, 2026-12-23: "instead of bot change it to
// commander"). The list itself and its order are the engine's `info`: Human, then runs.rs BOTS. BTTT is an acronym (a re-implementation of the computer opponent of
// BTTT: BattleTech TableTop, bttt.rs)
const botLabel = (b) => (b === "bttt" ? "BTTT" : b[0].toUpperCase() + b.slice(1));
