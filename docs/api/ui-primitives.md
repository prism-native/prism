# UI Primitives & Elements (`prism.ui`)

## Primitives

| Method | Signature | Description |
| :--- | :--- | :--- |
| `prism.ui.box` | `box(style?, children?)` | Flexbox container (supports gradients, shadows, borders, RTL). |
| `prism.ui.scroll` | `scroll(style?, children?)` | Scissor-clipped vertical scroll container with mouse wheel & auto scrollbar. |
| `prism.ui.text` | `text(content?, style?)` | System-font text node (`content` and `style` can be reactive functions). |
| `prism.ui.button` | `button(label?, style?, onClick?)` | Clickable, hoverable, keyboard-activatable button. |
| `prism.ui.input` | `input({ value?, placeholder?, secure?, style?, onChange?, onSubmit? })` | Single-line text editor with caret, selection, clipboard, and optional password masking. |
| `prism.ui.textarea` | `textarea({ value?, placeholder?, style?, onChange? })` | Multi-line text editor supporting `Enter` newlines and clipboard. |
| `prism.ui.checkbox` | `checkbox({ label?, checked?, style?, onChange? })` | Toggleable checkbox with label. |
| `prism.ui.switch` | `switch({ label?, checked?, style?, onChange? })` | Pill toggle switch with sliding thumb and label. |
| `prism.ui.slider` | `slider({ min?, max?, step?, value?, style?, onChange? })` | Draggable & keyboard-steppable range slider. |
| `prism.ui.progress` | `progress({ value?, max?, style? })` | Determinate progress bar. |
| `prism.ui.select` | `select({ options?, selectedIndex?, style?, onChange? })` | Dropdown selector with floating top-layer overlay menu. |
| `prism.ui.tabs` | `tabs({ items?, activeId?, style?, onChange? })` | Segmented tab bar helper returning `.setActive(id)`. |
| `prism.ui.badge` | `badge(label?, style?)` | Compact pill badge. |
| `prism.ui.divider` | `divider(style?)` | Horizontal or vertical 1px separator. |
| `prism.ui.image` | `image({ src?, style? })` | Cached GPU texture supporting PNG, JPEG, and WebP with rounded corners. |
| `prism.ui.canvas` | `canvas({ commands?, style? })` | Hardware-accelerated 2D GPU vector canvas (`rect`, `circle`, `line`, `text` commands). |
| `prism.ui.webview` | `webview({ url?, style?, onClick? })` | Zero-WebView escape hatch card that opens external/OAuth URLs in the OS browser. |
| `prism.ui.each` | `each(listSignal, container, renderItem)` | Reactively reconciles children of `container` whenever `listSignal` updates. |
| `prism.ui.mount` | `mount(rootElement)` | Mounts the root element into the main window. |

## `PrismElement` Methods

Every primitive returns a chainable `PrismElement` handle:

```ts
el.setText(text: string)
el.getText(): string
el.setValue(val: string | number)
el.getValue(): string
el.setChecked(checked: boolean)
el.setPlaceholder(text: string)
el.setSrc(src: string)
el.setCommands(commands: PrismCanvasCommand[])
el.setOptions(options: string[])
el.setSelectedIndex(index: number)
el.setStyle(style: PrismStyle)
el.setVisible(visible: boolean)
el.setAriaLabel(label: string)
el.setRole(role: string)
el.animate({ translateX?, translateY?, opacity?, duration?, easing? })
el.append(...children)
el.remove(child)
el.clear()
el.onClick(fn)
el.onContextMenu(fn)
el.onChange(fn)
el.onSubmit(fn)
```
