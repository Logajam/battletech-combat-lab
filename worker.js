// One of the page's battle players: an instance of the engine module in its own thread. The page (engine.js) hands it a
// batch (`prepare`) and then battle numbers (`play`); it answers each with the battle's line for the results.
// A battle that crashes the engine stops the instance (a WebAssembly panic cannot be caught); the worker records the
// crash with its seed, starts a fresh instance, prepares it again and carries on, as the desktop Lab does with a thread.
// The same file runs the page's coordinator (engine.js `makeCoord`, code review E10): its "call" asks the module any question
// by name and answers with {answer}.
"use strict";
importScripts("wasmio.js?v=7007ef6c");

let module = null, engine = null, prepared = null;
let coordDefaults = null;   // the coordinator's defaults.json, sent again to a fresh instance after a panic

async function fresh() {
  engine = await makeEngine(module);
  if (prepared) {
    engine.call("files", { defaults: prepared.defaults, files: prepared.files });
    engine.call("prepare", { setup: prepared.setup });
  }
}

// one message at a time, in the order they came: a message that arrives while a fresh instance is being started waits for it
let queue = Promise.resolve();
onmessage = (e) => { queue = queue.then(() => handle(e)); };

async function handle(e) {
  const { id, cmd } = e.data;
  const reply = (body) => postMessage({ id, ...body });
  try {
    if (cmd === "init") {
      module = e.data.module;
      engine = await makeEngine(module);
      reply({ ok: true });
    } else if (cmd === "prepare") {
      prepared = { defaults: e.data.defaults, files: e.data.files, setup: e.data.setup };
      engine.call("files", { defaults: prepared.defaults, files: prepared.files });
      reply(engine.call("prepare", { setup: prepared.setup }));
    } else if (cmd === "call") {
      // the coordinator: one question by name; a panic loses this instance's runs, and a fresh one is started
      const { name, request } = e.data;
      if (name === "files" && request && request.defaults) coordDefaults = request.defaults;
      try {
        reply({ answer: engine.call(name, request) });
      } catch (err) {
        const msg = engine.panic || String(err);
        engine = await makeEngine(module);
        if (coordDefaults) engine.call("files", { defaults: coordDefaults });
        reply({ answer: { error: "the engine stopped while answering '" + name + "': " + msg } });
      }
    } else if (cmd === "play") {
      try {
        reply(engine.call("play", { sim: e.data.sim }));
      } catch (err) {
        // the engine stopped inside this battle
        const msg = engine.panic || String(err);
        await fresh();
        const seed = engine.call("seed", { run_seed: prepared.setup.seed ?? 1, sim: e.data.sim }).seed;
        reply({ crash: true, line: { sim: e.data.sim, seed, crashed: msg, board: null, zones: null } });
      }
    } else if (cmd === "eval") {
      // the unit editor's question (BV, can it play) on an edited text: a text that crashes the engine stops only this instance
      try {
        engine.call("files", { defaults: e.data.defaults });
        reply(engine.call("unit_eval", { text: e.data.text }));
      } catch (err) {
        const msg = engine.panic || String(err);
        engine = await makeEngine(module);
        reply({ error: "the engine could not read this design: " + msg });
      }
    } else if (cmd === "history" || cmd === "page") {
      // answered on a fresh instance when the battle crashes it
      try {
        if (cmd === "history") engine.call("files", { defaults: e.data.defaults, files: e.data.files });
        reply(engine.call(cmd, e.data.request));
      } catch (err) {
        const msg = engine.panic || String(err);
        engine = await makeEngine(module);
        reply({ error: "this battle crashes when played again: " + msg });
      }
    }
  } catch (err) {
    reply({ error: String(err && err.message || err) });
  }
}
