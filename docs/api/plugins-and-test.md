# Plugins & Test Harness API

## Plugins (`prism.plugins`)

```ts
// List all registered native Rust and JS/TS plugins
const list: PrismPluginInfo[] = prism.plugins.list();

// Invoke a command on a native or JS plugin
const sys = prism.plugins.invoke("system", "info");
const uuid = prism.plugins.invoke<string>("crypto", "uuid");
const hash = prism.plugins.invoke<string>("crypto", "hash", "payload");

// Register a custom JS/TS plugin at runtime
prism.plugins.register(
  "format",
  {
    upper: (s: string) => s.toUpperCase(),
  },
  "1.0.0"
);
```

## Headless Test Harness (`prism.test`)

Available inside `prism test <dir|file>`:

| Method | Description |
| :--- | :--- |
| `prism.test.run(name, fn)` | Registers a test case. |
| `prism.test.assert(cond, msg?)` | Throws if `cond` is falsy. |
| `prism.test.assertEqual(actual, expected, msg?)` | Throws if `!Object.is(actual, expected)`. |
| `prism.test.layout(width?, height?)` | Computes Taffy Flexbox layout headlessly (defaults to `960 × 640`). |
| `prism.test.click(el)` | Fires the element's click handler. |
| `prism.test.type(el, text)` | Focuses an `input`/`textarea`, inserts `text`, and fires `onChange`. |
| `prism.test.getRect(el)` | Returns `{ x, y, width, height }` or `null`. |
| `prism.test.snapshot()` | Returns a JSON snapshot array of all computed `PaintItem`s. |
| `prism.test.a11yTree()` | Returns `PrismA11yNode[]` with semantic roles, labels, and bounds. |
