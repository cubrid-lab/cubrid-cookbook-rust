# Transactions, observed from a second session

**Development-only.** This recipe depends on an unpublished `cubrid-rs` revision pinned in `Cargo.toml` ([decision 0001](../../docs/adr/0001-driver-dependency-form.md)). `cargo add cubrid-client` does not work yet.

Session A writes; session B only reads, so every step shows what other sessions can see. Covers commit and rollback with autocommit off, a connection closed or dropped with an open transaction, a small guard type that rolls back on early return and on panic, and the isolation level.

## Run it

You need Docker and Rust 1.85 or newer. From the repository root:

```sh
scripts/cubrid-up.sh && scripts/cubrid-wait.sh
export CUBRID_DSN='cubrid://cookbook:cookbook-local-only@127.0.0.1:33000/cookbook'
cargo run --manifest-path recipes/transactions/Cargo.toml
scripts/cubrid-down.sh
```

## Expected output

Captured from a real run (also in [`expected.txt`](expected.txt)); the version line shows your server build:

```text
server version: 11.4.7.1995
A inserted 1, not committed: A sees 1, B sees 0
A committed: B sees 1
A inserted 2, in transaction: true
A rolled back: A sees 1, B sees 1
C inserted 3 and closed without commit: B sees 1
D inserted 4 and was dropped without commit: B sees 1
guard committed 5 and 6: B sees 3
guard returned early: protocol error: server error -670: Operation would have caused one or more unique constraint violations.
after early return: B sees 3, A in transaction: false
panicked: true; B sees 3, A in transaction: false
READ COMMITTED: A counted 3, B committed 9, A counted 4 in the same transaction
REPEATABLE READ: A counted 4, B committed 10, A counted 4; after commit A counts 5
```

## What it shows

- **Autocommit off.** `set_auto_commit(false)` starts grouping statements; nothing is visible to B until `commit()`, and `rollback()` discards it for both sessions. `in_transaction()` reports whether this client has uncommitted work.
- **Close or drop with an open transaction.** `close()`, and dropping a `Client` (its `Drop` calls `close()`), end the session; the server rolls the open transaction back. Nothing is committed implicitly.
- **A rollback guard.** The `Tx` type in [`src/main.rs`](src/main.rs) turns autocommit off on `begin`, commits only in `commit(self)`, and in `Drop` rolls back and turns autocommit back on. With it, an early return through `?` (here a duplicate key on the second insert) and a panic both leave no partial write, and the client is left out of a transaction. The driver has no such guard; copy this one.
- **Isolation level.** The server's default is READ COMMITTED (`isolation_level="tran_rep_class_commit_instance"` in `cubrid paramdump` for this image). The recipe sets the level explicitly with `SET TRANSACTION ISOLATION LEVEL` so the result does not depend on server configuration. Under READ COMMITTED, A sees B's committed row inside the same transaction (a non-repeatable read); under REPEATABLE READ, A keeps seeing the same count until it commits.

## Verified with

| | |
|---|---|
| Date | 2026-12-22 |
| Driver | `cubrid-rs` revision `f88e858521361bf72849a9de1768ad156d4796d0` (`cubrid-client`, `cubrid-protocol` 0.1.0) |
| Server | CUBRID 11.4.7 (11.4.7.1995-f39ab8c), image `cubrid/cubrid:11.4`, default isolation READ COMMITTED |
| Rust | built and run with 1.97.0; lowest that builds: 1.85 (the driver declares `rust-version = "1.85"`) |
| OS | Linux x86_64, Docker 29.10.1 |

## Driver behaviors relied on

- `set_auto_commit`, `commit`, `rollback`, `in_transaction` and `close` at the pinned revision. Two-session visibility is also covered by the driver's own live tests ([cubrid-rs#52](https://github.com/cubrid-lab/cubrid-rs/issues/52)).
- `Drop` for `Client` closes the session.
- `SET TRANSACTION ISOLATION LEVEL` passes through as ordinary SQL. `GET TRANSACTION ISOLATION LEVEL` returns no rows through this driver ([cubrid-rs#108](https://github.com/cubrid-lab/cubrid-rs/issues/108)), so the default was read from the server configuration instead.
- Pooled connections are covered separately: the pool resets or discards sessions with open transactions ([cubrid-rs#61](https://github.com/cubrid-lab/cubrid-rs/issues/61)); see the pooling work item (#10).
