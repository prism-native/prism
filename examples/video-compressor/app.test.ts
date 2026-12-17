const { ui, test } = prism;

test.run("video compressor exposes the required native APIs", () => {
  test.assert(typeof prism.dialog.openFile === "function", "file picker is available");
  test.assert(typeof prism.dialog.saveFile === "function", "save picker is available");
  test.assert(typeof prism.process.run === "function", "process execution is available");
  test.assert(typeof prism.process.runAsync === "function", "async process execution is available");
});

test.run("video compressor controls are layoutable", () => {
  const action = ui.button("Compress losslessly", { width: 175, height: 36 });
  ui.mount(ui.box({ width: "100%", height: "100%", padding: 20 }, [action]));
  test.layout(640, 480);
  const rect = test.getRect(action);
  test.assert(rect !== null && rect.width === 175, "compress button gets a layout rect");
});
