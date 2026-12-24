(function () {
  const internal = globalThis.__prismInternal;

  function unwrap(res: string): string {
    if (res.startsWith("__ERR__:")) throw new Error(res.slice(8));
    return res;
  }

  Object.assign(globalThis.prism, {
    dialog: {
      openFile(title = "Select a file") {
        const options: any = typeof title === "object" ? title : {};
        const label = typeof title === "string" ? title : String(options.title || "Select a file");
        const result = __prism_open_file_dialog_ex(label, JSON.stringify(options));
        return result.length > 0 ? result : null;
      },
      openFiles(options: any = {}) {
        return JSON.parse(
          __prism_open_files_dialog(String(options.title || "Select files"), JSON.stringify(options))
        );
      },
      saveFile(title: any = "Save file") {
        const options: any = typeof title === "object" && title !== null ? title : {};
        const label = typeof title === "string" ? title : String(options.title || "Save file");
        const result = __prism_save_file_dialog_ex(label, JSON.stringify(options));
        return result.length > 0 ? result : null;
      },
      openFolder(title = "Select a folder") {
        const result = __prism_open_folder_dialog(String(title));
        return result.length > 0 ? result : null;
      },
      alert(title = "Prism", message = "") {
        __prism_show_message(String(title), String(message));
      },
      confirm(title = "Prism", message = "") {
        return __prism_confirm(String(title), String(message));
      },
    },
    fs: {
      readText: (path) => unwrap(__prism_fs_read_text(String(path))),
      writeText: (path, content) => (unwrap(__prism_fs_write_text(String(path), String(content))), true),
      readBytes: (path) => unwrap(__prism_fs_read_bytes(String(path))),
      writeBytes: (path, base64) => (unwrap(__prism_fs_write_bytes(String(path), String(base64))), true),
      exists: (path) => __prism_fs_exists(String(path)),
      mkdir: (path) => (unwrap(__prism_fs_mkdir(String(path))), true),
      remove: (path) => (unwrap(__prism_fs_remove(String(path))), true),
      rename: (from, to) => (unwrap(__prism_fs_rename(String(from), String(to))), true),
      copy: (from, to) => (unwrap(__prism_fs_copy(String(from), String(to))), true),
      stat: (path) => JSON.parse(unwrap(__prism_fs_stat(String(path)))),
      readDir: (path) => JSON.parse(unwrap(__prism_fs_read_dir(String(path)))),
      watch(path, cb) {
        const id = internal.nextWatchId++;
        if (typeof cb === "function") internal.fsWatchHandlers.set(id, cb);
        __prism_fs_watch(id, String(path));
        return id;
      },
      unwatch(id) {
        internal.fsWatchHandlers.delete(Number(id));
        return __prism_fs_unwatch(Number(id));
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
        const normalized = (Array.isArray(items) ? items : []).map((entry: any) => {
          if (entry === "---" || entry?.separator) {
            return { id: "", label: "---" };
          }
          const id = entry?.id ? String(entry.id) : `__menu_ctx_${internal.nextMenuId++}`;
          if (typeof entry?.onClick === "function") {
            internal.menuItemHandlers.set(id, entry.onClick);
          }
          return { id, label: String(entry?.label || "") };
        });
        __prism_menu_popup(JSON.stringify(normalized));
      },
      setBar(menus = []) {
        const normalized = (Array.isArray(menus) ? menus : []).map((top: any) => ({
          label: String(top?.label || ""),
          items: (Array.isArray(top?.items) ? top.items : []).map((entry: any) => {
            if (entry === "---" || entry?.separator) {
              return { id: "", label: "", separator: true };
            }
            const id = entry?.id ? String(entry.id) : `__menu_bar_${internal.nextMenuId++}`;
            if (typeof entry?.onClick === "function") {
              internal.menuItemHandlers.set(id, entry.onClick);
            }
            return { id, label: String(entry?.label || ""), separator: false };
          }),
        }));
        __prism_menu_set_bar(JSON.stringify(normalized));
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
      set: (service, key, secret) =>
        (unwrap(__prism_secret_set(String(service), String(key), String(secret))), true),
      get(service, key) {
        const res = __prism_secret_get(String(service), String(key));
        return res.startsWith("__VAL__:") ? res.slice(8) : null;
      },
      delete: (service, key) => __prism_secret_delete(String(service), String(key)),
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
        const id = Number(unwrap(__prism_db_open(String(path))));
        return {
          id,
          execute: (sql, params = []) =>
            Number(unwrap(__prism_db_execute(id, String(sql), JSON.stringify(params)))),
          query: (sql, params = []) =>
            JSON.parse(unwrap(__prism_db_query(id, String(sql), JSON.stringify(params)))),
          close: () => __prism_db_close(id),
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
      unregister(scheme) {
        return __prism_deeplink_unregister(String(scheme));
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
      get(name) {
        const value = __prism_env_get(String(name));
        return value.length > 0 ? value : null;
      },
      args() {
        return JSON.parse(__prism_env_args());
      },
      cwd() {
        return __prism_env_cwd();
      },
      arch() {
        return __prism_env_arch();
      },
      family() {
        return __prism_env_family();
      },
      hostname() {
        return __prism_env_hostname();
      },
      locale() {
        return __prism_env_locale();
      },
      cpus() {
        return __prism_env_cpus();
      },
    },
    clipboard: {
      readText() {
        return __prism_clipboard_read();
      },
      writeText(text) {
        return __prism_clipboard_write(String(text));
      },
      readImage() {
        const value = __prism_clipboard_read_image();
        return value.length > 0 ? value : null;
      },
      writeImage(base64Png) {
        return __prism_clipboard_write_image(String(base64Png));
      },
      clear() {
        return __prism_clipboard_clear();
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
      run: (cmd, args = []) => {
        const result = JSON.parse(
          unwrap(__prism_process_run(String(cmd), JSON.stringify(args.map(String))))
        );
        globalThis.prism.events.emit("process-exit", {
          command: String(cmd),
          args: args.map(String),
          status: result.status,
        });
        return result;
      },
      runAsync: (cmd, args = []) => {
        const id = internal.nextProcessId++;
        const stringArgs = args.map(String);
        return new Promise((resolve, reject) => {
          internal.processPending.set(id, { resolve, reject, cmd: String(cmd), args: stringArgs });
          __prism_process_run_async(id, String(cmd), JSON.stringify(stringArgs));
        });
      },
      spawn(cmd, args = [], opts: any = {}) {
        const id = internal.nextStreamProcId++;
        const stringArgs = args.map(String);
        const spawnOpts = {
          cwd: opts.cwd || undefined,
          env: opts.env || {},
        };
        const pid = Number(
          unwrap(
            __prism_process_spawn(
              id,
              String(cmd),
              JSON.stringify(stringArgs),
              JSON.stringify(spawnOpts)
            )
          )
        );
        internal.processStreams.set(id, {
          cmd: String(cmd),
          args: stringArgs,
          onStdout: opts.onStdout,
          onStderr: opts.onStderr,
          onExit: opts.onExit,
          onError: opts.onError,
        });
        return {
          id,
          pid,
          write: (data: string) => __prism_process_write(id, String(data)),
          kill: () => __prism_process_kill(id),
        };
      },
    },
    openUrl(url) {
      return __prism_open_url(String(url));
    },
    shell: {
      openPath(path) {
        return __prism_shell_open_path(String(path));
      },
      showInFolder(path) {
        return __prism_shell_show_in_folder(String(path));
      },
      trash(path) {
        return __prism_shell_trash(String(path));
      },
    },
    screen: {
      displays() {
        return JSON.parse(__prism_screen_displays());
      },
      primary() {
        const all = JSON.parse(__prism_screen_displays());
        return all.find((d: any) => d.isPrimary) || all[0] || null;
      },
    },
    fonts: {
      load(path) {
        unwrap(__prism_fonts_load(String(path)));
        return true;
      },
      families() {
        return JSON.parse(__prism_fonts_families());
      },
    },
    crypto: {
      sha256: (text) => __prism_sha256(String(text)),
      sha256Bytes: (base64) => unwrap(__prism_crypto_sha256_bytes(String(base64))),
      hmacSha256: (key, data) => __prism_crypto_hmac_sha256(String(key), String(data)),
      randomBytes: (length = 32) => unwrap(__prism_crypto_random_bytes(Number(length))),
      uuid: () => __prism_crypto_uuid(),
      verifyEd25519: (payload, signatureBase64, publicKeyBase64) =>
        __prism_verify_update_signature(
          String(payload),
          String(signatureBase64),
          String(publicKeyBase64)
        ),
    },
    network: {
      isOnline: () => __prism_network_is_online(),
      localIp: () => {
        const ip = __prism_network_local_ip();
        return ip.length > 0 ? ip : null;
      },
      checkPort: (host, port, timeoutMs = 1500) =>
        __prism_network_check_port(String(host), Number(port), Number(timeoutMs)),
      onChange(fn) {
        return globalThis.prism.events.on("network-status", (ev: any) => fn(Boolean(ev?.online)));
      },
    },
    archive: {
      zip: (srcPath, destZip) => (unwrap(__prism_archive_zip(String(srcPath), String(destZip))), true),
      unzip: (zipPath, destDir) =>
        (unwrap(__prism_archive_unzip(String(zipPath), String(destDir))), true),
    },
    audio: {
      beep: () => __prism_audio_beep(),
      play: (path, opts: any = {}) => __prism_audio_play(String(path), Boolean(opts?.loop)),
      stop: () => __prism_audio_stop(),
    },
    events: {
      on(name, handler) {
        if (typeof handler !== "function") return () => {};
        const key = String(name);
        let handlers = internal.eventHandlers.get(key);
        if (!handlers) {
          handlers = new Set();
          internal.eventHandlers.set(key, handlers);
        }
        handlers.add(handler);
        return () => {
          handlers.delete(handler);
          if (handlers.size === 0) internal.eventHandlers.delete(key);
        };
      },
      off(name, handler) {
        const handlers = internal.eventHandlers.get(String(name));
        if (!handlers) return;
        handlers.delete(handler);
        if (handlers.size === 0) internal.eventHandlers.delete(String(name));
      },
      once(name, handler) {
        if (typeof handler !== "function") return () => {};
        const unsub = globalThis.prism.events.on(name, (payload: any) => {
          unsub();
          handler(payload);
        });
        return unsub;
      },
      emit(name, payload = null) {
        const handlers = internal.eventHandlers.get(String(name));
        if (handlers) {
          for (const handler of [...handlers]) handler(payload);
        }
      },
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
      center: () => __prism_window_action("center", 0, 0),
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
      onSecondInstance(fn) {
        return globalThis.prism.events.on("second-instance", fn);
      },
    },
    permissions: {
      get() {
        return JSON.parse(__prism_permissions());
      },
    },
    updater: {
      async check(manifestUrl) {
        const current = __prism_app_version();
        const res = await fetch(String(manifestUrl));
        if (!res.ok) throw new Error("Update check failed: HTTP " + res.status);
        const data = await res.json();
        if (data.payload && data.signature && data.publicKey) {
          if (!__prism_verify_update_signature(String(data.payload), String(data.signature), String(data.publicKey))) {
            throw new Error("Update manifest signature verification failed");
          }
        } else {
          throw new Error("Update manifest is unsigned");
        }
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
          sha256: data.sha256 || "",
          signatureVerified: true,
        };
      },
      stage(url, sha256) {
        return unwrap(__prism_updater_stage(String(url), String(sha256 || "")));
      },
      relaunch(stagedPath) {
        return __prism_updater_relaunch(String(stagedPath));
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
    _dispatchContextMenu(id, x, y) {
      const fn = internal.contextMenuHandlers.get(id);
      if (fn) {
        fn({ x, y });
        return true;
      }
      return false;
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
      const itemHandler = internal.menuItemHandlers.get(menuId);
      if (itemHandler) itemHandler();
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
    _dispatchProcess(id, status, stdout, stderr, error) {
      const pending = internal.processPending.get(id);
      if (!pending) return;
      internal.processPending.delete(id);
      globalThis.prism.events.emit("process-exit", {
        command: pending.cmd,
        args: pending.args,
        status,
      });
      if (error) {
        pending.reject(new Error(error));
      } else {
        pending.resolve({ status, stdout, stderr });
      }
    },
    _dispatchProcessStream(id, kind, text, code) {
      const entry = internal.processStreams.get(id);
      if (!entry) return;
      if (kind === "stdout") {
        if (typeof entry.onStdout === "function") entry.onStdout(text);
      } else if (kind === "stderr") {
        if (typeof entry.onStderr === "function") entry.onStderr(text);
      } else if (kind === "exit") {
        internal.processStreams.delete(id);
        globalThis.prism.events.emit("process-exit", {
          command: entry.cmd,
          args: entry.args,
          status: code,
        });
        if (typeof entry.onExit === "function") entry.onExit(code);
      } else if (kind === "error") {
        internal.processStreams.delete(id);
        if (typeof entry.onError === "function") entry.onError(new Error(text));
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
      globalThis.prism.events.emit("deep-link", { url });
    },
  });
})();
