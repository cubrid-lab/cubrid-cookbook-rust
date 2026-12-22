# Recipes

Each recipe is a self-contained crate in its own directory; see [the environment and layout guide](../docs/ENVIRONMENT.md). A recipe is linked from the main README only after its live check passes in CI.

| Recipe | What it shows | Live verification |
|---|---|---|
| [getting-started](getting-started/) | Connect, parameterized insert, read rows with NULL, commit and rollback seen from a second session | `Recipes` workflow, live check on CUBRID 11.4 |
| [sync-queries](sync-queries/) | `query` vs `execute`, columns by name, value conversion with errors, NULL, empty and large results | `Recipes` workflow, live check on CUBRID 11.4 |
| [crud](crud/) | Insert, select, update, delete, affected rows and the generated id on the inserting session | `Recipes` workflow, live check on CUBRID 11.4 |
| [data-types](data-types/) | Round trip of each CUBRID type with a verified / represented / unsupported verdict | `Recipes` workflow, live check on CUBRID 11.4 |
| [lob](lob/) | Native LOB reads are unsupported (locator returned); writing via parameters and reading via `BLOB_TO_BIT`/`CLOB_TO_CHAR` works | `Recipes` workflow, live check on CUBRID 11.4 |
| [testing](testing/) | Unit tests without a server, ignored-by-default live tests that fail without `CUBRID_DSN`, unique tables, cleanup on failure | `Recipes` workflow: live check plus both test modes |
| [prepared-statements](prepared-statements/) | Prepare once and run many with server-side binding; wrong count, empty bytes, other session and closed statement refused | `Recipes` workflow, live check on CUBRID 11.4 |
| [transactions](transactions/) | Commit, rollback, close/drop with an open transaction, a rollback guard for early return and panic, READ COMMITTED vs REPEATABLE READ, all seen from a second session | `Recipes` workflow, live check on CUBRID 11.4 |
| [async-tokio](async-tokio/) | The getting-started scenario with `cubrid-tokio` (same output), and how `tokio::time::timeout` and the DSN timeout retire the session | `Recipes` workflow, live check on CUBRID 11.4 |
| [error-handling](error-handling/) | Server, driver, transport and closed-client errors from live scenarios, safe printing, and retries that never replay a write of unknown outcome | `Recipes` workflow, live check on CUBRID 11.4 |
| [connection-pooling](connection-pooling/) | Sync and async pools: configuration, fail-fast exhaustion, rollback or discard of sessions returned with an open transaction | `Recipes` workflow, live check on CUBRID 11.4 |
| [configuration](configuration/) | DSN parts and the two options the driver reads, their pitfalls, percent-encoding, a `Dsn` from separate variables, redacted printing, no TLS yet | `Recipes` workflow, live check on CUBRID 11.4 |
| [web-api](web-api/) | An axum order API on the async pool: a transaction per request, 409/404/503 mappings, rollback checked from a second session, graceful shutdown | `Recipes` workflow, live check on CUBRID 11.4 |
| [performance](performance/) | Measured timings for commit batching, prepared-statement reuse, multi-row inserts, pooling and a large read, with method and raw CSV | `Recipes` workflow runs the smoke mode; numbers from the documented `--measure` run |
