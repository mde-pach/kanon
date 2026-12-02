// Kanon's site: what Kanon is and how it works, written by hand and built with VitePress.
// Kanon generates the packages' sites, not this one.
import { defineConfig } from 'vitepress';

const concepts = [
  { text: 'Scenarios', link: '/docs/concepts/scenarios' },
  { text: 'Tests folders and levels', link: '/docs/concepts/tests-folders' },
  { text: 'Isolation', link: '/docs/concepts/isolation' },
  { text: 'Entry points', link: '/docs/concepts/entry-points' },
  { text: 'Decision records', link: '/docs/concepts/decisions' },
  { text: 'Doc comments and documents', link: '/docs/concepts/doc-comments' },
  { text: 'Checks and the baseline', link: '/docs/concepts/checks' },
  { text: 'The generated documentation', link: '/docs/concepts/documentation' },
  { text: 'How Kanon is built', link: '/docs/concepts/architecture' },
];

const guides = [
  { text: 'Configuration', link: '/docs/guides/configuration' },
  { text: 'The kanon command', link: '/docs/guides/command' },
  { text: 'A project in both languages', link: '/docs/guides/packages' },
  { text: 'Contributing', link: '/docs/guides/contributing' },
  { text: 'Repositories and names', link: '/docs/repository-layout' },
];

const sidebar = [
  { text: 'Concepts', items: concepts },
  { text: 'Guides', items: guides },
];

export default defineConfig({
  title: 'Kanon',
  description: "Documentation that can't drift from the code.",
  base: '/kanon/',
  cleanUrls: true,
  // Decision records stay in the repository: the site explains the framework, not its history.
  srcExclude: ['CLAUDE.md', 'docs/design.md', 'docs/decisions/**', 'mockup/**', 'compatibility/**', 'crates/**', 'schema/**', 'target/**'],
  rewrites: { 'README.md': 'index.md' },
  sitemap: { hostname: 'https://mde-pach.github.io/kanon/' },
  themeConfig: {
    nav: [
      { text: 'Concepts', link: concepts[0]!.link },
      { text: 'Guides', link: guides[0]!.link },
    ],
    sidebar,
    search: { provider: 'local' },
    outline: [2, 3],
    socialLinks: [{ icon: 'github', link: 'https://github.com/mde-pach/kanon' }],
  },
});
