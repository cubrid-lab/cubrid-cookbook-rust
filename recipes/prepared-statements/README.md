# Prepared statements: reuse, binding, ownership and close

**Development-only.** This recipe depends on an unpublished `cubrid-rs` revision pinned in `Cargo.toml` ([decision 0001](../../docs/adr/0001-driver-dependency-form.md)). `cargo add cubrid-client` does not work yet.

Prepares an `INSERT` and a `SELECT` once, runs them several times with values containing quotes, a `?`, NULL and binary data, then shows what the driver refuses: a wrong parameter count, an empty byte string, a statement used from another session, and a statement used after `close`.

## Run it

You need Docker and Rust 1.85 or newer. From the repository root:

```sh
scripts/cubrid-up.sh && scripts/cubrid-wait.sh
export CUBRID_DSN='cubrid://cookbook:cookbook-local-only@127.0.0.1:33000/cookbook'
cargo run --manifest-path recipes/prepared-statements/Cargo.toml
scripts/cubrid-down.sh
```

## Expected output

Captured from a real run (also in [`expected.txt`](expected.txt)); the version line shows your server build:

```text
server version: 11.4.7.1995
prepared INSERT with 3 parameters
executed it 4 times
id 1: name=String("plain") payload=Bytes([1, 2])
id 2: name=String("it's 'quoted'") payload=Bytes([0, 255])
id 3: name=String("a ? is not a placeholder here") payload=Null
id 4: name=Null payload=Bytes([127])
wrong parameter count refused: protocol error: invalid packet: statement has 3 parameter(s) but 1 were supplied
empty byte string refused: protocol error: invalid packet: parameter 3 is an empty byte string, which the server would read as NULL
another session refused: protocol error: invalid packet: statement was prepared on a different client session
closed INSERT twice without error
closed statement refused: connection closed
rows in table: Long(4)
```

## What it shows

- **Binding.** At this driver revision parameters are **bound on the server**, both for `client.execute/query(sql, params)` and for prepared statements ([cubrid-rs#73](https://github.com/cubrid-lab/cubrid-rs/issues/73); the driver README's "Prepared statements" table). Values are never written into the SQL text, so `it's 'quoted'` and a literal `?` inside a value arrive unchanged, and `Value::Null` stores NULL.
- **Prepare once, run many.** `client.prepare(sql)` returns a `Statement` with `bind_count()`. Run it with `stmt.execute(&mut client, params)` or `stmt.query_with(&mut client, params)`. Use `query_with`: the sync `Statement::query` is deprecated and always fails at this revision.
- **Ownership.** A `Statement` belongs to the client that prepared it. Passing another client is refused before anything is sent ([cubrid-rs#63](https://github.com/cubrid-lab/cubrid-rs/issues/63)).
- **Parameter checks.** A wrong parameter count and an empty `Bytes` are refused on the client with a `Protocol` error, before the server sees them.
- **Close.** `stmt.close(&mut client)` releases the server handle; a second `close` is a no-op. Dropping a `Statement` does **not** release the handle, so close statements you no longer need. A closed statement returns `ConnectionClosed`, even though the connection itself is still open, as the final `COUNT(*)` shows.

## Verified with

| | |
|---|---|
| Date | 2026-12-22 |
| Driver | `cubrid-rs` revision `f88e858521361bf72849a9de1768ad156d4796d0` (`cubrid-client`, `cubrid-protocol` 0.1.0) |
| Server | CUBRID 11.4.7 (11.4.7.1995-f39ab8c), image `cubrid/cubrid:11.4` |
| Rust | built and run with 1.97.0; lowest that builds: 1.85 (the driver declares `rust-version = "1.85"`) |
| OS | Linux x86_64, Docker 29.10.1 |

## Driver behaviors relied on

- Server-side binding for prepared statements and direct calls (cubrid-rs#73), and refusal of another session's statement (cubrid-rs#63), as documented in the driver README at the pinned revision.
- The client-side checks for parameter count and empty byte strings, and their error text.
- `ConnectionClosed` for a statement used after `close`.
