# Incremental 0.x roadmap

Each row is one independently scoped work item. Keys are planning references; the GitHub issue number is in the issue column. Start with evidence and resolve dependencies before assigning implementation. Rank is the recommended sequence among eligible items; high priority can remain blocked.

| Rank | Work item | Issue | Priority | Size | Requires |
|---:|---|---|---|---|---|
| 1 | COOK-01 — chore: establish the disposable CUBRID 11.4 environment and recipe layout | #1 | high | S | None |
| 2 | COOK-02 — research: decide how recipes depend on the unpublished cubrid-rs crates | #2 | high | S | [cubrid-rs#37](https://github.com/cubrid-lab/cubrid-rs/issues/37) |
| 3 | COOK-03 — docs: getting started with a first synchronous connection | #3 | high | M | COOK-01, COOK-02 |
| 4 | COOK-04 — chore: add live CUBRID 11.4 verification for every recipe in CI | #4 | high | M | COOK-01, COOK-03 |
| 5 | COOK-05 — docs: synchronous driver recipes (queries, rows, NULL handling) | #5 | high | M | COOK-03 |
| 6 | COOK-06 — docs: CRUD recipe with owned test tables | #6 | high | M | COOK-05 |
| 7 | COOK-07 — docs: prepared statements recipe limited to verified behavior | #7 | medium | M | COOK-06; [cubrid-rs#63](https://github.com/cubrid-lab/cubrid-rs/issues/63); [cubrid-rs#73](https://github.com/cubrid-lab/cubrid-rs/issues/73) |
| 8 | COOK-08 — docs: transactions recipe with two-session verification | #8 | high | M | COOK-06; [cubrid-rs#52](https://github.com/cubrid-lab/cubrid-rs/issues/52); [cubrid-rs#61](https://github.com/cubrid-lab/cubrid-rs/issues/61) |
| 9 | COOK-09 — docs: asynchronous driver recipes with Tokio | #9 | medium | M | COOK-06; [cubrid-rs#62](https://github.com/cubrid-lab/cubrid-rs/issues/62); [cubrid-rs#74](https://github.com/cubrid-lab/cubrid-rs/issues/74) |
| 10 | COOK-10 — docs: connection pooling recipes (sync and async) | #10 | medium | M | COOK-08, COOK-09; [cubrid-rs#60](https://github.com/cubrid-lab/cubrid-rs/issues/60); [cubrid-rs#61](https://github.com/cubrid-lab/cubrid-rs/issues/61) |
| 11 | COOK-11 — docs: error handling recipe | #11 | medium | S | COOK-06; [cubrid-rs#74](https://github.com/cubrid-lab/cubrid-rs/issues/74) |
| 12 | COOK-12 — docs: data types recipe limited to verified types | #12 | medium | L | COOK-06 |
| 13 | COOK-13 — docs: LOB recipe or a documented unsupported status | #13 | low | M | COOK-12 |
| 14 | COOK-14 — docs: web API integration recipe with a pooled async client | #14 | medium | L | COOK-10, COOK-11 |
| 15 | COOK-15 — docs: ORM integration recipe using diesel-cubrid once verified | #15 | low | M | COOK-06; [diesel-cubrid#10](https://github.com/cubrid-lab/diesel-cubrid/issues/10) |
| 16 | COOK-16 — docs: configuration recipe (DSN options, environment, secrets) | #16 | medium | S | COOK-03; [cubrid-rs#75](https://github.com/cubrid-lab/cubrid-rs/issues/75) |
| 17 | COOK-17 — docs: testing recipe for applications using CUBRID | #17 | medium | M | COOK-06 |
| 18 | COOK-18 — docs: performance recipe based on measured, reproducible runs | #18 | low | L | COOK-10 |
| 19 | COOK-19 — docs: production best practices checklist | #19 | low | M | COOK-10, COOK-11, COOK-16, COOK-17 |
| 20 | COOK-20 — docs: plan operational-tool recipes once each tool is released and verified | #20 | low | S | COOK-19 |

Release decisions belong to this repository. Select a small verified slice per 0.x release. A topic appears in the README only after its recipe has passed live verification on CUBRID 11.4 with a recorded driver revision. Operational-tool recipes wait for released, verified tools.

## Operational-tool recipes (planned, not available)

These are placeholders, not recipes. Nothing below can be used from this cookbook today, and none of it appears in the README until the prerequisite is met and a recipe passes live verification on CUBRID 11.4.

| Planned recipe | Tool | Prerequisite before a recipe is written | State on 2026-12-22 |
|---|---|---|---|
| Database environment diagnostics | to be chosen | A diagnostics tool with a released version, verified against a disposable CUBRID 11.4 | No released tool |
| Schema extraction and comparison | [cubrid-schema](https://github.com/cubrid-lab/cubrid-schema) | Its first tagged release, installable from a registry and verified on CUBRID 11.4 | No release tag |
| SQL static analysis | [cubrid-sql-lint](https://github.com/cubrid-lab/cubrid-sql-lint) | Its first tagged release, installable from a registry and verified on CUBRID 11.4 | No release tag |
| CI/CD integration | the tools above | At least one of them released, with a documented non-interactive entry point a workflow can run | Waiting on the rows above |

When a prerequisite is met, open a work item for that recipe, record the tool version it ran with, and follow the [recipe contract](docs/ARCHITECTURE.md#recipe-contract).

[Compatibility and verification](docs/SUPPORT_MATRIX.md)
