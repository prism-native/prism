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

## Official TypeScript Plugins (`plugins/`)

The repository also includes 6 ready-to-use TypeScript plugins in `plugins/`:

- **`logger`** (`plugins/logger.ts`) — structured ring-buffer & file logger (`debug`, `info`, `warn`, `error`, `history`, `format`, `saveToFile`, `clear`)
- **`store`** (`plugins/store.ts`) — JSON settings/document store over `prism.storage` (`get`, `set`, `patch`, `has`, `delete`, `all`, `clear`)
- **`cache`** (`plugins/cache.ts`) — TTL key-value cache with metrics (`set`, `get`, `has`, `invalidate`, `prune`, `clear`, `stats`)
- **`i18n`** (`plugins/i18n.ts`) — multi-locale translations with `{param}` interpolation (`load`, `setLocale`, `getLocale`, `locales`, `t`)
- **`markdown`** (`plugins/markdown.ts`) — Markdown AST parser & native GPU `prism.ui` renderer (`parse`, `strip`, `render`)
- **`commands`** (`plugins/commands.ts`) — command palette registry with fuzzy search & shortcuts (`register`, `unregister`, `list`, `search`, `run`)

## Listing & Invoking Plugins

```ts
const plugins = prism.plugins.list();
// [{ name: "crypto", version: "0.2.0", kind: "native", commands: ["uuid", "hash"] }, ...]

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
