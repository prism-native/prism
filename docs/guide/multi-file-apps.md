# Multi-file Prism Apps

Prism apps can compose a small module graph without Node or a JavaScript bundler. Set the config entry to a file under `src/`, then use normal TypeScript imports:

```json
{
  "entry": "src/app.ts"
}
```

```ts
import { theme } from "./theme";
import { createCard } from "./components";
```

Prism resolves relative imports, transpiles each TypeScript module with OXC, and evaluates the graph in the same QuickJS context. The release packager embeds the complete module graph, including local imports and `@prism-native/*` packages. Keep the entry file as the composition root and put reusable UI factories, state, and native services in separate files.
