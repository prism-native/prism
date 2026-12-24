import { defineConfig, type DefaultTheme } from 'vitepress';
import { withMermaid } from 'vitepress-plugin-mermaid';

declare const process: { env: Record<string, string | undefined> };

const guideSidebar: DefaultTheme.SidebarItem[] = [
  { text: 'Overview', link: '/guide/' },
  {
    text: 'Getting Started',
    collapsed: false,
    items: [
      { text: 'Getting Started', link: '/guide/getting-started' },
      { text: 'Architecture', link: '/guide/architecture' },
      { text: 'Configuration', link: '/guide/configuration' },
      { text: 'Production Roadmap', link: '/guide/production-roadmap' },
    ],
  },
  {
    text: 'Building UI',
    collapsed: false,
    items: [
      { text: 'Reactivity & JSX', link: '/guide/reactivity-and-jsx' },
      { text: 'Styling, Flexbox & RTL', link: '/guide/styling-and-layout' },
      { text: '120fps Animations', link: '/guide/animations' },
      { text: 'Accessibility & Keyboard', link: '/guide/accessibility' },
    ],
  },
  {
    text: 'Desktop Capabilities',
    collapsed: false,
    items: [
      { text: 'Multi-Window & WebView', link: '/guide/multi-window' },
      { text: 'Plugin Ecosystem', link: '/guide/plugins' },
      { text: 'Headless UI Testing', link: '/guide/testing' },
    ],
  },
];

const apiSidebar: DefaultTheme.SidebarItem[] = [
  { text: 'API Overview', link: '/api/' },
  { text: 'UI Primitives & Elements', link: '/api/ui-primitives' },
  { text: 'Dialogs', link: '/api/native-os#dialogs-prismdialog-requires-permissionsdialog-true' },
  { text: 'Filesystem', link: '/api/native-os#filesystem-prismfs-requires-permissionsfs-true' },
  { text: 'Paths & Theme', link: '/api/native-os#os-paths-prismpath-theme-prismtheme' },
  { text: 'SQLite Database', link: '/api/native-os#embedded-sqlite-prismdb' },
  { text: 'Desktop Integration', link: '/api/native-os#system-tray-notifications-context-menus-global-hotkeys' },
  { text: 'Secrets, Links & Power', link: '/api/native-os#os-keychain-prismsecrets-autostart-deep-links-power' },
  { text: 'Clipboard', link: '/api/native-os#clipboard-prismclipboard' },
  { text: 'Persistent Storage', link: '/api/native-os#persistent-storage-prismstorage' },
  { text: 'Process Execution', link: '/api/native-os#process-execution-prismprocess-requires-permissionsprocess-true' },
  { text: 'Streaming Processes & Shell', link: '/api/native-os#streaming-processes-prismprocessspawn-shell-helpers-prismshell' },
  { text: 'Screen, Fonts, Crypto & Media', link: '/api/native-os#screen-custom-fonts-crypto-network-zip-archive-audio' },
  { text: 'Window, App & Environment', link: '/api/native-os#window-app-environment' },
  { text: 'Async, Fetch & Updater', link: '/api/async-and-http' },
  { text: 'Plugins & Test Harness', link: '/api/plugins-and-test' },
];

const cliSidebar: DefaultTheme.SidebarItem[] = [
  { text: 'CLI Overview', link: '/cli/' },
  {
    text: 'Tooling & Distribution',
    collapsed: false,
    items: [
      { text: 'CLI Commands', link: '/cli/commands' },
      { text: 'Single-File & Installers', link: '/cli/packaging' },
    ],
  },
];

export default withMermaid(
  defineConfig({
    title: 'Prism',
    base: process.env.BASE_PATH || '/',
    description:
      'Zero-WebView, GPU-rendered TypeScript application runtime built in Rust (wgpu + Taffy + QuickJS + OXC).',
    head: [
      ['link', { rel: 'icon', type: 'image/svg+xml', href: '/favicon.svg' }],
      ['meta', { property: 'og:type', content: 'website' }],
      ['meta', { property: 'og:site_name', content: 'Prism' }],
      ['meta', { property: 'og:title', content: 'Prism — Zero-WebView TypeScript Desktop Runtime' }],
    ],
    cleanUrls: true,
    ignoreDeadLinks: false,
    vite: {
      esbuild: {
        target: 'es2022',
      },
    },

    themeConfig: {
      logo: '/favicon.svg',
      outline: false,
      search: {
        provider: 'local',
      },
      nav: [
        { text: 'Guide', link: '/guide/', activeMatch: '^/guide/' },
        { text: 'API', link: '/api/', activeMatch: '^/api/' },
        { text: 'CLI & Packaging', link: '/cli/', activeMatch: '^/cli/' },
      ],
      sidebar: {
        '/guide/': guideSidebar,
        '/api/': apiSidebar,
        '/cli/': cliSidebar,
      },
      socialLinks: [
        { icon: 'github', link: 'https://github.com/prism-native/prism' },
      ],
    },

    mermaid: {},
  })
);
