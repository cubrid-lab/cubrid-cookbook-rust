//! Measured, reproducible timings with `cubrid-client` and `cubrid-pool`.
//!
//! `cargo run` runs every scenario once with small sizes and prints only what
//! is deterministic (row counts), so CI can check that the scenarios work.
//! `cargo run --release -- --measure` runs the full method and writes one CSV
//! line per repetition to standard output; the README's numbers come from it.

use std::process::ExitCode;
use std::time::Instant;

use cubrid_client::{Client, Dsn};
use cubrid_pool::{PoolConfig, SyncPool};
use cubrid_protocol::value::Value;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

struct Plan {
    rows: i32,
    connections: usize,
    read_rows: i32,
    warmups: usize,
    repetitions: usize,
}

const SMOKE: Plan = Plan {
    rows: 200,
    connections: 20,
    read_rows: 1000,
    warmups: 0,
    repetitions: 1,
};
const MEASURE: Plan = Plan {
    rows: 2000,
    connections: 200,
    read_rows: 10_000,
    warmups: 1,
    repetitions: 5,
};

fn main() -> ExitCode {
    let measure = std::env::args().any(|a| a == "--measure");
    // Never print the DSN: it contains the password.
    let Ok(dsn_text) = std::env::var("CUBRID_DSN") else {
        eprintln!("set CUBRID_DSN, for example cubrid://user:password@127.0.0.1:33000/database");
        return ExitCode::FAILURE;
    };
    let Ok(dsn) = Dsn::parse(&dsn_text) else {
        eprintln!("CUBRID_DSN is not a valid cubrid:// connection string");
        return ExitCode::FAILURE;
    };
    let mut client = match Client::connect_with_dsn(&dsn) {
        Ok(client) => client,
        Err(err) => {
            eprintln!("connect failed: {err}");
            return ExitCode::FAILURE;
        }
    };
    let table = format!("cookbook_performance_{}", std::process::id());
    let outcome = run(
        &mut client,
        &dsn,
        &dsn_text,
        &table,
        if measure { &MEASURE } else { &SMOKE },
        measure,
    );

    client.set_auto_commit(true);
    if let Err(err) = client.execute(&format!("DROP TABLE IF EXISTS {table}"), &[]) {
        eprintln!("cleanup failed, drop {table} by hand: {err}");
    }
    let _ = client.close();
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("recipe failed: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run(
    client: &mut Client,
    dsn: &Dsn,
    dsn_text: &str,
    table: &str,
    plan: &Plan,
    measure: bool,
) -> Result<()> {
    let version = client.ping()?;
    if measure {
        println!("scenario,repetition,units,elapsed_ms");
    } else {
        println!("server version: {version}");
    }
    client.execute(
        &format!("CREATE TABLE {table} (id INT PRIMARY KEY, name VARCHAR(40))"),
        &[],
    )?;

    // Each scenario times only its own work and returns (units, milliseconds).
    type Scenario<'a> = (&'a str, Box<dyn Fn(&mut Client) -> Result<(i64, f64)> + 'a>);
    let scenarios: Vec<Scenario> = vec![
        (
            "insert, autocommit per row",
            Box::new(|c| timed(|| insert_rows(c, table, plan.rows, 1, None))),
        ),
        (
            "insert, one transaction",
            Box::new(|c| timed(|| insert_rows(c, table, plan.rows, 1, Some(plan.rows)))),
        ),
        (
            "insert, prepared once, one transaction",
            Box::new(|c| timed(|| insert_prepared(c, table, plan.rows))),
        ),
        (
            "insert, commit every 100",
            Box::new(|c| timed(|| insert_rows(c, table, plan.rows, 1, Some(100)))),
        ),
        (
            "insert, 50 rows per statement, one transaction",
            Box::new(|c| timed(|| insert_rows(c, table, plan.rows, 50, Some(plan.rows)))),
        ),
        (
            "connect, ping, close per operation",
            Box::new(|_| timed(|| connect_per_operation(dsn, plan.connections))),
        ),
        (
            "pool get, ping, return per operation",
            Box::new(|_| pooled(dsn_text, plan.connections)),
        ),
        (
            "read all rows with one query",
            Box::new(|c| read_all(c, table, plan.read_rows)),
        ),
    ];

    for (name, scenario) in &scenarios {
        let mut samples = Vec::new();
        for rep in 0..plan.warmups + plan.repetitions {
            client.execute(&format!("DELETE FROM {table}"), &[])?;
            let (units, ms) = scenario(client)?;
            if measure {
                if rep >= plan.warmups {
                    println!("\"{name}\",{},{units},{ms:.1}", rep - plan.warmups + 1);
                    samples.push(ms);
                }
            } else {
                println!("{name}: {units} done");
            }
        }
        if measure {
            // A summary for the README, on standard error so the CSV stays clean.
            samples.sort_by(f64::total_cmp);
            let median = samples[samples.len() / 2];
            eprintln!(
                "| {name} | {median:.1} | {:.1} | {:.1} |",
                samples[0],
                samples[samples.len() - 1]
            );
        }
    }
    Ok(())
}

/// Insert `rows` rows, `per_statement` per INSERT, committing every `commit_every`
/// rows (None = autocommit). Returns the number of rows in the table afterwards.
fn insert_rows(
    c: &mut Client,
    table: &str,
    rows: i32,
    per_statement: i32,
    commit_every: Option<i32>,
) -> Result<i64> {
    c.set_auto_commit(commit_every.is_none());
    let placeholders = vec!["(?, ?)"; per_statement as usize].join(", ");
    let sql = format!("INSERT INTO {table} (id, name) VALUES {placeholders}");
    let mut since_commit = 0;
    let mut id = 0;
    while id < rows {
        let mut params = Vec::with_capacity(2 * per_statement as usize);
        for _ in 0..per_statement {
            id += 1;
            params.push(Value::Int(id));
            params.push(Value::from(format!("row {id}")));
        }
        c.execute(&sql, &params)?;
        since_commit += per_statement;
        if let Some(every) = commit_every {
            if since_commit >= every {
                c.commit()?;
                since_commit = 0;
            }
        }
    }
    if commit_every.is_some() && since_commit > 0 {
        c.commit()?;
    }
    c.set_auto_commit(true);
    count(c, table)
}

/// One prepared INSERT executed for every row, in one transaction.
fn insert_prepared(c: &mut Client, table: &str, rows: i32) -> Result<i64> {
    c.set_auto_commit(false);
    let mut stmt = c.prepare(&format!("INSERT INTO {table} (id, name) VALUES (?, ?)"))?;
    for id in 1..=rows {
        stmt.execute(c, &[Value::Int(id), Value::from(format!("row {id}"))])?;
    }
    stmt.close(c)?;
    c.commit()?;
    c.set_auto_commit(true);
    count(c, table)
}

fn connect_per_operation(dsn: &Dsn, n: usize) -> Result<i64> {
    for _ in 0..n {
        let mut c = Client::connect_with_dsn(dsn)?;
        c.ping()?;
        c.close()?;
    }
    Ok(n as i64)
}

/// The pool is created (and its one session opened) before timing starts.
fn pooled(dsn: &str, n: usize) -> Result<(i64, f64)> {
    let pool = SyncPool::new(PoolConfig::new(dsn).max_size(1).min_idle(1))?;
    let result = timed(|| {
        for _ in 0..n {
            let mut c = pool.get()?;
            c.ping()?;
        }
        Ok(n as i64)
    });
    pool.close();
    result
}

/// The rows are inserted before timing starts; only the query is timed.
fn read_all(c: &mut Client, table: &str, rows: i32) -> Result<(i64, f64)> {
    insert_rows(c, table, rows, 50, Some(rows))?;
    timed(|| {
        Ok(
            c.query(&format!("SELECT id, name FROM {table} ORDER BY id"), &[])?
                .len() as i64,
        )
    })
}

fn timed(work: impl FnOnce() -> Result<i64>) -> Result<(i64, f64)> {
    let start = Instant::now();
    let units = work()?;
    Ok((units, start.elapsed().as_secs_f64() * 1000.0))
}

fn count(c: &mut Client, table: &str) -> Result<i64> {
    let rows = c.query(&format!("SELECT COUNT(*) FROM {table}"), &[])?;
    match rows.rows.first().and_then(|r| r.first()) {
        Some(Value::Long(n)) => Ok(*n),
        other => Err(format!("COUNT(*) returned {other:?}").into()),
    }
}
