# Synchronous queries: query vs execute, rows, values and NULL

**Development-only.** This recipe depends on an unpublished `cubrid-rs` revision pinned in `Cargo.toml` ([decision 0001](../../docs/adr/0001-driver-dependency-form.md)). `cargo add cubrid-client` does not work yet.

Shows which call to use for which statement, how to walk rows and find columns by name, how to turn `Value`s into Rust types with errors you handle instead of panics, what NULL and an empty result look like, and that `query` returns every row of a result larger than one network fetch.

## Run it

You need Docker and Rust 1.85 or newer. From the repository root:

```sh
scripts/cubrid-up.sh && scripts/cubrid-wait.sh
export CUBRID_DSN='cubrid://cookbook:cookbook-local-only@127.0.0.1:33000/cookbook'
cargo run --manifest-path recipes/sync-queries/Cargo.toml
scripts/cubrid-down.sh
```

## Expected output

Captured from a real run (also in [`expected.txt`](expected.txt)); the version line shows your server build:

```text
server version: 11.4.7.1995
execute INSERT: 3 rows affected
execute UPDATE: 2 rows affected (the NULL score is not updated)
execute SELECT: returns 3, the row count, and no rows
column: id Int
column: name String
column: score Int
row: id=1 name=Ada score=91
row: id=2 name=Grace score=NULL
row: id=3 name=Linus score=76
conversion error: column name: expected an integer, got String
conversion error: column score: NULL where a value is required
empty result: 0 rows, is_empty=true, columns: id, name
COUNT(*), SUM(id), AVG(score) come back as: Long, Int, Double
large result: 2500 rows, server total 2500, sum of ids 3126250 (expected 3126250)
```

## What it shows

- **`execute` or `query`.** Use `execute` for DDL and DML: it returns the affected row count. Use `query` for anything that returns rows. `execute` on a `SELECT` returns only the number of matching rows.
- **Rows and columns.** `QueryResult::columns` holds the metadata (`name`, `column_type`) and `rows` holds one `Vec<Value>` per row in column order. Look up the index once by name instead of hard-coding positions.
- **Conversions.** `Value` is an enum. Small `to_i32`, `to_opt_i32` and `to_string` helpers return a `Result`: a wrong type or an unexpected NULL becomes an error message, not a panic. Nullable columns convert to `Option<T>`.
- **NULL.** A NULL arrives as `Value::Null`. `UPDATE ... SET score = score + 1` leaves the NULL score untouched and does not count it as affected.
- **Empty result.** No rows, `is_empty()` is true, and the column names are still available.
- **Aggregate types.** At this revision `COUNT(*)` is `Long`, `SUM` of an `INT` column is `Int` and `AVG` is `Double`. Match on the variant you get rather than assuming one.
- **Large result.** `query` collects the whole result in memory. The driver fetches 100 rows per round trip, so 2,500 rows take several fetches; the recipe checks that every row arrived. There is no streaming API at this revision, so very large results need `LIMIT`/paging in SQL.

## Verified with

| | |
|---|---|
| Date | 2026-12-22 (re-verified on the new driver revision) |
| Driver | `cubrid-rs` revision `f88e858521361bf72849a9de1768ad156d4796d0` (`cubrid-client`, `cubrid-protocol` 0.1.0) |
| Server | CUBRID 11.4.7 (11.4.7.1995-f39ab8c), image `cubrid/cubrid:11.4` |
| Rust | built and run with 1.97.0; lowest that builds: 1.85 (the driver declares `rust-version = "1.85"`) |
| OS | Linux x86_64, Docker 29.10.1 |

## Driver behaviors relied on, and one not relied on

- `execute`, `query`, `QueryResult::{columns, rows, total_count, len, is_empty, column_names}` and the `Value` variants shown above, at the pinned revision.
- `query` fetches every remaining row (`DEFAULT_FETCH_SIZE` is 100 at this revision).
- **Not relied on:** `ColumnMetaData::is_nullable`. At this revision it reported `true` for a `PRIMARY KEY` column and a `NOT NULL` column and `false` for a nullable column, the reverse of the schema, so the recipe does not print or use it. Tracked in [cubrid-rs#105](https://github.com/cubrid-lab/cubrid-rs/issues/105).
