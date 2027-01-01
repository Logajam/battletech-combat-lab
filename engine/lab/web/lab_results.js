// BATTLEROM page, part 5 of 7: Run, Results, bug report, unit statistics, Replay, tabs, the demo. The parts: see the top of lab.js.
// ---------------------------------------------------------------- RUN and RESULTS
// BATTLEROM: play a battle. The teams whose bot is Human are played from the play page; the rest by their bots.
// RESUME BATTLE (P15): the play page keeps the game in this browser (localStorage "bm_save"); this button opens it again, "Open game file" first
// puts a file's game there. Only a button in the Lab: the play page does the work.
// a game kept in this browser: an ONLINE game's save is not resumed here (it needs the other player and the lobby's connection: play.js, lab_online.js)
function savedGame() { try { const g = JSON.parse(localStorage.getItem("bm_save") || "null"); return g && !g.online ? g : null; } catch (e) { return null; } }
function refreshResume() { $("resume-btn").hidden = !savedGame(); }
// A GAME OFF THE NETWORK OPENS IN THIS TAB, not a new one (the owner, 2026-12-15: "Non networked games need to stop making pop ups"; a tab a run,
// and every return to the setup came back as a page of its own). The play page's Return to setup comes back to this page, on the tab that
// was open (lab-page, sessionStorage). An installed app (home screen / desktop) needs it too: a new tab would leave the app's own window.
// Online games still run in the lobby's frame (lab_online.js).
function openPlay(url) { location.href = url; }
function resumeGame() { openPlay("play.html?resume=1"); }
function openGameFile(file) {
  const rd = new FileReader();
  rd.onload = () => {
    try {
      const f = JSON.parse(rd.result);
      if (!(f.battlerom_game || f.combatlab_game) || !f.orders || !f.setup) throw new Error("not a saved game");
      localStorage.setItem("bm_save", JSON.stringify(f));
    } catch (e) { $("run-error").textContent = "That file is not a saved BattleROM game (" + (e.message || e) + ")."; return; }
    refreshResume(); resumeGame();
  };
  rd.readAsText(file);
}
async function playGame() {
  $("run-error").textContent = "";
  if (!mapCheck().ok) { $("run-error").textContent = "The map is not ready: see the Map page."; return; }
  const zp = zonesProblem();
  if (zp) { $("run-error").textContent = zp + " See the Map page."; return; }
  const chosen = setup();
  if (!$("seed").value.trim()) chosen.seed = freshSeed();
  // Spectate (lab_units.js): only bots play, so a person's team with no units is added to the game handed over; the play page watches it
  if (spectating()) { chosen.teams = [...chosen.teams, { name: "Spectator", bot: "human", units: [] }]; chosen.battles = 1; }
  if (window.LAB_WASM) {
    // the browser build: this page only checks the setup; the play page (its own tab) starts the battle in its own worker
    const c = await api("play_check", { setup: chosen });
    if (c.error) { $("run-error").textContent = c.error; return; }
    try { localStorage.setItem("bm_play_setup", JSON.stringify(chosen)); } catch (e) { $("run-error").textContent = "This browser will not let the page hand the game over (storage is off)."; return; }
    openPlay("play.html");
    return;
  }
  // the desktop Lab: no game is started here; like the browser build, the play page starts it from the setup left in localStorage (REC layer, Phase F)
  const c = await api("play_check", { setup: chosen });
  if (c && c.error) { $("run-error").textContent = c.error; return; }
  try { localStorage.setItem("bm_play_setup", JSON.stringify(chosen)); } catch (e) { $("run-error").textContent = "This browser will not let the page hand the game over (storage is off)."; return; }
  openPlay("play.html");
}

async function runBatch() {
  $("run-error").textContent = "";
  if (!mapCheck().ok) { $("run-error").textContent = "The map is not ready: see the Map page."; return; }
  const zp = zonesProblem();
  if (zp) { $("run-error").textContent = zp + " See the Map page."; return; }
  const chosen = setup();
  if (!DEMO && !$("seed").value.trim()) chosen.seed = freshSeed();   // an empty seed box: a new starting seed for this run, written into the setup (so the saved file replays it)
  const r = await api("run", { setup: chosen });
  if (r.error) { $("run-error").textContent = r.error; return; }
  watchRun(r.run, DEMO ? DEMO.setup : chosen);     // the demo's canned battles belong to the setup they were recorded from
}
// the Results page follows run ID while it is played
function watchRun(id, ofSetup) {
  lab.run = id;
  lab.runSetup = ofSetup;
  lab.runPicked = null;
  lab.filter = {};
  $("results-empty").hidden = true;
  $("results").hidden = false;
  drawFilterForm(null);
  show("results");
  clearInterval(lab.poll);
  let ticks = 0, inTick = false, failedTicks = 0;
  lab.poll = setInterval(async () => {
    // ONE TICK AT A TIME, and a failing one counted (code review 2026-12-17): a tick that took longer than 400 ms was joined by the next, and a call that
    // threw left the timer running for ever
    if (inTick) return;
    inTick = true;
    try { await pollTick(); failedTicks = 0; } catch (e) { if (++failedTicks >= 10) { clearInterval(lab.poll); setStatus("The run's progress could not be read: " + (e && e.message || e)); } } finally { inTick = false; }
  }, 400);
  async function pollTick() {
    const p = await api("progress", { run: lab.run });
    $("bar").style.width = pct(p.done / p.battles);
    // ETA countdown (the owner, 2026-11-20): the time so far per finished battle, times the battles still to play
    const eta = !p.finished && !p.cancelled && p.done > 0 && p.seconds > 0 ? ` &middot; ETA ${fmtSecs(p.seconds / p.done * (p.battles - p.done))}` : "";
    $("progress-text").innerHTML = `${p.done} / ${p.battles} battles, ${fmtSecs(p.seconds)}${eta}, seed ${esc(String(lab.runSetup.seed))}${p.cancelled ? " (cancelled)" : ""}`
      + (p.finished ? "" : p.keep_error ? `<br><span class="err">This run is not being saved (${esc(p.keep_error)}): keep this tab open until it ends.</span>`
        : p.kept_at ? `<br><span class="note">Saved in this browser at ${new Date(p.kept_at).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })}: if this tab closes, the run can go on from there.</span>` : "");
    $("cancel-btn").disabled = p.finished;
    $("cancel-btn-2").hidden = p.finished;
    setStatus(p.finished ? "Batch finished" : "Running...", `${p.done} / ${p.battles}`);
    if (p.finished || ticks++ % 5 === 0) await drawResults();
    if (p.finished) { clearInterval(lab.poll); setTimeout(drawKept, 1500); }      // the last battles are written after the end
  }
}

