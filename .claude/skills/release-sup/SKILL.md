---
name: release-sup
description: Use when cutting a new sup release (patch/minor/major) from a clean main checkout — bumping the version, finalizing the changelog, tagging, and letting CI publish the GitHub release, binaries, and Debian/APT repository.
---

# Release sup

## Overview

A release is driven entirely by `cargo release` (wrapped as `cargo make
patch`/`minor`). It bumps the version, rewrites the changelog, commits, tags
`vX.Y.Z`, and pushes `main` + the tag. The pushed tag triggers
`.github/workflows/build.yaml`, which builds every platform target, publishes a
GitHub release with the changelog section and tarballs, then calls
`package.yaml` to build and sign the Debian package and deploy the APT repo to
GitHub Pages. There is no manual publish step — pushing the tag is the release.

## Before releasing

- **Finalize the changelog.** The top of `CHANGELOG.md` has a `## [Unreleased]`
  section seeded with the placeholder `WIP`. Replace `WIP` with the real entries
  (`### Added` / `### Changed` / `### Fixed`) for this release. `cargo release`
  turns `## [Unreleased]` into `## [X.Y.Z] - <date>` and seeds a fresh `WIP`
  afterward (see `release.toml` `pre-release-replacements`).
- **Clean working tree.** `cargo release` refuses to run with uncommitted
  changes. Commit the changelog edit and any fix first.

## Cutting the release

Run from a clean `main`:

```sh
cargo make patch      # or: cargo make minor
```

`cargo make` does not forward flags, and `cargo release` prompts interactively
(`Release sup X.Y.Z? [y/N]`). In a non-interactive shell that prompt aborts, so
run the underlying command directly instead:

```sh
cargo release patch --execute --no-confirm
```

This bumps `Cargo.toml`, rewrites `CHANGELOG.md`, commits
`chore: Release sup version X.Y.Z`, tags `vX.Y.Z`, and pushes `main` and the tag.

## What CI does (on the `vX.Y.Z` tag)

`build.yaml`:
1. `test` + `build` — build all targets (linux gnu/musl, windows, mac) with
   `cross`, upload tarball artifacts.
2. `publish` — download artifacts, read the matching `CHANGELOG.md` section, and
   create the GitHub release with the `sup-*.tar.gz` files.
3. `publish-package` → `package.yaml` `package-debian` — build and GPG-sign the
   `.deb`, assemble the `reprepro` APT repo, and deploy it to GitHub Pages.

### Debian packaging detail

`packages/debian/Dockerfile` compiles the packaged binary **inside the
`debian:12` base** so it links against that glibc (2.36) and installs on Debian
12 and newer. Do not switch the Dockerfile to repackage the cross-built release
binary — those link against a newer glibc and fail `sup --version` during
packaging (and on older systems). If you bump the base image, you raise the
minimum glibc for everyone installing the `.deb`.

## Watching the result

```sh
gh run list --limit 3
gh run watch <tag-run-id> --exit-status
```

The **tag** run (ref `vX.Y.Z`) is the one that publishes; the parallel `main`
run does not. If a job fails, fix it and cut the next patch — tags are
single-use, so re-releasing means a new version, not re-running the old tag.
