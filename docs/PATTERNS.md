---
title: "Rules for the code"
created: 2026-05-22
updated: 2027-01-02
---

# Rules for the code

These are the rules of this repo. `cargo xtask patterns` checks many of them. Rules that all
Dinglebear servers share are in
[soma](https://github.com/dinglebear-ai/soma/blob/main/docs/PATTERNS.md). Change those there, and
keep this page to what holds for Yarr.

## What goes where

- Everything an app can do must also work on the command line, and the other way around.
  `tests/parity.rs` checks it. The exceptions are `op`, which has its own form on the command line,
  and `serve`, `mcp`, `doctor`, `watch` and `setup`, which are about Yarr itself.
- `src/mcp/tools.rs` and `src/cli.rs` only read input, call the service and show the answer. They
  send no web requests themselves.
- Use `foo.rs` beside a folder `foo/`, never `foo/mod.rs`.
- Keep files short. Above 350 lines of Rust the check warns, and above 700 it fails. Comments and
  tests don't count, and neither do the files in `src/openapi/generated/`.
- Tests for `src/foo.rs` go in `src/foo_tests.rs`.
- `AGENTS.md` and `GEMINI.md` must be symlinks to the `CLAUDE.md` beside them.

## Safety

- On a network, Yarr must not start without a password, a sign-in or an explicit
  `YARR_NOAUTH=true`.
- Mark an action as `destructive` when it deletes something that is hard to get back. Then Yarr asks
  first. Nothing in the input of an action may skip that question.
- Never put text that someone typed straight into an address. Use the helpers in
  `src/yarr/helpers.rs`, which make it safe.
- Keys must not appear in input, answers, logs, docs or examples.
- `.env` files must not be committed. `scripts/block-env-commits.sh` stops you.

## Answers

- An app can only read so much. No answer is longer than 40,000 bytes.
- Keep the names of fields stable, because scripts rely on them.
- An error says what failed, why, and what to do.
- `help` must work without a permission.

## The plugins

- Plugin files must not have a `version`. The marketplace uses the commit.
- Every plugin must have its hooks. They write the settings that the skills read, and a skill can't
  get a secret in any other way.
- No plugin may contain the program itself. `plugins/yarr` starts it through npm.

[The plugin guide](PLUGINS.md) has the rest.

## Check it

```bash
cargo xtask patterns            # errors fail, warnings don't
cargo xtask patterns --strict   # warnings fail too
cargo xtask patterns --json     # for other programs
```