// ---- KEPT RUNS (the browser build; engine/wasm/web/kept_runs.js): a long run is saved in the browser as it goes. The line over the info bar says one was
// cut off, on every tab; the Results tab lists them all
async function drawKept() {
  if (!window.LAB_WASM) return;
  const runs = (await api("kept_runs", {})).runs || [], cut = runs.filter((r) => !r.finished && !r.cancelled && !r.playing);
  const done = (r) => r.stored + r.crashed.length, nm = (n) => n.toLocaleString("en-US");
  const say = (r) => `${esc(r.setup.teams.map((t) => t.name).join(" vs "))}: ${nm(done(r))} of ${nm(r.battles)} battles`;
  const btn = (r, act, label, title) => `<button class="btn small" data-kept="${act}" data-key="${esc(r.key)}" title="${title}">${label}</button>`;
  $("kept-runs").hidden = !runs.length;
  $("kept-list").innerHTML = runs.map((r) => `<div class="kept"><span>${say(r)} <span class="note">${r.playing ? "being played now" : (r.finished ? "finished" : r.cancelled ? "cancelled" : "cut off") + ", " + esc(new Date(r.at).toLocaleString([], { dateStyle: "medium", timeStyle: "short" }))}</span></span>${r.playing ? "" : `<span>
    ${r.finished ? "" : btn(r, "go", "Continue", "Play the battles that are left")} ${btn(r, "open", "Open", "Show the results it has")} ${btn(r, "drop", "Delete", "Remove it from this browser")}</span>`}</div>`).join("");
  $("kept-bar").hidden = !cut.length;
  if (cut.length) $("kept-bar").innerHTML = `<span><b>A run was cut off.</b> ${say(cut[0])}${cut.length > 1 ? ` (and ${cut.length - 1} more on the Results tab)` : ""}</span><span>${btn(cut[0], "go", "Continue", "Play the battles that are left")} ${btn(cut[0], "open", "Open", "Show the results it has")} <button class="btn small" data-kept="hide" title="Hide this line; the run stays on the Results tab" aria-label="Hide">&times;</button></span>`;
}
async function keptPressed(e) {
  const b = e.target.closest("[data-kept]"); if (!b) return;
  const act = b.dataset.kept, key = b.dataset.key;
  if (act === "hide") { $("kept-bar").hidden = true; return; }
  if (act === "drop") { if (confirm("Delete this run from this browser? Its battles cannot be brought back.")) { await api("kept_drop", { key }); drawKept(); } return; }
  document.querySelectorAll("[data-kept]").forEach((x) => { x.disabled = true; });
  setStatus("Opening the run...");
  const r = await api("kept_open", { key, go_on: act === "go" });
  if (r.error) { setStatus(r.error); drawKept(); return; }
  watchRun(r.run, r.setup);          // an opened run is finished: the first look draws it and stops
  drawKept();
}

// ---- HOW SURE A WIN RATE IS, and who played (the owner, 2026-12-22: the Results tab must be honest about how sure a win rate is and what it depends on)
// The 95% Wilson interval of WINS out of N battles, as [low, high] between 0 and 1; null with no battles. DRAWS: the win rate is wins / ALL battles
// (runs.rs `summary`), so a draw is a battle the team did not win, here as there.
function wilson95(wins, n) {
  if (!(n > 0)) return null;
  const z = 1.959964, p = wins / n, d = 1 + z * z / n, mid = (p + z * z / (2 * n)) / d, half = z / d * Math.sqrt(p * (1 - p) / n + z * z / (4 * n * n));
  return [wins <= 0 ? 0 : Math.max(0, mid - half), wins >= n ? 1 : Math.min(1, mid + half)];
}
// "55%, range 34% to 74%"
function winRateText(wins, n) {
  const r = wilson95(wins, n);
  return r ? `${pct(wins / n)}, range ${pct(r[0])} to ${pct(r[1])}` : "no battles";
}
// How often two EVEN sides would end at least this far apart in the battles one of them won (draws left out): the exact two-sided coin-toss
// (sign) test, which holds for a handful of battles too, where the interval's approximation calls 4 to 0 a sure lead.
function leadByChance(a, b) {
  const n = a + b, top = Math.max(a, b);
  let ln = -n * Math.LN2, sum = 0;                        // ln = the log of the chance of exactly i wins, from i = n down
  for (let i = n; i >= top; i--) { sum += Math.exp(ln); ln += Math.log(i / (n - i + 1)); }
  return Math.min(1, 2 * sum);
}
// The line under the win bar: two teams whose lead could be chance ("" = nothing to say: three teams or more, or a lead chance does not explain)
function leadText(s) {
  const t = Object.entries(s.teams);
  if (t.length !== 2 || !s.battles) return "";
  const [[an, a], [bn, b]] = t, decided = a.wins + b.wins, many = (k) => `${k} battle${k === 1 ? "" : "s"}`;
  if (!decided) return `Too close to call at ${many(s.battles)}: every one was a draw.`;
  if (leadByChance(a.wins, b.wins) < 0.05) return "";
  return `Too close to call at ${many(s.battles)}${s.draws ? ` (${decided} decided)` : ""}: ${an} ${a.wins}, ${bn} ${b.wins}. ${a.wins === b.wins ? "Neither side leads." : "A lead this size could be chance."}`;
}
// Who played a team, from the run's own setup (so a reopened file shows its own bots, not the Units page's). `drivers` is written by a PLAYED game
// (play_report.js `teamDrivers`), whose setup files the person's team under a bot; otherwise the team's bot, with any bot its units name for themselves.
function driversText(t) {
  if (!t) return "not recorded";
  const own = Array.isArray(t.drivers) ? t.drivers : (t.units || []).map((u) => u.bot || t.bot || "gladiator");      // gladiator: the engine's default (runs.rs)
  const all = [...new Set(own.map((b) => String(b).toLowerCase()))];
  return all.length ? all.map(botLabel).join(" + ") + (all.length > 1 ? " (mixed)" : "") : "not recorded";
}

