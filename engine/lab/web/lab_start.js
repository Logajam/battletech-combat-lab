// BATTLEROM page, part 7 of 7: start-up, resume, Get Results, Watch replay. The parts: see the top of lab.js.
// ---------------------------------------------------------------- start
// AN ABANDONED GAME COMES BACK BY ITSELF (Daniel, 2026-12-02: "an open game that was abandoned should be returned to automatically"): a visit
// that starts with a game kept in this browser (localStorage "bm_save"; the play page drops it when the game ends) goes straight back into it.
// Only the FIRST page of a visit does so (sessionStorage): leaving the game for the Lab on purpose does not send the player back again, and
// "Resume game" in the Menu is still there. A link with a query (?join=, ?replay=1) and the demo are left alone. The flag is written by the
// play page when it opens (play.js), not here: a first visit on a host that has to install its service worker reloads this page once
// (coi.js), and that reload must still find the game.
// P30 (Daniel, 2026-12-09): build.json's UTC build time, shown in the reader's own time zone to the minute ("2026-12-09 14:05"); an older
// build.json that holds a date alone is shown as it is
function lastUpdated(v) {
  const d = /T/.test(v) ? new Date(v) : null; if (!d || isNaN(d)) return v;
  const p = (n) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}`;
}
// ADD TO HOME SCREEN (Daniel, 2026-12-15: "Where to put the 'Do you want to add a button to your homescreen' button. Probably the menu for now."):
// a Menu item of the browser build, hidden once the page runs as the installed app. Where the browser offers its own install window
// (Chrome, Edge, Samsung Internet: beforeinstallprompt) the item opens it; elsewhere it names the browser's own command in one line
// (Daniel, 2026-12-15: "Its instructions are unclear when using firefox"). Firefox installs web apps only on Windows (143 and later: the
// web apps button in the address bar) and on Android; on a Mac or Linux it cannot, so the item is hidden there.
// The listener is set as the script loads: the browser may offer the install before start() runs.
(() => {
  let offer = null;
  const installed = () => ["fullscreen", "standalone", "minimal-ui"].some((m) => matchMedia(`(display-mode: ${m})`).matches) || navigator.standalone === true;
  const ua = navigator.userAgent, firefox = /Firefox\//.test(ua), android = /Android/.test(ua);
  const ios = /iPhone|iPad|iPod/.test(ua) || (/Macintosh/.test(ua) && navigator.maxTouchPoints > 1);
  const cannot = firefox && !android && !/Windows/.test(ua); // Firefox on a Mac or Linux: no install at all
  const refresh = () => { const b = document.getElementById("install-btn"); if (b) b.hidden = !window.LAB_WASM || !!window.LAB_DEMO || installed() || (cannot && !offer); };
  addEventListener("beforeinstallprompt", (e) => { e.preventDefault(); offer = e; refresh(); });
  addEventListener("appinstalled", () => { offer = null; refresh(); });
  addEventListener("DOMContentLoaded", () => {
    refresh();
    const b = document.getElementById("install-btn"); if (!b) return;
    b.addEventListener("click", () => {
      if (offer) { const o = offer; offer = null; o.prompt(); o.userChoice.then(refresh, refresh); return; }
      // name a browser's own menu only when the page is sure which browser it is: Brave, Opera, Vivaldi and others also say "Chrome" in
      // their user agent, so go by the brand list where the browser gives one (Chromium browsers do), and otherwise give the general line.
      // Any browser that offers its own install window has already taken the branch above, whatever its name (Daniel: "Brave and other browsers?")
      const brands = ((navigator.userAgentData && navigator.userAgentData.brands) || []).map((x) => x.brand);
      const edge = brands.length ? brands.includes("Microsoft Edge") : /Edg\//.test(ua);
      const chrome = brands.length ? brands.includes("Google Chrome")
        : !edge && /Chrome\//.test(ua) && !/OPR\/|SamsungBrowser|Vivaldi|YaBrowser/.test(ua) && !navigator.brave;
      const macSafari = !ios && /Macintosh/.test(ua) && /Safari/.test(ua) && !/Chrome|Chromium|Edg|Firefox/.test(ua);
      const how = ios ? "Tap the Share button, then <b>Add to Home Screen</b>."
        : macSafari ? "In Safari's menu bar, pick <b>File &gt; Add to Dock</b>."
        : firefox && android ? "Open Firefox's menu and tap <b>Add app to Home screen</b>."
        : firefox ? "Click the web apps button at the right end of Firefox's address bar (Firefox 143 or later)."
        : edge ? "Open Edge's menu and pick <b>Apps &gt; Install this site as an app</b>."
        : chrome && android ? "Open Chrome's menu and tap <b>Add to Home screen</b>, then <b>Install</b>."
        : chrome ? "Open Chrome's menu and pick <b>Cast, save, and share &gt; Install page as app</b>."
        : "Open your browser's menu and look for <b>Install</b> or <b>Add to Home screen</b>. If it has neither, this browser can't install BattleROM; Chrome and Edge can.";
      const d = openDialog("Add to home screen", "install");
      d.querySelector(".dialog-body").innerHTML = `<p>This puts a BattleROM icon on your device that opens it full screen, like an app.</p><p>${how}</p>`;
    });
  });
})();
function autoResume() {
  try {
    const seen = sessionStorage.getItem("lab-seen");
    if (!seen && !DEMO && !location.search && savedGame()) { location.replace("play.html?resume=1&back=1"); return true; }
    sessionStorage.setItem("lab-seen", "1");
  } catch (e) { /* storage off: no automatic resume */ }
  return false;
}
async function start() {
  if (autoResume()) return;
  try {
    lab.info = await api("info");
  } catch (e) {
    $("banner").hidden = false;
    $("banner").textContent = "BattleROM's program is not running: start CombatLab, then reload this page.";
    return;
  }
  if (lab.info.missing_data) {
    $("banner").hidden = false;
    $("banner").innerHTML = `<b>No units or boards found.</b> BattleROM comes in two parts: unzip the data part into the same folder as CombatLab.exe (the folder <code>data</code> must sit beside it), then close the black window and start CombatLab again.`;
  }
  if (DEMO) {
    $("mode").textContent = "DEMO";
    $("banner").hidden = false;
    $("banner").innerHTML = `<span>${DEMO.banner}</span><button class="btn small" id="banner-x">Hide</button>`;
    $("banner-x").addEventListener("click", () => { $("banner").hidden = true; });
  } else {
    // ALPHA: unfinished software (Daniel, 2026-11-14: "the program should probably be considered as Alpha status")
    $("mode").textContent = "ALPHA";
    // "LAST UPDATED" beside the status (Daniel, 2026-12-07, P25; down to the minute in the reader's own time zone, P30): build.json is written by tools/build_web_lab.py; the desktop Lab has none and shows only ALPHA
    fetch("build.json", { cache: "no-store" }).then((r) => (r.ok ? r.json() : null)).then((j) => { if (j && j.updated) { $("mode").textContent = `ALPHA \u00b7 LAST UPDATED ${lastUpdated(j.updated)}`; $("mode").title = `build ${j.build} (${j.updated})`; } }).catch(() => {});
    // the yellow "Alpha: unfinished, expect bugs" banner is gone (Daniel, 2026-12-15); the ALPHA tag in the title bar stays
  }
  lab.vehicles = false; if (!DEMO) UT.atStart();      // Combined Arms: the unit types beside the 'Mech (lab_types.js)
  setStatus("Loading the unit and board lists...");
  const [u, b] = await Promise.all([api("list_units", lab.vehicles ? { others: true } : {}), api("list_boards")]);
  lab.units = u.units; lab.boards = b.boards;
  lab.units.forEach((x) => { if (!x.name.trim()) x.name = x.id.replace(/\.(mtf|blk)$/i, ""); lab.byId.set(x.id, x); });   // a unit file with no chassis/model line shows its file name
  lab.boards.forEach((x) => lab.boardById.set(x.id, x));
  const sizes = [...new Set(lab.boards.filter((x) => !x.hidden).map((x) => `${x.width}x${x.height}`))].sort((p, q) => parseInt(p) - parseInt(q) || p.localeCompare(q, undefined, { numeric: true }));
  $("board-size").innerHTML = `<option value="">Any</option>` + sizes.map((s) => `<option>${s}</option>`).join("");
  restore();
  drawTeams();
  drawZones();
  drawBoards();
  wireBrowserWindow();
  await initBrowser();
  await loadOptions();
  pickedChanged();
  setStatus(""); $("loaded").textContent = `${lab.units.length} units loaded`; $("loaded").title = `${lab.units.length} units, ${lab.boards.length} boards, ${lab.info.cores} cores`;

  document.querySelectorAll(".tab").forEach((t) => t.addEventListener("click", () => show(t.dataset.page)));
  $("team-count").addEventListener("change", (e) => setTeamCount(+e.target.value));
  ["battles", "seed", "threads", "max-turns"].forEach((id) => $(id).addEventListener("change", save));
  $("estimate-btn").addEventListener("click", estimate);
  wireCommit();
  $("team-prev").addEventListener("click", () => selectTeam(lab.cur - 1));
  $("team-next").addEventListener("click", () => (lab.cur >= lab.teams.length - 1 ? addTeam() : selectTeam(lab.cur + 1)));
  $("picker-close").addEventListener("click", closePicker);
  // THE RUNS ARROWS (Daniel, 2026-12-15: "The Runs button on the front page needs up and down arrows to help bring attention to that is a setting"):
  // an arrow steps the count along RUNS_STEPS (one at a time would take long to reach a hundred); a tap anywhere else opens the box to type a number
  $("runs-btn").addEventListener("click", (e) => {
    const arrow = e.target.closest("[data-runs]");
    if (arrow) { const v = runsStep(+$("battles").value || 20, +arrow.dataset.runs); if (v !== +$("battles").value) { $("battles").value = v; $("battles").dispatchEvent(new Event("change")); drawCommit(); } return; }
    const p = $("runs-pop"); p.hidden = !p.hidden; if (!p.hidden) $("battles").focus();
  });
  $("battles").addEventListener("input", drawCommit);
  // Host / Join: the first press opens the name box (the online module needs a name); after that it does what it always did
  $("online-btn").addEventListener("click", (e) => { const box = $("online-box"); if (!box.classList.contains("open") && !$("user-name").value.trim()) { e.stopImmediatePropagation(); box.classList.add("open"); $("user-name").focus(); } }, true);
  // the menu
  const setMenu = (open) => {
    $("menu").hidden = !open; $("menu-btn").setAttribute("aria-expanded", String(open));
    if (open) { const r = $("menu-btn").getBoundingClientRect(); $("menu").style.left = `${Math.max(4, Math.min(r.left, innerWidth - $("menu").offsetWidth - 4))}px`; $("menu").style.top = `${r.bottom + 4}px`;
      // a short screen (a phone held sideways): the menu scrolls inside the room under its button (Daniel, 2026-12-15: "Menu does not scroll down
      // in wide screen phone mode")
      $("menu").style.maxHeight = `${Math.max(120, (window.visualViewport ? visualViewport.height : innerHeight) - r.bottom - 10)}px`; }
  };
  $("menu-btn").addEventListener("click", (e) => { e.stopPropagation(); setMenu($("menu").hidden); });
  $("menu").addEventListener("click", (e) => { if (e.target.closest(".mi")) setMenu(false); });
  document.addEventListener("click", (e) => { if (!$("menu").hidden && !e.target.closest("#menu, #menu-btn")) setMenu(false); });
  addEventListener("keydown", (e) => { if (e.key === "Escape") { setMenu(false); closePicker(); } });
  // the phone's map preview: the Chosen board panel as a sheet under the tabs
  const peek = (open) => { const c = $("chosen-box"); c.classList.toggle("open", open); if (open) { c.style.top = `${$("page-map").getBoundingClientRect().top}px`; drawPreview(); } };
  $("ready-btn").addEventListener("click", () => { const m = $("ready-btn").dataset.mode; if (m === "peek") peek(true); else if (m === "spectate") { lab.spectate = !lab.spectate; save(); } });
  window.addEventListener("resize", drawSpare);
  $("map-peek-close").addEventListener("click", () => peek(false));
  $("viewer-close").addEventListener("click", () => { $("page-replay").hidden = true; });
  $("resume-btn").addEventListener("click", resumeGame);
  $("open-game-btn").addEventListener("click", () => $("open-game-file").click());
  $("open-game-file").addEventListener("change", (e) => { if (e.target.files[0]) openGameFile(e.target.files[0]); e.target.value = ""; });
  refreshResume(); addEventListener("focus", refreshResume); addEventListener("storage", refreshResume);
  $("opt-search").addEventListener("input", filterOptions);
  document.querySelectorAll(".subtab").forEach((b) => b.addEventListener("click", () => showOptionPane(b.dataset.pane)));
  $("opt-reset-all").addEventListener("click", () => { const was = lab.options; lab.options = {}; if (!UT.mayChange()) lab.options = { VEHICLES: was.VEHICLES }; save(); UT.sync(); drawOptions(); });
  $("about-btn").addEventListener("click", () => { $("about").hidden = false; });
  $("about-close").addEventListener("click", () => { $("about").hidden = true; });
  for (const id of ["report-btn", "report-mi", "viewer-report"]) $(id).addEventListener("click", openReport);
  $("report-save-run").addEventListener("click", () => $("save-run").click());
  $("report-log").addEventListener("click", () => { if (window.LOG) window.LOG.download(); });
  $("report-copy").addEventListener("click", () => {
    const b = $("report-copy");
    BUGREPORT.copy(BUGREPORT.text(lab.reportOpts)).then((ok) => { b.textContent = ok ? "Copied" : "Could not copy: use Download report"; setTimeout(() => (b.textContent = "Copy report"), 2500); });
  });
  $("report-download").addEventListener("click", () => BUGREPORT.download(BUGREPORT.text(lab.reportOpts)));
  $("log-btn").addEventListener("click", () => { $("menu").hidden = true; window.LOG.download(); });
  $("log-copy-btn").addEventListener("click", async () => { $("menu").hidden = true; setStatus((await window.LOG.copy()) ? "Diagnostic log copied: paste it into a message" : "Could not copy: use Diagnostic log: download"); });
  $("report-close").addEventListener("click", () => { $("report").hidden = true; });
  // Cancel run (Daniel, 2026-11-17): beside the progress bar and beside the battle counter in the status bar
  const cancelRun = async () => { if (!lab.run) return; setStatus("Cancelling..."); await api("cancel", { run: lab.run }); };
  $("cancel-btn").addEventListener("click", cancelRun);
  $("cancel-btn-2").addEventListener("click", cancelRun);
  // Full power: every core; the threads box does not apply while it is on
  const fullPower = () => { $("threads").disabled = $("full-power").checked; $("full-power-warn").classList.toggle("on", $("full-power").checked); };
  $("full-power").addEventListener("change", () => { fullPower(); save(); });
  fullPower();
  $("board-search").addEventListener("input", drawBoards);
  $("board-size").addEventListener("change", drawBoards);
  $("board-random").addEventListener("click", randomMap);
  $("map-stitch").addEventListener("change", () => { lab.peek = null; lab.map.mode = "stitch"; save(); drawBoards(); });
  $("map-playlist").addEventListener("change", () => { lab.peek = null; lab.map.mode = "playlist"; save(); drawBoards(); });
  $("playlist-order").addEventListener("change", (e) => { lab.map.order = e.target.value; save(); drawBoards(); });
  $("playlist-clear").addEventListener("click", () => { lab.map.playlist = []; save(); drawBoards(); });
  $("zone-mode").addEventListener("change", (e) => { lab.deploy.mode = e.target.value; drawZones(); });
  $("zone-opposite").addEventListener("change", (e) => { lab.deploy.opposite = e.target.checked; zonesChanged(); });
  $("stitch-save").addEventListener("click", saveGridAsMap);
  $("stitch-cols").addEventListener("change", resizeStitch);
  $("stitch-rows").addEventListener("change", resizeStitch);
  $("f-add-unit").addEventListener("click", () => addUnitCondition());
  $("kept-bar").addEventListener("click", keptPressed); $("kept-list").addEventListener("click", keptPressed); drawKept();
  $("save-run").addEventListener("click", async () => {
    const file = await api("save_run", { run: lab.run });
    if (file.error) { setStatus(file.error); return; }
    if (lab.runPicked) file.picked = lab.runPicked;
    saveRunFile(file);
  });
  $("f-save").addEventListener("click", saveListed);
  $("f-init").addEventListener("change", () => { $("f-init-like-label").hidden = $("f-init").value !== "like"; });
  $("open-run").addEventListener("click", () => $("open-run-input").click());
  $("open-run-input").addEventListener("change", async (e) => {
    const f = e.target.files[0]; if (!f) return;
    let file; try { file = JSON.parse(await f.text()); } catch (x) { setStatus("That is not a run file"); return; }
    const r = await api("load_run", { file });
    if (r.error) { setStatus(r.error); return; }
    lab.run = r.run; lab.runSetup = r.setup; lab.filter = {}; lab.runPicked = file.picked || null;
    $("bar").style.width = "100%"; $("progress-text").textContent = `Opened from a file: ${(file.stored || 0).toLocaleString("en-US")} battles, seed ${r.setup.seed}`; $("cancel-btn").disabled = true;
    $("results-empty").hidden = true; $("results").hidden = false;
    if (confirm("Also put this run's setup (teams, map, zones, options) into the Units, Map and Options pages?")) applySetup(r.setup);
    show("results"); drawResults(); setStatus(`Opened ${f.name}`);
    e.target.value = "";
  });
  $("unit-stats-box").addEventListener("toggle", () => { if ($("unit-stats-box").open) loadUnitStats(); });
  $("f-apply").addEventListener("click", async () => { const bad = await readInitiative(); if (bad) { setStatus(bad); return; } lab.filter = readFilter(); drawResults(); });
  $("f-clear").addEventListener("click", () => {
    ["f-winner", "f-capped", "f-tmin", "f-tmax", "f-init"].forEach((id) => { $(id).value = ""; });
    lab.initOrder = null; $("f-init-like-label").hidden = true;
    $("f-units").innerHTML = ""; lab.filter = {}; drawResults();
  });
  $("replay-seed-btn").addEventListener("click", () => {
    const seed = $("replay-seed").value.trim();
    if (/^\d+$/.test(seed)) openReplay({ seed }); else setStatus("A seed is a whole number");
  });
  // back from a game played in this tab (Return to setup, or the browser's Back): the tab that was open when it started (show() keeps it)
  try { const pg = sessionStorage.getItem("lab-page"); if (pg && pg !== "units" && $("page-" + pg)) show(pg); } catch (e) { /* storage off */ }
  if (DEMO && DEMO.autorun) runBatch();
  openPlayedGame();
  openStoredReplay();
}

// a run file handed to the browser to keep
function saveRunFile(file) {
  const a = document.createElement("a");
  a.href = URL.createObjectURL(new Blob([JSON.stringify(file)], { type: "application/json" }));
  a.download = `battlerom-run-${new Date().toISOString().slice(0, 16).replace(/[:T]/g, "-")}.json.txt`;   // .txt: GitHub issues accept it, and not .json
  a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 5000);
  setStatus(`Saved ${file.stored} battles, ${file.crashed.length} crashes`);
}

// GET RESULTS (bug B21, Daniel 2026-11-22: when the battle is over the commit button becomes "Get Results", which switches to the results
// tab with all the battle statistics): the play page leaves the finished game here as a one-battle run file; it opens like a saved run.
// LINGERING RESULTS (Daniel 2026-12-10: "A completed live game should have its results linger in the results tab even after the viewer is
// closed"): a finished played game is also kept under "bm_last_played"; a plain Lab load with no fresh handover shows that last record in
// the Results tab (without switching tabs). Only the played game is kept; a batch run's results are not.
async function openPlayedGame() {
  let file = null, fresh = false;
  try { file = JSON.parse(localStorage.getItem("bm_play_result") || "null"); localStorage.removeItem("bm_play_result"); } catch (e) { file = null; }
  if (file) {
    fresh = true;
    try { localStorage.setItem("bm_last_played", JSON.stringify(file)); }
    catch (e) { // storage full: keep the results without the replay, which is the bulky part
      try { const slim = Object.assign({}, file); delete slim.replay; delete slim.played_orders; delete slim.played_setup; localStorage.setItem("bm_last_played", JSON.stringify(slim)); } catch (e2) { /* nothing more to do */ }
    }
  } else {
    try { file = JSON.parse(localStorage.getItem("bm_last_played") || "null"); } catch (e) { file = null; }
  }
  if (!file) return;
  // a game played before `drivers` was written: its setup says a bot played the person's team, so the Results tab says "not recorded"
  if (file.setup) for (const t of file.setup.teams || []) if (!t.drivers) t.drivers = [];
  const r = await api("load_run", { file });
  if (r.error) { if (fresh) setStatus("The played game could not be opened: " + r.error); return; }
  lab.run = r.run; lab.runSetup = r.setup; lab.filter = {}; lab.runPicked = null;
  $("results-empty").hidden = true; $("results").hidden = false;
  lab.playedReplay = file.replay ? { record: file.replay, orders: file.played_orders || null, setup: file.played_setup || null } : null;
  drawResults();
  if (fresh) { show("results"); setStatus("Your played game: its results (Replay shows your own moves)"); }
  else setStatus("Showing the results of your last played game (open the Results tab)");
}
// WATCH REPLAY from the play page: the Replay tab, with the record the play page left in localStorage "bm_replay"
function openStoredReplay() {
  if (!/[?&]replay=1/.test(location.search)) return;
  let meta = null; try { meta = JSON.parse(localStorage.getItem("bm_replay") || "null"); } catch (e) { meta = null; }
  if (!meta || !meta.record) return;
  show("replay"); $("replay-what").textContent = "Your played game";
  const frame = $("replay-frame"); frame.removeAttribute("srcdoc"); frame.src = `play.html?replay=1&t=${Date.now()}`;
  history.replaceState(null, "", location.pathname);
}

start();

// the counts the Runs arrows step through; a typed count in between steps to its neighbours on the list
const RUNS_STEPS = [1, 2, 5, 10, 20, 50, 100, 200, 500, 1000, 2000, 5000, 10000, 20000, 50000, 100000];
function runsStep(n, by) {
  if (by > 0) return RUNS_STEPS.find((x) => x > n) ?? RUNS_STEPS[RUNS_STEPS.length - 1];
  return [...RUNS_STEPS].reverse().find((x) => x < n) ?? RUNS_STEPS[0];
}
