# Production checklist

Each item links the recipe that demonstrates it against CUBRID 11.4 in CI. An item without a verified recipe is left out rather than written from memory. All recipes are **development-only** while they depend on an unpublished `cubrid-rs` revision ([decision 0001](adr/0001-driver-dependency-form.md)); the driver revision is in each recipe's "Verified with" table.

## Connection lifecycle

- [ ] Connect once per unit of work or borrow from a pool; close what you open. Dropping a `Client` closes the session. ([getting-started](../recipes/getting-started/), [transactions](../recipes/transactions/))
- [ ] Treat a client as unusable after a timeout, cancellation or transport error: it is retired and returns `connection closed`. Connect a new one. ([async-tokio](../recipes/async-tokio/), [error-handling](../recipes/error-handling/))
- [ ] Close prepared statements you no longer need: dropping a `Statement` does not release the server handle, and a statement only works on the client that prepared it. ([prepared-statements](../recipes/prepared-statements/))

## Pool sizing

- [ ] Size `max_size` for your peak concurrency: `get()` fails at once with `pool exhausted`, it does not wait. Answer with a retryable error such as HTTP 503 with `Retry-After`, or retry with your own backoff. ([connection-pooling](../recipes/connection-pooling/), [web-api](../recipes/web-api/))
- [ ] Keep `min_idle` within what the broker can serve: the pool opens those sessions at start-up. ([connection-pooling](../recipes/connection-pooling/))

## Timeouts

- [ ] Set the DSN `timeout` deliberately. It is a deadline for connect plus handshake and for each request (default 30 s, `0` for none); raise it for statements you expect to run long. ([configuration](../recipes/configuration/), [async-tokio](../recipes/async-tokio/))
- [ ] Do not rely on a timeout to stop work on the server: a request cut short by the deadline can still commit. ([error-handling](../recipes/error-handling/))

## Retries

- [ ] Never replay a write whose outcome is unknown (timeout or transport error during `INSERT`, `UPDATE`, `DELETE` or `commit`). Check on a new connection or make the write idempotent. ([error-handling](../recipes/error-handling/))
- [ ] Retry reads, and connection attempts that failed before any statement ran, a bounded number of times on a new connection. ([error-handling](../recipes/error-handling/))
- [ ] Do not retry server errors such as duplicate key (-670), NOT NULL (-631) or syntax (-493); fix the input. ([error-handling](../recipes/error-handling/))

## Transactions

- [ ] Use a guard that rolls back on early return and on panic; the driver has none. ([transactions](../recipes/transactions/))
- [ ] Know your isolation level: the server default is READ COMMITTED; set it explicitly if your logic depends on it. ([transactions](../recipes/transactions/))
- [ ] Keep one request's writes in one transaction and roll back on any error. ([web-api](../recipes/web-api/))
- [ ] Do not expect a pooled connection to carry a transaction to the next borrower: the sync pool rolls it back, the async pool discards the session. ([connection-pooling](../recipes/connection-pooling/))

## Data

- [ ] Check the type table before relying on a column type: collections, timezone types and LOB content are not supported at the pinned revision, and `NUMERIC` comes back as text. ([data-types](../recipes/data-types/), [lob](../recipes/lob/))
- [ ] Bind values as parameters; they are bound on the server. Empty byte strings are refused because the server would store NULL. ([prepared-statements](../recipes/prepared-statements/))
- [ ] `query` loads the whole result into memory: page large results in SQL. ([sync-queries](../recipes/sync-queries/))

## Secrets

- [ ] Read credentials from the environment or a secret store, never from source. ([configuration](../recipes/configuration/))
- [ ] Never log a `Dsn`, a `PoolConfig` or a DSN parse error: all three can contain the password. ([configuration](../recipes/configuration/), [error-handling](../recipes/error-handling/))
- [ ] Remember that there is no TLS at this revision: run the broker connection on a trusted network or through a tunnel. ([configuration](../recipes/configuration/))

## Testing and upgrades

- [ ] Keep live tests ignored by default, fail them when the database is missing, use unique table names and clean up on failure. ([testing](../recipes/testing/))
- [ ] When you move the driver revision, re-run every live check and compare the output, as this repository does in CI ([decision 0001](adr/0001-driver-dependency-form.md) has the procedure). The data types recipe shows a behavior change as a diff. ([data-types](../recipes/data-types/))

Observability (logging, metrics, tracing) has no item yet: no recipe demonstrates it.

## Known driver limitations

Found while writing these recipes, at `cubrid-rs` revision `f88e858521361bf72849a9de1768ad156d4796d0`.

| Limitation | Shown in | Tracking issue |
|---|---|---|
| `SET`, `MULTISET` and `LIST` columns decode incorrectly; `Value` has no collection variant | [data-types](../recipes/data-types/) | [cubrid-rs#99](https://github.com/cubrid-lab/cubrid-rs/issues/99) |
| `TIMESTAMPTZ` and `DATETIMELTZ` cannot be read (`unsupported data type` 29, 32) | [data-types](../recipes/data-types/) | [cubrid-rs#104](https://github.com/cubrid-lab/cubrid-rs/issues/104) |
| No LOB API; a direct `BLOB`/`CLOB` read returns the locator, not the content | [lob](../recipes/lob/) | [cubrid-rs#99](https://github.com/cubrid-lab/cubrid-rs/issues/99) |
| `ColumnMetaData::is_nullable` is the reverse of the schema | [sync-queries](../recipes/sync-queries/) | [cubrid-rs#105](https://github.com/cubrid-lab/cubrid-rs/issues/105) |
| `Dsn::parse` errors quote the input, password included; `Dsn` and `PoolConfig` print the password in `Debug` | [configuration](../recipes/configuration/) | [cubrid-rs#106](https://github.com/cubrid-lab/cubrid-rs/issues/106) |
| Unknown DSN options are ignored silently; `autocommit` values other than `true`, `1`, `yes` turn it off | [configuration](../recipes/configuration/) | [cubrid-rs#107](https://github.com/cubrid-lab/cubrid-rs/issues/107) |
| No TLS | [configuration](../recipes/configuration/) | [cubrid-rs#75](https://github.com/cubrid-lab/cubrid-rs/issues/75) |
| A closed `Statement` reports `connection closed` while the connection is open | [prepared-statements](../recipes/prepared-statements/) | not filed yet |
| `GET TRANSACTION ISOLATION LEVEL` returns no rows | [transactions](../recipes/transactions/) | [cubrid-rs#108](https://github.com/cubrid-lab/cubrid-rs/issues/108) |
