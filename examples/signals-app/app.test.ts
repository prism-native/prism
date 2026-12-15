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

test.run("accessibility tree and RTL layout mirroring work", () => {
  const a = h("button", { ariaLabel: "First Action", style: { width: 100, height: 40 } }, "A");
  const b = h("button", { ariaLabel: "Second Action", style: { width: 100, height: 40 } }, "B");
  ui.mount(h("box", { style: { width: 400, height: 100, flexDirection: "row", direction: "rtl" } }, a, b));
  test.layout(400, 100);

  const rectA = test.getRect(a);
  const rectB = test.getRect(b);
  test.assert(rectA.x > rectB.x, "RTL row should place first item to the right of second item");

  const a11y = test.a11yTree();
  const btnNode = a11y.find((n) => n.name === "First Action");
  test.assert(btnNode && btnNode.role === "Button", "a11y tree should expose Button role and ariaLabel");
});

test.run("native Rust plugins and JS plugins work via prism.plugins", () => {
  const sysInfo = prism.plugins.invoke("system", "info");
  test.assert(typeof sysInfo.os === "string" && sysInfo.cpus >= 1, "system.info should return os and cpus");

  const id1 = prism.plugins.invoke("crypto", "uuid");
  const id2 = prism.plugins.invoke("crypto", "uuid");
  test.assert(id1.length === 36 && id1 !== id2, "crypto.uuid should generate unique UUIDs");

  const digest = prism.plugins.invoke("crypto", "hash", "prism");
  test.assertEqual(digest.length, 16, "crypto.hash should return 16-char hex digest");

  prism.plugins.register("greeter", {
    hello: (name) => "Hello, " + name + "!",
  });
  test.assertEqual(prism.plugins.invoke("greeter", "hello", "World"), "Hello, World!");

  const names = prism.plugins.list().map((p) => p.name);
  test.assert(names.includes("system") && names.includes("crypto") && names.includes("greeter"), "all plugins listed");
});
