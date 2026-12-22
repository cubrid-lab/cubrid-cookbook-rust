# Connection pooling: sync and async pools

**Development-only.** This recipe depends on an unpublished `cubrid-rs` revision pinned in `Cargo.toml` ([decision 0001](../../docs/adr/0001-driver-dependency-form.md)). `cargo add cubrid-pool` does not work yet.

Configures a `SyncPool` and an `AsyncPool` from `cubrid-pool`, borrows and returns connections, shows what happens when the pool is exhausted, and shows that a connection returned with an open transaction never leaks that transaction to the next borrower.

## Run it

You need Docker and Rust 1.85 or newer. From the repository root:

```sh
scripts/cubrid-up.sh && scripts/cubrid-wait.sh
export CUBRID_DSN='cubrid://cookbook:cookbook-local-only@127.0.0.1:33000/cookbook'
cargo run --manifest-path recipes/connection-pooling/Cargo.toml
scripts/cubrid-down.sh
```

## Expected output

Captured from a real run (also in [`expected.txt`](expected.txt)); the version line shows your server build:

```text
server version: 11.4.7.1995
sync pool created: max 2, idle 1, active 0
sync: borrowed two: max 2, idle 0, active 2
sync: third get: pool exhausted: max 2 connections
sync: borrower inserted 1 without commit; observer sees 0
sync: both returned: max 2, idle 2, active 0; observer sees 0
sync: next borrower: autocommit true, in transaction false, sees 0 rows
sync: get after close: pool closed
async pool created: max 2, idle 1, active 0
async: third get: pool exhausted: max 2 connections
async: returned one clean and one with an open transaction: max 2, idle 1, active 0
async: observer sees ids [2]
async: next borrower: autocommit true, in transaction false
```

## What it shows

- **Configuration.** `PoolConfig::new(dsn).max_size(n).min_idle(m)` (defaults 10 and 1). `SyncPool::new(config)` and `AsyncPool::new(config).await` open `min_idle` sessions immediately and validate the config (`max_size > 0`, `min_idle <= max_size`). This is the pool API at the pinned revision; the `Pool::builder()` shown in the driver README's quick start does not exist there.
- **Borrow and return.** `pool.get()` returns a guard that derefs to the client; dropping it returns the session. `pool.status()` reports `idle_count` and `active_count`.
- **Exhaustion fails fast.** When `max_size` sessions are borrowed, `get()` returns `pool exhausted` immediately; it does not wait. Retry with your own backoff, or size the pool for your concurrency.
- **Open transactions never reach the next borrower** ([cubrid-rs#61](https://github.com/cubrid-lab/cubrid-rs/issues/61)). The **sync** pool rolls the transaction back and restores autocommit when the connection is dropped, then reuses the session (idle 2 above). The **async** pool cannot await a rollback in `Drop`, so it **discards** such a session (idle 1 above); closing it makes the server roll back. Either way the uncommitted row 1 or 3 never appears, and the committed row 2 is kept.
- **Closed pool.** After `close()`, `get()` returns `pool closed`.

## Verified with

| | |
|---|---|
| Date | 2026-12-22 |
| Driver | `cubrid-rs` revision `f88e858521361bf72849a9de1768ad156d4796d0` (`cubrid-pool`, `cubrid-client`, `cubrid-protocol` 0.1.0) |
| Server | CUBRID 11.4.7 (11.4.7.1995-f39ab8c), image `cubrid/cubrid:11.4` |
| Rust | built and run with 1.97.0, Tokio 1; lowest that builds: 1.85 (the driver declares `rust-version = "1.85"`) |
| OS | Linux x86_64, Docker 29.10.1 |

## Driver behaviors relied on

- Fail-fast exhaustion, rollback-or-discard on return (cubrid-rs#61) and the `status()` counts at the pinned revision.
- Async pool capacity is kept when a `get` is cancelled or a lease is dropped ([cubrid-rs#60](https://github.com/cubrid-lab/cubrid-rs/issues/60)); this recipe does not cancel a `get`, so that path is the driver's own test coverage, not shown here.
- `PoolConfig` stores the DSN string and derives `Debug`: never log it. The recipe parses `CUBRID_DSN` itself first, because the driver's DSN errors quote the input.
