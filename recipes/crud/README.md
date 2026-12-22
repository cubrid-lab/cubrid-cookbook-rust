# CRUD: create, read, update, delete

**Development-only.** This recipe depends on an unpublished `cubrid-rs` revision pinned in `Cargo.toml` ([decision 0001](../../docs/adr/0001-driver-dependency-form.md)). `cargo add cubrid-client` does not work yet.

Creates a table with an `AUTO_INCREMENT` key, inserts rows and reads the generated id on the same session, selects, updates and deletes with the affected-row counts, and drops the table.

## Run it

You need Docker and Rust 1.77 or newer. From the repository root:

```sh
scripts/cubrid-up.sh && scripts/cubrid-wait.sh
export CUBRID_DSN='cubrid://cookbook:cookbook-local-only@127.0.0.1:33000/cookbook'
cargo run --manifest-path recipes/crud/Cargo.toml
scripts/cubrid-down.sh
```

## Expected output

Captured from a real run (also in [`expected.txt`](expected.txt)); the version line shows your server build:

```text
server version: 11.4.7.1995
create: table ready
insert: 1 row, generated id 1
other session inserted id 2; this session's last id is still 1
insert: 1 row, generated id 3
insert: 3 rows in one statement, last id reports 4
select: 6 rows
  id=1 done=0 title=write the recipe
  id=2 done=0 title=inserted by another session
  id=3 done=0 title=review it
  id=4 done=0 title=ship it
  id=5 done=0 title=it's done
  id=6 done=0 title=tell people
update: 2 rows affected
update of a missing id: 0 rows affected
delete: 2 rows affected
after delete: 4 rows
  id=3 done=0 title=review it
  id=4 done=0 title=ship it
  id=5 done=0 title=it's done
  id=6 done=0 title=tell people
```

## What it shows

- **Affected rows.** `execute` returns the number of rows the statement changed: 1 per single-row insert, 3 for one `INSERT` with three `VALUES` lists, the rows matched by an `UPDATE` or `DELETE`'s `WHERE`, and 0 when nothing matched. A missing row is not an error, so check the count when a row must exist.
- **Generated ids.** `last_insert_id()` runs `SELECT LAST_INSERT_ID()` on the same connection and returns the value as a `String` (parse it if you need a number). It is per session: the other connection's insert (id 2) does not change this session's value. After a multi-row `INSERT` it reports the **first** id of that statement (4, not 6). Read it right after the insert, on the connection that inserted.
- **Quotes in values.** `it's done` goes through a `?` parameter unchanged. At this driver revision parameters are substituted into the SQL text on the client with `'` doubled, not bound on the server; see the prepared statements work item (#7).
- **Cleanup scope.** The table name is `cookbook_crud_<process id>`, and cleanup runs `DROP TABLE IF EXISTS` on exactly that name, also after a failed step. No other object is touched.

## Verified with

| | |
|---|---|
| Date | 2026-12-22 |
| Driver | `cubrid-rs` revision `f2feed108a4734f404da9a732635b2aace292aaa` (`cubrid-client`, `cubrid-protocol` 0.1.0) |
| Server | CUBRID 11.4.7 (11.4.7.1995-f39ab8c), image `cubrid/cubrid:11.4` |
| Rust | built and run with 1.97.0; lowest that builds: 1.77 |
| OS | Linux x86_64, Docker 29.10.1 |

## Driver behaviors relied on

- `execute` returns affected rows for `INSERT`, `UPDATE` and `DELETE`, including multi-row `INSERT`.
- `last_insert_id()` reads `LAST_INSERT_ID()` on the calling connection.
- `SMALLINT` comes back as `Value::Short`, `INT` as `Value::Int`.
- Parameters are interpolated on the client at this revision. [cubrid-rs#81](https://github.com/cubrid-lab/cubrid-rs/pull/81) (open at the time of writing) moves them to server-side binding; when the pin moves past it, re-run this recipe and update this note.
