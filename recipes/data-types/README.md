# Data types: what round-trips, and how the rest is represented

**Development-only.** This recipe depends on an unpublished `cubrid-rs` revision pinned in `Cargo.toml` ([decision 0001](../../docs/adr/0001-driver-dependency-form.md)). `cargo add cubrid-client` does not work yet.

Adds one column per CUBRID type to a table only this run uses, writes a value, reads it back and prints a verdict. Types you can write as a `Value` are written through a `?` parameter and compared with what comes back. Types with no matching `Value` are written as SQL text and the recipe prints what the driver returns. Failures are part of the output, not hidden: the recipe still exits 0, and CI compares the whole table.

## Run it

You need Docker and Rust 1.85 or newer. From the repository root:

```sh
scripts/cubrid-up.sh && scripts/cubrid-wait.sh
export CUBRID_DSN='cubrid://cookbook:cookbook-local-only@127.0.0.1:33000/cookbook'
cargo run --manifest-path recipes/data-types/Cargo.toml
scripts/cubrid-down.sh
```

## Expected output

Captured from a real run (also in [`expected.txt`](expected.txt)); the version line shows your server build:

```text
server version: 11.4.7.1995
SMALLINT               verified     Short(-32768)
INTEGER                verified     Int(2147483647)
BIGINT                 verified     Long(-9223372036854775808)
FLOAT                  verified     Float(1.5)
DOUBLE                 verified     Double(0.1)
VARCHAR(20)            verified     String("plain ASCII")
VARCHAR(20)            verified     String("it's 'quoted'")
VARCHAR(20)            verified     String("한글 äöü")
STRING                 verified     String("")
CHAR(5)                differs      sent String("ab") got String("ab   ")
BIT VARYING(64)        verified     Bytes([0, 255, 16])
BIT VARYING(64)        unsupported  insert failed: protocol error: invalid packet: parameter 2 is an empty byte string, which the server woul
DATE                   verified     Date { year: 2026, month: 12, day: 22 }
TIME                   verified     Time { hour: 23, minute: 59, second: 58 }
TIMESTAMP              verified     Timestamp { year: 2026, month: 12, day: 22, hour: 9, minute: 30, second: 0 }
DATETIME               verified     Datetime { year: 2026, month: 12, day: 22, hour: 9, minute: 30, second: 0, ms: 123 }
NUMERIC(20,4)          represented  String("12345678901234.5678")
MONETARY               represented  Double(12.34)
ENUM('red', 'green')   represented  String("green")
SET(INTEGER)           no variant   got Int(134217728)
MULTISET(INTEGER)      no variant   got Int(134217728)
LIST(VARCHAR(10))      no variant   got String("\u{2}\0\0\0\u{2}\0\0\0\u{2}b\0\0\0\0\u{2}a")
JSON                   represented  String("{\"a\":[1,2]}")
TIMESTAMPTZ            unsupported  read failed: protocol error: unsupported data type: 29
DATETIMELTZ            unsupported  read failed: protocol error: unsupported data type: 32
NCHAR VARYING(10)      represented  String("abc")
BLOB                   wrong value  expected Bytes([202, 254]) got Bytes(<more than 16 bytes>)
CLOB                   wrong value  expected String("long text") got Bytes(<more than 16 bytes>)
```

Verdicts: **verified** means the value sent through a parameter came back equal; **represented** means the driver returns a faithful but untyped form (a `String` or `Double`); **differs**, **wrong value**, **no variant** and **unsupported** mean you cannot rely on it at this driver revision.

## The table

| CUBRID type | Rust `Value` | Status at this revision |
|---|---|---|
| `SMALLINT`, `INTEGER`, `BIGINT` | `Short`, `Int`, `Long` | Verified, including the minimum and maximum values used above |
| `FLOAT`, `DOUBLE` | `Float`, `Double` | Verified for the values above (`0.1` returns the same `f64`) |
| `VARCHAR`, `STRING` | `String` | Verified, including quotes, UTF-8 (Korean, umlauts) and the empty string |
| `CHAR(n)` | `String` | Verified with SQL padding: `'ab'` in `CHAR(5)` comes back as `"ab   "`. Trim if you need the unpadded text |
| `BIT VARYING` | `Bytes` | Verified for non-empty bytes. **An empty byte string is rejected** by the driver before it is sent (the server would store it as NULL); write `Value::Null` if that is what you mean |
| `DATE`, `TIME`, `TIMESTAMP`, `DATETIME` | `Date`, `Time`, `Timestamp`, `Datetime` | Verified, including milliseconds on `DATETIME` |
| `NUMERIC` | `String` | Represented only: exact decimal text, no numeric type. Parse with a decimal crate if you compute with it |
| `MONETARY` | `Double` | Represented only, as `f64` |
| `ENUM`, `NCHAR VARYING` | `String` | Represented only, as the text value |
| `JSON` | `String` | Represented only, as the server's normalized JSON text (whitespace removed) |
| `SET`, `MULTISET`, `LIST` | none | **Unsupported.** `Value` has no collection variant; the driver returns a wrong `Int` for `SET`/`MULTISET` and raw encoded bytes as a `String` for `LIST` |
| `TIMESTAMPTZ`, `DATETIMELTZ` | none | **Unsupported.** Reading the column fails with `unsupported data type` (29, 32) |
| `BLOB`, `CLOB` | `Bytes` | **Unsupported for content.** The driver returns the LOB locator (it contains a server file path), not the data. See the LOB work item (#13) |

The driver's own README lists collections as `Vec<Value>` and `BLOB`/`CLOB` as `Vec<u8>`/`String`; the live results above show that is not the behavior at this revision.

## Verified with

| | |
|---|---|
| Date | 2026-12-22 (re-verified on the new driver revision) |
| Driver | `cubrid-rs` revision `f88e858521361bf72849a9de1768ad156d4796d0` (`cubrid-client`, `cubrid-protocol` 0.1.0) |
| Server | CUBRID 11.4.7 (11.4.7.1995-f39ab8c), image `cubrid/cubrid:11.4`, locale `en_US` |
| Rust | built and run with 1.97.0; lowest that builds: 1.85 (the driver declares `rust-version = "1.85"`) |
| OS | Linux x86_64, Docker 29.10.1 |

## Driver behaviors relied on

- Parameters are bound on the server ([cubrid-rs#73](https://github.com/cubrid-lab/cubrid-rs/issues/73)); an empty `Bytes` parameter is refused with `parameter N is an empty byte string`.
- Gaps found here are tracked in `cubrid-rs`: collection decoding and LOB content in [cubrid-rs#99](https://github.com/cubrid-lab/cubrid-rs/issues/99), the timezone types in [cubrid-rs#104](https://github.com/cubrid-lab/cubrid-rs/issues/104).
