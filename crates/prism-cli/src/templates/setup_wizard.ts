/// <reference path="../../../../prism.d.ts" />

declare var __PRISM_SETUP_PAYLOAD: {
  appName: string;
  appVersion: string;
  slug: string;
  bundleJson: string;
  assets: Array<[string, string]>;
};
declare function __prism_install_write_exe(destPath: string, bundleJson: string): string;
declare function __prism_spawn_detached(exePath: string): boolean;

(function () {
  const {
    appName: APP_NAME,
    appVersion: APP_VERSION,
    slug: SLUG,
    bundleJson: APP_BUNDLE_JSON,
    assets: STATIC_ASSETS,
  } = __PRISM_SETUP_PAYLOAD;

  const { box, text, button, input, checkbox, progress, badge, divider, mount } = prism.ui;
  const appConfig: any = JSON.parse(APP_BUNDLE_JSON);

  const defaultDir = prism.path.appData().replace(/\//g, "\\") + "\\Programs\\" + SLUG;
  const installDir = prism.signal(defaultDir);
  const startMenu = prism.signal(true);
  const desktopIcon = prism.signal(true);
  const launchAfter = prism.signal(true);
  const pct = prism.signal(0);
  const statusMsg = prism.signal("Ready to install " + APP_NAME + " on your computer.");
  let installedExePath = "";
  let finished = false;

  const dirInput = input({
    value: installDir,
    style: {
      flexGrow: 1,
      height: 36,
      fontSize: 13,
      backgroundColor: "#0f172a",
      borderColor: "#1e293b",
    },
    onChange: (v) => installDir.set(v),
  });

  const installBtn = button(
    "Install Now",
    {
      width: 140,
      height: 38,
      backgroundColor: "#2563eb",
      hoverBackgroundColor: "#3b82f6",
      borderRadius: 8,
      fontSize: 14,
      color: "#ffffff",
    },
    () => runInstall()
  );

  function psEscape(s: string): string {
    return String(s).replace(/'/g, "''");
  }

  function createShortcut(lnkPath: string, targetExe: string, workDir: string): void {
    const script =
      "$ws = New-Object -ComObject WScript.Shell; " +
      "$s = $ws.CreateShortcut('" + psEscape(lnkPath) + "'); " +
      "$s.TargetPath = '" + psEscape(targetExe) + "'; " +
      "$s.WorkingDirectory = '" + psEscape(workDir) + "'; " +
      "$s.IconLocation = '" + psEscape(targetExe) + ",0'; " +
      "$s.Save()";
    prism.process.run("powershell", ["-NoProfile", "-NonInteractive", "-Command", script]);
  }

  function runInstall(): void {
    if (finished) {
      if (launchAfter() && installedExePath) {
        __prism_spawn_detached(installedExePath);
      }
      prism.app.quit();
      return;
    }

    try {
      const dir = installDir().trim().replace(/[\\/]+$/, "");
      statusMsg.set("Creating installation directory...");
      pct.set(15);
      prism.fs.mkdir(dir);

      installedExePath = dir + "\\" + SLUG + ".exe";
      statusMsg.set("Extracting " + SLUG + ".exe...");
      pct.set(45);
      const writeRes = __prism_install_write_exe(installedExePath, APP_BUNDLE_JSON);
      if (String(writeRes).startsWith("__ERR__:")) {
        throw new Error(String(writeRes).slice(8));
      }

      for (const [rel, b64] of STATIC_ASSETS) {
        const target = dir + "\\" + rel.replace(/\//g, "\\");
        const lastSep = target.lastIndexOf("\\");
        if (lastSep > 0) prism.fs.mkdir(target.slice(0, lastSep));
        prism.fs.writeBytes(target, b64);
      }

      pct.set(70);
      statusMsg.set("Configuring uninstaller & shortcuts...");

      const home = prism.path.home().replace(/\//g, "\\");
      const startMenuLnk =
        home + "\\AppData\\Roaming\\Microsoft\\Windows\\Start Menu\\Programs\\" + APP_NAME + ".lnk";
      const desktopLnk = prism.path.desktop().replace(/\//g, "\\") + "\\" + APP_NAME + ".lnk";
      const regKey = "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\" + SLUG;
      const appUserModelId = "com.prism." + SLUG;
      const uninstallerPath = dir + "\\uninstall.cmd";

      const uninstallCmd = [
        "@echo off",
        'del /f /q "' + startMenuLnk + '" >nul 2>&1',
        'del /f /q "' + desktopLnk + '" >nul 2>&1',
        'reg delete "' + regKey + '" /f >nul 2>&1',
        'reg delete "HKCU\\Software\\Classes\\AppUserModelId\\' + appUserModelId + '" /f >nul 2>&1',
        ...(Array.isArray(appConfig.protocols) ? appConfig.protocols.map((p: any) => 'reg delete "HKCU\\Software\\Classes\\' + String(p.scheme) + '" /f >nul 2>&1') : []),
        ...(Array.isArray(appConfig.fileAssociations) ? appConfig.fileAssociations.flatMap((a: any) => (a.extensions || []).flatMap((e: string) => { const ext = String(e).replace(/^\\./, ''); return ['reg delete "HKCU\\Software\\Classes\\.' + ext + '" /f >nul 2>&1', 'reg delete "HKCU\\Software\\Classes\\' + SLUG + '.' + ext + '" /f >nul 2>&1']; })) : []),
        'start "" /b cmd /c "ping 127.0.0.1 -n 2 >nul & rmdir /s /q ""' + dir + '"""',
      ].join("\r\n");
      prism.fs.writeText(uninstallerPath, uninstallCmd);

      if (startMenu()) createShortcut(startMenuLnk, installedExePath, dir);
      if (desktopIcon()) createShortcut(desktopLnk, installedExePath, dir);

      prism.process.run("reg", ["add", regKey, "/v", "DisplayName", "/d", APP_NAME, "/f"]);
      prism.process.run("reg", ["add", regKey, "/v", "DisplayVersion", "/d", APP_VERSION, "/f"]);
      prism.process.run("reg", ["add", regKey, "/v", "InstallLocation", "/d", dir, "/f"]);
      prism.process.run("reg", ["add", regKey, "/v", "DisplayIcon", "/d", installedExePath, "/f"]);
      prism.process.run("reg", [
        "add",
        regKey,
        "/v",
        "UninstallString",
        "/d",
        '"' + uninstallerPath + '"',
        "/f",
      ]);
      prism.process.run("reg", ["add", "HKCU\\Software\\Classes\\AppUserModelId\\" + appUserModelId, "/v", "DisplayName", "/d", APP_NAME, "/f"]);

      for (const protocol of Array.isArray(appConfig.protocols) ? appConfig.protocols : []) {
        const scheme = String(protocol.scheme || "").replace(/[^a-zA-Z0-9+.-]/g, "");
        if (!scheme) continue;
        const base = "HKCU\\Software\\Classes\\" + scheme;
        prism.process.run("reg", ["add", base, "/ve", "/d", "URL:" + scheme + " Protocol", "/f"]);
        prism.process.run("reg", ["add", base, "/v", "URL Protocol", "/d", "", "/f"]);
        prism.process.run("reg", ["add", base + "\\shell\\open\\command", "/ve", "/d", '"' + installedExePath + '" "%1"', "/f"]);
      }
      for (const association of Array.isArray(appConfig.fileAssociations) ? appConfig.fileAssociations : []) {
        for (const rawExtension of association.extensions || []) {
          const extension = String(rawExtension).replace(/^\./, "").replace(/[^a-zA-Z0-9_-]/g, "");
          if (!extension) continue;
          const extensionKey = "HKCU\\Software\\Classes\\." + extension;
          const fileType = SLUG + "." + extension;
          prism.process.run("reg", ["add", extensionKey, "/ve", "/d", fileType, "/f"]);
          prism.process.run("reg", ["add", "HKCU\\Software\\Classes\\" + fileType + "\\shell\\open\\command", "/ve", "/d", '"' + installedExePath + '" "%1"', "/f"]);
        }
      }
      prism.process.run("reg", [
        "add",
        regKey,
        "/v",
        "NoModify",
        "/t",
        "REG_DWORD",
        "/d",
        "1",
        "/f",
      ]);
      prism.process.run("reg", [
        "add",
        regKey,
        "/v",
        "NoRepair",
        "/t",
        "REG_DWORD",
        "/d",
        "1",
        "/f",
      ]);

      pct.set(100);
      finished = true;
      statusMsg.set("Installed successfully to " + dir);
      installBtn.setText(launchAfter() ? "Launch & Finish" : "Finish");
      installBtn.setStyle({ backgroundColor: "#059669", hoverBackgroundColor: "#10b981" });
    } catch (err: any) {
      statusMsg.set("Install error: " + (err && err.message ? err.message : String(err)));
    }
  }

  mount(
    box(
      {
        width: "100%",
        height: "100%",
        padding: 26,
        gap: 14,
        backgroundColor: "#0b1120",
        flexDirection: "column",
        justifyContent: "space-between",
      },
      [
        box({ flexDirection: "column", gap: 14 }, [
          box({ flexDirection: "row", justifyContent: "space-between", alignItems: "center" }, [
            text("Install " + APP_NAME, { fontSize: 22, height: 30, color: "#f8fafc" }),
            badge("v" + APP_VERSION, {
              height: 24,
              paddingX: 10,
              fontSize: 12,
              backgroundColor: "#1e3a8a",
              color: "#93c5fd",
            }),
          ]),
          text("Choose where to install the application and configure shortcuts.", {
            fontSize: 13,
            height: 20,
            color: "#94a3b8",
          }),
          divider({ backgroundColor: "#1e293b" }),
          box({ flexDirection: "column", gap: 6 }, [
            text("Destination Folder", { fontSize: 12, height: 18, color: "#cbd5e1" }),
            box({ flexDirection: "row", gap: 8, alignItems: "center" }, [
              dirInput,
              button(
                "Browse...",
                {
                  height: 36,
                  paddingX: 14,
                  backgroundColor: "#1e293b",
                  hoverBackgroundColor: "#334155",
                  borderRadius: 7,
                  fontSize: 13,
                },
                () => {
                  const picked = prism.dialog.openFolder("Select Installation Folder");
                  if (picked) installDir.set(picked.replace(/\//g, "\\") + "\\" + SLUG);
                }
              ),
            ]),
          ]),
          box({ flexDirection: "column", gap: 8, paddingY: 4 }, [
            checkbox({
              label: "Create Start Menu shortcut",
              checked: startMenu,
              onChange: (v) => startMenu.set(v),
            }),
            checkbox({
              label: "Create Desktop shortcut",
              checked: desktopIcon,
              onChange: (v) => desktopIcon.set(v),
            }),
            checkbox({
              label: "Launch " + APP_NAME + " when setup finishes",
              checked: launchAfter,
              onChange: (v) => launchAfter.set(v),
            }),
          ]),
        ]),
        box({ flexDirection: "column", gap: 12 }, [
          progress({
            value: pct,
            max: 100,
            style: { width: "100%", height: 8, accentColor: "#38bdf8" },
          }),
          text(statusMsg, { fontSize: 12, height: 18, color: "#94a3b8" }),
          box({ flexDirection: "row", justifyContent: "flex-end", gap: 10 }, [
            button(
              "Cancel",
              {
                height: 38,
                paddingX: 16,
                backgroundColor: "#1e293b",
                hoverBackgroundColor: "#334155",
                borderRadius: 8,
                fontSize: 13,
              },
              () => prism.app.quit()
            ),
            installBtn,
          ]),
        ]),
      ]
    )
  );
})();
