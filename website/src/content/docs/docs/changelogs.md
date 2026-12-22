---
title: Changelogs
description: Maintain CHANGELOG.md by hand or generate its entries from commit messages.
---

## How a release updates the file

Panrelease updates `CHANGELOG.md` at the repository root. If the file does not exist, this step is skipped. Track the file in Git, otherwise it is not part of the release commit.

On release, a version heading with the current UTC date is inserted below `## [Unreleased]`, so the unreleased entries now belong to that version:

```text title="CHANGELOG.md"
## [Unreleased]

## [1.3.0] 2026-03-05

### Added
- Export reports as CSV
```

If there is no `## [Unreleased]` heading, panrelease adds one before the first `##` heading. Keep a title or introduction above it, because the heading is not recognised on the first line of the file. Comparison links at the bottom of the file are not updated.

## Manual entries

This is the default. Write entries under `## [Unreleased]`, grouped as in [Keep a Changelog](https://keepachangelog.com/), and commit them before releasing:

```text title="CHANGELOG.md"
## [Unreleased]

### Added
- Export reports as CSV

### Fixed
- Keep the selected filter after a page reload
```

## Entries from commits

Enable generation in [`.panproject.toml`](../configuration/):

```toml
[changelog]
from_commits = true
commit_format = "auto"       # auto, conventional or gitmoji
include_scope = true
include_unmatched = false
```

Panrelease reads the commits since the most recent tag reachable from `HEAD`. If there is no tag, nothing is generated and your existing entries are released as they are. Create a tag for your current version before the first release if you want generation from the start.

### Conventional Commits

The format is `type(scope): description`; the scope is optional.

| Type | Section |
|------|---------|
| `feat` | Added |
| `fix` | Fixed |
| `refactor`, `perf` | Changed |
| `deprecate` | Deprecated |
| `security` | Security |
| `docs`, `chore`, `ci`, `build`, `style`, `test`, other types | Skipped |

A `!` after the type or scope, or a `BREAKING CHANGE:` line in the body, moves an entry of a mapped type to **Changed** with a `[BREAKING]` prefix. Skipped types stay skipped even when marked as breaking.

```text
feat(auth): add OAuth2 support   ->  Added:   (auth) Add OAuth2 support
fix: resolve timeout error       ->  Fixed:   Resolve timeout error
feat!: remove legacy API         ->  Changed: [BREAKING] Remove legacy API
```

### Gitmoji

The format is `:shortcode: description` or the emoji followed by the description.

| Gitmoji | Section |
|---------|---------|
| `:sparkles:` | Added |
| `:bug:` | Fixed |
| `:recycle:`, `:zap:` | Changed |
| `:boom:` | Changed, marked `[BREAKING]` |
| `:wastebasket:` | Deprecated |
| `:fire:` | Removed |
| `:lock:` | Security |
| Others | Skipped |

### Auto mode and unmatched commits

`auto` picks one format for the whole release: the one that matches more commits. Conventional Commits wins a tie.

With `include_unmatched = true`, every commit not mapped by the chosen format goes to an **Other** section, including `docs` and `chore` commits and merge commits.

## Combining manual and generated entries

Manual entries under `Unreleased` are kept and merged with generated ones, newest first within each section.

Panrelease uses Git blame to skip a commit that also wrote a line that is currently under `Unreleased`. If you add the changelog line in a separate commit, the original commit still generates its own entry. To avoid duplicates, commit a manual entry together with the change it describes.

:::caution
When at least one entry is generated, panrelease rewrites the `Unreleased` section. It keeps only bullet lines (`-` or `*`) under `Added`, `Changed`, `Deprecated`, `Removed`, `Fixed`, `Security` and `Other` headings. Introductory text, wrapped continuation lines and custom headings are dropped, and nested bullets are flattened. Use one line per entry.
:::

## Post releases

A [post release](../cli/#post-releases) also moves the `Unreleased` entries under its own version heading.