async function drawResults() {
  const total = lab.runSetup.battles, ranSetup = lab.runSetup, filtered = Object.keys(lab.filter).length > 0;       // what THIS answer is about, whatever is opened while it is awaited
  const res = await api("results", { run: lab.run, filter: lab.filter, from: 1, to: total, bucket: bucketFor(total) });
  if (res.error) { setStatus(res.error); return; }
  drawFilterForm(res);
  const s = res.summary, all = res.all;
  // a filter that is new on a big run is counted a second at a time (runs.rs `results`): show it so far, and ask again
  const counting = res.counted < res.stored;
  clearTimeout(lab.countAgain);
  if (counting) { const of = lab.run; lab.countAgain = setTimeout(() => { if (lab.run === of) drawResults(); }, 50); }
  $("filter-note").textContent = counting ? `Counting: ${res.counted.toLocaleString("en-US")} of ${res.stored.toLocaleString("en-US")} battles looked at so far...` : filtered ? `${res.matching} of ${all.battles} battles match: the statistics below are theirs.` : `${all.battles} battles.`;
  if (lab.runPicked) $("filter-note").textContent += ` This file holds battles picked from ${lab.runPicked.of.toLocaleString("en-US")} (${lab.runPicked.said}).`;
  const n = Math.max(1, s.battles);
  const teams = Object.entries(s.teams);
  $("winbar").innerHTML = teams.map(([name, t]) => `<div style="width:${100 * t.wins / n}%;background:${colourOf(name)}" title="${esc(name)}: ${t.wins} wins (${winRateText(t.wins, s.battles)})"></div>`).join("")
    + `<div style="width:${100 * s.draws / n}%;background:var(--face)" title="Draws: ${s.draws}"></div>`;
  $("win-call").textContent = filtered ? "A selected subset: these win rates and ranges describe the battles picked, not the matchup." : leadText(s);
  $("win-note").textContent = "Win rate = wins out of all battles; a draw is not a win. " + (filtered ? "Show all gives the matchup's own win rate and range."
    : "Range = where the win rate could plausibly lie, allowing for luck (95% Wilson interval). It holds for these bots, maps and settings only: another bot can turn the result round.");
  $("stats").innerHTML = teams.map(([name, t]) => `<fieldset><legend><span style="color:${colourOf(name)}">&#9632;</span> ${esc(name)}</legend><dl>
      <dt>Wins</dt><dd>${t.wins} (${winRateText(t.wins, s.battles)})</dd>
      <dt>Played by</dt><dd>${esc(driversText(ranSetup.teams.find((x) => x.name === name)))}</dd>
      <dt>Losses</dt><dd>${s.battles - t.wins - s.draws}</dd>
      <dt>Damage dealt, average</dt><dd>${t.mean_damage_dealt.toFixed(1)}</dd>
      <dt>Units lost, average</dt><dd>${t.mean_units_lost.toFixed(2)}</dd>
      <dt>Armor left</dt><dd>${t.max_armor ? pct(t.mean_armor_left / t.max_armor) : "n/a"}</dd>
      <dt>Structure left</dt><dd>${t.max_structure ? pct(t.mean_structure_left / t.max_structure) : "n/a"}</dd>
      <dt>Shots that hit</dt><dd>${pct(t.hit_rate)}</dd></dl></fieldset>`).join("")
    + `<fieldset><legend>${filtered ? "Matching battles" : "All battles"}</legend><dl>
      <dt>Battles</dt><dd>${s.battles}</dd>
      <dt>Draws</dt><dd>${s.draws}</dd>
      <dt>Turns, average</dt><dd>${s.mean_turns.toFixed(1)}</dd>
      <dt>Reached the turn cap (${s.max_turns})</dt><dd>${s.hit_turn_cap}</dd>
      <dt>Runtime</dt><dd>${fmtSecs(res.progress.seconds)}</dd>
      <dt>Seconds a battle</dt><dd>${s.mean_battle_seconds.toFixed(2)}</dd>
      ${res.crashed.length ? `<dt class="err">Crashed</dt><dd class="err">${res.crashed.length}</dd>` : ""}</dl></fieldset>`;
  drawBreakdown(res);                 // lab_breakdown.js: by map, by start, how close
  $("save-run").disabled = false;
  drawCrashes(res.crashed || []);
  reportFlag(res.crashed || []);
  lab.causes = res.causes || [];      // the cause drop-down (attachDrop) reads these: [cause, how many units]
  if ($("unit-stats-box").open) loadUnitStats();
  const tree = $("battle-tree");
  tree.innerHTML = "";
  MassReplay.count();
  fillRange(tree, 1, total, res);
}

// A new starting seed: random bits mixed with the clock (the owner, 2026-11-14: "starter seed + time ... is a more random plan"),
// kept under 2^52 so it stays an exact whole number in JSON. The battles' own seeds follow from it (runs.rs, PcgDice::battle_seed).
function freshSeed() {
  const r = new Uint32Array(2);
  crypto.getRandomValues(r);
  const mixed = (BigInt(r[0]) << 20n) ^ BigInt(r[1]) ^ (BigInt(Date.now()) * 0x9E3779B1n);
  return Number(mixed % (1n << 52n)) || 1;
}

// ---------------------------------------------------------------- REPORT A PROBLEM
// The button on the info line (its place before the 2026-12-02 front page; the owner, 2026-12-11: "It needs to come back"), the Menu item and the
// Viewer's bar all open this dialog. Its two links are new GitHub issues filled in by bug_report.js (build, browser, screen, recent errors)
// with what this page adds: the tab, the game mode, the open run's seeds and crashed battles, the battle in the Viewer. The report button and
// the Menu button flash while the open run has crashed battles.
let reportCrashes = [];
function reportFlag(crashed) {
  reportCrashes = crashed;
  for (const id of ["report-btn", "report-mi", "menu-btn"]) { const b = $(id); if (b) b.classList.toggle("flash", crashed.length > 0); }
}
function labReportFacts(fromViewer) {
  const ON = window.__online || {};
  const shown = ["manual", "units", "map", "options", "results"].find((pg) => $("page-" + pg) && !$("page-" + pg).hidden) || "?";
  const rows = [["Setup tab", fromViewer ? "Viewer (over " + shown + ")" : shown],
    ["Game mode", ON.on ? `online, ${ON.role || "?"}${ON.peer ? ", link " + ON.peer.state : ""}` : "local"]];
  if (lab.runSetup) rows.push(["Open run", `batch seed ${lab.runSetup.seed ?? "default"}, ${lab.runSetup.battles} battles, ${(lab.runSetup.teams || []).map((t, i) => `team ${i + 1}: ${(t.units || []).length} units, ${t.bot || "human"}`).join("; ")}`]);
  const w = lab.replayWhich;
  if (fromViewer && w) rows.push(["Battle in the Viewer", w.run ? `battle ${w.sim} of the open run (batch seed ${lab.runSetup ? lab.runSetup.seed ?? "default" : "?"})` : `the current setup on seed ${w.seed}`]);
  return rows;
}
function openReport(e) {
  const fromViewer = !!(e && e.currentTarget && e.currentTarget.id === "viewer-report");
  const n = reportCrashes.length;
  // the setup as the engine plays it, minus what could be personal: team names (an online team is named after its player), a custom unit's
  // account source and full file (the run file has those, attached by the player's choice)
  const setupText = lab.runSetup ? JSON.stringify({ ...lab.runSetup, teams: (lab.runSetup.teams || []).map(({ name, units, ...t }, i) => ({ team: i + 1, ...t,
    units: (units || []).map((u) => ({ unit: u.unit, gunnery: u.gunnery, piloting: u.piloting, ...(u.ammo ? { ammo: u.ammo } : {}), ...(u.start ? { start: u.start } : {}), ...(u.crew2 ? { crew2: u.crew2 } : {}), ...(u.suits ? { suits: u.suits } : {}), ...(u.aboard != null ? { aboard: u.aboard.replace(/^.*?( \d+)?$/, "unit$1") } : {}), ...(u.custom || u.mtf_text ? { custom: true } : {}) })) })) }) : "";
  const crashes = reportCrashes.slice(0, 10).map((c) => `- battle ${c.sim}, seed ${c.seed}${c.board ? ", map " + c.board : ""}: ${String(c.crashed || "").slice(0, 160)}`).join("\n");
  const more = [n ? `**Crashed battles (${n})**\n\n${crashes}${n > 10 ? "\n- ... and " + (n - 10) + " more (see the run file)" : ""}` : "",
    setupText ? `<details><summary>Run setup</summary>\n\n\`\`\`json\n${setupText}\n\`\`\`\n</details>` : ""];   // the setup goes first when the address is too long
  const attach = lab.runSetup ? "(Drag the saved run file here: Save run to a file, in this dialog or the Menu.)" : "(Drag any file here: a screenshot, the diagnostic log, a saved game.)";
  const go = () => {
    const extra = labReportFacts(fromViewer);
    const title = n ? `Problem: ${n} battle${n === 1 ? "" : "s"} crashed` : fromViewer && lab.replayWhich ? `Problem in the Viewer: ` : "Problem: ";
    $("report-bug").href = window.BUGREPORT ? BUGREPORT.url({ title, extra, more, attach }) : "https://github.com/Logajam/battletech-combat-lab/issues/new";
    $("report-idea").href = window.BUGREPORT ? BUGREPORT.url({ kind: "idea", extra: extra.slice(0, 2) }) : "https://github.com/Logajam/battletech-combat-lab/issues/new";
    lab.reportOpts = { title, extra, more, attach };       // Copy report and Download report (no GitHub account) use the same, uncut
  };
  go();
  if (window.BUGREPORT) BUGREPORT.ready().then(go);       // the build's name arrives with build.json
  $("report-crash").hidden = !n;
  $("report-crash").textContent = n ? `${n} battle${n === 1 ? "" : "s"} crashed in this run. That is a bug in the engine: please report it.` : "";
  $("report-save-run").hidden = !lab.runSetup || $("save-run").disabled;
  $("report-log").hidden = !window.LOG;
  $("report-nogh").hidden = !window.BUGREPORT;
  $("report").hidden = false;
}

