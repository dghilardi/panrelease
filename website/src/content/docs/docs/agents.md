---
title: Coding agents and design documents
description: Teach coding agents the release workflow and record releases in design documents.
---

## Agent skill

Panrelease ships an agent skill that describes how to prepare a changelog, choose a bump level, work with strict mode and handle failures. It tells agents not to push release commits or tags unless you ask.

Install it with the [skills CLI](https://github.com/vercel-labs/skills):

```bash
npx skills add dghilardi/panrelease
```

To read the skill bundled with your installed version, without installing it:

```bash
panrelease skill print
```

## Repository instructions

```bash
panrelease skill agents-md
```

This adds a short "Versioning" section to the `AGENTS.md` and `CLAUDE.md` files that exist at the repository root. If neither exists, it creates `AGENTS.md`.

The section sits between `<!-- panrelease:start -->` and `<!-- panrelease:end -->`. Running the command again replaces what is between these markers, so keep your own notes outside them. Review and commit the change. `panrelease init --interactive` offers the same step.

## Design documents

Panrelease can record, in a design document, the first stable version that shipped its implementation. Add to [`.panproject.toml`](../configuration/):

```toml
[design_docs]
service = "my-service"
path = "docs/design"           # default
format = "cloud-design-v1"     # default, the only format
```

Documents are tracked `.md` or `.mdx` files under `path`, with YAML front matter:

```yaml
---
status: accepted
delivery:
  service: my-service
  tracking: PROJ-42
  implementation: implemented
  released_in: null
---
```

### Which documents are updated

All of these must be true:

- The release version is stable: no pre-release and no build metadata.
- `status` is `accepted` and `delivery.implementation` is `implemented`.
- `delivery.service` equals the configured `service`.
- `delivery.tracking` is set.
- `delivery.released_in` is written as `null` or `~`.
- Git history shows `implementation` changing from `not_started` or `in_progress` to `implemented` after the previous stable tag.

Panrelease then replaces the null with the version, for example `released_in: "1.3.0"`, in the release commit. Nothing else in the document changes.

### Workflow

1. Add the document with `implementation: not_started` or `in_progress` and `released_in: null`, and commit it.
2. In the pull request that completes the work, set `implementation: implemented`.
3. Make the next stable release.

A document that first appears as `implemented` has no transition and is not updated. Keep the same path, `service` and `tracking` across the change. History is followed along first parents. If you revert an implementation, revert its status in the same change.

Panrelease prints a message when it skips a document with invalid front matter or without a verified transition. Use a full checkout with release tags, especially in [CI](../ci/). When adopting the feature, fill in `released_in` by hand for work that has already shipped.
