import { defineConfig, type DefaultTheme } from 'vitepress';
import { withMermaid } from 'vitepress-plugin-mermaid';

const guideSidebar: DefaultTheme.SidebarItem[] = [
  { text: 'Overview', link: '/guide/' },
  {
    text: 'Getting Started',
    collapsed: false,
    items: [
      { text: 'Getting Started', link: '/guide/getting-started' },
      { text: 'Architecture', link: '/guide/architecture' },
      { text: 'Configuration', link: '/guide/configuration' },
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
  {
    text: 'Modules',
    collapsed: false,
    items: [
      { text: 'UI Primitives & Elements', link: '/api/ui-primitives' },
      { text: 'Native OS & Storage', link: '/api/native-os' },
      { text: 'Async, Fetch & Updater', link: '/api/async-and-http' },
      { text: 'Plugins & Test Harness', link: '/api/plugins-and-test' },
    ],
  },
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
    description:
      'Zero-WebView, GPU-rendered TypeScript desktop application runtime built in Rust (wgpu + Taffy + QuickJS + OXC).',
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
        { icon: 'github', link: 'https://github.com/georgechitechi/prism' },
      ],
    },

    mermaid: {},
  })
);
