# Headless UI Testing (`prism test`)

Prism includes a built-in headless test runner that executes `*.test.ts`, `*.test.tsx`, and `*.test.js` suites **without needing a display server or GPU**, making it ideal for GitHub Actions CI.

## Running Tests

```bash
prism test examples/signals-app
# or target a single file:
prism test examples/signals-app/app.test.ts
```

Prism exits with code `0` when all tests pass, or `1` if any test fails.

## Writing a Test Suite

```ts
const { signal, computed, h, ui, test } = prism;

test.run("Flexbox layout computes exact button rect", () => {
  const btn = ui.button("Save", { width: 160, height: 44 });
  ui.mount(ui.box({ width: "100%", height: "100%", padding: 20 }, [btn]));

  test.layout(800, 600);
  const rect = test.getRect(btn);

  test.assert(rect !== null, "button rect should exist");
  test.assertEqual(rect.x, 20);
  test.assertEqual(rect.y, 20);
  test.assertEqual(rect.width, 160);
  test.assertEqual(rect.height, 44);
});

test.run("simulated click, typing, and a11y tree", () => {
  const count = signal(0);
  const text = signal("");

  const btn = h("button", { ariaLabel: "Increment", onClick: () => count.update((c) => c + 1) }, "+");
  const inp = h("input", { onChange: (v: string) => text.set(v) });
  ui.mount(h("box", { style: { width: "100%", height: "100%" } }, btn, inp));

  test.click(btn);
  test.assertEqual(count(), 1);

  test.type(inp, "Prism");
  test.assertEqual(text(), "Prism");

  test.layout(640, 480);
  const a11y = test.a11yTree();
  test.assert(a11y.some((n) => n.role === "Button" && n.name === "Increment"));
});
```
