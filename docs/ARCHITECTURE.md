# Proposed architecture

The repository is a Cargo workspace used for verification, but each recipe is a self-contained crate under `recipes/<topic>/` with its own manifest, README and expected output. A reader can copy one directory and build it without the rest. Shared prose lives in `docs/`; shared code does not exist: recipes may repeat small helpers so each stays copyable. Naming, settings and the table rules are in [the environment and layout guide](ENVIRONMENT.md).

## Recipe contract

1. A README with prerequisites, commands and the exact expected output captured from a real run.
2. Only uniquely prefixed tables created and dropped by the recipe, on a database the reader started for it.
3. A statement of the driver revision or version, the CUBRID server build and the Rust toolchain used.
4. A list of driver behaviors relied on, each linking its tracking issue when unresolved.
5. A live check script run by CI. A recipe without an executed live check is not listed in the README.

## Dependencies

Recipes depend on the `cubrid-rs` crates. Until they are published, recipes pin a git revision and say so; after publication they use versioned crates. Web recipes use one established async web framework chosen by a recorded decision. No cross-repository runtime or test-framework dependency on other CUBRID Lab projects, except the ORM and tool recipes that by definition use that project's released public API.

## Content ordering

Order follows verified capability, not the topic list: content that depends on an unresolved driver defect (binding, async cancellation, pooling, LOB, TLS) waits or documents the real status. See [the roadmap](../ROADMAP.md).

## Decision gate

Record decisions in [the ADR index](adr/README.md).
