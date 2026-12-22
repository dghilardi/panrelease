<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/dghilardi/panrelease/main/website/public/brand/panrelease-dark.svg">
    <img alt="Panrelease" width="330" src="https://raw.githubusercontent.com/dghilardi/panrelease/main/website/public/brand/panrelease-light.svg">
  </picture>
</p>

# Panrelease for Node.js

**One version across your stack.** Release an npm package together with a Rust crate, a Java service or a custom version file. Panrelease updates the configured manifests, refreshes lockfiles, updates an existing changelog and creates a local Git commit and tag.

[Documentation](https://dghilardi.github.io/panrelease/docs/) · [CLI reference](https://dghilardi.github.io/panrelease/docs/cli/) · [GitHub](https://github.com/dghilardi/panrelease)

## Install

This package includes the Rust release engine compiled to WebAssembly. You need Node.js 18 or later, Git and the package managers your project uses. A Node.js-only project can run it without installing Rust.

Install Panrelease as a development dependency at the repository root.

```sh
npm install --save-dev panrelease
npx panrelease init
npx panrelease show
```

For Yarn or pnpm, use `yarn add --dev panrelease` or `pnpm add --save-dev panrelease` and run the local executable with `yarn panrelease` or `pnpm exec panrelease`.

## Release a package

Review the generated `.panproject.toml`. Each npm module needs a lockfile in its directory. Panrelease checks for `package-lock.json`, `yarn.lock` and `pnpm-lock.yaml` in that order. The corresponding command must be on your path.

For an npm project, commit the setup changes before releasing.

```sh
git add package.json package-lock.json .panproject.toml
git commit -m "chore: configure Panrelease"
```

If you keep a `CHANGELOG.md`, commit your notes under `## [Unreleased]` first. The following command updates files, commits tracked changes and creates a tag locally.

```sh
npx panrelease release patch
git show --stat HEAD
git tag --points-at HEAD
```

Choose `minor`, `major` or a specific version instead of `patch` as needed. [Post releases](https://dghilardi.github.io/panrelease/docs/cli/#post-releases) use build metadata and are intended for internal builds.

## Use a package script

```json
{
  "scripts": {
    "release": "panrelease release"
  }
}
```

Run `npm run release -- minor` from a clean working tree. For a [monorepo](https://dghilardi.github.io/panrelease/docs/monorepos/), mark one module as the source of the version and list the others in the same configuration.

## Automation

Use `npx panrelease show --format docker-tag` to print a container tag. The CLI writes diagnostics to stderr and exits with `0` on success, `2` for invalid arguments and `1` for runtime errors.

Panrelease checks every module before writing files. If a command fails during execution, [inspect the changes before retrying](https://dghilardi.github.io/panrelease/docs/troubleshooting/). Push and publish separately when ready.

[MIT license](https://github.com/dghilardi/panrelease/blob/main/LICENSE) · [Report an issue](https://github.com/dghilardi/panrelease/issues)
