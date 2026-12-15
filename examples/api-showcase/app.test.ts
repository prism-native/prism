const { signal, computed, ui, test } = prism;

test.run("showcase API contract is available", () => {
  const count = signal(2);
  const doubled = computed(() => count() * 2);
  count.set(7);
  test.assertEqual(doubled(), 14, "signals and computed");
  test.assert(typeof ui.image === "function" && typeof ui.webview === "function", "media primitives");
  test.assert(typeof prism.fs.readText === "function" && typeof prism.db.open === "function", "native storage APIs");
  test.assert(typeof prism.plugins.register === "function" && typeof prism.updater.check === "function", "runtime APIs");
});

test.run("showcase controls are layoutable and accessible", () => {
  const action = ui.button("Showcase action", { width: 180, height: 36 });
  const root = ui.box({ width: "100%", height: "100%", padding: 20 }, [action]);
  ui.mount(root);
  test.layout(640, 480);
  const rect = test.getRect(action);
  test.assert(rect !== null && rect.width === 180, "button gets a Taffy rect");
  test.assert(test.a11yTree().some((node) => node.name === "Showcase action"), "button appears in a11y tree");
});
