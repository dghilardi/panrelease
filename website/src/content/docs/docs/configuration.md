---
title: Configuration
description: Configure Git, manifests, hooks and release rules in .panproject.toml.
---

Panrelease reads `.panproject.toml` from the root of the Git repository. Run `panrelease init` there to create it. Commit the file so every contributor and CI job uses the same settings.

## Minimal configuration

```toml
[modules.app]
path = "."
packageManager = "Cargo"
```

With no modules configured, Panrelease checks the Git root for `Cargo.toml`, `pom.xml`, `package.json` and `gradle.properties`, in that order. It stops at the first match. Add [multiple modules](../monorepos/) explicitly to keep their versions in sync.

## Git

```toml
[vcs]
software = "Git"
force_sign = false
tag_template = "v{{version}}"
```

Omit the entire section to accept the defaults. If you include it, specify `software = "Git"`.

| Field | Default | Effect |
| --- | --- | --- |
| `force_sign` | `false` | Ask Git to sign the commit and tag. Configure signing in Git first. The optional libgit backend cannot sign. |
| `tag_template` | `"{{version}}"` | Substitute the release version in the local tag name. For example, `v{{version}}` produces `v1.5.0`. |
| `[vcs.strict]` → `mainline` | disabled | Set a branch such as `"main"` to enable [branch rules](../strict-mode/). |

## Modules

Each `[modules.<name>]` table represents a manifest. Choose a unique name. Set `path` relative to the repository root and use `"."` for the root itself. Set `packageManager` to one of the case-sensitive names below.

| Manager | Version source | Built-in action |
| --- | --- | --- |
| `Cargo` | String `[package].version` in `Cargo.toml` | Run `cargo check` |
| `Npm` | Top-level `version` in `package.json` | Refresh the local lockfile |
| `Maven` | `project/version` in `pom.xml` or the project property it references | Edit the XML |
| `Gradle` | `version=1.2.3` in `gradle.properties` | Edit the property |
| `Generic` | A field in a JSON, XML or TOML file | Edit the specified field |

With one module, `main` is optional. With several, set `main = true` on exactly one. Panrelease reads the current version there, computes the next version once and writes it to every module.

### Node.js lockfiles

Panrelease selects the first lockfile present **in the module directory**. It checks for the corresponding executable before updating any files.

| File | Command |
| --- | --- |
| `package-lock.json` | `npm i --package-lock-only --no-audit --no-fund` |
| `yarn.lock` | `yarn install --non-interactive --silent` |
| `pnpm-lock.yaml` | `pnpm install --lockfile-only` |

### Generic

```toml
[modules.desktop]
path = "src-tauri"
packageManager = "Generic"
file = "tauri.conf.json"
format = "json"
versionField = "version"
```

`file` is relative to the module directory. Choose `json`, `xml` or `toml` for `format`. Use a dotted `versionField` to address nested values.

| Format | Example | Field |
| --- | --- | --- |
| JSON | `{"package":{"version":"1.0.0"}}` | `package.version` |
| XML | `<project><version>1.0.0</version></project>` | `project.version` |
| TOML | `version = "1.0.0"` under `[package]` | `package.version` |

## Hooks

```toml
[modules.app.hooks.after_rel]
01_build = ["cargo", "build", "--release"]
02_test = ["cargo", "test"]
```

Define the module first. Each array holds the executable followed by literal arguments. All executables must be available before the release starts. Each hook runs in the module directory after that module's built-in action. Hooks run alphabetically within a module. Avoid relying on the order of different modules.

If a hook fails, Panrelease stops. Files written earlier may have changed. [Inspect the working tree](../troubleshooting/) before retrying. Keep [publishing](../ci/) separate because hooks run **before** the release commit and tag.

## Release notes and design documents

Use [`[changelog]`](../changelogs/) to generate release notes from commits and [`[design_docs]`](../agents/#design-documents) to record when an implementation first ships. Both features are opt-in.
