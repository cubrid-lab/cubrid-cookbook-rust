//! The async Tokio client: the same scenario as the getting-started recipe
//! (same output lines), then what a timeout does to the session.

use std::process::ExitCode;
use std::time::Duration;

use cubrid_protocol::value::Value;
use cubrid_tokio::{Client, Dsn};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[tokio::main]
async fn main() -> ExitCode {
    // Never print the DSN: it contains the password.
    let Ok(dsn_text) = std::env::var("CUBRID_DSN") else {
        eprintln!("set CUBRID_DSN, for example cubrid://user:password@127.0.0.1:33000/database");
        return ExitCode::FAILURE;
    };
    // Dsn::parse echoes the input in its error message, so report a fixed message instead.
    let Ok(dsn) = Dsn::parse(&dsn_text) else {
        eprintln!("CUBRID_DSN is not a valid cubrid:// connection string");
        return ExitCode::FAILURE;
    };
    let mut client = match Client::connect_with_dsn(&dsn).await {
        Ok(client) => client,
        Err(err) => {
            eprintln!("connect failed: {err}");
            return ExitCode::FAILURE;
        }
    };

    let table = format!("cookbook_async_tokio_{}", std::process::id());
    let outcome = match same_as_sync(&mut client, &dsn, &table).await {
        Ok(()) => timeouts(&dsn).await,
        Err(err) => Err(err),
    };

    client.set_auto_commit(true);
    if let Err(err) = client
        .execute(&format!("DROP TABLE IF EXISTS {table}"), &[])
        .await
    {
        eprintln!("cleanup failed, drop {table} by hand: {err}");
    }
    let _ = client.close().await;

    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("recipe failed: {err}");
            ExitCode::FAILURE
        }
    }
}

/// The getting-started scenario, line for line, with `.await`.
async fn same_as_sync(client: &mut Client, dsn: &Dsn, table: &str) -> Result<()> {
    println!("server version: {}", client.ping().await?);
    println!("autocommit: {}", client.auto_commit());

    client
        .execute(
            &format!("CREATE TABLE {table} (id INT PRIMARY KEY, name VARCHAR(50))"),
            &[],
        )
        .await?;
    println!("created table");

    let insert = format!("INSERT INTO {table} (id, name) VALUES (?, ?)");
    let inserted = client
        .execute(&insert, &[Value::Int(1), Value::from("Ada")])
        .await?
        + client
            .execute(&insert, &[Value::Int(2), Value::Null])
            .await?;
    println!("inserted {inserted} rows");

    let rows = client
        .query(&format!("SELECT id, name FROM {table} ORDER BY id"), &[])
        .await?;
    println!("columns: {}", rows.column_names().join(", "));
    for row in &rows {
        let id = match &row[0] {
            Value::Int(id) => id.to_string(),
            other => format!("unexpected {other:?}"),
        };
        let name = match &row[1] {
            Value::String(name) => name.clone(),
            Value::Null => "NULL".to_string(),
            other => format!("unexpected {other:?}"),
        };
        println!("row: id={id} name={name}");
    }

    let mut observer = Client::connect_with_dsn(dsn).await?;
    client.set_auto_commit(false);

    client
        .execute(&insert, &[Value::Int(3), Value::from("Grace")])
        .await?;
    client.commit().await?;
    println!(
        "committed id 3; other session sees {} rows",
        count(&mut observer, table).await?
    );

    client
        .execute(&insert, &[Value::Int(4), Value::from("Linus")])
        .await?;
    println!(
        "inserted id 4 without commit; this session sees {} rows, other session sees {} rows",
        count(client, table).await?,
        count(&mut observer, table).await?
    );
    client.rollback().await?;
    println!(
        "rolled back id 4; this session sees {} rows, other session sees {} rows",
        count(client, table).await?,
        count(&mut observer, table).await?
    );

    observer.close().await?;
    client.set_auto_commit(true);
    Ok(())
}

/// What happens to a session when a request takes too long.
async fn timeouts(dsn: &Dsn) -> Result<()> {
    // 1. tokio::time::timeout drops the request future part-way. The driver then
    //    retires the session: the client is closed and cannot be used again.
    let mut c = Client::connect_with_dsn(dsn).await?;
    match tokio::time::timeout(Duration::from_millis(500), c.query("SELECT SLEEP(2)", &[])).await {
        Ok(_) => println!("unexpected: SLEEP(2) finished within 500 ms"),
        Err(_) => println!("tokio timeout: the query was cancelled after 500 ms"),
    }
    println!("after the timeout: client closed = {}", c.is_closed());
    match c.ping().await {
        Ok(_) => println!("unexpected: the retired client still answers"),
        Err(err) => println!("next call on that client: {err}"),
    }

    // 2. The DSN `timeout` (seconds) bounds each request inside the driver and
    //    also retires the session. Connect a fresh client for any further work.
    let mut short = dsn.clone();
    short.timeout = Duration::from_secs(1);
    let mut c = Client::connect_with_dsn(&short).await?;
    match c.query("SELECT SLEEP(2)", &[]).await {
        Ok(_) => println!("unexpected: SLEEP(2) finished within the 1 s deadline"),
        Err(err) => println!("DSN timeout of 1 s: {err}"),
    }
    println!("after the deadline: client closed = {}", c.is_closed());

    let mut fresh = Client::connect_with_dsn(dsn).await?;
    println!("a new client works: {}", fresh.ping().await.is_ok());
    fresh.close().await?;
    Ok(())
}

async fn count(client: &mut Client, table: &str) -> Result<i64> {
    let rows = client
        .query(&format!("SELECT COUNT(*) FROM {table}"), &[])
        .await?;
    match rows.rows.first().and_then(|row| row.first()) {
        Some(Value::Long(n)) => Ok(*n),
        other => Err(format!("COUNT(*) returned {other:?}").into()),
    }
}
