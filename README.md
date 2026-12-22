<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/dghilardi/panrelease/main/website/public/brand/panrelease-dark.svg">
    <img alt="Panrelease" width="370" src="https://raw.githubusercontent.com/dghilardi/panrelease/main/website/public/brand/panrelease-light.svg">
  </picture>
</h1>

<p align="center"><strong>One version across your stack.</strong></p>

<p align="center">
  <a href="https://github.com/dghilardi/panrelease/actions/workflows/tests.yml"><img alt="Tests" src="https://github.com/dghilardi/panrelease/actions/workflows/tests.yml/badge.svg?branch=main"></a>
  <a href="https://crates.io/crates/panrelease"><img alt="crates.io" src="https://img.shields.io/crates/v/panrelease.svg"></a>
  <a href="https://www.npmjs.com/package/panrelease"><img alt="npm" src="https://img.shields.io/npm/v/panrelease.svg"></a>
  <a href="https://github.com/dghilardi/panrelease/blob/main/LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-18213d.svg"></a>
</p>

<p align="center">
  <a href="https://dghilardi.github.io/panrelease/">Interactive demo</a> ·
  <a href="https://dghilardi.github.io/panrelease/docs/">Get started</a> ·
  <a href="https://dghilardi.github.io/panrelease/docs/cli/">CLI reference</a> ·
  <a href="https://github.com/dghilardi/panrelease/blob/main/CHANGELOG.md">Changelog</a>
</p>

Panrelease is a CLI for projects that ship several packages together. Pick the version once. Panrelease updates the configured manifests, refreshes lockfiles, updates an existing changelog and creates one local Git commit and tag.

## A Rust crate and an npm package

Panrelease uses [its own configuration](https://github.com/dghilardi/panrelease/blob/main/.panproject.toml) to release the native CLI and its Node.js distribution together. With both packages at `1.4.2`, a minor release looks like this.

```sh
panrelease release minor
```

| File or Git object | Result |
| --- | --- |
| `Cargo.toml` | `1.4.2` → `1.5.0` |
| `nodejs/package.json` | `1.4.2` → `1.5.0` |
| `CHANGELOG.md` | Moves unreleased notes under a dated `1.5.0` heading |
| Git | Creates commit `1.5.0` and tag `1.5.0` |

The main module supplies the starting version. All modules receive the same release version. You decide when to push or publish.

## Install

Choose one distribution. Both use Git and the package manager tools required by your project.

```sh
# Native CLI with Rust 1.87+/Cargo
cargo install panrelease --locked

# Or the WebAssembly CLI for Node.js 18+
npm install --global panrelease
```

[Download Linux or Windows binaries](https://github.com/dghilardi/panrelease/releases/latest) or [install locally with npm](https://github.com/dghilardi/panrelease/tree/main/nodejs).

## Your first release

In a Git repository with a supported manifest at the root, run these commands to create and inspect the configuration.

```sh
panrelease init
panrelease show
```

Review `.panproject.toml`. For several packages, add each module and mark exactly one as `main = true`. For example, the following file pairs a root crate with an npm package in `nodejs/`.

```toml
[modules.core]
path = "."
packageManager = "Cargo"
main = true

[modules.client]
path = "nodejs"
packageManager = "Npm"
```

Commit the configuration and any release notes under `## [Unreleased]` in `CHANGELOG.md`. Start with a clean working tree. The next command **writes files and creates a local commit and tag**.

```sh
panrelease release patch
git show --stat HEAD
git tag --points-at HEAD
```

Panrelease checks all configured modules before writing files. If a package manager or hook fails during execution, inspect the changes [before retrying](https://dghilardi.github.io/panrelease/docs/troubleshooting/). There is no automatic rollback.

## Supported projects

| Project | Version source | Requirements |
| --- | --- | --- |
| Rust | `Cargo.toml` | Cargo runs `cargo check` |
| Node.js | `package.json` | A local npm, Yarn or pnpm lockfile and its matching CLI |
| Maven | `pom.xml` | Project version or a property referenced by it |
| Gradle | `gradle.properties` | A `version` property |
| Custom | JSON, XML or TOML | Configure the file and version field explicitly |

## Guides

- [Configure modules and hooks](https://dghilardi.github.io/panrelease/docs/configuration/) or [release a Tauri app](https://dghilardi.github.io/panrelease/docs/monorepos/).
- [Generate changelogs](https://dghilardi.github.io/panrelease/docs/changelogs/) from Conventional Commits or Gitmoji.
- [Enforce branch rules](https://dghilardi.github.io/panrelease/docs/strict-mode/) and [create post releases](https://dghilardi.github.io/panrelease/docs/cli/#post-releases) for internal builds.
- [Use Panrelease in CI](https://dghilardi.github.io/panrelease/docs/ci/) or [configure coding agents](https://dghilardi.github.io/panrelease/docs/agents/).

## Contributing

See the [contributor guide](https://github.com/dghilardi/panrelease/blob/main/CONTRIBUTING.md), [architecture](https://github.com/dghilardi/panrelease/blob/main/docs/ARCHITECTURE.md) and [security policy](https://github.com/dghilardi/panrelease/blob/main/SECURITY.md). Panrelease is available under the [MIT license](https://github.com/dghilardi/panrelease/blob/main/LICENSE).
