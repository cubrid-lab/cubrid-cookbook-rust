# Compatibility and verification

Status: planned. Verified recipes, CUBRID versions, Rust versions and driver revisions: none.

| Dimension | Target | Verified |
|---|---|---|
| CUBRID server | 11.4 first; other versions only after a recipe runs on them | No |
| Driver | `cubrid-rs` crates (unpublished; one pinned full git revision during development, see [decision 0001](adr/0001-driver-dependency-form.md)) | No |
| Rust | the highest floor among each recipe's dependencies, confirmed by building | No |

| Topic | State | Gate before it ships |
|---|---|---|
| Getting started, sync, CRUD | Planned | Live verification with second-session observer |
| Prepared statements | Planned | Driver statement ownership and binding behavior documented from observation |
| Transactions | Planned | Two-session visibility evidence |
| Async, pooling | Planned | Driver cancellation and pool-capacity fixes released and verified |
| Error handling, data types | Planned | Error and type behavior produced by live scenarios |
| LOB | Native LOB API unsupported at the pinned revision; SQL-conversion route verified in [`recipes/lob`](../recipes/lob/) | Public-API LOB round trip, or documented unsupported status |
| Web API | Planned | Pooled async client and error handling recipes |
| ORM integration | Not started | `diesel-cubrid` live CRUD suite passing and installable |
| Operational-tool recipes | Planned only, see [the roadmap](../ROADMAP.md#operational-tool-recipes-planned-not-available) | Released, verified tools |

Record each recipe's verification date, server build and driver revision next to its entry once it exists. A change that raises a recipe's Rust floor or driver revision is documented with the last working combination.
