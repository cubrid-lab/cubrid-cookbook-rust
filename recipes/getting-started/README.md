# Getting started: a first synchronous connection

**Development-only.** This recipe depends on an unpublished `cubrid-rs` revision pinned in `Cargo.toml` ([decision 0001](../../docs/adr/0001-driver-dependency-form.md)). `cargo add cubrid-client` does not work yet.

Connect, check the server, create a table only this run uses, insert with parameters, read rows including a NULL, then commit and roll back while a second connection watches. The table is dropped at the end, also when a step fails.

## Run it

You need Docker and Rust 1.77 or newer. From the repository root:

```sh
scripts/cubrid-up.sh && scripts/cubrid-wait.sh
export CUBRID_DSN='cubrid://cookbook:cookbook-local-only@127.0.0.1:33000/cookbook'
cargo run --manifest-path recipes/getting-started/Cargo.toml
scripts/cubrid-down.sh
```

The directory also builds on its own: copy `recipes/getting-started` anywhere and run `cargo run` inside it.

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
```

## What it shows

- **The connection string.** `cubrid://user:password@host:port/database`, read from `CUBRID_DSN`. The recipe never prints it. `Dsn::parse` puts the rejected input into its error message, so a malformed value is reported with a fixed message instead; connection errors themselves (`Incorrect or missing password`, `Connection refused`) do not contain the connection string.
- **Autocommit.** A new `Client` starts with autocommit on: each statement is committed when it succeeds. `set_auto_commit(false)` groups the following statements into one transaction that ends with `commit()` or `rollback()`. The table is created with autocommit on.
- **Parameters.** `?` placeholders take `cubrid_protocol::value::Value`. At this driver revision the values are substituted into the SQL text on the client (strings quoted, `'` doubled, `Value::Null` written as `NULL`); they are not bound on the server. What that means for statements you prepare once and run many times is the subject of the prepared statements recipe (#7).
- **Rows.** `query` returns all rows at once; each row is a `Vec<Value>` in column order. The recipe matches `Value::Null` explicitly rather than assuming a column is never NULL.
- **Commit and rollback from another session.** The second connection sees the committed row, does not see the uncommitted one, and still sees three rows after the rollback.

## Verified with

| | |
|---|---|
| Date | 2026-12-22 |
| Driver | `cubrid-rs` revision `f2feed108a4734f404da9a732635b2aace292aaa` (`cubrid-client`, `cubrid-protocol` 0.1.0) |
| Server | CUBRID 11.4.7 (11.4.7.1995-f39ab8c), image `cubrid/cubrid:11.4` |
| Rust | built and run with 1.97.0; lowest that builds: 1.77 (`thiserror` 2 needs it; 1.76 fails) |
| OS | Linux x86_64, Docker 29.10.1 |

## Driver behaviors relied on

- `Client::connect_with_dsn`, `ping` (returns the server version), `execute`, `query`, `set_auto_commit`, `commit`, `rollback` and `close` behave as shown above at the pinned revision.
- `COUNT(*)` comes back as `Value::Long`.
- Parameters are interpolated on the client, not bound; open driver work on binding is tracked from [#7](https://github.com/cubrid-lab/cubrid-cookbook-rust/issues/7).
- An uncommitted insert is invisible to another session under the server's default isolation level, which this recipe does not change.
