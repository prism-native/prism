import { markdownPlugin } from "@prism-native/plugins/markdown";
import { openVault, type VaultNote } from "../db";
import { actionButton, cardStyle, palette } from "../theme";

const TAG_OPTIONS = ["Guide", "Ship", "Idea", "Draft"];

export function createNotesScreen(notify: (msg: string) => void) {
  const { box, scroll, text, input, textarea, select, badge, divider } = prism.ui;
  const vault = openVault();

  const searchQuery = prism.signal("");
  const notes = prism.signal<VaultNote[]>(vault.list());
  const selectedId = prism.signal<number>(notes()[0]?.id ?? 0);

  const activeTitle = prism.signal(notes()[0]?.title ?? "");
  const activeBody = prism.signal(notes()[0]?.body ?? "");
  const activeTag = prism.signal(notes()[0]?.tag ?? "Guide");
  let contextTargetId: number | null = null;

  function reloadList(keepId?: number) {
    const list = vault.list(searchQuery());
    notes.set(list);
    const target =
      list.find((n) => n.id === (keepId ?? selectedId())) || list[0] || null;
    if (target) {
      selectNote(target);
    }
  }

  function selectNote(note: VaultNote) {
    selectedId.set(note.id);
    activeTitle.set(note.title);
    activeBody.set(note.body);
    activeTag.set(note.tag);
    tagSelect.setSelectedIndex(Math.max(0, TAG_OPTIONS.indexOf(note.tag)));
    refreshPreview();
  }

  function persistCurrent() {
    const id = selectedId();
    if (!id) return;
    vault.update(id, activeTitle() || "Untitled", activeBody(), activeTag());
    notes.set(vault.list(searchQuery()));
    refreshPreview();
  }

  function createNewNote() {
    const created = vault.create("New Architecture Note", "# Architecture Note\n- Zero WebViews\n- Bundled SQLite", "Idea");
    searchQuery.set("");
    reloadList(created.id);
    notify(`Created note "${created.title}" in SQLite vault`);
  }

  function exportVaultSnapshot() {
    const outPath = prism.dialog.saveFile({
      title: "Export Markdown Note",
      filters: [{ name: "Markdown", extensions: ["md"] }],
    });
    if (!outPath) return;
    prism.fs.writeText(outPath, activeBody());
    notify(`Exported Markdown to ${outPath}`);
  }

  // Handle native right-click popup actions for note cards
  prism.app.onMenu((menuId) => {
    if (!contextTargetId) return;
    const target = notes().find((n) => n.id === contextTargetId);
    if (!target) return;

    if (menuId === "note.duplicate") {
      const copy = vault.create(`${target.title} (Copy)`, target.body, target.tag);
      reloadList(copy.id);
      notify(`Duplicated "${target.title}"`);
    } else if (menuId === "note.hash") {
      const digest = prism.crypto.sha256(target.body);
      prism.clipboard.writeText(digest);
      notify(`Copied note SHA-256 (${digest.slice(0, 12)}…)`);
    } else if (menuId === "note.delete") {
      vault.remove(target.id);
      reloadList();
      notify(`Deleted "${target.title}" from SQLite`);
    }
  });

  const listContainer = scroll({
    flexGrow: 1,
    flexDirection: "column",
    gap: 8,
    padding: 4,
  });

  prism.ui.each(notes, listContainer, (note) => {
    const isSelected = note.id === selectedId();
    const row = box(
      {
        flexDirection: "column",
        gap: 4,
        padding: 12,
        backgroundColor: isSelected ? "#1e293b" : palette.surfaceAlt,
        hoverBackgroundColor: palette.surfaceHover,
        borderColor: isSelected ? palette.cyan : palette.border,
        borderWidth: 1,
        borderRadius: 9,
      },
      [
        box({ flexDirection: "row", justifyContent: "space-between", alignItems: "center" }, [
          text(note.title, { fontSize: 13, height: 19, color: palette.ink }),
          badge(note.tag, {
            height: 20,
            paddingX: 8,
            fontSize: 10,
            backgroundColor: "#1e3a8a",
            color: "#93c5fd",
          }),
        ]),
        text(note.body.replace(/[#*`>-]/g, "").trim().slice(0, 52) || "Empty note", {
          fontSize: 11,
          height: 16,
          color: palette.muted,
        }),
      ]
    );
    row.onClick(() => selectNote(note));
    row.onContextMenu(() => {
      contextTargetId = note.id;
      prism.menu.popup([
        { id: "note.duplicate", label: "Duplicate Note" },
        { id: "note.hash", label: "Copy SHA-256 Digest" },
        { id: "sep", label: "---" },
        { id: "note.delete", label: "Delete Note" },
      ]);
    });
    return row;
  });

  const previewScroll = scroll({
    flexGrow: 1,
    padding: 14,
    backgroundColor: "#09101d",
    borderColor: palette.border,
    borderWidth: 1,
    borderRadius: 10,
  });

  function refreshPreview() {
    previewScroll.clear();
    previewScroll.append(markdownPlugin.render(activeBody()));
  }

  const tagSelect = select({
    options: TAG_OPTIONS,
    selectedIndex: 0,
    style: { width: 130, height: 36 },
    onChange: (val) => {
      activeTag.set(val);
      persistCurrent();
    },
  });

  refreshPreview();

  const view = box({ flexGrow: 1, flexDirection: "row", gap: 14, display: "none" }, [
    // Left SQLite Note List Sidebar
    box(
      Object.assign({}, cardStyle, {
        width: 310,
        flexShrink: 0,
      }),
      [
        box({ flexDirection: "row", justifyContent: "space-between", alignItems: "center" }, [
          text(() => `SQLite Vault (${notes().length})`, {
            fontSize: 15,
            height: 22,
            color: palette.ink,
          }),
          actionButton("+ New", createNewNote, "primary"),
        ]),
        input({
          value: searchQuery,
          placeholder: "Filter notes in SQLite...",
          style: { height: 34, fontSize: 12 },
          onChange: (q) => {
            searchQuery.set(q);
            notes.set(vault.list(q));
          },
        }),
        text("Tip: Right-click any note for native OS actions.", {
          fontSize: 11,
          height: 16,
          color: palette.faint,
        }),
        listContainer,
      ]
    ),

    // Right Markdown Editor + Live Zero-WebView GPU Preview
    box(Object.assign({}, cardStyle, { flexGrow: 1 }), [
      box({ flexDirection: "row", gap: 10, alignItems: "center" }, [
        input({
          value: activeTitle,
          placeholder: "Note title...",
          style: { flexGrow: 1, height: 36, fontSize: 14 },
          onChange: (v) => {
            activeTitle.set(v);
            persistCurrent();
          },
        }),
        tagSelect,
        actionButton("Pop Out Preview", () => {
          const popupRoot = box(
            {
              width: "100%",
              height: "100%",
              padding: 22,
              backgroundColor: palette.bg,
              flexDirection: "column",
              gap: 12,
            },
            [
              text(activeTitle() || "Preview", { fontSize: 20, height: 28, color: palette.cyan }),
              divider({ backgroundColor: palette.border }),
              scroll({ flexGrow: 1 }, [markdownPlugin.render(activeBody())]),
            ]
          );
          prism.window.create({
            title: `Preview — ${activeTitle()}`,
            width: 560,
            height: 460,
            root: popupRoot,
          });
          notify("Opened independent GPU preview window");
        }),
        actionButton("Delete", () => {
          const id = selectedId();
          if (!id) return;
          vault.remove(id);
          reloadList();
          notify("Deleted note from SQLite vault");
        }, "danger"),
      ]),

      box({ flexGrow: 1, flexDirection: "row", gap: 12 }, [
        box({ flexGrow: 1, width: "50%", flexDirection: "column", gap: 6 }, [
          text("MARKDOWN SOURCE", { fontSize: 11, height: 16, color: palette.faint }),
          textarea({
            value: activeBody,
            placeholder: "Write Markdown...",
            style: { flexGrow: 1, height: "100%", fontSize: 13, backgroundColor: "#09101d" },
            onChange: (v) => {
              activeBody.set(v);
              persistCurrent();
            },
          }),
        ]),
        box({ flexGrow: 1, width: "50%", flexDirection: "column", gap: 6 }, [
          text("NATIVE GPU PREVIEW (@prism-native/plugins/markdown)", {
            fontSize: 11,
            height: 16,
            color: palette.cyan,
          }),
          previewScroll,
        ]),
      ]),
    ]),
  ]);

  return {
    view,
    createNewNote,
    exportVaultSnapshot,
  };
}
