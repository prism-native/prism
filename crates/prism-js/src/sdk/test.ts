(function () {
  const internal = globalThis.__prismInternal;
  const suite: Array<{ name: string; fn: () => void }> = [];

  globalThis.prism.test = {
    run(name, fn) {
      suite.push({ name: String(name), fn });
    },
    assert(cond, msg = "Assertion failed") {
      if (!cond) throw new Error(msg);
    },
    assertEqual(actual, expected, msg = "") {
      if (!Object.is(actual, expected)) {
        throw new Error(
          (msg ? msg + ": " : "") +
            `expected ${JSON.stringify(expected)}, got ${JSON.stringify(actual)}`
        );
      }
    },
    assertThrows(fn, msg = "Expected function to throw") {
      let threw = false;
      try { fn(); } catch (_) { threw = true; }
      if (!threw) throw new Error(msg);
    },
    wait(ms = 0) {
      return new Promise((resolve) => setTimeout(resolve, Number(ms) || 0));
    },
    layout(w = 960, h = 640) {
      __prism_test_layout(Number(w), Number(h));
    },
    click(el) {
      if (el && typeof el.id === "number") {
        const fn = internal.clickHandlers.get(el.id);
        if (fn) fn();
      }
    },
    type(el, text) {
      if (el && typeof el.id === "number") {
        const val = __prism_test_type(el.id, String(text));
        const fn = internal.changeHandlers.get(el.id);
        if (fn) fn(val);
        return val;
      }
      return "";
    },
    getRect(el) {
      if (!el || typeof el.id !== "number") return null;
      return JSON.parse(__prism_test_get_rect(el.id));
    },
    snapshot() {
      return JSON.parse(__prism_test_snapshot());
    },
    a11yTree() {
      return JSON.parse(__prism_test_a11y_tree());
    },
    _runAll() {
      const results = [];
      for (const t of suite) {
        try {
          t.fn();
          results.push({ name: t.name, pass: true });
        } catch (err) {
          results.push({
            name: t.name,
            pass: false,
            error: err && err.message ? err.message : String(err),
          });
        }
      }
      return JSON.stringify(results);
    },
  };

  delete globalThis.__prismInternal;
})();