// crashed battles stay visible: seed, what happened, where; "Replay" plays the same battle again on the play page, watched, up to where it crashes; the
// page then offers the game file and the report (a replay record made here would be lost with the engine that crashed)
function replayCrash(c) {
  const s = lab.runSetup;
  const chosen = { ...s, battles: 1, teams: [...s.teams, { name: "Spectator", bot: "human", units: [] }], crash_replay: { seed: c.seed, sim: c.sim, error: c.crashed } };
  try { localStorage.setItem("bm_play_setup", JSON.stringify(chosen)); } catch (e) { setStatus("This browser will not let the page hand the battle over (storage is off)."); return; }
  if (!window.open("play.html", "_blank")) openPlay("play.html");   // a new tab, so this run's results stay open
}
function drawCrashes(list) {
  const box = $("crashes");
  box.hidden = !list.length;
  if (!list.length) return;
  box.innerHTML = `<fieldset><legend class="err">Crashed battles (${list.length})</legend><table class="leaves"><thead><tr><th class="num">#</th><th>Seed</th><th>Map</th><th>Zones</th><th>What happened</th><th></th></tr></thead><tbody>${list.map((c) => `<tr><td class="num">${c.sim}</td><td>${esc(c.seed)}</td><td>${esc(String(c.board || "").replace(/\.board$/, "").replace(/_/g, " "))}</td><td>${c.zones ? esc(Object.entries(c.zones).map(([k, v]) => `${k}: ${v}`).join("; ")) : ""}</td><td>${esc(c.crashed)}</td>
    <td><button class="btn small" data-replay="${c.sim}">Replay</button> <button class="btn small" data-repro="${esc(c.seed)}" title="Copy what is needed to play it again on the command line">Copy seed</button></td></tr>`).join("")}</tbody></table></fieldset>`;
  box.querySelectorAll("[data-replay]").forEach((b) => b.addEventListener("click", () => replayCrash(list.find((c) => String(c.sim) === b.dataset.replay))));
  box.querySelectorAll("[data-repro]").forEach((b) => b.addEventListener("click", () => { try { navigator.clipboard.writeText(b.dataset.repro); } catch (e) { /* no clipboard */ } setStatus(`Seed ${b.dataset.repro} (battle seed: use it with Load by seed, or btsim --seed with the run's seed and battle number)`); }));
}

// a saved run's setup back into the Units, Map and Options pages
function applySetup(s) {
  lab.options = s.options || {}; UT.sync();       // first: the option says whether the teams may hold units that are not 'Mechs
  lab.teams = s.teams.map((t, i) => ({ name: t.name, colour: t.colour || defaultColour(i), bot: t.bot, zone: t.zone, ...(t.settings ? { settings: t.settings } : {}),
    units: t.units.map((u) => withAmmo(u.mtf_text ? modifiedEntry(u.mtf_text, u.unit, u.gunnery ?? 4, u.piloting ?? 5, u.custom ? { custom: true, src: u.custom } : undefined) : unitEntry(u.unit, u.gunnery ?? 4, u.piloting ?? 5), u.ammo, c3FromSetup(t, u.c3), u.start, u.crew2, UT.aboardIn(t, u.aboard), u.suits)).filter(Boolean) }));
  if (s.maps) lendMaps(s.maps);
  const m = lab.map;
  if (typeof s.board === "string") Object.assign(m, { mode: "stitch", cols: 1, rows: 1, cells: [s.board], cell: 0 });
  else if (s.board && s.board.playlist) { m.mode = "playlist"; m.playlist = [...s.board.playlist]; m.order = s.board.order || "sequence"; }
  else if (s.board && s.board.grid) { const g = s.board.grid; Object.assign(m, { mode: "stitch", rows: g.length, cols: g[0].length, cells: g.flat(), cell: 0 }); }
  lab.deploy = { mode: s.zone_mode || "rulebook", opposite: !!s.zone_opposite };
  $("battles").value = s.battles; $("seed").value = s.seed; $("threads").value = s.threads || 0; $("max-turns").value = s.max_turns || 100; $("full-power").checked = !!s.full_power; $("threads").disabled = $("full-power").checked;
  $("team-count").value = lab.teams.length;
  save(); drawTeams(); drawZones(); drawBoards(); drawOptions();
}

