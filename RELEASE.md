# Release Process

This document describes how to publish a new release of `nv-flip` and `nv-flip-sys`.

## Prerequisites

- Push access to `trunk`. A direct push needs a bypass of the `trunk` ruleset. Without one, land
  the release commit through a pull request. Then make and push the signed tag of step 6 on
  `trunk@origin`, and do steps 7 to 9.
- A crates.io API token with publish rights for both crates, configured for cargo (`cargo login`
  or a credential provider).
- `gh` CLI installed and authenticated.
- cargo 1.90 or newer, for `cargo publish --workspace`.
- A signing key configured for jj and for git.

## Steps

We use `X.Y.Z` for the new version and `vPREVIOUS` for the last release tag.

### 1. Sync the checkout

```bash
jj git fetch
jj new trunk@origin
git submodule update --init
```

`nv-flip-sys` packages the ꟻLIP headers from the `nv-flip-sys/extern` submodule. A stale
submodule publishes old headers.

### 2. Pick the versions

Each crate has its own version. Read the Unreleased section of `CHANGELOG.md` and pick a version
for each crate that changed. A breaking change, which includes an MSRV bump, needs a minor bump
while the major version is 0.

The tag and the changelog heading use the `nv-flip` version.

### 3. Update the manifests

- Set `version` in `nv-flip/Cargo.toml` and `nv-flip-sys/Cargo.toml`.
- If `nv-flip-sys` gets a new version, set the same version in the `nv-flip-sys` dependency of
  `nv-flip/Cargo.toml`.
- Run `cargo update -w` to update `Cargo.lock`.

### 4. Update CHANGELOG.md

- In the Table of Contents, add `- [vX.Y.Z](#vXYZ)` below `- [Unreleased](#unreleased)`. The
  anchor is the version without dots, for example `#v020`.
- Below `## Unreleased`, add a `## vX.Y.Z` heading and a `Released YYYY-MM-DD` line. All
  existing Unreleased entries are then in the new section.
- In the Diffs section, change the Unreleased link to compare from `vX.Y.Z`, and add
  `- [vX.Y.Z](https://github.com/gfx-rs/nv-flip-rs/compare/vPREVIOUS...vX.Y.Z)` below it.

### 5. Commit and check

```bash
jj commit -m "Release vX.Y.Z"
cargo clippy --all-features
cargo nextest run
cargo test --doc
cargo publish --workspace --dry-run
```

The dry run packages and builds both crates as crates.io will see them. Cargo refuses to package
uncommitted changes, so commit first.

### 6. Tag and push

```bash
jj sign -r @-
jj bookmark set trunk -r @-
jj git push -b trunk
git tag -s vX.Y.Z -m vX.Y.Z "$(jj log -r trunk --no-graph -T commit_id)"
git push origin vX.Y.Z
```

Sign the commit before you move `trunk`, because jj does not sign immutable commits. jj makes
only lightweight tags, which cannot be signed, so use git for the tag.

If `trunk@origin` moved after step 1, the push fails. Rebase the release commit onto
`trunk@origin` and do step 5 again.

### 7. Publish to crates.io

```bash
cargo publish --workspace
```

Cargo publishes `nv-flip-sys` first and waits for it to be available before it publishes
`nv-flip`. If only one crate has a new version, use `cargo publish -p <crate>`, because
crates.io refuses a version that it already has.

### 8. Create the GitHub release

```bash
awk '/^## vX\.Y\.Z$/{f=1;next} /^## /{f=0} f' CHANGELOG.md | sed '/^Release/d;/./,$!d' \
  | gh release create vX.Y.Z --title vX.Y.Z --notes-file - --verify-tag
```

### 9. Verify

- [ ] CI passes on `trunk`.
- [ ] Both crates are on crates.io: https://crates.io/crates/nv-flip and
  https://crates.io/crates/nv-flip-sys
- [ ] docs.rs built both crates: https://docs.rs/crate/nv-flip/latest and
  https://docs.rs/crate/nv-flip-sys/latest
- [ ] The GitHub release exists: https://github.com/gfx-rs/nv-flip-rs/releases/tag/vX.Y.Z
