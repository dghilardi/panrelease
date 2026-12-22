---
title: CI and publishing
description: Read the version in CI and publish artifacts from an approved release tag.
---

## Read the version in build and test jobs

Install a pinned Panrelease version in CI for reproducible behavior. Run `show` from the checkout to read the current version. This command works on a detached checkout, including when strict mode is configured, and leaves manifests and Git history untouched.

```bash
set -eo pipefail
version="$(panrelease show | tail -n 1)"
docker_tag="$(panrelease show --format docker-tag | tail -n 1)"

printf 'Package version: %s\n' "$version"
printf 'Container tag: %s\n' "$docker_tag"
```

In Bash, `pipefail` propagates a failed command. Selecting the last line excludes an optional update notice from the native CLI.

The `docker-tag` format replaces the SemVer build metadata separator `+` with `_`. For example, `1.2.3+dev.r1` becomes `1.2.3_dev.r1`.

## Create a release in a dedicated job

If CI runs `panrelease release`, use a dedicated job with a clean checkout, Git author and committer identity, and the package managers and hook executables required by the configured modules. Use a named branch if [strict mode](../strict-mode/) is enabled. Make the mainline branch and the relevant history and tags available when strict validation needs the merge base or when generating [changelogs from commits](../changelogs/).

Review the release commit and tag before pushing them. A release only creates local Git refs unless your configured hooks perform additional actions.

## Publish from the release tag

Trigger publishing from the pushed, approved tag. Match the trigger to the configured Git tag template, such as `v{{version}}`, and check out the tagged commit before building and testing artifacts. Use `panrelease show` to read the manifest version at that commit, then invoke the registry command for each artifact in its package directory. Keep registry credentials in the publishing job and reserve `post` releases for internal builds.