// ---- unit statistics: team folders, unit folders inside them, the numbers inside those
async function loadUnitStats() {
  if (!lab.run) return;
  const res = await api("results", { run: lab.run, filter: lab.filter, from: 1, to: 1, unit_stats: true });
  if (res.error || !res.unit_stats) { $("unit-stats").textContent = res.error || "No statistics yet."; return; }
  const openKeys = new Set([...document.querySelectorAll("#unit-stats details[open]")].map((d) => d.dataset.key));
  const f1 = (x) => x.toFixed(1), p = (a, m) => (m > 0 ? pct(a / m) : "n/a");
  const html = Object.entries(res.unit_stats).map(([team, units]) => `<details class="folder" data-key="${esc(team)}" ${openKeys.has(team) || !openKeys.size ? "open" : ""}>
    <summary><span style="color:${colourOf(team)}">&#9632;</span> <b>${esc(team)}</b></summary>
    ${Object.entries(units).map(([label, u]) => {
      const n = u.battles || 1;
      const rows = [["Survived", u.survived], ...Object.entries(u.causes).sort((a, b) => b[1] - a[1])];
      return `<details class="folder" data-key="${esc(label)}" ${openKeys.has(label) ? "open" : ""}>
        <summary>${esc(u.name)} <span class="note">survived ${pct(u.survived / n)} &middot; armor left ${p(u.armor_left, u.armor_max)} &middot; structure left ${p(u.structure_left, u.structure_max)} &middot; ${u.kills.toFixed(2)} kills</span></summary>
        <div class="ustat">
          <table class="leaves"><thead><tr><th>How it ended (share of battles)</th><th class="num">%</th></tr></thead><tbody>${rows.map(([c, k], i) => `<tr class="cause-row" data-unit="${esc(label)}" data-cause="${i === 0 ? "" : esc(c)}" title="Show the battles where it ${i === 0 ? "survived" : "ended this way"}"><td><a href="#">${esc(c)}</a></td><td class="num">${pct(k / n)}</td></tr>`).join("")}</tbody></table>
          <table class="leaves wide"><thead><tr><th>Location</th><th class="num">Front armor left (avg)</th><th class="num">%</th><th class="num">Rear armor left (avg)</th><th class="num">%</th><th class="num">Structure left (avg)</th><th class="num">%</th></tr></thead><tbody>
            ${Object.entries(u.locations).map(([loc, v]) => `<tr><td>${esc(loc)}</td><td class="num">${f1(v.armor)} / ${f1(v.armor_max)}</td><td class="num">${p(v.armor, v.armor_max)}</td>${v.rear_max > 0 ? `<td class="num">${f1(v.rear)} / ${f1(v.rear_max)}</td><td class="num">${p(v.rear, v.rear_max)}</td>` : `<td class="num">-</td><td class="num"></td>`}<td class="num">${f1(v.structure)} / ${f1(v.structure_max)}</td><td class="num">${p(v.structure, v.structure_max)}</td></tr>`).join("")}
            <tr><td><b>Whole unit</b></td>${(() => { const L = Object.values(u.locations), sum = (k) => L.reduce((t, v) => t + (v[k] || 0), 0); return `<td class="num">${f1(sum("armor"))} / ${f1(sum("armor_max"))}</td><td class="num">${p(sum("armor"), sum("armor_max"))}</td><td class="num">${f1(sum("rear"))} / ${f1(sum("rear_max"))}</td><td class="num">${p(sum("rear"), sum("rear_max"))}</td>`; })()}<td class="num">${f1(u.structure_left)} / ${f1(u.structure_max)}</td><td class="num">${p(u.structure_left, u.structure_max)}</td></tr></tbody></table>
          <table class="leaves"><thead><tr><th>Movement and spacing (per turn standing)</th><th class="num">Average</th></tr></thead><tbody>
            ${[["Hexes moved", "hexes_moved", "Straight-line hexes from where its move began to where it ended"], ["Distance to nearest opponent", "nearest_enemy", "Hexes, once every unit has moved"], ["Distance to its target", "target", "Hexes, to the unit it fired on (turns it fired on someone)"], ["Distance to its allies", "allies", "Hexes: the mean over its living allies (turns it had any)"]].map(([lab_, k, tip]) => `<tr title="${esc(tip)}"><td>${lab_}</td><td class="num">${u.track && u.track[k] != null ? u.track[k].toFixed(2) : "n/a"}</td></tr>`).join("")}</tbody></table>
          <p><button class="btn small" data-crit="${esc(label)}" title="Show every critical slot, shaded by how often it was still working">&#128065; Critical slot survival&hellip;</button></p>
          <table class="leaves"><thead><tr><th>Weapon</th><th class="num">Shots a battle</th><th class="num">Accuracy</th><th class="num">Damage a turn</th><th class="num" title="Share of its turns standing in which the weapon fired">Used</th></tr></thead><tbody>
            ${Object.entries(u.weapons).map(([w, v]) => `<tr><td>${esc(weaponLabel(w))}</td><td class="num">${f1(v.fired_per_battle)}</td><td class="num">${pct(v.accuracy)}</td><td class="num">${v.damage_per_turn.toFixed(2)}</td><td class="num">${pct(v.utilization)}</td></tr>`).join("") || `<tr><td colspan="5" class="note">No weapons.</td></tr>`}</tbody></table>
          <p class="note">Standing ${u.turns_alive.toFixed(1)} turns a battle on average. Damage a turn = damage dealt by that weapon over every turn the unit stood.</p>
        </div></details>`;
    }).join("")}</details>`).join("");
  $("unit-stats").innerHTML = html;
  lab.unitStats = res.unit_stats;
  $("unit-stats").querySelectorAll("[data-crit]").forEach((btn) => btn.addEventListener("click", () => showCritMap(btn.dataset.crit)));
  $("unit-stats").querySelectorAll(".cause-row").forEach((tr) => tr.addEventListener("click", (e) => { e.preventDefault(); filterByCause(tr.dataset.unit, tr.dataset.cause); }));
}

// The critical slot diagram of one unit (the owner, 2026-11-20: "an eye button and a critical diagram pop up for each unit"): the unit
// sheet's grid, but every slot shows the share of the battles in which it was still working at the end. A location lost takes its
// slots with it, so a torso that is often destroyed shows red all down its column.
function showCritMap(label) {
  let u = null;
  for (const units of Object.values(lab.unitStats || {})) if (units[label]) u = units[label];
  if (!u) return;
  const shade = (s) => `hsl(${Math.round(120 * s)}, 55%, ${s > 0.5 ? 82 : 78}%)`;
  const grid = Object.entries(u.crits || {}).map(([loc, c]) => {
    const slots = c.names.map((nm, i) => { const s = c.survival[i] ?? 0; if (/^-?empty-?$/i.test(nm.trim())) return `<div class="crit-slot empty">(empty)</div>`; return `<div class="crit-slot surv" style="background:${shade(s)}" title="${esc(nm)}: working at the end in ${pct(s)} of the battles"><span${typeof wnRow === "function" && wnRow(nm) ? ` data-wn="${esc(nm)}"` : ""}>${esc(pretty(nm))}</span><b>${Math.round(s * 100)}%</b></div>`; }).join("");
    const pos = SHEET_POS[loc] || [3, 3];
    return `<div class="crit-loc" style="grid-row:${pos[0]};grid-column:${pos[1]}"><h4><span>${esc(loc)}</span></h4>${slots}</div>`;
  }).join("");
  $("critmap-title-text").textContent = `Critical slot survival: ${u.name} (${u.battles} battles)`;
  $("critmap-body").innerHTML = `<p class="note">Each slot: the share of battles it was still working when the battle ended (empty slots are not listed as parts; a lost location loses all its slots).</p><div class="crit-grid">${grid}</div>`;
  $("critmap").hidden = false;
}

