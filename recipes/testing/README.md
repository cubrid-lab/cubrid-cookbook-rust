# Testing code that uses CUBRID

**Development-only.** This recipe depends on an unpublished `cubrid-rs` revision pinned in `Cargo.toml` ([decision 0001](../../docs/adr/0001-driver-dependency-form.md)). `cargo add cubrid-client` does not work yet.

A small task store ([`src/lib.rs`](src/lib.rs)) with two kinds of tests:

- **Unit tests** for plain logic (`normalize_title`), in `src/lib.rs`. They need no server and always run.
- **Live tests** for the SQL (`TaskStore`), in [`tests/live.rs`](tests/live.rs). They are marked `#[ignore]`, so a plain `cargo test` reports them as **ignored**, never as passed. When you ask for them, they need `CUBRID_DSN`; without it they **fail** instead of quietly doing nothing.

## Run it

Without a database, inside `recipes/testing`: `cargo test` runs the unit tests and lists the 3 live tests as ignored.

With the disposable database, from the repository root:

```sh
scripts/cubrid-up.sh && scripts/cubrid-wait.sh
export CUBRID_DSN='cubrid://cookbook:cookbook-local-only@127.0.0.1:33000/cookbook'
cargo test --manifest-path recipes/testing/Cargo.toml                         # unit only, live ignored
cargo test --manifest-path recipes/testing/Cargo.toml -- --include-ignored    # unit and live
scripts/cubrid-down.sh
```

A plain `cargo test` prints these result lines for the unit tests and the live test file (live tests ignored, not passed):

```text
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
test result: ok. 0 passed; 0 failed; 3 ignored; 0 measured; 0 filtered out
```

With `-- --ignored` and no `CUBRID_DSN`, each live test panics with `CUBRID_DSN is not set; live tests must not pass without a database` and `cargo test` exits with an error.

`cargo run` runs the task store once; its output is what the cookbook's live check compares ([`expected.txt`](expected.txt)):

```text
server version: 11.4.7.1995
added task 1
rejected: title is empty
titles: ["write the recipe"]
```

## Techniques

- **Ignored by default.** `#[ignore = "needs a disposable CUBRID database in CUBRID_DSN"]` keeps live tests out of a plain `cargo test` and shows the reason in the output.
- **No silent skips.** The live tests call `connect()`, which panics when `CUBRID_DSN` is missing. Do not write `if dsn.is_none() { return; }` in a test: that reports a pass for a test that did nothing.
- **Unique tables.** `unique_table("adds")` returns `cookbook_testing_adds_<process id>_<counter>`. The process id separates concurrent `cargo test` runs; the atomic counter separates tests and threads in one run. `parallel_tests_do_not_share_tables` runs eight threads at once to show it.
- **Cleanup on failure.** `TableGuard` drops its table in `Drop`, which also runs when the test panics. A deliberately failing test left no table behind when this recipe was checked.
- **Never print the DSN.** Helpers report a malformed `CUBRID_DSN` with a fixed message.

## CI

This is the snippet the cookbook's own `Recipes` workflow runs, in the job that already has a disposable database and `CUBRID_DSN`:

```yaml
- name: Testing recipe, unit and live tests
  run: |
    cargo test --locked --manifest-path recipes/testing/Cargo.toml
    cargo test --locked --manifest-path recipes/testing/Cargo.toml -- --include-ignored
```

## Verified with

| | |
|---|---|
| Date | 2026-12-22 (re-verified on the new driver revision) |
| Driver | `cubrid-rs` revision `f88e858521361bf72849a9de1768ad156d4796d0` (`cubrid-client`, `cubrid-protocol` 0.1.0) |
| Server | CUBRID 11.4.7 (11.4.7.1995-f39ab8c), image `cubrid/cubrid:11.4` |
| Rust | built and tested with 1.97.0; lowest that builds: 1.85 (the driver declares `rust-version = "1.85"`) |
| OS | Linux x86_64, Docker 29.10.1 |

## Driver behaviors relied on

- Each `Client` is an independent session, so the guard's connection can drop a table while the test's connection is still open.
- `execute`, `query` and `last_insert_id` as in the [CRUD recipe](../crud/).
