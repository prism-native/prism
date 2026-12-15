# Multi-file Prism Apps

Prism apps can compose a small module graph without Node or a JavaScript bundler. Set the config entry to a file under `src/`, then declare local TypeScript dependencies with reference directives:

```json
{
  "entry": "src/app.ts"
}
```

```ts
/// <reference path="./theme.ts" />
/// <reference path="./components.ts" />
```

Prism loads each referenced file once, in dependency order, transpiles the graph with OXC, and evaluates the result in the same QuickJS context. This is useful for small native apps that want separation without adding a Node-based toolchain. Keep the entry file as the composition root and put reusable UI factories, state, and native services in separate files.
