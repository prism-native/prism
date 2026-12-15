globalThis.__showcase.services = {
  inspectFile(log, output) {
    const path = prism.dialog.openFile("Pick a text file");
    if (!path) return;
    try {
      const stat = prism.fs.stat(path);
      output.setText(path + "\n" + stat.size + " bytes • " + prism.fs.readText(path).slice(0, 90));
      log("fs.stat/readText → " + path, "mint");
    } catch (error) {
      output.setText("Filesystem error: " + error.message);
      log("filesystem error → " + error.message, "rose");
    }
  },
  inspectRuntime(output, log) {
    prism.test.layout(1180, 760);
    output.setText("Runtime inspector\npaint items=" + prism.test.snapshot().length + " • a11y nodes=" + prism.test.a11yTree().length + " • plugins=" + prism.plugins.list().length + "\nOS=" + prism.env.os() + " • theme=" + prism.theme.current() + " • storage keys=" + prism.storage.keys().length);
    log("diagnostics: snapshot/a11y/plugins/storage inspected", "cyan");
  },
  sqlite(output) {
    const db = prism.db.open(":memory:");
    db.execute("CREATE TABLE demo (name TEXT, score INTEGER)");
    db.execute("INSERT INTO demo VALUES (?1, ?2)", ["Prism", 100]);
    output.setText("db.query() → " + JSON.stringify(db.query("SELECT * FROM demo")));
    db.close();
  },
};
