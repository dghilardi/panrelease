# Panrelease website

Run the following from this directory with Node.js 24 and npm.

```sh
npm ci
npm run dev
```

Open the URL printed by Astro, including the `/panrelease/` prefix. The landing page reads the repository’s [release configuration](../.panproject.toml) at build time. Edit the [Starlight guides](src/content/docs/docs/) and register new pages in [the sidebar](astro.config.mjs).

Run `npm run build` and `npm run preview` to test the static site and Pagefind search. The production output lives in `dist/`.

## GitHub Pages

Set **Settings → Pages → Build and deployment → Source** to **GitHub Actions** once. The [documentation workflow](../.github/workflows/pages.yml) builds changes on pull requests and deploys changes to the site, release configuration or workflow on `main`. To repeat a deployment, run the workflow manually on `main`.

When deploying a fork under another account or repository name, adjust `site` and `base` in the Astro configuration and update links in the package metadata and READMEs.
