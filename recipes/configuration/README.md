# Configuration: DSN options, environment and secrets

**Development-only.** This recipe depends on an unpublished `cubrid-rs` revision pinned in `Cargo.toml` ([decision 0001](../../docs/adr/0001-driver-dependency-form.md)). `cargo add cubrid-client` does not work yet.

Shows every part of the connection string the driver reads at the pinned revision, the two options it accepts and their pitfalls, how to put special characters in a password, how to build the connection from separate environment variables instead of one URL, and how to print configuration without the password.

## Run it

You need Docker and Rust 1.85 or newer. From the repository root:

```sh
scripts/cubrid-up.sh && scripts/cubrid-wait.sh
export CUBRID_DSN='cubrid://cookbook:cookbook-local-only@127.0.0.1:33000/cookbook'
cargo run --manifest-path recipes/configuration/Cargo.toml
scripts/cubrid-down.sh
```

## Expected output

Captured from a real run (also in [`expected.txt`](expected.txt)); the version line shows your server build:

```text
from CUBRID_DSN: user=cookbook password=(set) host=127.0.0.1 port=33000 database=cookbook autocommit=true timeout=30s
server version: 11.4.7.1995
defaults: user= password=(empty) host=localhost port=33000 database=somedb autocommit=true timeout=30s
with options: user=u password=(set) host=db.example port=33001 database=app autocommit=false timeout=5s
timeout=0 means no deadline: true
autocommit=true -> true
autocommit=1 -> true
autocommit=yes -> true
autocommit=TRUE -> false
autocommit=on -> false
timout=5&ssl=true is ignored: timeout stays 30s
timeout=soon -> not a valid cubrid:// connection string
percent-encoded password decodes to the same value: true
connected with the percent-encoded DSN
from separate variables: user=cookbook password=(set) host=127.0.0.1 port=33000 database=cookbook autocommit=true timeout=30s
connected with the Dsn built from parts
TLS: not available at this driver revision
```

## The DSN at this revision

```text
cubrid://[user[:password]@]host[:port]/database[?autocommit=...&timeout=...]
```

| Part | Default | Notes |
|---|---|---|
| `user`, `password` | empty | Percent-decoded as UTF-8; encode `@ : / ? # %` and other special characters |
| `host` | `localhost` | IPv6 in brackets: `[::1]:33000` |
| `port` | `33000` | The broker port |
| `database` | required | |
| `autocommit` | on | Only exactly `true`, `1` or `yes` turn it on; **any other value, including `TRUE` or `on`, turns it off** |
| `timeout` | `30` | Seconds; a deadline for connect plus handshake and for each request; `0` means none. Not a number: the DSN is rejected |

Any other option is **ignored without an error**: a typo such as `timout=5` leaves the 30 s default in place, and `ssl=true` does nothing. There is no TLS option at this revision, so traffic to the broker is unencrypted: keep it on a trusted network or a tunnel. TLS waits for driver support ([cubrid-rs#75](https://github.com/cubrid-lab/cubrid-rs/issues/75)).

## Keeping credentials out of logs

- `Dsn` derives `Debug`, and `Dsn::parse` errors quote the input: printing either can show the password. Parse with a wrapper that returns a fixed message, and print a redacted view such as `redacted()` in [`src/main.rs`](src/main.rs).
- `cubrid_pool::PoolConfig` stores the DSN string and also derives `Debug`.
- Building a `Dsn` from separate variables (`CUBRID_HOST`, `CUBRID_PORT`, `CUBRID_DATABASE`, `CUBRID_USER`, `CUBRID_PASSWORD` here) avoids putting the password in a URL at all, so it needs no percent-encoding and cannot appear in a logged connection string. `Dsn`'s fields are public and it implements `Default`.
- Read secrets from the environment or a secret store, never from source or a committed file.

## Verified with

| | |
|---|---|
| Date | 2026-12-22 |
| Driver | `cubrid-rs` revision `f88e858521361bf72849a9de1768ad156d4796d0` (`cubrid-client`, `cubrid-protocol` 0.1.0) |
| Server | CUBRID 11.4.7 (11.4.7.1995-f39ab8c), image `cubrid/cubrid:11.4` |
| Rust | built and run with 1.97.0; lowest that builds: 1.85 (the driver declares `rust-version = "1.85"`) |
| OS | Linux x86_64, Docker 29.10.1 |

## Driver behaviors relied on

- `Dsn::parse` as read in the pinned source and checked above: defaults, the `autocommit` and `timeout` options, ignored unknown options, percent-decoding of user and password.
- Connecting with a `Dsn` built field by field.
- The silent handling of unknown options and of `autocommit` values other than `true`/`1`/`yes` is tracked in [cubrid-rs#107](https://github.com/cubrid-lab/cubrid-rs/issues/107); the password in `Debug` output and parse errors in [cubrid-rs#106](https://github.com/cubrid-lab/cubrid-rs/issues/106).
