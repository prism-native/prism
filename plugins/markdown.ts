export type MarkdownBlock =
  | { type: "heading"; level: 1 | 2 | 3; text: string }
  | { type: "code"; lang: string; code: string }
  | { type: "quote"; text: string }
  | { type: "list"; items: string[] }
  | { type: "hr" }
  | { type: "paragraph"; text: string };

export interface MarkdownTheme {
  headingColor: string;
  textColor: string;
  mutedColor: string;
  codeBg: string;
  codeBorder: string;
  codeColor: string;
  accentColor: string;
}

const DEFAULT_THEME: MarkdownTheme = {
  headingColor: "#f1f5f9",
  textColor: "#cbd5e1",
  mutedColor: "#94a3b8",
  codeBg: "#0f172a",
  codeBorder: "#1e293b",
  codeColor: "#7dd3fc",
  accentColor: "#38bdf8",
};

function cleanInline(text: string): string {
  return text
    .replace(/\*\*(.+?)\*\*/g, "$1")
    .replace(/\*(.+?)\*/g, "$1")
    .replace(/`([^`]+)`/g, "$1")
    .replace(/\[([^\]]+)\]\([^)]+\)/g, "$1");
}

function parseMarkdown(src: string): MarkdownBlock[] {
  const lines = String(src || "").replace(/\r\n/g, "\n").split("\n");
  const blocks: MarkdownBlock[] = [];
  let i = 0;

  while (i < lines.length) {
    const line = lines[i];
    const trimmed = line.trim();

    if (!trimmed) {
      i++;
      continue;
    }

    if (trimmed.startsWith("```")) {
      const lang = trimmed.slice(3).trim();
      const buf: string[] = [];
      i++;
      while (i < lines.length && !lines[i].trim().startsWith("```")) {
        buf.push(lines[i]);
        i++;
      }
      i++;
      blocks.push({ type: "code", lang, code: buf.join("\n") });
      continue;
    }

    if (/^(-{3,}|\*{3,}|_{3,})$/.test(trimmed)) {
      blocks.push({ type: "hr" });
      i++;
      continue;
    }

    const headingMatch = /^(#{1,3})\s+(.+)$/.exec(trimmed);
    if (headingMatch) {
      const level = headingMatch[1].length as 1 | 2 | 3;
      blocks.push({ type: "heading", level, text: cleanInline(headingMatch[2]) });
      i++;
      continue;
    }

    if (trimmed.startsWith(">")) {
      const quoteLines: string[] = [];
      while (i < lines.length && lines[i].trim().startsWith(">")) {
        quoteLines.push(cleanInline(lines[i].trim().replace(/^>\s?/, "")));
        i++;
      }
      blocks.push({ type: "quote", text: quoteLines.join(" ") });
      continue;
    }

    if (/^[-*+]\s+/.test(trimmed)) {
      const items: string[] = [];
      while (i < lines.length && /^[-*+]\s+/.test(lines[i].trim())) {
        items.push(cleanInline(lines[i].trim().replace(/^[-*+]\s+/, "")));
        i++;
      }
      blocks.push({ type: "list", items });
      continue;
    }

    const para: string[] = [];
    while (
      i < lines.length &&
      lines[i].trim() !== "" &&
      !lines[i].trim().startsWith("#") &&
      !lines[i].trim().startsWith("```") &&
      !lines[i].trim().startsWith(">") &&
      !/^[-*+]\s+/.test(lines[i].trim())
    ) {
      para.push(cleanInline(lines[i].trim()));
      i++;
    }
    blocks.push({ type: "paragraph", text: para.join(" ") });
  }

  return blocks;
}

export const markdownPlugin = {
  parse: (markdown: string): MarkdownBlock[] => parseMarkdown(markdown),

  strip(markdown: string): string {
    return parseMarkdown(markdown)
      .map((b) => {
        if (b.type === "heading" || b.type === "paragraph" || b.type === "quote") return b.text;
        if (b.type === "list") return b.items.join("\n");
        if (b.type === "code") return b.code;
        return "";
      })
      .filter(Boolean)
      .join("\n");
  },

  render(payload: string | { markdown: string; theme?: Partial<MarkdownTheme> }): PrismElement {
    const src = typeof payload === "string" ? payload : payload.markdown;
    const theme: MarkdownTheme = Object.assign(
      {},
      DEFAULT_THEME,
      typeof payload === "object" && payload?.theme ? payload.theme : {}
    );
    const blocks = parseMarkdown(src);
    const children: PrismElement[] = [];

    for (const block of blocks) {
      switch (block.type) {
        case "heading": {
          const sizes = { 1: 24, 2: 19, 3: 16 };
          const heights = { 1: 34, 2: 28, 3: 24 };
          children.push(
            prism.ui.text(block.text, {
              fontSize: sizes[block.level],
              height: heights[block.level],
              color: theme.headingColor,
            })
          );
          break;
        }
        case "paragraph":
          children.push(
            prism.ui.text(block.text, {
              fontSize: 14,
              color: theme.textColor,
            })
          );
          break;
        case "quote":
          children.push(
            prism.ui.box(
              {
                paddingX: 12,
                paddingY: 8,
                backgroundColor: theme.codeBg,
                borderColor: theme.accentColor,
                borderWidth: 1,
                borderRadius: 6,
              },
              [prism.ui.text(block.text, { fontSize: 13, color: theme.mutedColor })]
            )
          );
          break;
        case "list":
          children.push(
            prism.ui.box(
              { flexDirection: "column", gap: 4, paddingX: 6 },
              block.items.map((item) =>
                prism.ui.text(`•  ${item}`, { fontSize: 14, color: theme.textColor })
              )
            )
          );
          break;
        case "code":
          children.push(
            prism.ui.box(
              {
                padding: 12,
                backgroundColor: theme.codeBg,
                borderColor: theme.codeBorder,
                borderWidth: 1,
                borderRadius: 8,
              },
              [prism.ui.text(block.code, { fontSize: 13, color: theme.codeColor })]
            )
          );
          break;
        case "hr":
          children.push(prism.ui.divider({ backgroundColor: theme.codeBorder }));
          break;
      }
    }

    return prism.ui.box({ flexDirection: "column", gap: 10 }, children);
  },
};

prism.plugins.register("markdown", markdownPlugin, "1.0.0");
