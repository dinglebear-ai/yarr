---
title: "Tests"
created: 2026-05-22
updated: 2027-01-02
---

# Tests

None of these need a media app:

```bash
just verify           # format, Clippy, compile, tests
just template-check   # the rules for the code, the plugins, the docs, the scripts
```

Or one at a time:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo nextest run                        # or `cargo test`
npm test --prefix packages/yarr-mcp      # after `npm ci` in that folder
cargo xtask tool-docs --check            # is the full list of actions up to date?
python3 scripts/check-doc-links.py       # do all links in the docs work?
```

[The tests README](../tests/README.md) says what each file checks.

## Write a test

- Check the values in the answer. "There was no error" doesn't prove that anything happened in the
  media app.
- Test as low as you can: a command in `tests/cli_parse.rs`, the work itself beside its code or in
  `tests/tool_dispatch.rs`, and HTTP only for what is about HTTP.
- `yarr::testing::loopback_state()` and `bearer_state(token)` give you a server without real keys.
- Tests that need private parts of `src/foo.rs` go in `src/foo_tests.rs`.
- After you add an action, run `cargo test --test parity`.

## Try it against real apps

`cargo xtask live` runs Yarr against a full set of real media apps. It adds, changes and deletes
things in them, so it only runs against one set of test apps, which the maintainers have. It refuses
any other address, and any settings folder other than that of the test set. Without those test apps
you can't run it.

```bash
cargo xtask live --suite guard     # only check that this is the test set
cargo xtask live --suite all
```

| Suite | What it tries |
|---|---|
| `cli` | Reading with the commands |
| `mcp` | Connecting, the tool, the prompt, and one script |
| `mcporter` | Every action made from an API description, through scripts. Uses [mcporter](https://github.com/openclaw/mcporter), a command that talks to MCP servers |
| `contract` | The same actions through `yarr <app> op` |
| `services`, `rest` | Each app on its own, and the open web addresses |
| `lifecycles` | Adding and removing downloads, renewing Tautulli, and cleaning up in Bazarr and Tracearr |
| `coverage-check`, `coverage-write` | Checks or renews [the list of tested addresses](LIVE_ENDPOINT_COVERAGE.md). Only needs the results of an earlier run |

`--no-destructive` skips deleting, `--service sonarr` tries one app, and `YARR_BIN` tests a program
you built before.

To only check the password of a running server:

```bash
scripts/test-mcp-auth.sh --url http://192.168.1.5:40070/mcp --token <password>
```

## Before you commit

`just install-hooks` adds checks that run at each commit: leftover merge marks, TOML format, `.env`
files and files that are too long. The slow checks run on GitHub. `just uninstall-hooks` removes
them.

`just --list` shows every recipe.
