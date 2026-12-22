# 0002. Use axum for the web API recipe

State: Proposed (2026-12-22). A maintainer accepts it by changing the state and date here and in [the index](README.md).

## Context

The web API recipe (#14) needs one established async web framework. The cookbook ships no framework code of its own, so the choice only has to be widely used, maintained, compatible with Tokio (which `cubrid-tokio` and `cubrid-pool` use) and buildable at the recipes' Rust floor.

## Options

1. **axum** (Tokio project). Router, extractors and `with_graceful_shutdown` built on Tokio, hyper and tower.
2. **actix-web.** Mature and fast, but runs its own actix runtime on top of Tokio, which adds a second execution model next to the driver's.
3. **Plain hyper.** No framework, but the recipe would have to write routing and JSON handling itself, which hides the database parts it is meant to show.

## Decision

Option 1, axum 0.8. It runs directly on the Tokio runtime the driver already needs, its state, `Json` and `Path` extractors keep the handlers short, and graceful shutdown is part of its serve API.

## Evidence

- 2026-12-22: crates.io lists axum 0.8.9 (released 2026-04-14), declaring Rust 1.75, below the recipes' 1.85 floor.
- 2026-12-22: `recipes/web-api` built with axum 0.8, `fmt`/`clippy -D warnings` clean, and its documented requests returned the documented responses against CUBRID 11.4.7 with `cubrid-rs` `f88e858`, including graceful shutdown.
- Maintenance and dependency review beyond this (security advisories, release cadence) is for the maintainer accepting this decision.
