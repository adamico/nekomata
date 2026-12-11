// Runs in the page before any of its scripts (Playwright init script).
// It watches the game without changing how it runs:
//
// - It catches emscripten's `Module.onAbort`. The shell's `var Module = {...}`
//   assigns through the accessor below, so the hook survives it.
// - It splices an AnalyserNode in front of every AudioContext's destination,
//   so the test can read what would reach the speakers.
//
// `window.__smokeFault` (set by the test before this runs) injects a failure,
// to show the test catches it:
//
// - "abort": when the game first connects audio to the speakers, call
//   emscripten's own abort, as a native crash on first sound play would.
// - "silent": drop the connection to the speakers, so no signal arrives.
(() => {
  const fault = window.__smokeFault || "";
  const smoke = {
    aborts: [],
    analysers: new Map(),
    abortJs: null,
  };
  window.__smoke = smoke;

  let module;
  Object.defineProperty(window, "Module", {
    configurable: true,
    get() {
      return module;
    },
    set(value) {
      module = value;
      if (!value || typeof value !== "object") return;
      const prev = value.onAbort;
      if (prev && prev.__smoke) return;
      const hook = (what) => {
        smoke.aborts.push(String(what));
        if (prev) prev(what);
      };
      hook.__smoke = true;
      value.onAbort = hook;
    },
  });

  // For the "abort" fault: keep emscripten's abort import (`__abort_js`, what
  // C `abort()` and a Rust panic call) as the wasm is instantiated.
  if (fault === "abort") {
    const grab = (imports) => {
      for (const ns of Object.values(imports || {})) {
        for (const fn of Object.values(ns || {})) {
          if (typeof fn === "function" && fn.name === "__abort_js") {
            smoke.abortJs = fn;
          }
        }
      }
    };
    for (const name of ["instantiate", "instantiateStreaming"]) {
      const orig = WebAssembly[name];
      WebAssembly[name] = function (source, imports) {
        grab(imports);
        return orig.apply(this, arguments);
      };
    }
  }

  const connect = AudioNode.prototype.connect;
  AudioNode.prototype.connect = function (dest) {
    if (!(dest instanceof AudioDestinationNode)) {
      return connect.apply(this, arguments);
    }
    const ctx = dest.context;
    let analyser = smoke.analysers.get(ctx);
    if (!analyser) {
      analyser = ctx.createAnalyser();
      analyser.fftSize = 2048;
      connect.call(analyser, dest);
      smoke.analysers.set(ctx, analyser);
    }
    if (fault === "abort") {
      if (!smoke.abortJs) throw new Error("smoke: no __abort_js import to call");
      smoke.abortJs();
    }
    if (fault === "silent") return dest;
    const args = Array.from(arguments);
    args[0] = analyser;
    connect.apply(this, args);
    return dest;
  };

  // What the test polls: each context's state, and the loudest sample the
  // analysers hold right now.
  smoke.sample = () => {
    const states = [];
    let peak = 0;
    const buf = new Float32Array(2048);
    for (const [ctx, analyser] of smoke.analysers) {
      states.push(ctx.state);
      analyser.getFloatTimeDomainData(buf);
      for (const v of buf) peak = Math.max(peak, Math.abs(v));
    }
    return { states, peak, aborts: smoke.aborts.slice() };
  };
})();
