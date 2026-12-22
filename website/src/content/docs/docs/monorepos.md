---
title: Monorepos
description: Release Rust, Node.js, Tauri, and Java modules together under one version.
---

## Release a Rust crate and an npm package together

Panrelease itself uses a Cargo module at the repository root and an npm module in `nodejs/`. The following configuration follows that layout.

```toml
[vcs]
software = "Git"

[modules.root]
path = "."
packageManager = "Cargo"
main = true

[modules.root.hooks.after_rel]
build = ["cargo", "build"]
test = ["cargo", "test"]

[modules.nodejs]
path = "./nodejs"
packageManager = "Npm"
```

Set `main = true` on exactly one module in a multi-module project. Its version is what `panrelease show` reports and what a relative bump starts from. Each configured module receives the same target version. A successful release creates one project commit and tag.

Module paths are relative to the repository root. In this example, `nodejs/yarn.lock` selects Yarn, and the Cargo module runs `cargo check` to update its lockfile. The configured build and test hooks run in the Cargo module directory before the release commit.

## Include a Tauri app

If your desktop app keeps an explicit version in both its Rust crate and `tauri.conf.json`, configure both files. This example assumes the frontend at the root also has a version and a lockfile.

```toml
[modules.frontend]
path = "."
packageManager = "Npm"
main = true

[modules.desktop]
path = "src-tauri"
packageManager = "Cargo"

[modules.tauri-config]
path = "src-tauri"
packageManager = "Generic"
file = "tauri.conf.json"
format = "json"
versionField = "version"
```

## Include Java modules

Add a Maven or Gradle module for each directory containing the corresponding version file.

```toml
[modules.api]
path = "services/api"
packageManager = "Maven"

[modules.worker]
path = "services/worker"
packageManager = "Gradle"
```

Maven updates `<project><version>` in `pom.xml` or the property it references in the same file. Gradle updates the `version` entry in `gradle.properties`. Add build or test hooks if those commands should run during the release. In a Java-only repository with multiple modules, mark one as `main = true`.

See the [configuration reference](../configuration/) for module settings and hook options.
