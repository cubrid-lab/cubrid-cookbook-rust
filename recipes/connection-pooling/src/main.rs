//! Connection pools with `cubrid-pool`: configuration, borrowing and returning,
//! what happens when the pool is exhausted, and what happens to a connection
//! returned with an open transaction, for both the sync and the async pool.

use std::process::ExitCode;

use cubrid_client::{Client, Dsn};
use cubrid_pool::{AsyncPool, PoolConfig, PoolStatus, SyncPool};
use cubrid_protocol::value::Value;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> ExitCode {
    // Never print the DSN: it contains the password. PoolConfig derives Debug and
    // holds the DSN, so never log a PoolConfig either.
    let Ok(dsn_text) = std::env::var("CUBRID_DSN") else {
        eprintln!("set CUBRID_DSN, for example cubrid://user:password@127.0.0.1:33000/database");
        return ExitCode::FAILURE;
    };
    // Validate it here: the pool passes the DSN to the driver, whose parse errors echo it.
    let Ok(dsn) = Dsn::parse(&dsn_text) else {
        eprintln!("CUBRID_DSN is not a valid cubrid:// connection string");
        return ExitCode::FAILURE;
    };
    // A plain connection for setup, cleanup and observing.
    let mut observer = match Client::connect_with_dsn(&dsn) {
        Ok(client) => client,
        Err(err) => {
            eprintln!("connect failed: {err}");
            return ExitCode::FAILURE;
        }
    };

    let table = format!("cookbook_connection_pooling_{}", std::process::id());
    let outcome = run(&mut observer, &dsn_text, &table);

    if let Err(err) = observer.execute(&format!("DROP TABLE IF EXISTS {table}"), &[]) {
        eprintln!("cleanup failed, drop {table} by hand: {err}");
    }
    let _ = observer.close();

    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("recipe failed: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run(observer: &mut Client, dsn: &str, table: &str) -> Result<()> {
    println!("server version: {}", observer.ping()?);
    observer.execute(&format!("CREATE TABLE {table} (id INT PRIMARY KEY)"), &[])?;
    sync_pool(observer, dsn, table)?;
    let runtime = tokio::runtime::Runtime::new()?;
    runtime.block_on(async_pool(observer, dsn, table))?;
    Ok(())
}

fn sync_pool(observer: &mut Client, dsn: &str, table: &str) -> Result<()> {
    // max_size caps open sessions; min_idle sessions are opened by SyncPool::new.
    let pool = SyncPool::new(PoolConfig::new(dsn).max_size(2).min_idle(1))?;
    println!("sync pool created: {}", show(pool.status()));

    let mut a = pool.get()?;
    let b = pool.get()?;
    println!("sync: borrowed two: {}", show(pool.status()));

    // Exhausted: get() fails at once; it does not wait for a connection to come back.
    match pool.get() {
        Ok(_) => println!("unexpected: a third connection"),
        Err(err) => println!("sync: third get: {err}"),
    }

    // A borrower leaves an open transaction and drops the connection.
    a.set_auto_commit(false);
    a.execute(
        &format!("INSERT INTO {table} (id) VALUES (?)"),
        &[Value::Int(1)],
    )?;
    println!(
        "sync: borrower inserted 1 without commit; observer sees {}",
        count(observer, table)?
    );
    drop(a);
    drop(b);
    println!(
        "sync: both returned: {}; observer sees {}",
        show(pool.status()),
        count(observer, table)?
    );

    // The next borrower gets a clean session: rolled back, autocommit restored.
    let mut c = pool.get()?;
    println!(
        "sync: next borrower: autocommit {}, in transaction {}, sees {} rows",
        c.auto_commit(),
        c.in_transaction(),
        count(&mut c, table)?
    );
    drop(c);

    pool.close();
    match pool.get() {
        Ok(_) => println!("unexpected: get after close"),
        Err(err) => println!("sync: get after close: {err}"),
    }
    Ok(())
}

async fn async_pool(observer: &mut Client, dsn: &str, table: &str) -> Result<()> {
    let pool = AsyncPool::new(PoolConfig::new(dsn).max_size(2).min_idle(1)).await?;
    println!("async pool created: {}", show(pool.status().await));

    let mut a = pool.get().await?;
    let mut b = pool.get().await?;
    match pool.get().await {
        Ok(_) => println!("unexpected: a third connection"),
        Err(err) => println!("async: third get: {err}"),
    }

    // A committed write is kept.
    b.execute(
        &format!("INSERT INTO {table} (id) VALUES (?)"),
        &[Value::Int(2)],
    )
    .await?;

    // An open transaction: the async pool cannot await a rollback in Drop, so it
    // discards the session instead of reusing it; closing it rolls the work back.
    a.set_auto_commit(false);
    a.execute(
        &format!("INSERT INTO {table} (id) VALUES (?)"),
        &[Value::Int(3)],
    )
    .await?;
    drop(a);
    drop(b);
    println!(
        "async: returned one clean and one with an open transaction: {}",
        show(pool.status().await)
    );
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    println!("async: observer sees ids {:?}", ids(observer, table)?);

    let c = pool.get().await?;
    println!(
        "async: next borrower: autocommit {}, in transaction {}",
        c.auto_commit(),
        c.in_transaction()
    );
    drop(c);
    pool.close().await;
    Ok(())
}

fn show(status: PoolStatus) -> String {
    format!(
        "max {}, idle {}, active {}",
        status.max_size, status.idle_count, status.active_count
    )
}

fn count(client: &mut Client, table: &str) -> Result<i64> {
    let rows = client.query(&format!("SELECT COUNT(*) FROM {table}"), &[])?;
    match rows.rows.first().and_then(|row| row.first()) {
        Some(Value::Long(n)) => Ok(*n),
        other => Err(format!("COUNT(*) returned {other:?}").into()),
    }
}

fn ids(client: &mut Client, table: &str) -> Result<Vec<i32>> {
    let rows = client.query(&format!("SELECT id FROM {table} ORDER BY id"), &[])?;
    rows.rows
        .iter()
        .map(|row| match row.first() {
            Some(Value::Int(id)) => Ok(*id),
            other => Err(format!("id {other:?}").into()),
        })
        .collect()
}