// A click on a "How it ended" row (the owner, 2026-11-17): the battle list and statistics show only the battles where that unit
// ended that way (the "Survived" row: where it survived). It is an ordinary unit condition in the Find battles form, so it
// can be read, changed, added to, or cleared with Show all.
function filterByCause(unit, cause) {
  $("f-units").innerHTML = "";
  addUnitCondition(cause ? { unit, state: "destroyed", cause, exact: true } : { unit, state: "survived" });
  lab.filter = readFilter();
  drawResults();
  const list = $("battle-tree");
  if (list && list.scrollIntoView) list.scrollIntoView({ block: "start" });
}

// A long battle list is nested: a range with more than 100 battles to show is split into at most 100 smaller ranges,
// each opened on demand ("Battles 1-100 (37)"), so no level of the list is ever long.
function bucketFor(count) {
  if (count <= 100) return 1;
  let b = 100;
  while (Math.ceil(count / b) > 100) b *= 10;
  return b;
}

const INIT_SHOWN = 8;
function initiativeMarks(won) {
  if (!won) return "";
  return `<span title="${esc(won.map((t, i) => `${i + 1}: ${t}`).join(", "))}">` + won.slice(0, INIT_SHOWN).map((t) => `<span style="color:${colourOf(t)}">&#9632;</span>`).join("") + (won.length > INIT_SHOWN ? "&hellip;" : "") + "</span>";
}

async function fillRange(box, from, to, res) {
  const bucket = bucketFor(to - from + 1);
  res = res || await api("results", { run: lab.run, filter: lab.filter, from, to, bucket });
  if (res.in_range <= 100 || bucket === 1) {
    if (!res.battles.length) { box.innerHTML = `<div class="note leaf">No battles here${Object.keys(lab.filter).length ? " match" : " yet"}.</div>`; return; }
    const table = document.createElement("table");
    table.className = "leaves";
    table.innerHTML = `<thead><tr><th></th><th class="num">#</th><th>Seed</th><th>Winner</th><th class="num">Turns</th><th title="The team that won initiative on each of the first turns, turn 1 at the left">Initiative</th><th class="num">Seconds</th><th>Map</th><th>Zones</th></tr></thead><tbody>` +
      res.battles.map((b) => `<tr data-sim="${b.sim}" data-seed="${b.seed}">${MassReplay.cell(b.sim)}<td class="num">${b.sim}</td><td>${b.seed}</td><td><span style="color:${colourOf(b.winner)}">&#9632;</span> ${esc(b.winner)}${b.capped ? " (turn cap)" : ""}</td><td class="num">${b.turns}</td><td>${initiativeMarks(b.initiative)}</td><td class="num">${b.seconds.toFixed(2)}</td><td>${esc(String(b.board || "").replace(/\.board$/, "").replace(/_/g, " "))}</td><td>${b.zones ? esc(Object.entries(b.zones).map(([k, v]) => `${k}: ${v}`).join("; ")) : ""}</td></tr>`).join("") + "</tbody>";
    table.querySelectorAll("tbody tr").forEach((tr) => tr.addEventListener("click", () => openReplay({ run: lab.run, sim: +tr.dataset.sim, seed: tr.dataset.seed })));
    MassReplay.wire(table);
    box.appendChild(table);
    return;
  }
  (res.buckets || []).forEach((count, i) => {
    if (!count) return;
    const a = from + i * bucket, b = Math.min(to, a + bucket - 1);
    const node = document.createElement("div");
    node.className = "branch";
    node.innerHTML = `<button class="twig" aria-expanded="false"><span class="sign">+</span> Battles ${a}&ndash;${b} <span class="note">(${count})</span></button><div class="kids" hidden></div>`;
    const btn = node.querySelector(".twig"), kids = node.querySelector(".kids");
    btn.addEventListener("click", async () => {
      const open = btn.getAttribute("aria-expanded") !== "true";
      btn.setAttribute("aria-expanded", String(open));
      btn.querySelector(".sign").textContent = open ? "−" : "+";
      kids.hidden = !open;
      if (open && !kids.childElementCount) await fillRange(kids, a, b);
    });
    box.appendChild(node);
  });
}

// the "Find battles" form: winner, turn cap, turns, and any number of unit conditions
function drawFilterForm(res) {
  const teams = lab.runSetup ? lab.runSetup.teams.map((t) => t.name) : [];
  const w = $("f-winner");
  const keepW = w.value;
  w.innerHTML = `<option value="">Any</option>` + teams.map((t) => `<option>${esc(t)}</option>`).join("") + `<option>Draw</option>`;
  w.value = keepW;
  const who = $("f-init"), keepI = who.value;
  who.innerHTML = `<option value="">Any</option>` + teams.map((t) => `<option value="team:${esc(t)}">${esc(t)} wins it</option>`).join("") + `<option value="like">The same as one battle's</option>`;
  who.value = keepI;
  if (!who.value) who.value = "";
  $("f-init-like-label").hidden = who.value !== "like";
  if (res && res.units) lab.unitLabels = res.units;
}

function addUnitCondition(cond = {}) {
  const labels = lab.unitLabels || {};
  const row = document.createElement("div");
  row.className = "cond";
  row.innerHTML = `<select class="c-unit" aria-label="Unit">${Object.entries(labels).map(([k, v]) => `<option value="${esc(k)}"${k === cond.unit ? " selected" : ""}>${esc(v)}</option>`).join("")}</select>
    <select class="c-state" aria-label="What happened">${[["destroyed", "was destroyed"], ["survived", "survived"], ["", "either"]].map(([v, t]) => `<option value="${v}"${(cond.state ?? "destroyed") === v ? " selected" : ""}>${t}</option>`).join("")}</select>
    <input type="text" class="c-cause" placeholder="cause (pick or type a word)" aria-label="Cause of death contains" value="${esc(cond.cause || "")}">
    <button class="btn small" title="Remove this condition">&times;</button>`;
  attachDrop(row.querySelector(".c-cause"), () => (lab.causes || []).map(([c, k]) => [c, `${k} unit${k === 1 ? "" : "s"}`]));
  row.querySelector("button").addEventListener("click", () => row.remove());
  // a condition made by clicking a cause matches that cause exactly, until its text is changed by hand (then: every word)
  if (cond.exact) row.dataset.exact = cond.cause;
  $("f-units").appendChild(row);
}

