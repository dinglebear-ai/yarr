---
title: "A release stopped halfway"
created: 2026-07-16
updated: 2027-01-02
---

# A release stopped halfway

Use this page when a version is on GitHub but not on npm, the other way around, or when files are
missing.

## How it should be

For a version such as `3.1.2`, all of this is true:

- the tag `v3.1.2` points to the right commit
- `Cargo.toml`, the npm package and `server.json` say `3.1.2`
- the release on GitHub has every file, and they match `SHA256SUMS`
- `@dinglebear/yarr@3.1.2` is on npm
- the release on GitHub was published last, after all the rest

## Ask first

Looking is always fine. These steps reach everyone who uses Yarr, and most can't be undone. Do them
only after the owner of this repo says yes:

- publish a missing version on npm, or a new version that repairs the old one
- turn a published release back into a draft
- delete or replace a published file
- move, delete or make a version tag again
- deprecate or remove a version on npm

## 1. See what is there

```bash
VERSION=3.1.2
REPO=dinglebear-ai/yarr
TAG="v${VERSION}"
gh release view "$TAG" --repo "$REPO" --json tagName,isDraft,publishedAt,assets,url
gh api "repos/${REPO}/git/ref/tags/${TAG}"
npm view "@dinglebear/yarr@${VERSION}" version dist.integrity --json
```

Save what you find before you change anything.

| Release on GitHub | On npm | What happened | What to do |
|---|---|---|---|
| Draft | No | It stopped before npm | Repair the cause, and run `Release` again for the same tag |
| Draft | Yes | It stopped after npm | Check the files, and run `Release` again for the same tag |
| Published | Yes | Probably nothing is wrong | Check the files and versions |
| Published | No | They don't match | Change nothing. [Ask first](#ask-first) |
| None | Yes | They don't match | Change nothing. [Ask first](#ask-first) |
| None | No | `Release` never ran | See whether the tag exists, and whether `Release` started |

## 2. Check the versions

```bash
git fetch origin --tags
git show "$TAG:Cargo.toml" | grep -m1 '^version'
git show "$TAG:packages/yarr-mcp/package.json" | jq -r .version
git show "$TAG:server.json" | jq -r .version
```

If they differ, don't move the tag. It takes a new version to repair that.

## 3. Check the files

```bash
tmp=$(mktemp -d)
gh release download "$TAG" --repo "$REPO" --dir "$tmp"
(cd "$tmp" && sha256sum --check SHA256SUMS)
```

Compare the list with [the files of a release](../CI.md#make-a-release).

## 4. See why it stopped

```bash
gh run list --repo "$REPO" --workflow Release --limit 20
gh run view <run> --repo "$REPO" --log-failed
```

## 5. Repair it

While the release is a draft, repair the cause and run `Release` again for the same tag. It keeps
what is already right, and publishes the release at the end.

If the release is already published but npm misses the version, don't move the tag, don't publish
another version, and don't change the version in the plugins. Write down what you found, and ask the
owner.

## 6. Check it again

```bash
node scripts/check-dist-contract.js
gh release view "$TAG" --repo "$REPO" --json isDraft,assets,url
npx -y "@dinglebear/yarr@${VERSION}" --version
```

Then look at the [MCP registry](../MCP-REGISTRY-PUBLISH-GUIDE.md), and close the issue that GitHub
opened about the failed release. Say in it what went wrong and what you did.
