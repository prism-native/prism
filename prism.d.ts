declare type PrismDimension = number | string;
declare type MaybeReactive<T> = T | (() => T);

declare interface PrismStyle {
  display?: "flex" | "none";
  overflow?: "visible" | "hidden" | "scroll";
  direction?: "ltr" | "rtl";
  flexDirection?: "row" | "row-reverse" | "column" | "column-reverse";
  flexWrap?: "nowrap" | "wrap" | "wrap-reverse";
  alignItems?: "start" | "flex-start" | "center" | "end" | "flex-end" | "stretch";
  justifyContent?:
    | "start"
    | "flex-start"
    | "center"
    | "end"
    | "flex-end"
    | "space-between"
    | "space-around"
    | "space-evenly";
  flexGrow?: number;
  flexShrink?: number;
  gap?: number;
  padding?: number;
  paddingX?: number;
  paddingY?: number;
  margin?: number;
  marginX?: number;
  marginY?: number;
  width?: PrismDimension;
  height?: PrismDimension;
  minWidth?: PrismDimension;
  minHeight?: PrismDimension;
  maxWidth?: PrismDimension;
  maxHeight?: PrismDimension;
  backgroundColor?: string;
  hoverBackgroundColor?: string;
  gradientTo?: string;
  borderColor?: string;
  focusBorderColor?: string;
  borderWidth?: number;
  borderRadius?: number;
  shadowColor?: string;
  shadowBlur?: number;
  shadowOffsetY?: number;
  opacity?: number;
  translateX?: number;
  translateY?: number;
  transitionMs?: number;
  layoutTransitionMs?: number;
  accentColor?: string;
  color?: string;
  placeholderColor?: string;
  fontSize?: number;
  textAlign?: "left" | "center" | "right";
  objectFit?: "cover" | "contain" | "fill";
}

declare interface PrismAnimateSpec {
  translateX?: number;
  translateY?: number;
  opacity?: number;
  duration?: number;
  easing?: "linear" | "ease-out" | "ease-in-out" | "spring";
}

declare interface PrismElement {
  readonly id: number;
  setText(text: string): this;
  getText(): string;
  setValue(val: string | number): this;
  getValue(): string;
  setChecked(checked: boolean): this;
  setPlaceholder(text: string): this;
  setSrc(src: string): this;
  setOptions(options: string[]): this;
  setSelectedIndex(index: number): this;
  setStyle(style: PrismStyle): this;
  setVisible(visible: boolean): this;
  setAriaLabel(label: string): this;
  setRole(role: string): this;
  animate(spec: PrismAnimateSpec): this;
  append(...children: (PrismElement | PrismElement[] | null | undefined)[]): this;
  remove(child: PrismElement): this;
  clear(): this;
  onClick(fn: () => void): this;
  onChange(fn: (value: any) => void): this;
  onSubmit(fn: (value: string) => void): this;
}

declare interface PrismSignal<T> {
  (): T;
  get(): T;
  peek(): T;
  set(next: T | ((prev: T) => T)): T;
  update(fn: (prev: T) => T): T;
  subscribe(fn: () => void): () => void;
}

declare interface PrismRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

declare interface PrismA11yNode {
  id: number;
  role: string;
  name: string | null;
  bounds: [number, number, number, number];
  focused: boolean;
  checked: boolean | null;
  value: number | null;
}

declare interface PrismPluginInfo {
  name: string;
  version: string;
  kind: "native" | "js";
  commands: string[];
}

declare interface PrismUpdateInfo {
  available: boolean;
  currentVersion: string;
  latestVersion: string;
  notes: string;
  url: string;
}

declare interface PrismResponse {
  ok: boolean;
  status: number;
  text(): Promise<string>;
  json<T = any>(): Promise<T>;
}

declare function fetch(
  url: string,
  opts?: { method?: string; headers?: Record<string, string>; body?: string }
): Promise<PrismResponse>;
declare function setTimeout(fn: () => void, ms?: number): number;
declare function clearTimeout(id: number): void;
declare function setInterval(fn: () => void, ms?: number): number;
declare function clearInterval(id: number): void;
declare function queueMicrotask(fn: () => void): void;

