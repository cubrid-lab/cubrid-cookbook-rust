# Compatibility and verification

Status: development-only recipes, live-checked in CI. Each recipe's README records its own verification date, server build, driver revision and Rust floor.

| Dimension | Target | Verified |
|---|---|---|
| CUBRID server | 11.4 first; other versions only after a recipe runs on them | 11.4.7 (11.4.7.1995-f39ab8c) locally; `cubrid/cubrid:11.4` in CI |
| Driver | `cubrid-rs` crates (unpublished; one pinned full git revision during development, see [decision 0001](adr/0001-driver-dependency-form.md)) | `f88e858521361bf72849a9de1768ad156d4796d0` |
| Rust | the highest floor among each recipe's dependencies, confirmed by building | 1.85, built for every recipe with fresh dependency resolution by the `Build on the Rust floor` CI job; 1.84 refused by the driver's `rust-version` |

| Topic | State | Gate before it ships |
|---|---|---|
| Getting started, sync, CRUD | Verified 2026-12-22 on CUBRID 11.4.7 (11.4.7.1995-f39ab8c), `cubrid-rs` `f88e858` | Live verification with second-session observer |
| Prepared statements | Verified 2026-12-22 on CUBRID 11.4.7 (11.4.7.1995-f39ab8c), `cubrid-rs` `f88e858` | Driver statement ownership and binding behavior documented from observation |
| Transactions | Verified 2026-12-22 on CUBRID 11.4.7 (11.4.7.1995-f39ab8c), `cubrid-rs` `f88e858` | Two-session visibility evidence |
| Async, pooling | Verified 2026-12-22 on CUBRID 11.4.7 (11.4.7.1995-f39ab8c), `cubrid-rs` `f88e858` | Driver cancellation and pool-capacity fixes released and verified |
| Error handling, data types | Verified 2026-12-22 on CUBRID 11.4.7 (11.4.7.1995-f39ab8c), `cubrid-rs` `f88e858`; data types lists unsupported types | Error and type behavior produced by live scenarios |
| LOB | Native LOB API unsupported at the pinned revision; SQL-conversion route verified in [`recipes/lob`](../recipes/lob/) | Public-API LOB round trip, or documented unsupported status |
| Web API | Verified 2026-12-22 on CUBRID 11.4.7 (11.4.7.1995-f39ab8c), `cubrid-rs` `f88e858` | Pooled async client and error handling recipes |
| ORM integration | Not started | `diesel-cubrid` live CRUD suite passing and installable |
| Configuration, testing | Verified 2026-12-22 on CUBRID 11.4.7 (11.4.7.1995-f39ab8c), `cubrid-rs` `f88e858` | Options accepted by the driver; skipped live tests never reported as passes |
| Performance | Measured 2026-12-22 on CUBRID 11.4.7 (11.4.7.1995-f39ab8c), `cubrid-rs` `f88e858`, one machine; raw CSV in [`recipes/performance/results`](../recipes/performance/results/) | Method, hardware and command published with the raw results |
| Operational-tool recipes | Planned only, see [the roadmap](../ROADMAP.md#operational-tool-recipes-planned-not-available) | Released, verified tools |

Record each recipe's verification date, server build and driver revision next to its entry once it exists. A change that raises a recipe's Rust floor or driver revision is documented with the last working combination.
