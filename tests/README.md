# Tests

None of these need a media app, except the live ones at the end.

```bash
just test                       # all tests, with cargo-nextest
cargo test                      # the same, without it
cargo nextest run --profile ci  # the way GitHub runs them
cargo test --test parity        # only one file
```

| File | What it checks |
|---|---|
| `cli_parse.rs` | That commands and their options are understood |
| `tool_dispatch.rs` | That actions do their work and give the right answer |
| `parity.rs` | That everything an app can do also works on the command line, and the other way around |
| `plugin_contract.rs`, `plugin_contract/` | The plugins: they agree with each other, have no version, set themselves up, and protect the sign-in |
| `template_invariants.rs` | That scripts are in `scripts/README.md`, recipes still exist, and versions and names agree |

Tests of a single file in `src/` are beside it, such as `src/app_tests.rs` for `src/app.rs`.

## Write a test

`yarr::testing` gives you a server without real keys:

| Function | What you get |
|---|---|
| `loopback_state()` | A server without a password |
| `bearer_state(token)` | A server that asks for that password |

Both point at an app that doesn't exist, so nothing leaves your computer.

Check the values in an answer, not only that there was no error. Write at least one test for each
action.

## Try it against real apps

`live/service_matrix.json` lists what to try, and `mcporter/test-mcp.sh` starts
`cargo xtask live --suite mcporter`. These only run against one set of test apps, which the
maintainers have. [The tests page](../docs/TESTING.md#try-it-against-real-apps) has more.
