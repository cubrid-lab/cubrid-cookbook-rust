# Async with Tokio: the same scenario, and what a timeout does

**Development-only.** This recipe depends on an unpublished `cubrid-rs` revision pinned in `Cargo.toml` ([decision 0001](../../docs/adr/0001-driver-dependency-form.md)). `cargo add cubrid-tokio` does not work yet.

Runs the [getting-started](../getting-started/) scenario with `cubrid-tokio` (connect, create, parameterized insert, read with NULL, commit and rollback seen from a second session), then shows what happens to a session when a request is cut short by `tokio::time::timeout` or by the DSN `timeout`.

## Run it

You need Docker and Rust 1.85 or newer. From the repository root:

```sh
scripts/cubrid-up.sh && scripts/cubrid-wait.sh
export CUBRID_DSN='cubrid://cookbook:cookbook-local-only@127.0.0.1:33000/cookbook'
cargo run --manifest-path recipes/async-tokio/Cargo.toml
scripts/cubrid-down.sh
```

## Expected output

Captured from a real run (also in [`expected.txt`](expected.txt)); the version line shows your server build:

```text
server version: 11.4.7.1995
autocommit: true
created table
inserted 2 rows
columns: id, name
row: id=1 name=Ada
row: id=2 name=NULL
committed id 3; other session sees 3 rows
inserted id 4 without commit; this session sees 4 rows, other session sees 3 rows
rolled back id 4; this session sees 3 rows, other session sees 3 rows
tokio timeout: the query was cancelled after 500 ms
after the timeout: client closed = true
next call on that client: connection closed
DSN timeout of 1 s: I/O error: CAS request timed out
after the deadline: client closed = true
a new client works: true
```

The first ten lines are identical to the sync recipe's output; check with:

```sh
diff <(head -n 10 recipes/async-tokio/expected.txt) recipes/getting-started/expected.txt
```

## What it shows

- **Same API, with `.await`.** `cubrid_tokio::Client` mirrors the sync client: `connect_with_dsn`, `execute`, `query`, `set_auto_commit`, `commit`, `rollback`, `close`. `Dsn` is re-exported from `cubrid-tokio`.
- **`tokio::time::timeout` retires the session.** When the timeout drops a request part-way, the driver closes that client ([cubrid-rs#62](https://github.com/cubrid-lab/cubrid-rs/issues/62)): `is_closed()` is true and every later call returns `connection closed`. Nothing is retried or replayed. Connect a new client to continue, and treat a write that was cut short as having an **unknown outcome**: it may or may not have committed.
- **The DSN `timeout` does the same inside the driver.** At this revision `timeout` (seconds, default 30, `0` for unbounded) is a deadline for connect plus handshake and for each request ([cubrid-rs#74](https://github.com/cubrid-lab/cubrid-rs/issues/74)). A request that exceeds it fails with `I/O error: CAS request timed out` and the session is retired. Raise it for statements you expect to run long.
- **Not verified here:** whether the server stops the statement when the session is retired. Do not rely on a timeout to cancel work on the server.

## Verified with

| | |
|---|---|
| Date | 2026-12-22 |
| Driver | `cubrid-rs` revision `f88e858521361bf72849a9de1768ad156d4796d0` (`cubrid-tokio`, `cubrid-protocol` 0.1.0) |
| Server | CUBRID 11.4.7 (11.4.7.1995-f39ab8c), image `cubrid/cubrid:11.4` |
| Rust | built and run with 1.97.0, Tokio 1; lowest that builds: 1.85 (the driver declares `rust-version = "1.85"`) |
| OS | Linux x86_64, Docker 29.10.1 |

## Driver behaviors relied on

- Retiring the session after an interrupted request (cubrid-rs#62) and the per-request DSN deadline (cubrid-rs#74), as listed in the driver changelog at the pinned revision.
- `SELECT SLEEP(n)` is used only to make a request slow on purpose.
- `Dsn` implements `Debug`, which would print the password: never log a `Dsn`.
