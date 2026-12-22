---
title: Command line reference
description: Every panrelease command, option and bump level, including what a post release changes.
---

## Synopsis

```text
panrelease [--path <PATH>] <COMMAND>

  init [--interactive]                 Create .panproject.toml
  release <LEVEL|VERSION>              Release a new version
  show [--format semver|docker-tag]    Print the current version
  skill print                          Print the bundled agent skill
  skill agents-md                      Add release instructions to agent files
```

## Global options

| Option | Description |
|--------|-------------|
| `-p`, `--path <PATH>` | Directory to work from (default: current directory). |
| `-h`, `--help` | Print help. |
| `-V`, `--version` | Print the panrelease version. |

Put `--path` before the command:

```bash
panrelease --path ../my-project release patch
```

The path can be any directory inside the repository. `init`, `release`, `show` and `skill agents-md` search upwards for the Git root and work there. `skill print` does not need a repository.

## init

```bash
panrelease init [--interactive]
```

Detects a package manifest at the repository root and writes `.panproject.toml`. It fails if the file already exists or no supported manifest is found. Supported manifests are `Cargo.toml`, `pom.xml`, `package.json` and `gradle.properties`. If there are several, the first in that order is used.

With `--interactive`, panrelease asks for these settings:

| Prompt | Default |
|--------|---------|
| Tag template | `{{version}}` |
| Force GPG sign commits and tags | no |
| Strict mode mainline branch | blank (disabled) |
| Generate changelog entries from commits | no |
| Commit format | `auto` |
| Include commit scope | yes |
| Include unmatched commits | no |
| Add release instructions to `AGENTS.md` / `CLAUDE.md` | no |

The three prompts about format, scope and unmatched commits appear only if you enable generation from commits. To add more modules, edit the file afterwards. See [configuration](../configuration/) and [monorepos](../monorepos/).

## release

```bash
panrelease release <LEVEL|VERSION>
```

| Argument | Result from `1.2.3` |
|----------|---------------------|
| `major` | `2.0.0` |
| `minor` | `1.3.0` |
| `patch` | `1.2.4` |
| `post` | `1.2.3+dev.r1` |
| `X.Y.Z` | The version you give, for example `2.0.0` or `2.0.0-rc.1` |

`major`, `minor` and `patch` drop any pre-release and build metadata: `1.2.3+dev.r2` with `patch` gives `1.2.4`. An explicit version is used as written and is not required to be higher than the current one.

A release:

1. Requires no uncommitted changes to tracked files.
2. Checks every module, hook command, the Git identity and the tag name before writing.
3. Updates the manifests, runs package manager commands and [hooks](../configuration/).
4. Updates [design documents](../agents/#design-documents), if configured, and [`CHANGELOG.md`](../changelogs/), if present.
5. Commits tracked changes with the version as the message and creates the tag.

Panrelease never pushes. Push the commit and tag yourself when you are ready.

Untracked files do not block a release and are not included in the release commit. A failure after writing has started is not rolled back. See [troubleshooting](../troubleshooting/).

## Post releases

`post` keeps `major.minor.patch` and adds a numbered build metadata suffix. It is meant for development or staging builds.

| Current version | After `release post` |
|-----------------|----------------------|
| `1.2.3` | `1.2.3+dev.r1` |
| `1.2.3+dev.r1` | `1.2.3+dev.r2` |
| `1.2.3+qa` | `1.2.3+qa.r1` |

With [strict mode](../strict-mode/), the name comes from the branch instead: `feat/login` gives `1.2.3+login.r1`. The counter restarts at `r1` when the name changes.

Before using `post`, consider these implications:

- **Ordering:** SemVer ignores build metadata when comparing precedence. `1.2.3+login.r1`, `1.2.3+login.r2` and `1.2.3` rank equally.
- **Publishing:** package registries and build tools handle build metadata differently, and some do not keep it. Check yours before publishing a post release.
- **It is a full release:** manifests are changed, hooks run, and a commit and tag are created.
- **Changelog:** `Unreleased` entries move under the post version's heading. The next stable release does not collect them again. With generation from commits, the next release starts from the post tag.
- **Merging:** the post version and changelog heading travel with the branch when you merge it. Review version files during the merge. A post tag at a later branch point blocks [strict mode](../strict-mode/) releases from that branch.
- **Design documents:** they are not stamped by post releases.

## show

```bash
panrelease show
panrelease show --format docker-tag
```

Prints the version of the main module. `--format` accepts `semver` (default) or `docker-tag`, which replaces `+` with `_`: `1.2.3+login.r1` becomes `1.2.3_login.r1`.

The native binary may also print a "New version is available" line to standard output. Account for it when capturing the output in a script.

## skill

```bash
panrelease skill print
panrelease skill agents-md
```

See [coding agents](../agents/).

## Environment and exit status

`RUST_LOG` (`error`, `warn`, `info`, `debug`, `trace`) sets the log level of the native binary:

```bash
RUST_LOG=debug panrelease release patch
```

Panrelease exits with `0` on success and a non-zero status on errors. See [CI usage](../ci/) for automation.
