# Prism Official Plugins (`plugins/`)

Zero-dependency TypeScript plugins built on top of the Prism runtime. Each plugin registers itself into `prism.plugins` and also exports a typed TypeScript module API.

## Included Plugins

| Plugin | File | Commands | Purpose |
| :--- | :--- | :--- | :--- |
| **`logger`** | `./logger.ts` | `debug`, `info`, `warn`, `error`, `history`, `format`, `saveToFile`, `clear` | Structured ring-buffer & file logger |
| **`store`** | `./store.ts` | `get`, `set`, `patch`, `has`, `delete`, `all`, `clear` | Typed JSON document/settings store over `prism.storage` |
| **`cache`** | `./cache.ts` | `set`, `get`, `has`, `invalidate`, `prune`, `clear`, `stats` | In-memory TTL cache with hit/miss metrics |
| **`i18n`** | `./i18n.ts` | `load`, `setLocale`, `getLocale`, `locales`, `t` | Reactive multi-locale translations with `{param}` interpolation |
| **`markdown`** | `./markdown.ts` | `parse`, `strip`, `render` | Markdown parser & zero-WebView GPU `prism.ui` renderer |
| **`commands`** | `./commands.ts` | `register`, `unregister`, `list`, `search`, `run` | Command palette registry with fuzzy search & keyboard shortcut binding |

*(In addition to the two built-in native Rust plugins `system` and `crypto`.)*

## Usage

### Option A — Declarative via `prism.config.json`

```json
{
  "plugins": [
    { "name": "logger", "path": "../../plugins/logger.ts", "enabled": true },
    { "name": "store", "path": "../../plugins/store.ts", "enabled": true },
    { "name": "i18n", "path": "../../plugins/i18n.ts", "enabled": true },
    { "name": "markdown", "path": "../../plugins/markdown.ts", "enabled": true }
  ]
}
```

Then invoke from any file:

```ts
prism.plugins.invoke("logger", "info", { message: "App booted", context: { env: "dev" } });
const card = prism.plugins.invoke<PrismElement>("markdown", "render", "# Hello GPU\n- Fast\n- Native");
```

### Option B — Direct ES Module Import

```ts
import { loggerPlugin, markdownPlugin } from "../../plugins";

loggerPlugin.info("Ready!");
const view = markdownPlugin.render("## Release Notes\n- Zero WebViews");
```
