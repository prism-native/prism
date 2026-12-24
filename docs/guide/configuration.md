# Configuration (`prism.config.json`)

Every Prism app is configured by a `prism.config.json` file in the project root. All fields have sensible defaults.

## Full Schema Example

```json
{
  "name": "My Prism App",
  "appId": "com.prism.my-app",
  "icon": "assets/icon.png",
  "version": "1.0.0",
  "singleInstance": false,
  "protocols": [{ "scheme": "myprism" }],
  "fileAssociations": [{ "extensions": [".myprism"], "mimeType": "application/x-myprism" }],
  "entry": "app.ts",
  "window": {
    "title": "My Prism App",
    "width": 980,
    "height": 660,
    "minWidth": 640,
    "minHeight": 420
  },
  "updater": {
    "enabled": true,
    "manifestUrl": "https://downloads.example.com/my-app/update.json",
    "checkOnLaunch": true,
    "checkIntervalHours": 24,
    "autoDownload": true,
    "autoInstall": false
  },
  "menu": [
    {
      "label": "&File",
      "items": [
        { "id": "file.open", "label": "Open File..." },
        { "separator": true },
        { "id": "file.quit", "label": "Quit" }
      ]
    },
    {
      "label": "&Help",
      "items": [
        { "id": "help.about", "label": "About" }
      ]
    }
  ],
  "permissions": {
    "dialog": true,
    "fs": true,
    "http": true,
    "httpAllowlist": ["api.github.com"],
    "process": false,
    "shell": false,
    "clipboard": true,
    "notifications": true,
    "env": true,
    "secrets": false
  },
  "plugins": [
    { "name": "custom-tools", "path": "./plugins/tools.ts", "enabled": true }
  ]
}
```

## Field Reference

| Field | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `appId` | `string` | *(required)* | Reverse-DNS application ID (e.g. `com.prism.my-app`). Used for OS notifications, macOS `CFBundleIdentifier`, storage folder, and Windows uninstall key. Generated automatically by `prism init` and `prism setup`. |
| `name` | `string` | `"Prism App"` | App display name; also used for window/installer titles and build output names. |
| `icon` | `string` | generated placeholder | Optional PNG/JPEG/WebP path relative to the app directory. |
| `version` | `string` | current Prism version | Semver string exposed via `prism.app.version()` and used by `prism.updater.check()`. |
| `singleInstance` | `boolean` | `false` | Prevents duplicate launches and forwards second-launch arguments through the `second-instance` event. |
| `protocols` | `{ scheme: string }[]` | `[]` | URL schemes to include in platform package metadata. |
| `fileAssociations` | `{ extensions: string[]; mimeType?: string }[]` | `[]` | File extensions and optional MIME types to include in platform package metadata. |
| `entry` | `string` | `"app.ts"` | Entry script (`.ts`, `.tsx`, `.jsx`, or `.js`). Automatically transpiled by OXC if TypeScript/JSX. |
| `window.title` | `string` | `"Prism App"` | Initial native window title. |
| `window.width` | `number` | `960` | Initial logical width in pixels (HiDPI scaled automatically). |
| `window.height` | `number` | `640` | Initial logical height in pixels. |
| `window.minWidth` | `number` | `640` | Minimum logical width enforced by the OS window manager (clamped to `width` if smaller). |
| `window.minHeight` | `number` | `420` | Minimum logical height enforced by the OS window manager (clamped to `height` if smaller). |
| `updater.enabled` | `boolean` | `false` | Enables runtime-managed signed update checks. |
| `updater.manifestUrl` | `string` | *(none)* | URL of the signed update manifest. Required when automatic updates are enabled. |
| `updater.checkOnLaunch` | `boolean` | `true` | Check shortly after startup. |
| `updater.checkIntervalHours` | `number` | `24` | Repeat check interval; `0` disables polling. |
| `updater.autoDownload` | `boolean` | `false` | Download and SHA-256 verify available updates automatically. |
| `updater.autoInstall` | `boolean` | `false` | Relaunch into a downloaded update automatically. Keep disabled to ask the user first. |
| `menu` | `MenuBarItemConfig[]` | File + Help | Native OS menu bar definition (`muda`). Clicks fire `prism.app.onMenu(id)`. |
| `permissions.dialog` | `boolean` | `true` | Enables `prism.dialog.*`. |
| `permissions.fs` | `boolean` | `false` | Enables `prism.fs.*`. |
| `permissions.http` | `boolean` | `false` | Enables `fetch()` and `prism.updater.check()`. |
| `permissions.httpAllowlist` | `string[]` | `[]` | If non-empty, restricts `fetch()` to matching hostnames/subdomains. |
| `permissions.process` | `boolean` | `false` | Enables `prism.process.run()`. |
| `permissions.shell` | `boolean` | `false` | Enables safe OS shell helpers such as `prism.shell.openPath()` and `showInFolder()`. |
| `permissions.clipboard` | `boolean` | `true` | Enables text and image clipboard access. |
| `permissions.notifications` | `boolean` | `true` | Enables native notifications. |
| `permissions.env` | `boolean` | `true` | Enables environment and process metadata inspection. |
| `permissions.secrets` | `boolean` | `false` | Enables OS keychain/secret storage APIs. |
| `plugins` | `PluginDeclaration[]` | `[]` | Local JS/TS plugin scripts loaded automatically before `entry`. |
