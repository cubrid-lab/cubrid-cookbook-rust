# Error handling: classes, live scenarios and safe retries

**Development-only.** This recipe depends on an unpublished `cubrid-rs` revision pinned in `Cargo.toml` ([decision 0001](../../docs/adr/0001-driver-dependency-form.md)). `cargo add cubrid-client` does not work yet.

Produces each kind of error against a real server, sorts it with a small `classify` function that matches on the driver's error variants, prints it without credentials or server internals, and shows the retry rule: reads may be retried on a new connection, a write whose outcome is unknown must not be replayed.

## Run it

You need Docker and Rust 1.85 or newer. From the repository root:

```sh
scripts/cubrid-up.sh && scripts/cubrid-wait.sh
export CUBRID_DSN='cubrid://cookbook:cookbook-local-only@127.0.0.1:33000/cookbook'
cargo run --manifest-path recipes/error-handling/Cargo.toml
scripts/cubrid-down.sh
```

It takes about six seconds: two steps wait for `SLEEP(2)` on purpose.

## Expected output

Captured from a real run (also in [`expected.txt`](expected.txt)); the version line shows your server build:

```text
server version: 11.4.7.1995
malformed connection string: rejected by the driver - invalid connection string (message withheld)
nothing listening on the port: transport (ConnectionRefused) - I/O error: Connection refused (os error 111)
wrong password: server error -171 - Incorrect or missing password.
unknown database: server error -677
duplicate key: server error -670 - Operation would have caused one or more unique constraint violations.
NULL in a NOT NULL column: server error -631 - SQL statement violated NOT NULL constraint.
syntax error: server error -493 - Syntax: Syntax error: unexpected END OF STATEMENT.
unknown table: server error -493 - Syntax: Unknown class "cookbook.cookbook_error_handling_no_such_table".
wrong parameter count: rejected by the driver - protocol error: invalid packet: statement has 2 parameter(s) but 1 were supplied
after those errors the session still works: true
slow insert past the deadline: transport (TimedOut) - I/O error: CAS request timed out
same client afterwards: client closed - connection closed
checked afterwards: the timed-out insert committed Long(1) row
read lost its session: transport (TimedOut) - I/O error: CAS request timed out
read retried on a fresh connection: 2 rows
```

## Matching on errors

`cubrid_client::Error` has five variants, and `Error::Protocol` wraps a `cubrid_protocol::ProtocolError`. At this driver revision:

| What happened | Variant you get | Class in the recipe |
|---|---|---|
| SQL or login rejected by the server (`-670` duplicate key, `-631` NOT NULL, `-493` syntax or unknown table, `-171` password, `-677` unknown database) | `Error::Protocol(ProtocolError::ServerError { code, message })`, **not** `Error::ServerError` | server error |
| The broker refuses the connection | `Error::ServerError { code, .. }` | server error |
| Bad parameters (wrong count, empty bytes) | `Error::Protocol(ProtocolError::InvalidPacket(_))` | rejected by the driver |
| Malformed connection string | `Error::InvalidDsn(_)` | rejected by the driver |
| Nothing listening, network failure, deadline passed | `Error::Io(_)` with an `ErrorKind` such as `ConnectionRefused` or `TimedOut` | transport |
| Using a client that was closed or retired | `Error::ConnectionClosed` | client closed |

Match both `ServerError` forms, as `classify` does. A server error leaves the session usable; a transport error or a passed deadline retires it.

## Printing errors safely

- `InvalidDsn` messages can quote the whole connection string, password included, so `describe` withholds them.
- Server messages can continue with index names, OIDs or the server's host name (the `-677` message names the container), so `describe` keeps the first sentence and the unknown-database case prints only its class.
- `Io` messages and the driver's own refusals contain no credentials.

## When to retry

- **Never replay a write whose outcome is unknown.** The slow insert above hit the 1 s deadline and the client was retired, yet the server finished it and committed the row anyway. Retrying would have inserted it twice (or failed on the key). After a transport error or timeout on `INSERT`, `UPDATE`, `DELETE` or `commit`, connect again and **check** whether the change happened, or make the write idempotent (a natural key, `INSERT ... ON DUPLICATE KEY UPDATE`), before doing anything else.
- **Reads can be retried** on a new connection after a transport error or a closed client: `read_with_one_retry` does it once. Retry a bounded number of times.
- **Do not retry server errors such as -670, -631 or -493**: the same statement fails the same way. Fix the input or the SQL.
- **Connection errors** (`ConnectionRefused`, broker rejection) happened before any statement ran, so retrying the connect with a backoff is safe.
- Lock timeouts and deadlocks were not produced here, so this recipe makes no claim about their codes or retry behavior.

## Verified with

| | |
|---|---|
| Date | 2026-12-22 |
| Driver | `cubrid-rs` revision `f88e858521361bf72849a9de1768ad156d4796d0` (`cubrid-client`, `cubrid-protocol` 0.1.0) |
| Server | CUBRID 11.4.7 (11.4.7.1995-f39ab8c), image `cubrid/cubrid:11.4` |
| Rust | built and run with 1.97.0; lowest that builds: 1.85 (the driver declares `rust-version = "1.85"`) |
| OS | Linux x86_64, Docker 29.10.1 |

## Driver behaviors relied on

- The error variants and messages listed above at the pinned revision.
- A request past the DSN `timeout` fails with `Io(TimedOut)` and retires the session, without replaying anything ([cubrid-rs#74](https://github.com/cubrid-lab/cubrid-rs/issues/74)).
- `Dsn` fields are public, which the recipe uses to build the failing variants; `Dsn` also implements `Debug`, so never log one.
