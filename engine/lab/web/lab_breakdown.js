// BATTLEROM page: the Results tab's breakdown and its two ways out (the owner, 2026-12-22: results by map and by starting side, how close the
// battles were, easier sharing). The numbers are the engine's (runs.rs `breakdown`), over the battles the finder keeps, like the statistics above
// them; nothing here changes a battle. Uses lab_results.js's `winRateText` (the win rate with its range) and `driversText` (who played a team).
// The demo page has no breakdown in its canned answers, so there the box stays hidden.

const boardName = (id) => String(id || "").replace(/\.board$/, "").replace(/_/g, " ");
// a battle's map in words. The engine calls a stitched map by its saved name, or "stitched map" when it has none (runs.rs `board_label`); its parts are
// named from the run's setup, row by row: without them nobody could set the same battle up from a copied summary (the owner's first one, 2026-12-22)
function mapName(id, setup) {
  const b = (setup && setup.board) || {}, hit = [b, ...(b.playlist || [])].find((x) => x.grid && (x.name || "stitched map") === id);
  if (!hit) return boardName(id);
  const g = hit.grid;
  return `${id} (${g[0].length} wide by ${g.length} deep: ${g.map((row) => row.map((c) => boardName(c)).join(" + ")).join(" / ")})`;
}

function drawBreakdown(res) {
  const box = $("breakdown"), b = res.breakdown, n = res.summary.battles;
  $("copy-summary").hidden = $("export-csv").hidden = !!DEMO;
  box.hidden = !b || n < 2;                 // one battle (a played game) has nothing to split
  if (box.hidden) { box.innerHTML = ""; return; }
  const teams = Object.keys(res.summary.teams);
  const startLines = (z) => Object.entries(z).map(([t, where]) => `${t}: ${where}`);      // a line each
  box.innerHTML = splitTable("Results by map", "Map", b.by_map, teams, (r) => [r.map === "stitched map" ? mapName(r.map, lab.runSetup) : boardName(r.map)])
    + splitTable("Results by starting side", "Start", b.by_start, teams, (r) => startLines(r.start))
    + `<div class="stats">${teams.map((t) => strengthChart(t, b.strength[t])).join("")}${turnsChart(b.turns)}</div>`;
}

// one row a map (or a start), each team's wins with the range; a single row says nothing the statistics above do not, so it is one line
function splitTable(title, head, rows, teams, label) {
  if (!rows.length) return "";
  if (rows.length === 1) return `<p class="note">${esc(title)}: every battle had the same one (${esc(label(rows[0]).join(", "))}).</p>`;
  return `<fieldset class="bd-split"><legend>${esc(title)}</legend><div class="bd-scroll"><table class="leaves plain"><thead><tr><th>${esc(head)}</th><th class="num">Battles</th>${teams.map((t) => `<th><span style="color:${colourOf(t)}">&#9632;</span> ${esc(t)} wins</th>`).join("")}<th class="num">Draws</th></tr></thead><tbody>${rows.map((r) =>
    `<tr><td>${label(r).map(esc).join("<br>")}</td><td class="num">${r.battles}</td>${teams.map((t) => `<td>${r.wins[t]} (${winRateText(r.wins[t], r.battles)})</td>`).join("")}<td class="num">${r.draws}</td></tr>`).join("")}</tbody></table></div></fieldset>`;
}

// A small column chart: every column carries its own count, so it reads without hovering (a phone has no hover) and needs no scale at the side.
function columns(counts, names, colour, what) {
  const top = Math.max(1, ...counts);
  return `<div class="bd-cols" role="img" aria-label="${esc(counts.map((c, i) => `${names[i]}: ${c}`).join("; "))}">${counts.map((c, i) =>
    `<div class="bd-col" title="${esc(`${names[i]}: ${c} ${c === 1 ? "battle" : "battles"}${what}`)}"><span class="cap">${c || ""}</span><span class="bar" style="height:${c ? Math.max(2, Math.round(70 * c / top)) : 0}px;background:${colour}"></span></div>`).join("")}</div>`;
}
const chartEnds = (a, b) => `<div class="bd-ends note"><span>${esc(a)}</span><span>${esc(b)}</span></div>`;

// how much armor + structure a team had left in the battles it WON: columns at the left are narrow wins, at the right easy ones
function strengthChart(team, bins) {
  const wins = bins.reduce((s, c) => s + c, 0);
  const names = bins.map((_, i) => `${i * 10}% to ${(i + 1) * 10}% left`);
  return `<fieldset><legend><span style="color:${colourOf(team)}">&#9632;</span> ${esc(team)}: strength left when it won</legend>${wins
    ? columns(bins, names, colourOf(team), " won") + chartEnds("0% (narrow)", "100% (untouched)") : `<p class="note">No wins.</p>`}</fieldset>`;
}
function turnsChart(t) {
  const names = t.counts.map((_, i) => (t.width === 1 ? `Turn ${i + 1}` : `Turns ${i * t.width + 1} to ${(i + 1) * t.width}`));
  return `<fieldset><legend>Battle length</legend>${columns(t.counts, names, "var(--title)", "")}${chartEnds(names[0], t.counts.length > 1 ? names[names.length - 1] : "")}</fieldset>`;
}

// ---- EXPORT: one row a battle, for a spreadsheet. Always every battle of the run (a spreadsheet has its own filters).
// A text cell that starts like a formula (a team named "=A1") gets a leading apostrophe, so a shared file cannot run anything.
function csvCell(v) {
  if (v === null || v === undefined) return "";
  if (typeof v === "number") return String(Math.round(v * 100) / 100);
  const s = String(v), safe = /^[=+\-@\t\r]/.test(s) ? "'" + s : s;
  return /[",\r\n]/.test(safe) ? `"${safe.replace(/"/g, '""')}"` : safe;
}
function runCsv(file) {
  const teams = file.setup.teams.map((t) => t.name);
  const head = ["Battle", "Dice seed", "Winner", "Turns", "Reached turn cap", "Map", ...teams.flatMap((t) => ["start", "units", "units lost", "damage dealt", "attacks", "hits", "armor left", "armor at start", "structure left", "structure at start"].map((k) => `${t} ${k}`))];
  const rows = file.lines.map((l) => [l.sim, `seed ${l.seed}`, l.winner, l.turns, l.capped ? "yes" : "no", mapName(l.board, file.setup), ...teams.flatMap((t) => {   // "seed 123": a bare 19-digit number loses its last digits in a spreadsheet
    const x = l.teams[t] || {}, a = x.armor || [], s = x.structure || [];
    return [(l.zones || {})[t], x.units, x.units_lost, x.damage_dealt, x.attacks, x.hits, a[0], a[1], s[0], s[1]];
  })]);
  return "\ufeff" + [head, ...rows].map((r) => r.map(csvCell).join(",")).join("\r\n") + "\r\n";      // the mark in front tells Excel the text is UTF-8
}
async function exportCsv() {
  // the rows come 2,000 at a time and without the units' details: a big run's whole record is too much for one text
  const file = { setup: lab.runSetup, lines: [] };
  for (;;) {
    const r = await api("rows", { run: lab.run, after: file.lines.length ? file.lines[file.lines.length - 1].sim : 0 });
    if (r.error) { setStatus(r.error); return; }
    if (!r.rows.length) break;
    file.lines.push(...r.rows);
    if (r.stored > 5000) setStatus(`Reading the battles: ${file.lines.length} of ${r.stored}`);
  }
  const a = document.createElement("a");
  a.href = URL.createObjectURL(new Blob([runCsv(file)], { type: "text/csv" }));
  a.download = `battlerom-run-${new Date().toISOString().slice(0, 16).replace(/[:T]/g, "-")}.csv`;
  a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 5000);
  setStatus(`Exported ${file.lines.length} battles to a spreadsheet file`);
}

