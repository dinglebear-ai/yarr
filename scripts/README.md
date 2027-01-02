# Scripts

Small programs that help with this repo. Run them from the main folder. Where there is a `just`
recipe, use that.

## Checks

| Script | Recipe | What it does |
|---|---|---|
| `validate-plugin-layout.sh` | `just validate-plugin` | Checks the plugins: they agree, hide secrets, have no version, and have their hooks |
| `test-plugin-distribution.js` | | Checks that the skills in `plugins/yarr` are exact copies of those in the small plugins, and that every plugin has its hooks |
| `test-plugin-http.js` | | Runs the scripts of the small plugins against a fake app |
| `sync-plugin-manifests.js` | | Puts the version of the npm package in every plugin file, plugin page and `server.json`, and in the README and "Get started". `--check` only says whether they match. A release does this by itself |
| `check-plugin-hook-contract.py` | | Checks `setup plugin-hook` in this repo, and in our other servers if they are in folders beside it. `--execute` also runs it |
| `check-schema-docs.py` | `just schema-docs-check` | Checks that `docs/MCP_SCHEMA.md`, the README, the help and the skill name every action. `just schema-docs` makes the file again. The text about `atomic`, `flat` and `codemode` in that file is in the script |
| `check-doc-links.py` | `just docs-links-check` | Checks every link between files, and to headings, in the docs |
| `check-coupled-files.sh` | `just coupled-files-check` | Fails when one of two files that belong together changed alone. [The list](../docs/CI.md#what-github-runs). With `WORKTREE` as the second word it also looks at what you didn't commit yet |
| `check-version-sync.sh` | | Checks that every file has the same version |
| `check-dist-contract.js` | | Checks that the npm package, the release and the install script agree on file names |
| `check-security-exceptions.sh` | | Fails when a known problem was allowed for longer than planned in `deny.toml` |
| `check-file-size.sh` | `just file-size-check` | Checks how long the code files in a commit are. `MAX_RS` and `MAX_TS` set the limits |
| `check-blob-size.py` | `just blob-size-check` | Stops very large files. `blob-size-allowlist.txt` lists the allowed ones |
| `asciicheck.py`, `run-ascii-check.sh` | `just ascii-check` | Finds odd characters, such as curly quotes. `just ascii-fix` replaces them |
| `block-env-commits.sh` | | Stops a commit that has an `.env` file |
| `test-installers.js` | | Tries the install scripts with a fake download |
| `test-template-features.sh` | `just template-features` | Tries several of these checks, to see that they work |
| `check-dependency-updates.sh` | `just deps-check` | Lists libraries with newer versions. Changes nothing. `--skip-search` stays offline, `--fail-on-updates` fails if there are any |
| `pre-release-check.sh` | `just pre-release` | Runs what a release needs. `--skip-verify` and `--mcporter` change the list |
| `kache-gate.sh`, `kache-gate-selftest.sh` | | Fails a build on GitHub when the cache for compiling has stopped helping |

Every plugin must have its hooks. They write the settings you typed in the app to a file, and the
skills read that file. A skill can't get a secret in any other way.

## With a running server

| Script | Recipe | What it does |
|---|---|---|
| `test-mcp-auth.sh` | `just auth-smoke` | Checks that a missing and a wrong password are refused and the right one works. Needs `--token` or `YARR_MCP_TOKEN`. Name another server with `--url` |
| `check-runtime-current.sh` | `just runtime-current` | Says whether the running server is the version you built. `--mode systemd` or `--mode docker` picks where to look |
| `repair.sh` | `just repair` | Stops Yarr, builds it again and starts it, with systemd or Docker Compose. Yarr is off while it builds |
| `generate-cli.sh` | `just generate-cli` | Makes a command-line program from the tools, with [mcporter](https://github.com/openclaw/mcporter). The result contains your password, so don't share it |
| `live-read-smoke.sh` | `just live-read-smoke` | Reads from the maintainers' test apps. It refuses any other address. `cargo xtask live` tries [much more](../docs/TESTING.md#try-it-against-real-apps) |

## Build, install and update

| Script | Recipe | What it does |
|---|---|---|
| `install.sh` | | Downloads Yarr, checks it and puts it in `~/.local/bin`. `YARR_VERSION=v3.1.2` picks a version, and `INSTALL_DIR` another folder |
| `bump-version.sh` | | Sets a new version in every file, such as `bump-version.sh patch`. Releases do this by themselves |
| `sync-cargo.sh` | | Copies `Cargo.lock` into a plugin's data folder |
| `refresh-docs.sh` | `just refresh-docs` | Downloads copies of other projects' docs into `docs/references/`, which git ignores. `--dry-run` only says what it would do, and `--skip-crawl` or `--skip-repomix` do half |

When you add or change a script, change this page too. A check fails if you don't.