declare const prism: {
  signal<T>(initialValue: T): PrismSignal<T>;
  computed<T>(fn: () => T): PrismSignal<T>;
  effect(fn: () => void): () => void;
  h(tag: string | symbol | ((props: any) => any), props?: Record<string, any> | null, ...children: any[]): any;
  readonly Fragment: symbol;
  ui: {
    box(style?: MaybeReactive<PrismStyle>, children?: PrismElement[]): PrismElement;
    scroll(style?: MaybeReactive<PrismStyle>, children?: PrismElement[]): PrismElement;
    text(content?: MaybeReactive<string>, style?: MaybeReactive<PrismStyle>): PrismElement;
    button(label?: MaybeReactive<string>, style?: MaybeReactive<PrismStyle>, onClick?: () => void): PrismElement;
    input(opts?: {
      value?: MaybeReactive<string>;
      placeholder?: string;
      secure?: boolean;
      style?: PrismStyle;
      onChange?: (val: string) => void;
      onSubmit?: (val: string) => void;
    }): PrismElement;
    textarea(opts?: {
      value?: MaybeReactive<string>;
      placeholder?: string;
      style?: PrismStyle;
      onChange?: (val: string) => void;
    }): PrismElement;
    image(opts?: { src?: MaybeReactive<string>; style?: PrismStyle }): PrismElement;
    webview(opts?: { url?: string; style?: PrismStyle; onClick?: (url: string) => void }): PrismElement;
    select(opts?: {
      options?: string[];
      selectedIndex?: number;
      style?: PrismStyle;
      onChange?: (val: string) => void;
    }): PrismElement;
    checkbox(opts?: {
      label?: string;
      checked?: MaybeReactive<boolean>;
      style?: PrismStyle;
      onChange?: (checked: boolean) => void;
    }): PrismElement;
    switch(opts?: {
      label?: string;
      checked?: MaybeReactive<boolean>;
      style?: PrismStyle;
      onChange?: (checked: boolean) => void;
    }): PrismElement;
    slider(opts?: {
      min?: number;
      max?: number;
      step?: number;
      value?: MaybeReactive<number>;
      style?: PrismStyle;
      onChange?: (val: number) => void;
    }): PrismElement;
    progress(opts?: { value?: MaybeReactive<number>; max?: number; style?: PrismStyle }): PrismElement;
    divider(style?: PrismStyle): PrismElement;
    badge(label?: MaybeReactive<string>, style?: MaybeReactive<PrismStyle>): PrismElement;
    tabs(opts?: {
      items?: { id: string; label: string }[];
      activeId?: string;
      style?: PrismStyle;
      onChange?: (id: string) => void;
    }): PrismElement & { setActive(id: string): void };
    each<T>(
      listSignal: MaybeReactive<T[]>,
      container: PrismElement,
      renderItem: (item: T, index: number) => PrismElement | null | undefined
    ): PrismElement;
    mount(rootElement: PrismElement): void;
  };
  dialog: {
    openFile(title?: string): string | null;
    saveFile(title?: string): string | null;
    openFolder(title?: string): string | null;
    alert(title?: string, message?: string): void;
  };
  fs: {
    readText(path: string): string;
    writeText(path: string, content: string): boolean;
    exists(path: string): boolean;
    readDir(path: string): string[];
  };
  env: {
    os(): string;
  };
  clipboard: {
    readText(): string;
    writeText(text: string): boolean;
  };
  storage: {
    get(key: string): string | null;
    set(key: string, value: string): void;
    remove(key: string): void;
    clear(): void;
    keys(): string[];
  };
  process: {
    run(cmd: string, args?: string[]): { status: number; stdout: string; stderr: string };
  };
  openUrl(url: string): boolean;
  window: {
    setTitle(title: string): void;
    create(opts: {
      id?: string;
      title?: string;
      width?: number;
      height?: number;
      root: PrismElement;
    }): { id: string; close(): void };
    close(id: string): void;
    onFileDrop(fn: (path: string) => void): void;
  };
  app: {
    version(): string;
    quit(): void;
    onMenu(fn: (menuId: string) => void): void;
    onShortcut(combo: string, fn: () => void): void;
  };
  updater: {
    check(manifestUrl: string): Promise<PrismUpdateInfo>;
  };
  plugins: {
    register(name: string, handlers: Record<string, (payload: any) => any>, version?: string): void;
    list(): PrismPluginInfo[];
    invoke<T = any>(pluginName: string, command: string, payload?: any): T;
  };
  test: {
    run(name: string, fn: () => void): void;
    assert(cond: unknown, msg?: string): void;
    assertEqual<T>(actual: T, expected: T, msg?: string): void;
    layout(width?: number, height?: number): void;
    click(el: PrismElement): void;
    type(el: PrismElement, text: string): string;
    getRect(el: PrismElement): PrismRect | null;
    snapshot(): Array<PrismRect & { id: number; kind: string; text: string | null }>;
    a11yTree(): PrismA11yNode[];
  };
};
