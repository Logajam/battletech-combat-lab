// replay_handover.js - BIG THINGS KEPT IN THE BROWSER (replay records and what carries them), and how a record's steps are read.
// localStorage holds only a few million characters, and a long battle between many units records far more (72 million for a
// 68-turn battle of 51 units, 2026-12-31: the Viewer stayed blank). So what it refuses goes into IndexedDB, and the key
// holds only the note {"in_db": name} saying where to look. Loaded by index.html and play.html.
const REPLAY_DB = (mode, work) => new Promise((done, fail) => {
  const open = indexedDB.open("battlerom-replay", 1);
  open.onupgradeneeded = () => open.result.createObjectStore("replay");
  open.onerror = () => fail(open.error);
  open.onsuccess = () => {
    const db = open.result, tx = db.transaction("replay", mode), req = work(tx.objectStore("replay"));
    tx.oncomplete = () => { db.close(); done(req.result); };
    tx.onerror = tx.onabort = () => { db.close(); fail(tx.error); };
  };
});
// Keeps `value` under `key` of `store` (localStorage or sessionStorage). True at once when the store takes it (the caller may then
// open a new tab from the same click), else a promise of true, or of false when the browser will keep it nowhere.
function stash(store, key, value) {
  const text = JSON.stringify(value);
  try { store.setItem(key, text); return true; } catch (e) { /* too big, full or off */ }
  // sessionStorage is one tab's own: so is its entry in the database
  const name = store === sessionStorage ? `${key}:${Date.now()}:${Math.random()}` : key;
  return REPLAY_DB("readwrite", (s) => s.put(text, name))
    .then(() => { store.setItem(key, JSON.stringify({ in_db: name })); return true; })
    .catch(() => false);
}
// what was kept under `key`, or null
async function unstash(store, key) {
  try {
    const value = JSON.parse(store.getItem(key) || "null");
    return value && value.in_db ? JSON.parse((await REPLAY_DB("readonly", (s) => s.get(value.in_db))) || "null") : value;
  } catch (e) { return null; }
}
// the replay's {record, setup, orders, seed}, from the Lab page to the play page or back
const handReplay = (meta) => stash(localStorage, "bm_replay", meta);
const takeReplay = () => unstash(localStorage, "bm_replay");
// A RECORD'S STEPS WITH EVERY UNIT IN EACH: a step holds only the units that changed since the one before (history.rs), so the
// others are carried forward. A new list (the record itself stays small, to be saved or handed on); the unit states are shared,
// not copied. Steps that already hold every unit (a live feed's, an older saved record's) come out the same.
function fullStates(steps) {
  let state = {};
  return (steps || []).map((s) => ({ ...s, state: (state = { ...state, ...s.state }) }));
}