function readFilter() {
  const f = {};
  if ($("f-winner").value) f.winner = $("f-winner").value;
  if ($("f-capped").value) f.capped = $("f-capped").value === "yes";
  if ($("f-tmin").value !== "") f.min_turns = +$("f-tmin").value;
  if ($("f-tmax").value !== "") f.max_turns = +$("f-tmax").value;
  if (lab.initOrder && $("f-init").value) f.initiative = lab.initOrder;
  const units = [...document.querySelectorAll("#f-units .cond")].map((r) => {
    const cause = r.querySelector(".c-cause").value, state = r.querySelector(".c-state").value;
    return r.dataset.exact !== undefined && r.dataset.exact === cause && state === "destroyed" ? { unit: r.querySelector(".c-unit").value, state, cause_is: cause } : { unit: r.querySelector(".c-unit").value, state, cause };
  });
  if (units.length) f.units = units;
  return f;
}

// THE INITIATIVE CONDITION: who must have won it on each of the first N turns, as a list of team names (runs.rs `matches`). "The same as one battle's"
// reads that battle's own list. Worked out before the filter is read; "" or an error in words.
async function readInitiative() {
  lab.initOrder = null;
  const who = $("f-init").value, n = Math.max(1, Math.floor(+$("f-init-turns").value || 1));
  if (!who) return "";
  if (who !== "like") { lab.initOrder = new Array(n).fill(who.slice(5)); return ""; }
  const sim = Math.floor(+$("f-init-like").value);
  if (!(sim >= 1)) return "Initiative: which battle number?";
  const res = await api("results", { run: lab.run, filter: {}, from: sim, to: sim });
  const won = ((res.battles || [])[0] || {}).initiative;
  if (!won) return `Battle ${sim} has no initiative recorded`;
  if (won.length < n) return `Battle ${sim} lasted only ${won.length} turns`;
  lab.initOrder = won.slice(0, n);
  return "";
}
// the conditions in words, for a file of listed battles
function filterWords(f) {
  const out = [];
  if (f.initiative) out.push(`initiative on turns 1 to ${f.initiative.length}: ${f.initiative.join(", ")}`);
  if (f.winner) out.push(`winner: ${f.winner}`);
  if (f.capped !== undefined) out.push(f.capped ? "reached the turn cap" : "did not reach the turn cap");
  if (f.min_turns !== undefined) out.push(`at least ${f.min_turns} turns`);
  if (f.max_turns !== undefined) out.push(`at most ${f.max_turns} turns`);
  for (const c of f.units || []) out.push(`${(lab.unitLabels || {})[c.unit] || c.unit} ${c.state || "either way"}${c.cause_is || c.cause ? ` (${c.cause_is || c.cause})` : ""}`);
  return out.join("; ");
}
async function saveListed() {
  const file = await api("save_run", { run: lab.run, filter: lab.filter });
  if (file.error) { setStatus(file.error); return; }
  if (!file.stored) { setStatus("No battle is listed: nothing to save"); return; }
  // what these battles were picked from and by, carried along when a picked file is picked from again
  const was = lab.runPicked, said = [was && was.said, filterWords(lab.filter)].filter(Boolean).join("; ");
  if (said) file.picked = { of: was ? was.of : file.of, said };
  saveRunFile(file);
}

