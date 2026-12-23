# BLOB and CLOB: no LOB API yet, and the route that works

**Development-only.** This recipe depends on an unpublished `cubrid-rs` revision pinned in `Cargo.toml` ([decision 0001](../../docs/adr/0001-driver-dependency-form.md)). `cargo add cubrid-client` does not work yet.

**Status at this driver revision: native LOB access is unsupported.** `cubrid-client` has no LOB API, and reading a `BLOB` or `CLOB` column returns the server's LOB locator (bytes that name a file on the server), not the data. This recipe shows that live and then shows what does work through the public API: write the value through a `?` parameter and read it with the SQL functions `BLOB_TO_BIT` and `CLOB_TO_CHAR`.

## Run it

You need Docker and Rust 1.85 or newer. From the repository root:

```sh
scripts/cubrid-up.sh && scripts/cubrid-wait.sh
export CUBRID_DSN='cubrid://cookbook:cookbook-local-only@127.0.0.1:33000/cookbook'
cargo run --manifest-path recipes/lob/Cargo.toml
scripts/cubrid-down.sh
```

## Expected output

Captured from a real run (also in [`expected.txt`](expected.txt)); the version line shows your server build:

```text
server version: 11.4.7.1995
insert: 1 row with a 200000 byte BLOB and a 160000 character CLOB
direct read: BLOB is the content: false, CLOB is the content: false
direct read: BLOB comes back as Bytes, CLOB comes back as Bytes
BLOB_TO_BIT: 200000 bytes, equal to what was written: true
CLOB_TO_CHAR: 160000 characters, equal to what was written: true
NULL LOB: Null and Null
```

## What it shows

- **Writing works.** A `Value::Bytes` or `Value::String` parameter is stored in a `BLOB` or `CLOB` column; the server converts it. At this revision the parameter is bound on the server, but the whole value is still held in memory and sent in one request.
- **Reading the column directly does not.** The driver returns `Bytes` for both columns, holding the LOB locator rather than the content. Do not treat those bytes as your data.
- **Reading through SQL conversion works.** `SELECT BLOB_TO_BIT(doc), CLOB_TO_CHAR(note)` returns `Bytes` and `String` equal to what was written: checked here for 200,000 bytes and 160,000 characters of mixed Korean and ASCII text. A NULL LOB stays NULL.
- **Limits.** There is no streaming: the value is read and written in one piece. Only the sizes above were checked; larger values are untested.

## Verified with

| | |
|---|---|
| Date | 2026-12-22 (re-verified on the new driver revision) |
| Driver | `cubrid-rs` revision `f88e858521361bf72849a9de1768ad156d4796d0` (`cubrid-client`, `cubrid-protocol` 0.1.0) |
| Server | CUBRID 11.4.7 (11.4.7.1995-f39ab8c), image `cubrid/cubrid:11.4` |
| Rust | built and run with 1.97.0; lowest that builds: 1.85 (the driver declares `rust-version = "1.85"`) |
| OS | Linux x86_64, Docker 29.10.1 |

## Driver behaviors relied on

- A `Bytes`/`String` parameter can be inserted into a `BLOB`/`CLOB` column (bound on the server at this revision, [cubrid-rs#73](https://github.com/cubrid-lab/cubrid-rs/issues/73)).
- `BLOB_TO_BIT` and `CLOB_TO_CHAR` results come back as `Bytes` and `String`.
- The missing LOB read API and the locator returned for direct reads are tracked in [cubrid-rs#99](https://github.com/cubrid-lab/cubrid-rs/issues/99); the data types recipe shows the same result in its table.
