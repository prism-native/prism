const { signal, computed, h, ui, test } = prism;

test.run("signals and computed update reactively", () => {
  const count = signal(2);
  const doubled = computed(() => count() * 2);
  test.assertEqual(doubled(), 4);
  count.set(7);
  test.assertEqual(doubled(), 14);
});

test.run("headless Taffy Flexbox layout computes exact rects", () => {
  const btn = ui.button("Click", { width: 160, height: 44 });
  const root = ui.box({ width: "100%", height: "100%", padding: 20 }, [btn]);
  ui.mount(root);
  test.layout(800, 600);

  const rect = test.getRect(btn);
  test.assert(rect !== null, "button rect should exist");
  test.assertEqual(rect.x, 20);
  test.assertEqual(rect.y, 20);
  test.assertEqual(rect.width, 160);
  test.assertEqual(rect.height, 44);
});

test.run("simulated click and text input update reactive UI", () => {
  const clicked = signal(0);
  const typed = signal("");

  const btn = h("button", { onClick: () => clicked.update((c) => c + 1) }, "Go");
  const inp = h("input", { onChange: (v) => typed.set(v) });
  ui.mount(h("box", { style: { width: "100%", height: "100%" } }, btn, inp));

  test.click(btn);
  test.click(btn);
  test.assertEqual(clicked(), 2, "click count");

  test.type(inp, "Hello Prism");
  test.assertEqual(typed(), "Hello Prism", "typed text");

  test.layout(640, 480);
  const snap = test.snapshot();
  test.assert(snap.length >= 3, "snapshot should contain mounted elements");
});