// ---------------------------------------------------------------- REPLAY page
async function openReplay(which) {
  lab.replayWhich = which;        // for Report a problem in the Viewer's bar
  show("replay");
  const frame = $("replay-frame");
  if (which.run) {
    $("replay-what").textContent = `Battle ${which.sim}`;
  } else {
    $("replay-what").textContent = `The current setup on seed ${which.seed}`;
  }
  setStatus("Playing the battle again for its replay...");
  if (DEMO) {
    const rec = which.run ? DEMO.histories[which.sim] : null;
    if (rec) rec.colours = Object.fromEntries(lab.teams.map((t) => [t.name, t.colour]));
    frame.srcdoc = rec ? DEMO.viewer.replace("__REPLAY_JSON__", JSON.stringify(rec).replace(/<\//g, "<\\/"))
      : `<p style="font:13px Tahoma,sans-serif;padding:12px">This demo carries the replays of battles ${Object.keys(DEMO.histories).join(", ")} only. In the full BattleROM any battle replays.</p>`;
  } else {
    // THE REPLAY IS THE PLAY PAGE'S REC LAYER (play.html?replay=1; prompt Phase D): the record of the battle is handed over in "bm_replay" (replay_handover.js).
    // A played game replays its own record (your moves); any other battle is played again from its seed.
    // ANY OTHER BATTLE IS WATCHED WHILE IT IS PLAYED AGAIN (the owner, 2026-12-31: "you can start viewing it before the battle is done replaying"): the play page
    // plays it from its seed and shows it from turn 1. The browser build's watch needs a cross-origin isolated page; without one the record is made first, below.
    if (!(which.run && lab.playedReplay && which.run === lab.run) && (!window.LAB_WASM || window.crossOriginIsolated)) { watchBattle(which); return; }
    let rec, meta;
    // playing a long battle again takes a while: say so in the Viewer itself (the status line is under it), and clear the last replay
    frame.onload = null;
    frame.srcdoc = `<p style="font:13px Tahoma,sans-serif;padding:12px">Playing the battle again for its replay... A long battle between many units can take a minute.</p>`;
    const failed = (why) => { setStatus(why); frame.srcdoc = `<p style="font:13px Tahoma,sans-serif;padding:12px">${esc(why)}</p>`; };
    if (which.run && lab.playedReplay && which.run === lab.run) { rec = lab.playedReplay.record; meta = { record: rec, setup: lab.playedReplay.setup || lab.runSetup, orders: lab.playedReplay.orders, seed: rec.seed }; }
    else {
      const sim = which.run ? which.sim : Math.max(1, +$("replay-sim").value || 1);
      rec = await api("history", which.run ? { run: which.run, sim: which.sim } : { setup: setup(), seed: which.seed, sim });
      if (rec.error) { failed(rec.error); return; }
      meta = { record: rec, setup: which.run ? lab.runSetup || setup() : setup(), orders: null, seed: rec.seed };
    }
    if (!await handReplay(meta)) { failed("This browser will not hand the replay over (storage is full or off)."); return; }
    frame.removeAttribute("srcdoc");
    frame.src = `play.html?replay=1&t=${Date.now()}`;
  }
  frame.onload = () => setStatus("Replay ready");
}

// the battle handed to the play page in the Viewer's frame: the run's setup, a Spectator team (so it is watched), and which battle
function watchBattle(which) {
  const s = which.run ? lab.runSetup || setup() : setup(), sim = which.run ? which.sim : Math.max(1, +$("replay-sim").value || 1);
  const seed = which.seed;   // the battle's own seed: a results row's, or the one typed into "Load by seed"
  const chosen = { ...s, battles: 1, teams: [...s.teams, { name: "Spectator", bot: "human", units: [] }], viewer: { seed, sim } };
  try { localStorage.setItem("bm_play_setup", JSON.stringify(chosen)); } catch (e) { setStatus("This browser will not let the page hand the battle over (storage is off)."); return; }
  const frame = $("replay-frame");
  frame.onload = () => setStatus("");
  frame.removeAttribute("srcdoc");
  frame.src = `play.html?t=${Date.now()}`;
}
function closeViewer() {
  $("page-replay").hidden = true;
  $("replay-frame").removeAttribute("srcdoc"); $("replay-frame").src = "about:blank";   // a battle still being played stops with its page
}

// ---------------------------------------------------------------- tabs
function show(page) {
  if (page === "map" && typeof drawPreview === "function") setTimeout(drawPreview, 0);     // the deployment depths may have changed on the Options page
  if (page === "replay") { $("page-replay").hidden = false; return; }     // the Viewer: a layer over the window, closed by its Back button
  lab.page = page; setTimeout(drawSpare, 0);
  try { sessionStorage.setItem("lab-page", page); } catch (e) { /* storage off: the page opens on Units */ }
  $("page-replay").hidden = true;
  document.querySelectorAll(".tab").forEach((t) => t.setAttribute("aria-selected", String(t.dataset.page === page)));
  document.querySelectorAll(".page").forEach((p) => { p.hidden = p.id !== "page-" + page; });
}

// ---------------------------------------------------------------- the demo's canned answers
// (the same filter and pieces as the server's `results`, engine/lab/src/runs.rs, over the recorded battles)
let demoDone = 0;
function demoMatches(l, f) {
  if (f.winner && l.winner !== f.winner) return false;
  if (f.capped !== undefined && l.capped !== f.capped) return false;
  if (f.min_turns !== undefined && l.turns < f.min_turns) return false;
  if (f.max_turns !== undefined && l.turns > f.max_turns) return false;
  if (f.initiative && !f.initiative.every((t, i) => (l.initiative || [])[i] === t)) return false;
  return (f.units || []).every((c) => {
    const u = l.units[c.unit] || {};
    if (c.state === "destroyed" && !u.destroyed) return false;
    if (c.state === "survived" && u.destroyed) return false;
    if (c.cause_is !== undefined && (!u.destroyed || (u.cause || "unknown") !== c.cause_is)) return false;
    const cause = (u.cause || "").toLowerCase();
    return (c.cause || "").toLowerCase().split(/\s+/).filter(Boolean).every((w) => cause.includes(w));
  });
}
function demoSummary(lines) {
  const n = Math.max(1, lines.length);
  const teams = {};
  for (const t of DEMO.setup.teams.map((x) => x.name)) {
    const wins = lines.filter((l) => l.winner === t).length;
    const mean = (k) => lines.reduce((s, l) => s + (l.teams[t][k] || 0), 0) / n;
    const pair = (k, i) => lines.reduce((s, l) => s + ((l.teams[t][k] || [])[i] || 0), 0) / n;      // [left, full]
    const at = lines.reduce((s, l) => s + l.teams[t].attacks, 0), hi = lines.reduce((s, l) => s + l.teams[t].hits, 0);
    teams[t] = { wins, win_rate: wins / n, mean_damage_dealt: mean("damage_dealt"), mean_units_lost: mean("units_lost"), mean_hp_left: mean("final_hp"), max_hp: mean("max_hp"), hit_rate: at ? hi / at : 0,
      mean_armor_left: pair("armor", 0), max_armor: pair("armor", 1), mean_structure_left: pair("structure", 0), max_structure: pair("structure", 1) };
  }
  return { battles: lines.length, teams, draws: lines.filter((l) => l.winner === "Draw").length, hit_turn_cap: lines.filter((l) => l.capped).length,
    max_turns: DEMO.setup.max_turns, mean_turns: lines.reduce((s, l) => s + l.turns, 0) / n, mean_battle_seconds: lines.reduce((s, l) => s + l.seconds, 0) / n };
}
function demoApi(name, body) {
  const d = DEMO;
  const total = d.lines.length;
  switch (name) {
    case "info": return d.info;
    case "list_units": return { units: d.units };
    case "list_boards": return { boards: d.boards };
    case "equipment_list": return { equipment: d.equipment || [] };
    case "unit_text": return d.unit_texts && d.unit_texts[body.id] ? { id: body.id, text: d.unit_texts[body.id] } : { error: "this demo carries the sheets of a few units only; the full BattleROM has them all" };
    case "unit_eval": return { error: "the demo cannot work out a Battle Value" };
    case "board": return d.board_texts && d.board_texts[body.id] ? { id: body.id, text: d.board_texts[body.id] } : { error: "this board is not in the demo" };
    case "estimate": return { ...d.estimate, seconds: d.estimate.per_battle * Math.ceil((body.setup.battles || 20) / d.estimate.threads) };
    case "run": demoDone = 0; return { run: 1 };
    case "progress": {
      demoDone = Math.min(total, demoDone + Math.ceil(total / 8));
      return { run: 1, done: demoDone, battles: total, finished: demoDone >= total, cancelled: false, seconds: d.seconds * demoDone / total };
    }
    case "results": {
      const lines = d.lines.filter((l) => l.sim <= demoDone);
      const kept = lines.filter((l) => demoMatches(l, body.filter || {}));
      const from = body.from || 1, to = body.to || total;
      const inRange = kept.filter((l) => l.sim >= from && l.sim <= to);
      const out = { progress: { seconds: d.seconds * demoDone / total }, all: demoSummary(lines), summary: demoSummary(kept), matching: kept.length,
        in_range: inRange.length, battles: inRange.slice(0, 500), units: d.unitLabels, crashed: [] };
      if (body.bucket) { out.buckets = new Array(Math.ceil((to - from + 1) / body.bucket)).fill(0); inRange.forEach((l) => out.buckets[Math.floor((l.sim - from) / body.bucket)]++); }
      return out;
    }
    case "cancel": return { run: 1 };
    case "add_unit": {
      // the demo reads the file's own name and weight; the desktop program also copies it into the project and works out its BV
      const field = (k) => ((body.text.match(new RegExp(`^${k}:(.*)$`, "im")) || [])[1] || "").trim();
      const unit = { id: body.file, name: `${field("chassis")} ${field("model")}`.trim() || body.file, tons: +field("mass") || null, bv: null, source: "project", ok: true };
      return { unit, copied: true };
    }
    default: return { error: "not in the demo: " + name };
  }
}
