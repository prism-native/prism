const marker = prism.path.join(prism.path.temp(), "prism-smoke-ready");

prism.events.on("app-ready", () => {
  prism.fs.writeText(marker, "ready");
  setTimeout(() => prism.app.quit(), 500);
});

prism.mount(
  prism.ui.box(
    { width: "100%", height: "100%", alignItems: "center", justifyContent: "center" },
    prism.ui.text("Prism packaged smoke test ready")
  )
);
