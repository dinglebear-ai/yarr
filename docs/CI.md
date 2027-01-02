---
title: "Checks and releases"
created: 2026-05-22
updated: 2027-01-02
---

# Checks and releases

## Before you push

```bash
just verify           # format, Clippy, compile, tests
just template-check   # the rules for the code, the plugins, the docs, the scripts
just ci               # most of what GitHub runs, in one go
```

`just ci` skips a check if its program, such as `taplo`, isn't installed.

## What GitHub runs

The files are in `.github/workflows/`.

| File | When | What it does |
|---|---|---|
| `ci.yml` | Pull requests, and `main` | Format, Clippy, tests, TOML, the rules for the code, the plugins, the docs, known security problems, the npm package |
| `repository-contract.yml` | Pull requests, and `main` | Checks that names, versions and descriptions agree in every file |
| `msrv.yml` | `main`, and every Monday | Builds with Rust 1.99.1, the oldest version that must work |
| `codeql.yml` | `main`, and every Wednesday | Looks for security problems |
| `scheduled.yml` | Every Monday | Checks the libraries for new security problems, and opens an issue if it finds any |
| `dependabot-auto-merge.yml` | Pull requests of Dependabot | Merges small updates once the checks are green |
| `release-please.yml` | After `ci.yml` on `main` | Keeps a release pull request ready, and starts a release once it is merged |
| `release.yml` | A version tag, such as `v1.2.3` | Builds Yarr for Linux, Windows and Mac, and publishes the npm package and the release |
| `docker-publish.yml` | A version tag, and every night | Builds the Docker image, scans it, and publishes it if the scan is clean |
| `mcp-registry.yml` | A release is published | Updates the [MCP registry](MCP-REGISTRY-PUBLISH-GUIDE.md) |

On GitHub, the tests stop at the first failure and try a failed test up to 2 more times. On your
computer they run to the end, without a second try. The settings are in `.config/nextest.toml`.

`ci.yml` also fails when files that belong together don't change together:

| If you change | Also change |
|---|---|
| `scripts/` | `scripts/README.md` |
| `plugins/yarr/` | `docs/PLUGINS.md` |
| `src/mcp/schemas.rs` | `docs/MCP_SCHEMA.md`, if `just schema-docs` changes it |
| `Justfile` | `lefthook.yml`, and the other way around |

A very large file fails too, unless it is in `scripts/blob-size-allowlist.txt`.

Actions from others must be fixed to a commit, not to a version name that can move.

## Make a release

release-please writes `CHANGELOG.md` from the titles of merged pull requests, and collects the
changes in a pull request with the new version. Merging that does the rest:

1. release-please makes the version tag and a draft release.
2. `release.yml` checks that Rust, npm, the registry entry and the tag have the same version.
3. It builds the programs, adds them to the draft with their checksums, and downloads them again to
   check them.
4. It publishes the npm package.
5. Only then it publishes the release. That starts the registry entry.

`docker-publish.yml` builds the image from the same tag.

Each release has these files, each with a `.sha256` beside it, and `SHA256SUMS` for all of them:

| System | File |
|---|---|
| Linux, x86_64 | `yarr-x86_64.tar.gz` |
| Windows, x86_64 | `yarr-windows-x86_64.tar.gz` |
| Mac with Apple chip | `yarr-macos-arm64.tar.gz` |

Never move a tag. If a release stopped halfway, follow
[this page](runbooks/partial-release.md).

To check everything on your own computer first, run `just pre-release`. It runs the checks above,
compares versions and file sizes, and looks for odd characters. It shows everything that failed, not
only the first.
