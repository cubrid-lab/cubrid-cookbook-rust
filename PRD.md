# Product requirements

A Rust developer evaluating or adopting CUBRID can find a task, copy a small recipe, run it against a disposable database and get the documented result. The cookbook is the proof that the documented path works.

## Planned content and acceptance

Each item below is a roadmap work item. A topic ships only when its recipe passes live verification on CUBRID 11.4 and states the driver revision it used.

- **Getting started and sync driver.** Connect, ping, create an owned table, parameterized insert, read rows with explicit value handling and NULL, commit and roll back. Accept when a second session observes the committed and rolled-back outcomes.
- **CRUD and prepared statements.** Insert, select, update, delete, affected rows, generated key on the same session, repeated statement execution. Accept when the text states whether parameters are bound or interpolated at the pinned driver revision and quote, NULL and binary cases run.
- **Transactions.** Commit, rollback, autocommit off, early return, with a second session as observer and the isolation level recorded.
- **Async driver and connection pooling.** Tokio client recipes and pool use, with timeout and cancellation guidance limited to behavior the driver has verified, and pool exhaustion and session isolation shown from observation.
- **Error handling.** Server, transport and protocol errors produced by live scenarios; retry guidance that never replays a write of unknown outcome.
- **Data types and LOB.** A table of verified round trips; types carried only as strings or bytes labelled as such; LOB documented from a live result, including an unsupported status where that is the truth.
- **Web API integration.** A small order API with one established async web framework, transaction per request, defined error responses and graceful shutdown.
- **ORM integration.** A recipe for `diesel-cubrid` only after that adapter passes its own live CRUD suite and is installable.
- **Configuration, testing, performance, production practices.** Configuration recipes accepted by the driver; a testing guide with ignored-by-default live tests and unique table names; measured, reproducible performance notes; a checklist whose every item links a verified recipe.
- **Operational-tool recipes (later).** Database environment diagnostics, schema extraction and comparison, SQL static analysis and CI/CD integration, each added only when its tool has a released, verified version.

## Quality bar

Recipes are real crates built in CI, not pasted snippets. CI runs the documented commands against a disposable CUBRID 11.4 and fails when a recipe's live check does not execute. The README lists only verified recipes. Documentation says what a recipe does not cover.

## Boundaries

No reusable framework, driver, ORM or macro library. No recipe that targets a database the reader did not create for it. No performance claim without a reproducible measurement. No example of an unimplemented driver capability. Incremental 0.x content releases; no API-freeze commitment, since the cookbook ships no API.

## Official references

- [CUBRID manual (data types)](https://github.com/CUBRID/cubrid-manual/blob/fe09d0426be26ab70bef8bc8bbeab4a6f9cb07ba/en/sql/datatype.rst)
- [CUBRID manual (transactions)](https://github.com/CUBRID/cubrid-manual/blob/fe09d0426be26ab70bef8bc8bbeab4a6f9cb07ba/en/sql/transaction.rst)
- [`cubrid-rs` driver workspace](https://github.com/cubrid-lab/cubrid-rs)
