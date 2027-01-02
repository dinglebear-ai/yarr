---
title: "A library with a security problem"
created: 2026-07-16
updated: 2027-01-02
---

# A library with a security problem

Use this page when the check "Cargo Deny" or the weekly check fails. That means that a library Yarr
uses has a known security problem, or a license that isn't allowed.

## See what it is

```bash
cargo deny --all-features check advisories
cargo deny --all-features check
cargo tree -i <library>      # what brings it in
```

Find out whether a repaired version exists, and whether Yarr uses the part with the problem.

## Repair it

- Move to the repaired version, and keep the change in `Cargo.lock` small.
- If there is none yet, you can allow the problem for a while in `deny.toml`. Say who looks after it,
  why it can't hurt Yarr and until when, as `# Reviewed exception deadline: 2027-03-01`, and open
  an issue. `scripts/check-security-exceptions.sh` fails once that date has passed. Right now `deny.toml` has
  no exceptions.
- Never allow a problem just to get the check green.

Nothing can be merged into `main` while this check is red.
