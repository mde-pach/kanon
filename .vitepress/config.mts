// Kanon's site, arranged by Kanon from the passing runs of kanon-py and kanon-ts, and rendered
// by @kanon/vitepress. Build it with scripts/docs.sh.
import { defineConfig } from 'vitepress';
import { kanon } from '@kanon/vitepress';

export default defineConfig(
  await kanon({
    title: 'Kanon',
    description: "Documentation that can't drift from the code.",
    base: '/kanon/',
    cleanUrls: true,
    sitemap: { hostname: 'https://mde-pach.github.io/kanon/' },
    themeConfig: {
      socialLinks: [{ icon: 'github', link: 'https://github.com/mde-pach/kanon' }],
    },
  }),
);
