// Kanon's site: the README, the guides and the decision records, as written, with VitePress.
import { readdirSync, readFileSync } from 'node:fs';
import { defineConfig } from 'vitepress';

const decisions = new URL('../docs/decisions/', import.meta.url);

/** Each decision record, titled by its number and heading, in order. */
function records() {
  return readdirSync(decisions)
    .filter((file) => /^\d{4}-.*\.md$/.test(file))
    .sort()
    .map((file) => {
      const text = readFileSync(new URL(file, decisions), 'utf8');
      const title = /^# (.+)$/m.exec(text)?.[1] ?? file;
      const superseded = /^status: superseded/m.test(text) ? ' (superseded)' : '';
      return { text: `${file.slice(0, 4)} ${title}${superseded}`, link: `/docs/decisions/${file.replace(/\.md$/, '')}` };
    });
}

const guides = [
  { text: 'Packages', link: '/docs/guides/packages' },
  { text: 'Configuration', link: '/docs/guides/configuration' },
  { text: 'The kanon command', link: '/docs/guides/command' },
  { text: 'Contributing', link: '/docs/guides/contributing' },
  { text: 'Repositories and names', link: '/docs/repository-layout' },
];

export default defineConfig({
  title: 'Kanon',
  description: "Documentation that can't drift from the code.",
  base: '/kanon/',
  cleanUrls: true,
  srcExclude: ['CLAUDE.md', 'docs/design.md', 'mockup/**', 'compatibility/**', 'crates/**', 'schema/**', 'target/**'],
  rewrites: { 'README.md': 'index.md' },
  sitemap: { hostname: 'https://mde-pach.github.io/kanon/' },
  themeConfig: {
    nav: [
      { text: 'Guides', link: guides[0]!.link },
      { text: 'Decisions', link: records()[0]!.link },
    ],
    sidebar: [
      { text: 'Guides', items: guides },
      { text: 'Decisions', items: records() },
    ],
    search: { provider: 'local' },
    outline: [2, 3],
    socialLinks: [{ icon: 'github', link: 'https://github.com/mde-pach/kanon' }],
  },
});
