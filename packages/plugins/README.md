# `@prism-native/plugins`

Official zero-dependency TypeScript plugins for the **Prism** native GPU application runtime.

## Installation

```bash
npm install @prism-native/plugins
```

## Included Plugins

| Plugin | Subpath Import | Commands | Purpose |
| :--- | :--- | :--- | :--- |
| **`logger`** | `@prism-native/plugins/logger` | `debug`, `info`, `warn`, `error`, `history`, `format`, `saveToFile`, `clear` | Structured ring-buffer & file logger |
| **`store`** | `@prism-native/plugins/store` | `get`, `set`, `patch`, `has`, `delete`, `all`, `clear` | Write-through JSON document/settings store over `prism.storage` |
| **`cache`** | `@prism-native/plugins/cache` | `set`, `get`, `has`, `invalidate`, `prune`, `clear`, `stats` | In-memory TTL cache with hit/miss metrics |
| **`i18n`** | `@prism-native/plugins/i18n` | `load`, `setLocale`, `getLocale`, `locales`, `t` | Reactive multi-locale translations with `{param}` interpolation |
| **`markdown`** | `@prism-native/plugins/markdown` | `parse`, `strip`, `render` | Markdown parser & zero-WebView GPU `prism.ui` renderer |
| **`commands`** | `@prism-native/plugins/commands` | `register`, `unregister`, `list`, `search`, `run` | Command palette registry with fuzzy search & keyboard shortcut binding |

## Usage

### Option A — ES Module Import (Resolved Natively by Prism)

```ts
import { loggerPlugin, markdownPlugin } from "@prism-native/plugins";
// Or import a single plugin:
// import { loggerPlugin } from "@prism-native/plugins/logger";

loggerPlugin.info("App started");
const view = markdownPlugin.render("# Release Notes\n- Zero WebViews\n- 120fps GPU UI");
prism.ui.mount(view);
```

### Option B — Declarative via `prism.config.json`

```json
{
  "plugins": [
    { "name": "logger", "path": "./node_modules/@prism-native/plugins/src/logger.ts", "enabled": true },
    { "name": "markdown", "path": "./node_modules/@prism-native/plugins/src/markdown.ts", "enabled": true }
  ]
}
```

Then invoke from any script:

```ts
prism.plugins.invoke("logger", "info", "Ready!");
const card = prism.plugins.invoke<PrismElement>("markdown", "render", "## Hello Prism");
```
