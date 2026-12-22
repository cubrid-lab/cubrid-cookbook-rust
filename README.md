# CUBRID Rust Cookbook

**Development-only recipes · CUBRID Lab**

A Rust developer should be able to copy a small, verified example and use CUBRID in a real application: connect, run CRUD with parameters, commit and roll back, pool connections, handle errors and serve a web API. Every recipe in this repository must run as written against a disposable CUBRID 11.4 database before it is linked here.

## Status

The recipes below pass their live check on CUBRID 11.4 in CI (the `Recipes` workflow). They use the [`cubrid-rs`](https://github.com/cubrid-lab/cubrid-rs) crates, which are not published on crates.io yet, so every recipe pins one driver revision and is **development-only**: `cargo add cubrid-client` does not work yet ([decision 0001](docs/adr/0001-driver-dependency-form.md)). Each recipe's README gives the driver revision, server build and Rust version it was verified with.

| Topic | Recipe |
|---|---|
| Getting started | [getting-started](recipes/getting-started/) |
| Sync driver: queries, rows, NULL | [sync-queries](recipes/sync-queries/) |
| CRUD | [crud](recipes/crud/) |
| Prepared statements | [prepared-statements](recipes/prepared-statements/) |
| Transactions | [transactions](recipes/transactions/) |
| Async driver (Tokio) | [async-tokio](recipes/async-tokio/) |
| Connection pooling | [connection-pooling](recipes/connection-pooling/) |
| Error handling | [error-handling](recipes/error-handling/) |
| Data types | [data-types](recipes/data-types/) |
| LOB (native access unsupported; SQL-conversion route verified) | [lob](recipes/lob/) |
| Configuration | [configuration](recipes/configuration/) |
| Testing | [testing](recipes/testing/) |
| Web API (axum) | [web-api](recipes/web-api/) |
| Performance (measured on one machine; re-measure on yours) | [performance](recipes/performance/) |

Not covered yet: ORM integration waits for `diesel-cubrid` to pass its live CRUD suite. Start a disposable database with [the environment guide](docs/ENVIRONMENT.md).

Recipes for diagnostics, schema extraction and comparison, SQL static analysis and CI/CD checks are added only after the corresponding tool has a released, verified version.

A topic whose driver capability is unverified is documented with its actual status, or omitted.

[Production checklist](docs/PRODUCTION_CHECKLIST.md) · [Requirements](PRD.md) · [Architecture](docs/ARCHITECTURE.md) · [Development sequence](ROADMAP.md) · [Compatibility](docs/SUPPORT_MATRIX.md) · [Contribute](CONTRIBUTING.md) · [MIT license](LICENSE)
