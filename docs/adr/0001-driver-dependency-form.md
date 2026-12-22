# 0001. Pin a cubrid-rs git revision while the crates are unpublished

State: Proposed (2026-12-22). A maintainer accepts it by changing the state and date here and in [the index](README.md).

## Context

On 2026-12-22, crates.io answered "does not exist" for `cubrid-protocol`, `cubrid-client`, `cubrid-tokio` and `cubrid-pool`. A recipe that tells the reader to run `cargo add cubrid-client` does not work. The driver README still shows `cargo add` and crates.io badges, so the cookbook cannot point readers there. Driver release verification is tracked in [cubrid-rs#37](https://github.com/cubrid-lab/cubrid-rs/issues/37).

## Options

1. **Pin a git revision now.** Every recipe depends on `cubrid-rs` by `git` and a full 40-character `rev`, and states it is development-only.
2. **Wait for crates.io.** No recipe is written until the crates are published.
3. **Track a branch.** `git` with `branch = "main"`.

Option 3 is rejected: the recipe would change under the reader and its recorded output would stop matching the revision it was verified against. Option 2 blocks the whole roadmap on another repository's release. Option 1 keeps every recipe reproducible and can be replaced by a version requirement without touching recipe code.

## Decision

Option 1 until the crates are on crates.io.

- Every recipe manifest uses the same full commit SHA for every `cubrid-rs` crate it uses, for example
  `cubrid-client = { git = "https://github.com/cubrid-lab/cubrid-rs", rev = "<sha>" }`.
  A short SHA, a branch or a tag is not accepted.
- Every recipe README has a "Verified with" table giving the driver revision, the CUBRID server build, the Rust toolchain used and the lowest Rust version that built it.
- Every recipe README and the cookbook README say that the recipe is **development-only**: it depends on an unpublished driver revision, and `cargo add` does not work yet. No README tells the reader to run `cargo add cubrid-*` while this decision stands.
- A 0.x cookbook release that contains such recipes says so in its release notes.

## Updating the pin

1. Pick the new driver commit on `cubrid-rs` `main` and note why (a fix a recipe needs, a released version).
2. Replace the `rev` in every recipe manifest in one change; do not let recipes drift to different revisions.
3. Start a fresh disposable database and run every recipe's live check. Update each `expected.txt`, README output block and "Verified with" table from the real run.
4. If a recipe fails on the new revision, keep the old pin, record the failing combination and the last working one, and link the driver issue.

## When the crates are published

Replace `git`/`rev` with a version requirement for the first published version that passes every live check, re-run the checks, change "Verified with" to the version, and remove the development-only wording. Record that as a new decision that supersedes this one.

## Evidence

- 2026-12-22: a scratch crate pinned to `cubrid-rs` revision `f2feed108a4734f404da9a732635b2aace292aaa` built from a clean directory and connected to CUBRID 11.4.7 (11.4.7.1995-f39ab8c): ping, DDL, parameterized insert and select, commit and rollback observed from a second connection.
- The same crate, resolved fresh (no lock file), did not build on Rust 1.75 although the driver declares `rust-version = 1.75`: `thiserror` 2.0.21 requires 1.77. It built on 1.77, 1.80 and 1.85. Recipes therefore record the lowest Rust version that built them rather than repeating the driver's declared floor.
- 2026-12-22: `recipes/getting-started` (#3) built from a clean copy outside the repository with this pin (`scripts/copy-out-build.sh`) and its output matched `expected.txt`.
- 2026-12-22: the pin moved to `f88e858521361bf72849a9de1768ad156d4796d0` following the update procedure above: all recipes re-run on CUBRID 11.4.7; only the empty-`Bytes` case in the data types recipe changed (now rejected by the driver after server-side binding, cubrid-rs#73). The driver now declares Rust 1.85, so recipes declare 1.85.
