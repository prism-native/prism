(function () {
  const internal = {
    clickHandlers: new Map(),
    contextMenuHandlers: new Map(),
    changeHandlers: new Map(),
    submitHandlers: new Map(),
    menuHandlers: [],
    menuItemHandlers: new Map(),
    nextMenuId: 1,
    fileDropHandlers: [],
    themeHandlers: [],
    resizeHandlers: [],
    fsWatchHandlers: new Map(),
    shortcutHandlers: new Map(),
    globalShortcutHandlers: new Map(),
    deepLinkHandlers: [],
    eventHandlers: new Map(),
    wsInstances: new Map(),
    jsPlugins: new Map(),
    timerCallbacks: new Map(),
    httpPending: new Map(),
    processPending: new Map(),
    processStreams: new Map(),
    nextTimerId: 1,
    nextHttpId: 1,
    nextProcessId: 1,
    nextStreamProcId: 1,
    nextWatchId: 1,
    nextWsId: 1,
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
  globalThis.console.info = globalThis.console.log;
  globalThis.console.debug = globalThis.console.log;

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

  globalThis.fetch = (url, opts: any = {}) => {
    const id = internal.nextHttpId++;
    const method = (opts.method || "GET").toUpperCase();
    const headers = JSON.stringify(opts.headers || {});
    const body = opts.body != null ? String(opts.body) : "";
    return new Promise((resolve, reject) => {
      internal.httpPending.set(id, { resolve, reject });
      __prism_http_request(id, String(url), method, headers, body);
    });
  };

  globalThis.WebSocket = class WebSocket {
    static CONNECTING = 0;
    static OPEN = 1;
    static CLOSING = 2;
    static CLOSED = 3;

    url: string;
    readyState: number;
    onopen: any;
    onmessage: any;
    onclose: any;
    onerror: any;
    _id: number;

    constructor(url: string) {
      this.url = String(url);
      this.readyState = WebSocket.CONNECTING;
      this.onopen = null;
      this.onmessage = null;
      this.onclose = null;
      this.onerror = null;
      this._id = internal.nextWsId++;
      internal.wsInstances.set(this._id, this);
      __prism_ws_connect(this._id, this.url);
    }

    send(data) {
      if (this.readyState !== WebSocket.OPEN) {
        throw new Error("WebSocket is not open");
      }
      __prism_ws_send(this._id, String(data));
    }

    close() {
      if (this.readyState === WebSocket.CLOSED) return;
      this.readyState = WebSocket.CLOSING;
      __prism_ws_close(this._id);
    }
  };

  globalThis.prism = {};
})();
