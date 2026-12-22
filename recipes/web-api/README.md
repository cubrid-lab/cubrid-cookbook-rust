# Web API: an order service with axum and the async pool

**Development-only.** This recipe depends on an unpublished `cubrid-rs` revision pinned in `Cargo.toml` ([decision 0001](../../docs/adr/0001-driver-dependency-form.md)). `cargo add cubrid-pool` does not work yet.

A small order API built with [axum](../../docs/adr/0002-web-framework.md) and `cubrid_pool::AsyncPool`: an explicit two-table schema, one transaction per request, defined HTTP errors for conflicts, missing rows, an exhausted pool and an unreachable database, and graceful shutdown. `cargo run` starts the server on a random local port, sends the requests below to it, checks the database from a second session, and shuts it down.

## Run it

You need Docker and Rust 1.85 or newer. From the repository root:

```sh
scripts/cubrid-up.sh && scripts/cubrid-wait.sh
export CUBRID_DSN='cubrid://cookbook:cookbook-local-only@127.0.0.1:33000/cookbook'
cargo run --manifest-path recipes/web-api/Cargo.toml
scripts/cubrid-down.sh
```

## Requests and responses

Captured from a real run (also in [`expected.txt`](expected.txt)); the version line shows your server build:

```text
server version: 11.4.7.1995
POST /orders {"id":1,"customer":"Ada","items":[{"sku":"book","quantity":2},{"sku":"pen","quantity":5}]}
  -> 201 Created {"id":1}
GET /orders/1
  -> 200 OK {"id":1,"customer":"Ada","items":[{"sku":"book","quantity":2},{"sku":"pen","quantity":5}]}
GET /orders/2
  -> 404 Not Found {"error":"order not found"}
POST /orders {"id":1,"customer":"Ada","items":[]}
  -> 409 Conflict {"error":"order or item already exists"}
POST /orders {"id":2,"customer":"Grace","items":[{"sku":"lamp","quantity":1},{"sku":"lamp","quantity":3}]}
  -> 409 Conflict {"error":"order or item already exists"}
second session: orders [1], items for order 2: 0
POST /orders {"id":"three"}
  -> 422 Unprocessable Entity Failed to deserialize the JSON body into the target type: id: invalid type: string "three", expected i32 at line 1 column 13
GET /orders/1
  -> 503 Service Unavailable (retry-after: 1) {"error":"database busy, try again"}
GET /orders/1
  -> 200 OK {"id":1,"customer":"Ada","items":[{"sku":"book","quantity":2},{"sku":"pen","quantity":5}]}
GET /orders/1
  -> 503 Service Unavailable {"error":"database unavailable"}
server shut down gracefully; pool closed
```

## The API

| Request | Success | Errors |
|---|---|---|
| `POST /orders` with `{"id", "customer", "items": [{"sku", "quantity"}]}` | `201 {"id": n}` | `409` if the order or one of its items already exists (the whole order is rolled back); `422` if the body does not match; `503` busy or unavailable |
| `GET /orders/{id}` | `200` with the order and its items | `404`; `503` busy or unavailable |

| Condition | Response |
|---|---|
| Unique key violated (server error `-670`) | `409 {"error":"order or item already exists"}` |
| Pool exhausted (`get()` fails fast) | `503` with `Retry-After: 1`, `{"error":"database busy, try again"}` |
| Database unreachable (`Io` error, closed client) | `503 {"error":"database unavailable"}` |
| Anything else | `500 {"error":"internal error"}`; the detail goes to the server log only |

## How it works

- **Schema.** `orders (id PK, customer)` and `items (order_id, sku, quantity, PK (order_id, sku))`, created by the recipe with a per-run suffix and dropped at the end.
- **A transaction per request.** `create_order` borrows a connection, turns autocommit off, inserts the order and every item, and commits. On any error it rolls back explicitly before answering. If the request is cancelled half-way (the client disconnects), the pooled connection is dropped with an open transaction and the async pool discards it, so the server rolls back ([cubrid-rs#61](https://github.com/cubrid-lab/cubrid-rs/issues/61)). The second session confirms that the failed order 2 left neither an order row nor any item.
- **Error mapping.** `From<cubrid_pool::Error>` and `From<cubrid_tokio::Error>` turn driver errors into `ApiError`, which implements `IntoResponse`. Server error messages never reach the client.
- **Pool sizing.** `max_size(2)` here so exhaustion is easy to show; size it for your concurrency. Exhaustion does not wait, so the API answers `503` with `Retry-After` instead of queuing.
- **Graceful shutdown.** `axum::serve(...).with_graceful_shutdown(...)` stops accepting connections and lets in-flight requests finish; then `pool.close()` closes the idle sessions. A real service would trigger it from `tokio::signal::ctrl_c()`; the recipe uses a channel so it can stop itself.
- **Secrets.** The DSN is parsed once and never printed. `PoolConfig` takes a DSN string, so credentials put into it are percent-encoded.

## Verified with

| | |
|---|---|
| Date | 2026-12-22 |
| Driver | `cubrid-rs` revision `f88e858521361bf72849a9de1768ad156d4796d0` (`cubrid-pool`, `cubrid-tokio`, `cubrid-protocol` 0.1.0) |
| Framework | axum 0.8, Tokio 1, serde 1 |
| Server | CUBRID 11.4.7 (11.4.7.1995-f39ab8c), image `cubrid/cubrid:11.4` |
| Rust | built and run with 1.97.0; lowest that builds: 1.85 (the driver declares `rust-version = "1.85"`) |
| OS | Linux x86_64, Docker 29.10.1 |

## Driver behaviors relied on

- The pool behaviors from the [connection pooling recipe](../connection-pooling/): fail-fast exhaustion and discarding sessions returned with an open transaction.
- Error variants from the [error handling recipe](../error-handling/): `-670` arrives as `Protocol(ServerError)`, connection failures as `Io`.
