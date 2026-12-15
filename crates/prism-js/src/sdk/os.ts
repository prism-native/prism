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
      exists(path) {
        return __prism_fs_exists(String(path));
      },
      readDir(path) {
        const res = __prism_fs_read_dir(String(path));
        if (res.startsWith("__ERR__:")) throw new Error(res.slice(8));
        return JSON.parse(res);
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
      create(opts = {}) {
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
    _dispatchShortcut(combo) {
      const fn = internal.shortcutHandlers.get(String(combo).toLowerCase());
      if (fn) {
        fn();
        return true;
      }
      return false;
    },
  });
})();
