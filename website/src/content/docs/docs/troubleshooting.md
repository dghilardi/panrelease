---
title: Troubleshooting
description: Diagnose Panrelease setup errors, preflight failures, and interrupted releases.
---

## The npm CLI prints nothing or returns the wrong exit code

The npm package `panrelease@0.20.3` can suppress help and version output or report success after an error. Upgrade to `0.20.4` or later. Run `npm ls panrelease` for a project installation or `npm ls --global panrelease` for a global installation to check which version you have.

## The project or version could not be found

Check that the current directory is inside the intended Git repository. To target another checkout or get more logging, run the following.

```bash
RUST_LOG=debug panrelease --path /path/to/checkout show
```

Check the `path` and `packageManager` for each module in `.panproject.toml`. When several modules are configured, exactly one must have `main = true`. The main module needs a readable version in the expected field. See the [configuration reference](../configuration/) for the manifest fields each manager uses.

## Release preflight failed

- **Uncommitted changes.** Check `git status --short` and commit or stash your staged and unstaged tracked changes before retrying.
- **Missing Node.js lockfile or command.** The module directory needs `package-lock.json`, `yarn.lock`, or `pnpm-lock.yaml` and the matching executable on `PATH`. If multiple lockfiles exist, Panrelease checks them in that order. Commit the intended lockfile before releasing.
- **Missing executable.** Install `cargo` for Cargo modules and any executable referenced by a configured release hook. Check availability in the same environment that runs Panrelease.
- **Git identity or tag error.** Check `git var GIT_AUTHOR_IDENT` and `git var GIT_COMMITTER_IDENT`. Check the rendered tag name and existing tags before choosing a different version or correcting the tag template.
- **Strict mode rejection.** Confirm the checkout is on the intended branch and that the required mainline history and version tags are available. See [strict mode](../strict-mode/) for the branch and version rules.

When a preflight check fails, Panrelease stops before writing release files or running release hooks.

## The release failed after writing files

A package manager, hook, Git signing step, or file write can fail after preflight. Panrelease leaves partial changes in place, so inspect the working tree and Git history before retrying.

```bash
git status --short
git diff
git diff --staged
git log -1 --oneline
git tag --points-at HEAD
```

If only working tree or index changes remain, review and revert the partial release changes before retrying from the original version. If the release commit already exists, confirm its version and contents and check whether it has the intended tag. Resolve the missing step before doing another bump.

## The changelog did not update

Panrelease updates an existing `CHANGELOG.md` at the Git root. Create and commit it with an `## [Unreleased]` section before your next release. If commit-generated notes are enabled, check that a previous version tag is reachable and that its history is available in your checkout. See the [changelog guide](../changelogs/) for formatting and commit conventions.
