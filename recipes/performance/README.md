# Performance: measured, reproducible timings

**Development-only.** This recipe depends on an unpublished `cubrid-rs` revision pinned in `Cargo.toml` ([decision 0001](../../docs/adr/0001-driver-dependency-form.md)). `cargo add cubrid-client` does not work yet.

Measures commit batching, multi-row inserts, prepared-statement reuse, a pool against connecting per operation, and one large read. Every number below comes from the command in this file and is stored raw in [`results/`](results/). Your numbers will differ: re-run the command on your own machine before you rely on them.

## Run it

You need Docker and Rust 1.85 or newer. From the repository root:

```sh
scripts/cubrid-up.sh && scripts/cubrid-wait.sh
export CUBRID_DSN='cubrid://cookbook:cookbook-local-only@127.0.0.1:33000/cookbook'

# Smoke run (what CI checks): every scenario once, small sizes, row counts only
cargo run --manifest-path recipes/performance/Cargo.toml

# Measurement: release build, CSV on stdout, summary table on stderr
cargo run --release --manifest-path recipes/performance/Cargo.toml -- --measure \
  > results.csv 2> summary.md

scripts/cubrid-down.sh
```

The smoke run prints ([`expected.txt`](expected.txt)):

```text
server version: 11.4.7.1995
insert, autocommit per row: 200 done
insert, one transaction: 200 done
insert, prepared once, one transaction: 200 done
insert, commit every 100: 200 done
insert, 50 rows per statement, one transaction: 200 done
connect, ping, close per operation: 20 done
pool get, ping, return per operation: 20 done
read all rows with one query: 1000 done
```

## Method

- **Database:** a fresh disposable container from `scripts/cubrid-up.sh` (CUBRID 11.4.7, 11.4.7.1995-f39ab8c, default configuration), on the same host as the client, over loopback TCP.
- **Data:** a two-column table (`id INT PRIMARY KEY, name VARCHAR(40)`), emptied with `DELETE` before every repetition. Inserts write 2,000 rows; connection scenarios run 200 operations; the read returns 10,000 rows.
- **Repetitions:** one warm-up (not recorded), then five recorded repetitions per scenario. The table reports the median, minimum and maximum of the five.
- **Timing:** wall-clock time of the scenario's own work only. Table setup, pool creation and loading the rows for the read are outside the timed part.
- **Build:** `--release`.

## Results

Measured 2026-12-22 on Linux x86_64 (kernel 6.18), 4 vCPU Intel Xeon @ 2.10 GHz, 15 GiB RAM, Docker 29.10.1, Rust 1.97.0, driver `f88e858`. Raw data: [`results/2026-12-22-linux-x86_64.csv`](results/2026-12-22-linux-x86_64.csv).

| Scenario (2,000 rows / 200 operations / 10,000 rows) | Median ms | Min ms | Max ms |
|---|---:|---:|---:|
| insert, autocommit per row | 5466.5 | 5071.4 | 6047.8 |
| insert, one transaction | 2853.5 | 2589.1 | 2905.6 |
| insert, prepared once, one transaction | 935.5 | 828.0 | 1034.9 |
| insert, commit every 100 | 2845.3 | 2635.5 | 3111.5 |
| insert, 50 rows per statement, one transaction | 135.5 | 129.0 | 145.1 |
| connect, ping, close per operation | 535.2 | 488.6 | 559.0 |
| pool get, ping, return per operation | 21.1 | 17.0 | 25.4 |
| read all rows with one query | 21.2 | 18.1 | 24.0 |

## What these numbers show (on this machine)

- **Autocommit per row is the slowest way to insert:** about 2.7 ms per row. Grouping the same 2,000 single-row inserts into one transaction roughly halves the time; committing every 100 rows cost about the same as one transaction here.
- **Each parameterized `client.execute` is several round trips.** At this driver revision a call with parameters prepares, executes and closes a statement on the server. Preparing once and executing the statement 2,000 times was about 3 times faster than calling `client.execute` 2,000 times in the same transaction.
- **Multi-row `INSERT` statements were the fastest:** 50 rows per statement (100 bound parameters) inserted 2,000 rows about 20 times faster than single-row inserts in one transaction.
- **Pooling avoids the connect cost:** connect, ping and close took about 2.7 ms per operation; borrowing from a pool and pinging about 0.1 ms.
- **Reading 10,000 rows with one `query`** took about 21 ms, fetching 100 rows per round trip.

Not measured: **fetch size**. It is fixed at 100 rows per fetch in the driver at this revision (`DEFAULT_FETCH_SIZE`) and cannot be configured, so there is nothing to compare. Concurrency, larger rows and network latency between client and server are not covered either; each would change these numbers.

For server-side and cross-driver benchmarks, see the organization's [cubrid-benchmark](https://github.com/cubrid-lab/cubrid-benchmark) repository. This recipe only compares ways of using the Rust driver.

## Verified with

| | |
|---|---|
| Date | 2026-12-22 |
| Driver | `cubrid-rs` revision `f88e858521361bf72849a9de1768ad156d4796d0` (`cubrid-client`, `cubrid-pool`, `cubrid-protocol` 0.1.0) |
| Server | CUBRID 11.4.7 (11.4.7.1995-f39ab8c), image `cubrid/cubrid:11.4` |
| Rust | built and run with 1.97.0; lowest that builds: 1.85 (the driver declares `rust-version = "1.85"`) |
| OS | Linux x86_64, Docker 29.10.1 |
