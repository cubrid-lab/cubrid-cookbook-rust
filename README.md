# CUBRID Rust Cookbook

**Planned · Pre-development · CUBRID Lab**

A Rust developer should be able to copy a small, verified example and use CUBRID in a real application: connect, run CRUD with parameters, commit and roll back, pool connections, handle errors and serve a web API. Every recipe in this repository must run as written against a disposable CUBRID 11.4 database before it is linked here.

## Status

No recipe exists yet and nothing in this repository is runnable. The recipes will use the [`cubrid-rs`](https://github.com/cubrid-lab/cubrid-rs) crates, which are not yet published on crates.io, so the first recipes can only be verified against a pinned source revision. This document will list a recipe only after its live verification passes.

## Planned topics

Getting started · Sync driver · Async driver · CRUD · Prepared statements · Transactions · Connection pooling · Error handling · Data types · LOB · Web API integration · ORM integration · Configuration · Testing · Performance · Production best practices.

Recipes for diagnostics, schema extraction and comparison, SQL static analysis and CI/CD checks are added only after the corresponding tool has a released, verified version.

Planned topics are not features. A topic whose driver capability is unverified (for example server-side parameter binding, LOB or async cancellation) is documented with its actual status, or omitted.

[Production checklist](docs/PRODUCTION_CHECKLIST.md) · [Requirements](PRD.md) · [Architecture](docs/ARCHITECTURE.md) · [Development sequence](ROADMAP.md) · [Compatibility](docs/SUPPORT_MATRIX.md) · [Contribute](CONTRIBUTING.md) · [MIT license](LICENSE)
