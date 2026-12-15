import { theme } from "./theme";

export const components = {
  card(title, description, children) {
    return prism.ui.box({ flexDirection: "column", gap: 12, padding: 18, flexGrow: 1, backgroundColor: theme.panel, borderColor: theme.line, borderWidth: 1, borderRadius: 12 }, [
      prism.ui.text(title, { height: 27, fontSize: 17, color: theme.ink }),
      prism.ui.text(description, { height: 18, fontSize: 11, color: theme.faint }),
      prism.ui.divider({ backgroundColor: theme.line }),
      ...children,
    ]);
  },
  button(label, onClick) {
    return prism.ui.button(label, { height: 32, paddingX: 12, backgroundColor: theme.panel2, hoverBackgroundColor: "#22334b", borderColor: theme.line, borderWidth: 1, borderRadius: 7, color: theme.ink, fontSize: 12 }, onClick);
  },
  row(children) {
    return prism.ui.box({ flexDirection: "row", gap: 8, flexWrap: "wrap" }, children);
  },
  heading(label) {
    return prism.ui.text(label, { height: 18, fontSize: 12, color: theme.mint });
  },
};
