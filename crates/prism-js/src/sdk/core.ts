(function () {
  const internal = {
    clickHandlers: new Map(),
    changeHandlers: new Map(),
    submitHandlers: new Map(),
    menuHandlers: [],
    fileDropHandlers: [],
    shortcutHandlers: new Map(),
    jsPlugins: new Map(),
    timerCallbacks: new Map(),
    httpPending: new Map(),
    nextTimerId: 1,
    nextHttpId: 1,
  };

  globalThis.__prismInternal = internal;

  globalThis.console = {
    log: (...args) =>
      __prism_log(
        args
          .map((a) => (typeof a === "object" && a !== null ? JSON.stringify(a) : String(a)))
          .join(" ")
      ),
    warn: (...args) => __prism_log("[WARN] " + args.map(String).join(" ")),
    error: (...args) => __prism_log("[ERROR] " + args.map(String).join(" ")),
  };

  globalThis.setTimeout = (fn, ms = 0) => {
    const id = internal.nextTimerId++;
    internal.timerCallbacks.set(id, { fn, repeat: false });
    __prism_schedule_timer(id, Number(ms) || 1, false);
    return id;
  };

  globalThis.clearTimeout = (id) => {
    internal.timerCallbacks.delete(id);
    __prism_cancel_timer(Number(id) || 0);
  };

  globalThis.setInterval = (fn, ms = 16) => {
    const id = internal.nextTimerId++;
    internal.timerCallbacks.set(id, { fn, repeat: true });
    __prism_schedule_timer(id, Math.max(1, Number(ms) || 16), true);
    return id;
  };

  globalThis.clearInterval = globalThis.clearTimeout;
  globalThis.queueMicrotask = (fn) => Promise.resolve().then(fn);

  globalThis.fetch = (url, opts = {}) => {
    const id = internal.nextHttpId++;
    const method = (opts.method || "GET").toUpperCase();
    const headers = JSON.stringify(opts.headers || {});
    const body = opts.body != null ? String(opts.body) : "";
    return new Promise((resolve, reject) => {
      internal.httpPending.set(id, { resolve, reject });
      __prism_http_request(id, String(url), method, headers, body);
    });
  };

  globalThis.prism = {};
})();
