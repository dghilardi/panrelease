import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';

export default defineConfig({
  site: 'https://dghilardi.github.io',
  base: '/panrelease',
  trailingSlash: 'always',
  integrations: [
    starlight({
      title: 'Panrelease',
      favicon: '/favicon.svg',
      components: { SiteTitle: './src/components/SiteTitle.astro' },
      social: [{ icon: 'github', label: 'GitHub', href: 'https://github.com/dghilardi/panrelease' }],
      customCss: ['./src/styles/docs.css'],
      sidebar: [
        'docs',
        { label: 'Guides', items: ['docs/monorepos', 'docs/changelogs', 'docs/strict-mode', 'docs/ci', 'docs/agents'] },
        { label: 'Reference', items: ['docs/cli', 'docs/configuration', 'docs/troubleshooting'] },
      ],
    }),
  ],
});
