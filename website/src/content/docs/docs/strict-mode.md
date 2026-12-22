---
title: Strict mode
description: Restrict releases by Git branch and derive post release names automatically.
---

## Enable it

```toml
[vcs]
software = "Git"

[vcs.strict]
mainline = "main"
```

Strict mode applies to `panrelease release` only.

## Branch rules

| Branch | Allowed versions | Build metadata name |
|--------|------------------|---------------------|
| Exactly `mainline` | Versions without build metadata | none |
| `feat/*`, `feature/*` | Post releases | branch name |
| `fix/*`, `hotfix/*` | Post releases | `fix-` + branch name |
| Anything else | rejected | |
| Detached `HEAD` | rejected | |

On mainline, use `major`, `minor`, `patch` or an explicit version. On feature and fix branches, use `post`. An explicit version is also accepted there if it meets the same rules, such as `1.2.3+login.r5` on `feat/login`.

## Names from branches

The part after the prefix is converted as follows: every character that is not an ASCII letter or digit becomes a hyphen, repeated hyphens are collapsed, and leading or trailing hyphens are removed. Case is preserved. An empty result is rejected.

| Branch | Post version from `1.2.3` |
|--------|---------------------------|
| `feat/user-registration` | `1.2.3+user-registration.r1` |
| `feature/hello@.-world` | `1.2.3+hello-world.r1` |
| `fix/timeout` | `1.2.3+fix-timeout.r1` |
| `hotfix/JIRA_42` | `1.2.3+fix-JIRA-42.r1` |

Running `post` again on the same branch produces `r2`, `r3` and so on.

## Checks on feature and fix branches

Panrelease finds the merge base of `HEAD` and the local `mainline` branch, then the nearest tag reachable from it. All of the following must hold:

- The tag exists and matches your `tag_template`.
- The tagged version has no build metadata.
- The new version has the same `major.minor.patch` as the tagged version.
- The new version has build metadata, and its name matches the branch.

The nearest tag is used even if it is not a version tag, so unrelated tags on mainline can make the check fail.

## Examples

Mainline is tagged `1.2.3` where the branch starts:

```bash
git switch -c feat/login main
# commit your work
panrelease release post    # 1.2.3+login.r1
# commit more work
panrelease release post    # 1.2.3+login.r2
panrelease release patch   # error: only post releases here
```

After merging into mainline:

```bash
git switch main
panrelease release post    # error: no post releases from mainline
panrelease release minor   # 1.3.0
```

Review version files and the changelog when merging. See [post release implications](../cli/#post-releases).

## Fixing a base version mismatch

If mainline has released since you created the branch, your branch still has the old base and can still make post releases for it. The check fails when the manifest version and the tag at the merge base differ, for example after a manual version edit or an intermediate release. Rebase on the latest mainline and remove the intermediate releases, then retry.

In [CI](../ci/), check out a named branch, and fetch tags, history and the local mainline branch.
