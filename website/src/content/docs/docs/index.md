---
title: Getting started
description: Install Panrelease and create your first local release commit and tag.
---

Panrelease updates package versions, lockfiles, and an existing changelog, then creates a local Git commit and tag. Run it in a Git repository that already has a commit and a supported package manifest.

:::note[Using panrelease@0.20.3 from npm?]
The published Node.js package `panrelease@0.20.3` has known issues with help, version output and exit codes. Use the native CLI for automation with that release. The fixes described here are on `main` and will ship in the next release.
:::

## Install Panrelease

Choose one distribution. Both provide the `panrelease` command and use Git and the package manager tools available in your environment.

**Native CLI with Rust 1.87 or later and Cargo**

```bash
cargo install panrelease --locked
```

**Node.js CLI with Node.js 18 or later and npm**

```bash
npm install --global panrelease
```

Check the installation with `panrelease --version`.

## Prepare the repository

From the repository root, initialize the configuration if you don't already have a `.panproject.toml`.

```bash
panrelease init
panrelease show
```

Initialization detects a supported package at the root. Review the generated configuration and add any other packages you want to release together. For a Node.js module, ensure its directory contains a committed lockfile and the matching package manager is installed.

Create `CHANGELOG.md` at the root if you want Panrelease to update release notes. Keep existing entries and add the notes for this release under `## [Unreleased]`.

```text title="CHANGELOG.md"
# Changelog

## [Unreleased]

### Fixed

- Correct an example in the setup instructions.
```

Commit the configuration and changelog together before releasing. If both files are already committed and unchanged, skip the commit.

```bash
git add .panproject.toml
# Include this step if you created or edited the changelog.
git add CHANGELOG.md
git commit -m "chore: configure Panrelease"
git status --short
```

## Create and review a local release

When your tracked changes are committed, choose the bump that fits the changes. For a patch release, run the following.

```bash
panrelease release patch
```

Panrelease checks the configured modules and Git state before writing release updates. After success, review the new version, release commit, and tag locally.

```bash
panrelease show
git show --stat HEAD
git tag --points-at HEAD
git status --short
```

Push the commit and tag only when you're ready for any downstream publishing workflow they trigger. See the [CI guide](./ci/) and the [CLI reference](./cli/).
