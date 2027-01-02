# xtask

Small programs that help with this repo. Run them from any folder with `cargo xtask <command>`, or
with the `just` recipe of the same name.

| Command | What it does |
|---|---|
| `ci` | Runs the checks: format, Clippy, tests, TOML, the rules for the code, known security problems. Stops at the first failure |
| `patterns` | Checks the [rules for the code](../docs/PATTERNS.md). `--strict` fails on warnings, `--json` is for other programs |
| `check-test-siblings` | Checks that each file with tests has them in a file of its own, such as `app_tests.rs` |
| `skill-keys` | Checks that the skills only use names of fields that exist |
| `gen-openapi` | Makes the actions in `src/openapi/generated/` from [`specs/`](../specs/README.md) |
| `tool-docs` | Makes the [full list of actions](../docs/TOOLS_ACTIONS_ENDPOINTS.md). `--check` only says whether it is up to date |
| `live` | Tries Yarr [against real test apps](../docs/TESTING.md#try-it-against-real-apps) |
| `backuphost` | Starts, stops and fills those test apps. See below |
| `check-env` | Says which settings for the server are set. `yarr doctor` tells you more |
| `symlink-docs` | Makes `AGENTS.md` and `GEMINI.md` links next to each `CLAUDE.md` |
| `dist` | Builds Yarr for use, and copies it to `bin/` |

`ci` skips `taplo` and `cargo-audit` if you don't have them, and uses `cargo test` if
`cargo-nextest` is missing.

## The test apps

`backuphost` is the computer of the maintainers that runs the test apps. The command touches nothing
else on it.

```bash
cargo xtask backuphost status --json
cargo xtask backuphost start
cargo xtask backuphost stop
cargo xtask backuphost seed --dry-run
cargo xtask backuphost seed
```

`seed` throws away what is in the test apps and puts their saved starting point back. Run it with
`--dry-run` first: that only shows what it would do. `seed` stops all test apps, puts them back one
by one, and starts them. If one fails, the ones before it are already back, and all apps stay off.
Repair the cause, and run it again. It tells you which apps have no saved starting point.

## Add a command

1. Write a file `src/your_command.rs` with a function `run`, and its tests in
   `src/your_command_tests.rs`.
2. Add it to the `match` in `main()` and to `print_help()` in `src/main.rs`.
3. Add a recipe to the `Justfile` if people will use it often. Then `lefthook.yml` has to change
   too, or a check on GitHub fails.
4. Add it to the table above.
