export interface VaultNote {
  id: number;
  title: string;
  body: string;
  tag: string;
  updatedAt: string;
}

const STARTER_NOTES: Array<Omit<VaultNote, "id" | "updatedAt">> = [
  {
    title: "Welcome to Prism Pulse Studio",
    tag: "Guide",
    body: [
      "# Prism Pulse Studio",
      "A 100% **zero-WebView**, GPU-rendered native desktop app built with Prism.",
      "## Capabilities Active in This App",
      "- Direct `wgpu` 2D vector canvas telemetry charts",
      "- Bundled `rusqlite` SQLite database vault",
      "- Zero-WebView Markdown -> GPU element renderer",
      "- FIPS SHA-256, HMAC-SHA256 & OS CSPRNG cryptography",
      "```ts",
      "const digest = prism.crypto.sha256('Hello Native GPU!');",
      "```",
    ].join("\n"),
  },
  {
    title: "Release Checklist",
    tag: "Ship",
    body: [
      "## Desktop Release Checklist",
      "- Verify `prism test` passes in headless CI",
      "- Build single-file executable with `prism build --single-file`",
      "- Build native setup wizard with `prism build --installer`",
      "> Zero Chromium or Node.js runtime dependencies.",
    ].join("\n"),
  },
];

export function openVault(customPath?: string) {
  let db: PrismDbHandle;
  if (customPath) {
    db = prism.db.open(customPath);
  } else {
    try {
      const dbPath = prism.path.join(prism.path.temp(), "prism-pulse-vault.db");
      db = prism.db.open(dbPath);
    } catch {
      db = prism.db.open(":memory:");
    }
  }

  db.execute(
    "CREATE TABLE IF NOT EXISTS notes (id INTEGER PRIMARY KEY AUTOINCREMENT, title TEXT NOT NULL, body TEXT NOT NULL, tag TEXT NOT NULL, updatedAt TEXT NOT NULL)"
  );

  const existing = db.query<{ count: number }>("SELECT COUNT(*) as count FROM notes");
  if (!existing.length || existing[0].count === 0) {
    const now = new Date().toISOString();
    for (const seed of STARTER_NOTES) {
      db.execute("INSERT INTO notes (title, body, tag, updatedAt) VALUES (?1, ?2, ?3, ?4)", [
        seed.title,
        seed.body,
        seed.tag,
        now,
      ]);
    }
  }

  return {
    list(search = ""): VaultNote[] {
      const q = search.trim();
      if (!q) {
        return db.query<VaultNote>("SELECT id, title, body, tag, updatedAt FROM notes ORDER BY id DESC");
      }
      const pattern = `%${q}%`;
      return db.query<VaultNote>(
        "SELECT id, title, body, tag, updatedAt FROM notes WHERE title LIKE ?1 OR body LIKE ?1 OR tag LIKE ?1 ORDER BY id DESC",
        [pattern]
      );
    },

    create(title = "Untitled Note", body = "# New Note\nStart typing Markdown...", tag = "Draft"): VaultNote {
      const now = new Date().toISOString();
      db.execute("INSERT INTO notes (title, body, tag, updatedAt) VALUES (?1, ?2, ?3, ?4)", [
        title,
        body,
        tag,
        now,
      ]);
      const rows = db.query<VaultNote>(
        "SELECT id, title, body, tag, updatedAt FROM notes ORDER BY id DESC LIMIT 1"
      );
      return rows[0];
    },

    update(id: number, title: string, body: string, tag: string): void {
      db.execute("UPDATE notes SET title = ?1, body = ?2, tag = ?3, updatedAt = ?4 WHERE id = ?5", [
        title,
        body,
        tag,
        new Date().toISOString(),
        id,
      ]);
    },

    remove(id: number): void {
      db.execute("DELETE FROM notes WHERE id = ?1", [id]);
    },

    close(): boolean {
      return db.close();
    },
  };
}
