(function () {
  const internal = globalThis.__prismInternal;

  Object.assign(globalThis.prism, {
    dialog: {
      openFile(title = "Select a file") {
        const result = __prism_open_file_dialog(String(title));
        return result.length > 0 ? result : null;
      },
      saveFile(title = "Save file") {
        const result = __prism_save_file_dialog(String(title));
        return result.length > 0 ? result : null;
      },
      openFolder(title = "Select a folder") {
        const result = __prism_open_folder_dialog(String(title));
        return result.length > 0 ? result : null;
      },
      alert(title = "Prism", message = "") {
        __prism_show_message(String(title), String(message));
      },
    },
    fs: {
      readText(path) {
        const res = __prism_fs_read_text(String(path));
        if (res.startsWith("__ERR__:")) throw new Error(res.slice(8));
        return res;
      },
      writeText(path, content) {
        const res = __prism_fs_write_text(String(path), String(content));
        if (res.startsWith("__ERR__:")) throw new Error(res.slice(8));
        return true;
      },
      readBytes(path) {
        const res = __prism_fs_read_bytes(String(path));
        if (res.startsWith("__ERR__:")) throw new Error(res.slice(8));
        return res;
      },
      writeBytes(path, base64) {
        const res = __prism_fs_write_bytes(String(path), String(base64));
        if (res.startsWith("__ERR__:")) throw new Error(res.slice(8));
        return true;
      },
      exists(path) {
        return __prism_fs_exists(String(path));
      },
      mkdir(path) {
        const res = __prism_fs_mkdir(String(path));
        if (res.startsWith("__ERR__:")) throw new Error(res.slice(8));
        return true;
      },
      remove(path) {
        const res = __prism_fs_remove(String(path));
        if (res.startsWith("__ERR__:")) throw new Error(res.slice(8));
        return true;
      },
      rename(from, to) {
        const res = __prism_fs_rename(String(from), String(to));
        if (res.startsWith("__ERR__:")) throw new Error(res.slice(8));
        return true;
      },
      copy(from, to) {
        const res = __prism_fs_copy(String(from), String(to));
        if (res.startsWith("__ERR__:")) throw new Error(res.slice(8));
        return true;
      },
      stat(path) {
        const res = __prism_fs_stat(String(path));
        if (res.startsWith("__ERR__:")) throw new Error(res.slice(8));
        return JSON.parse(res);
      },
      readDir(path) {
        const res = __prism_fs_read_dir(String(path));
        if (res.startsWith("__ERR__:")) throw new Error(res.slice(8));
        return JSON.parse(res);
      },
      watch(path, cb) {
        const id = internal.nextWatchId++;
        if (typeof cb === "function") internal.fsWatchHandlers.set(id, cb);
        __prism_fs_watch(id, String(path));
        return id;
      },
    },
    path: {
      home: () => __prism_path_get("home"),
      desktop: () => __prism_path_get("desktop"),
      documents: () => __prism_path_get("documents"),
      downloads: () => __prism_path_get("downloads"),
      appData: () => __prism_path_get("appData"),
      temp: () => __prism_path_get("temp"),
      join: (...parts) => parts.map(String).join("/").replace(/\/+/g, "/"),
    },
    theme: {
      current: () => __prism_theme_current(),
      onChange(fn) {
        if (typeof fn === "function") internal.themeHandlers.push(fn);
      },
    },
    menu: {
      popup(items = []) {
        __prism_menu_popup(JSON.stringify(items));
      },
    },
    notifications: {
      show(opts: any = {}) {
        const title = typeof opts === "string" ? opts : String(opts.title || "Prism");
        const body = typeof opts === "string" ? "" : String(opts.body || "");
        return __prism_notify(title, body);
      },
    },
    secrets: {
      set(service, key, secret) {
        const res = __prism_secret_set(String(service), String(key), String(secret));
        if (res.startsWith("__ERR__:")) throw new Error(res.slice(8));
        return true;
      },
      get(service, key) {
        const res = __prism_secret_get(String(service), String(key));
        return res.startsWith("__VAL__:") ? res.slice(8) : null;
      },
      delete(service, key) {
        return __prism_secret_delete(String(service), String(key));
      },
    },
    tray: {
      create(opts: any = {}) {
        const tooltip = String(opts.tooltip || "Prism");
        const items = Array.isArray(opts.items) ? opts.items : [];
        __prism_tray_create(tooltip, JSON.stringify(items));
      },
      setTooltip(tooltip) {
        __prism_tray_set_tooltip(String(tooltip));
      },
      destroy() {
        __prism_tray_destroy();
      },
    },
    globalShortcut: {
      register(combo, fn) {
        const key = String(combo);
        if (typeof fn === "function") {
          internal.globalShortcutHandlers.set(key.toLowerCase(), fn);
        }
        __prism_global_shortcut_register(key);
      },
      unregisterAll() {
        internal.globalShortcutHandlers.clear();
        __prism_global_shortcut_clear();
      },
    },
    db: {
      open(path = ":memory:") {
        const res = __prism_db_open(String(path));
        if (res.startsWith("__ERR__:")) throw new Error(res.slice(8));
        const id = Number(res);
        return {
          id,
          execute(sql, params = []) {
            const out = __prism_db_execute(id, String(sql), JSON.stringify(params));
            if (out.startsWith("__ERR__:")) throw new Error(out.slice(8));
            return Number(out);
          },
          query(sql, params = []) {
            const out = __prism_db_query(id, String(sql), JSON.stringify(params));
            if (out.startsWith("__ERR__:")) throw new Error(out.slice(8));
            return JSON.parse(out);
          },
          close() {
            return __prism_db_close(id);
          },
        };
      },
    },
    autostart: {
      enable(name = "PrismApp") {
        return __prism_autostart_set(String(name), true);
      },
      disable(name = "PrismApp") {
        return __prism_autostart_set(String(name), false);
      },
      isEnabled(name = "PrismApp") {
        return __prism_autostart_is_enabled(String(name));
      },
    },
    deepLink: {
      register(scheme) {
        return __prism_deeplink_register(String(scheme));
      },
      onOpen(fn) {
        if (typeof fn === "function") internal.deepLinkHandlers.push(fn);
      },
    },
    power: {
      preventSleep(prevent = true) {
        return __prism_power_prevent_sleep(Boolean(prevent));
      },
    },
    env: {
      os() {
        return __prism_env_os();
      },
    },
    clipboard: {
      readText() {
        return __prism_clipboard_read();
      },
      writeText(text) {
        return __prism_clipboard_write(String(text));
      },
    },
    storage: {
      get(key) {
        const res = __prism_storage_get(String(key));
        return res.startsWith("__VAL__:") ? res.slice(8) : null;
      },
      set(key, value) {
        __prism_storage_set(String(key), String(value));
      },
      remove(key) {
        __prism_storage_remove(String(key));
      },
      clear() {
        __prism_storage_clear();
      },
      keys() {
        return JSON.parse(__prism_storage_keys());
      },
    },
    process: {
      run(cmd, args = []) {
        const res = __prism_process_run(String(cmd), JSON.stringify(args.map(String)));
        if (res.startsWith("__ERR__:")) throw new Error(res.slice(8));
        return JSON.parse(res);
      },
    },
    openUrl(url) {
      return __prism_open_url(String(url));
    },
    window: {
      setTitle(title) {
        __prism_set_window_title(String(title));
      },
      minimize: () => __prism_window_action("minimize", 0, 0),
      maximize: () => __prism_window_action("maximize", 0, 0),
      unmaximize: () => __prism_window_action("unmaximize", 0, 0),
      setFullscreen: (on) => __prism_window_action("fullscreen", on ? 1 : 0, 0),
      setAlwaysOnTop: (on) => __prism_window_action("alwaysOnTop", on ? 1 : 0, 0),
      setDecorations: (on) => __prism_window_action("decorations", on ? 1 : 0, 0),
      setResizable: (on) => __prism_window_action("resizable", on ? 1 : 0, 0),
      setSize: (w, h) => __prism_window_action("size", Number(w), Number(h)),
      setPosition: (x, y) => __prism_window_action("position", Number(x), Number(y)),
      show: () => __prism_window_action("show", 0, 0),
      hide: () => __prism_window_action("hide", 0, 0),
      focus: () => __prism_window_action("focus", 0, 0),
      create(opts: any = {}) {
        const id = String(opts.id || "win-" + Math.floor(Math.random() * 1e9));
        const title = String(opts.title || "Prism Window");
        const width = Number(opts.width || 560);
        const height = Number(opts.height || 420);
        const rootId = opts.root && typeof opts.root.id === "number" ? opts.root.id : 0;
        __prism_window_create(id, title, width, height, rootId);
        return {
          id,
          close() {
            __prism_window_close(id);
          },
        };
      },
      close(id) {
        __prism_window_close(String(id));
      },
      onFileDrop(fn) {
        if (typeof fn === "function") internal.fileDropHandlers.push(fn);
      },
      onResize(fn) {
        if (typeof fn === "function") internal.resizeHandlers.push(fn);
      },
    },
    app: {
      version() {
        return __prism_app_version();
      },
      quit() {
        __prism_quit();
      },
      onMenu(fn) {
        if (typeof fn === "function") internal.menuHandlers.push(fn);
      },
      onShortcut(combo, fn) {
        if (typeof fn === "function") {
          internal.shortcutHandlers.set(String(combo).toLowerCase(), fn);
        }
      },
    },
    updater: {
      async check(manifestUrl) {
        const current = __prism_app_version();
        const res = await fetch(String(manifestUrl));
        if (!res.ok) throw new Error("Update check failed: HTTP " + res.status);
        const data = await res.json();
        const latest = String(data.version || current);
        const parse = (v) => v.replace(/^v/, "").split(".").map((n) => parseInt(n, 10) || 0);
        const c = parse(current);
        const l = parse(latest);
        const available =
          l[0] > c[0] ||
          (l[0] === c[0] && l[1] > c[1]) ||
          (l[0] === c[0] && l[1] === c[1] && l[2] > c[2]);
        return {
          available,
          currentVersion: current,
          latestVersion: latest,
          notes: data.notes || "",
          url: data.url || "",
        };
      },
    },
    plugins: {
      register(name, handlers = {}, version = "1.0.0") {
        internal.jsPlugins.set(String(name), { version: String(version), handlers });
      },
      list() {
        const nativeList = JSON.parse(__prism_plugin_list());
        const scriptList = [];
        for (const [name, p] of internal.jsPlugins.entries()) {
          scriptList.push({
            name,
            version: p.version,
            kind: "js",
            commands: Object.keys(p.handlers),
          });
        }
        return nativeList.concat(scriptList);
      },
      invoke(pluginName, command, payload = null) {
        const jsP = internal.jsPlugins.get(String(pluginName));
        if (jsP) {
          const fn = jsP.handlers[command];
          if (typeof fn !== "function") {
            throw new Error(`Unknown command '${command}' in JS plugin '${pluginName}'`);
          }
          return fn(payload);
        }
        const raw = __prism_plugin_invoke(
          String(pluginName),
          String(command),
          JSON.stringify(payload)
        );
        const res = JSON.parse(raw);
        if (!res.ok) throw new Error(res.error || "Plugin invoke failed");
        return res.value;
      },
    },
    _dispatchClick(id) {
      const fn = internal.clickHandlers.get(id);
      if (fn) fn();
    },
    _dispatchChange(id, value) {
      const fn = internal.changeHandlers.get(id);
      if (fn) fn(value);
    },
    _dispatchSubmit(id, value) {
      const fn = internal.submitHandlers.get(id);
      if (fn) fn(value);
    },
    _dispatchMenu(menuId) {
      for (const fn of internal.menuHandlers) fn(menuId);
    },
    _dispatchTimer(id) {
      const entry = internal.timerCallbacks.get(id);
      if (!entry) return;
      if (!entry.repeat) internal.timerCallbacks.delete(id);
      entry.fn();
    },
    _dispatchHttp(id, status, body, error) {
      const pending = internal.httpPending.get(id);
      if (!pending) return;
      internal.httpPending.delete(id);
      if (error) {
        pending.reject(new Error(error));
      } else {
        pending.resolve({
          ok: status >= 200 && status < 300,
          status,
          text: () => Promise.resolve(body),
          json: () => Promise.resolve(JSON.parse(body)),
        });
      }
    },
    _dispatchFileDrop(path) {
      for (const fn of internal.fileDropHandlers) fn(path);
    },
    _dispatchTheme(theme) {
      for (const fn of internal.themeHandlers) fn(theme);
    },
    _dispatchResize(width, height) {
      for (const fn of internal.resizeHandlers) fn({ width, height });
    },
    _dispatchFsWatch(id, path) {
      const fn = internal.fsWatchHandlers.get(id);
      if (fn) fn(path);
    },
    _dispatchShortcut(combo) {
      const fn = internal.shortcutHandlers.get(String(combo).toLowerCase());
      if (fn) {
        fn();
        return true;
      }
      return false;
    },
    _dispatchWs(id, kind, data) {
      const ws = internal.wsInstances.get(id);
      if (!ws) return;
      if (kind === "open") {
        ws.readyState = 1;
        if (typeof ws.onopen === "function") ws.onopen({ type: "open" });
      } else if (kind === "message") {
        if (typeof ws.onmessage === "function") ws.onmessage({ type: "message", data });
      } else if (kind === "close") {
        ws.readyState = 3;
        internal.wsInstances.delete(id);
        if (typeof ws.onclose === "function") ws.onclose({ type: "close" });
      } else if (kind === "error") {
        ws.readyState = 3;
        internal.wsInstances.delete(id);
        if (typeof ws.onerror === "function") ws.onerror({ type: "error", message: data });
      }
    },
    _dispatchGlobalShortcut(combo) {
      const fn = internal.globalShortcutHandlers.get(String(combo).toLowerCase());
      if (fn) fn();
    },
    _dispatchDeepLink(url) {
      for (const fn of internal.deepLinkHandlers) fn(url);
    },
  });
})();
