type Dictionary = Record<string, any>;

const catalogs = new Map<string, Dictionary>();
let currentLocale = prism.signal("en");
let fallbackLocale = "en";

function lookupKey(dict: Dictionary | undefined, dotKey: string): string | undefined {
  if (!dict) return undefined;
  if (typeof dict[dotKey] === "string") return dict[dotKey];
  const parts = dotKey.split(".");
  let cur: any = dict;
  for (const part of parts) {
    if (cur == null || typeof cur !== "object") return undefined;
    cur = cur[part];
  }
  return typeof cur === "string" ? cur : undefined;
}

function interpolate(template: string, params?: Record<string, any>): string {
  if (!params) return template;
  return template.replace(/\{(\w+)\}/g, (_match, token) =>
    params[token] !== undefined ? String(params[token]) : `{${token}}`
  );
}

export const i18nPlugin = {
  load(payload: { locale: string; messages: Dictionary; fallback?: boolean }): string {
    if (!payload || typeof payload.locale !== "string" || typeof payload.messages !== "object") {
      throw new Error("i18n.load expects { locale: string, messages: object }");
    }
    const existing = catalogs.get(payload.locale) || {};
    catalogs.set(payload.locale, Object.assign({}, existing, payload.messages));
    if (payload.fallback) fallbackLocale = payload.locale;
    return payload.locale;
  },

  setLocale(locale: string | { locale: string }): string {
    const next = typeof locale === "string" ? locale : locale.locale;
    currentLocale.set(String(next));
    return currentLocale();
  },

  getLocale: (): string => currentLocale(),

  locales: (): string[] => Array.from(catalogs.keys()),

  t(
    payload:
      | string
      | {
          key: string;
          params?: Record<string, any>;
          locale?: string;
          fallback?: string;
        }
  ): string {
    const key = typeof payload === "string" ? payload : payload.key;
    const params = typeof payload === "object" && payload !== null ? payload.params : undefined;
    const locale =
      (typeof payload === "object" && payload !== null && payload.locale) || currentLocale();
    const fallbackText =
      (typeof payload === "object" && payload !== null && payload.fallback) || key;

    const raw =
      lookupKey(catalogs.get(locale), key) ??
      lookupKey(catalogs.get(fallbackLocale), key) ??
      fallbackText;
    return interpolate(raw, params);
  },
};

prism.plugins.register("i18n", i18nPlugin, "1.0.0");
