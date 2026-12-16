# Plugin Ecosystem

Prism supports both **Native Rust Plugins** (`PrismPlugin` trait) and **TypeScript/JS Plugins** loaded via `prism.config.json` or registered at runtime.

## Built-In Native Plugins

Every Prism runtime ships with two native Rust plugins out of the box:

### `system`
- `prism.plugins.invoke("system", "info")` → `{ os, arch, family, cpus }`
- `prism.plugins.invoke("system", "uptimeMs")` → `number` (milliseconds since startup)

### `crypto`
- `prism.plugins.invoke("crypto", "uuid")` → RFC 4122 v4 UUID string
- `prism.plugins.invoke("crypto", "hash", "hello")` → 16-character FNV-1a 64-bit hex digest

## Official Plugins Package (`@prism-native/plugins`)

Install or import the official plugin suite (`packages/plugins`):

```bash
npm install @prism-native/plugins
```

```ts
import { loggerPlugin, markdownPlugin } from "@prism-native/plugins";
// Or import individual subpath modules:
// import "@prism-native/plugins/logger";
```

- **`logger`** (`@prism-native/plugins/logger`) — structured ring-buffer & file logger (`debug`, `info`, `warn`, `error`, `history`, `format`, `saveToFile`, `clear`)
- **`store`** (`@prism-native/plugins/store`) — JSON settings/document store over `prism.storage` (`get`, `set`, `patch`, `has`, `delete`, `all`, `clear`)
- **`cache`** (`@prism-native/plugins/cache`) — TTL key-value cache with metrics (`set`, `get`, `has`, `invalidate`, `prune`, `clear`, `stats`)
- **`i18n`** (`@prism-native/plugins/i18n`) — multi-locale translations with `{param}` interpolation (`load`, `setLocale`, `getLocale`, `locales`, `t`)
- **`markdown`** (`@prism-native/plugins/markdown`) — Markdown AST parser & native GPU `prism.ui` renderer (`parse`, `strip`, `render`)
- **`commands`** (`@prism-native/plugins/commands`) — command palette registry with fuzzy search & shortcuts (`register`, `unregister`, `list`, `search`, `run`)

## Listing & Invoking Plugins

```ts
const plugins = prism.plugins.list();
// [{ name: "crypto", version: "<Prism version>", kind: "native", commands: ["uuid", "hash"] }, ...]

const id = prism.plugins.invoke<string>("crypto", "uuid");
const info = prism.plugins.invoke("system", "info");
```

## Creating a TypeScript Plugin

1. Create `plugins/math.ts`:
```ts
prism.plugins.register(
  "math",
  {
    add: ({ a, b }: { a: number; b: number }) => a + b,
  },
  "1.0.0"
);
```

2. Declare it in `prism.config.json` so Prism loads it automatically before `app.ts`:
```json
{
  "plugins": [
    { "name": "math", "path": "./plugins/math.ts", "enabled": true }
  ]
}
```

3. Call it from `app.ts`:
```ts
const sum = prism.plugins.invoke<number>("math", "add", { a: 4, b: 6 }); // 10
```

## Writing a Native Rust Plugin

Implement `prism_core::PrismPlugin` and register it into `SharedState.plugins`:

```rust
use prism_core::PrismPlugin;
use serde_json::{json, Value};

pub struct GreetingPlugin;

impl PrismPlugin for GreetingPlugin {
    fn name(&self) -> &str { "greeting" }
    fn version(&self) -> &str { "1.0.0" }
    fn commands(&self) -> Vec<&'static str> { vec!["hello"] }
    fn invoke(&self, command: &str, payload: Value) -> Result<Value, String> {
        match command {
            "hello" => Ok(json!(format!("Hello, {}!", payload.as_str().unwrap_or("world")))),
            _ => Err(format!("Unknown command: {command}")),
        }
    }
}
```