// ---- COPY SUMMARY: the whole run in a few lines of plain text, with what another player needs to judge it or play it again
function runSummary(file, res) {
  const setup = file.setup, s = res.all;
  const units = (t) => {
    const seen = new Map();
    t.units.forEach((u, i) => {
      const label = t.units.length > 1 ? `${t.name} ${i + 1}` : t.name, full = res.units[label] || "Unknown unit";      // labels: core/src/setup.rs
      const mech = full.startsWith(label + " (") && full.endsWith(")") ? full.slice(label.length + 2, -1) : full;        // "Red 1 (Atlas AS7-K)" -> "Atlas AS7-K"
      const nm = `${mech} ${u.gunnery ?? 4}/${u.piloting ?? 5}${u.mtf_text ? " (modified)" : ""}`;
      seen.set(nm, (seen.get(nm) || 0) + 1);
    });
    return [...seen].map(([nm, k]) => (k > 1 ? `${k}x ${nm}` : nm)).join(", ");
  };
  const maps = res.breakdown.by_map.map((m) => mapName(m.map, file.setup)), b = s.battles;
  const changed = Object.entries(setup.options || {}).map(([k, v]) => `${k}=${typeof v === "object" ? JSON.stringify(v) : v}`);
  return [`BattleROM: ${setup.teams.map((t) => t.name).join(" vs ")}, ${b} battle${b === 1 ? "" : "s"}`,
    ...setup.teams.map((t) => `${t.name}, played by ${driversText(t)}: ${units(t)}`),
    ...setup.teams.map((t) => `${t.name} won ${s.teams[t.name].wins} (${winRateText(s.teams[t.name].wins, b)})`),
    `Draws ${s.draws}, average ${s.mean_turns.toFixed(1)} turns, ${s.hit_turn_cap} reached the turn cap (${s.max_turns})${file.crashed.length ? `, ${file.crashed.length} crashed` : ""}`,
    `Map: ${maps.length > 6 ? `${maps.slice(0, 6).join(", ")} and ${maps.length - 6} more` : maps.join(", ") || "not recorded"}`,
    ...(changed.length ? [`Changed options: ${changed.join(", ")}`] : []),
    ...(setup.teams.some((t) => t.settings && Object.keys(t.settings).length) ? ["Bot settings were changed (they are in the saved run file)"] : []),
    `Batch seed ${file.batch_seed}, build ${file.build}`].join("\n");
}
async function copySummary() {
  const [file, res] = await Promise.all([api("save_run", { run: lab.run, head: true }), api("results", { run: lab.run, filter: {}, from: 1, to: 1 })]);
  if (file.error || res.error) { setStatus(file.error || res.error); return; }
  const text = runSummary(file, res), out = $("summary-text");
  try { await navigator.clipboard.writeText(text); out.hidden = true; setStatus("Summary copied"); }
  catch (e) { out.value = text; out.hidden = false; out.focus(); out.select(); setStatus("The browser refused to copy: the summary is selected, copy it from the box"); }
}
$("copy-summary").addEventListener("click", copySummary);
$("export-csv").addEventListener("click", exportCsv);
