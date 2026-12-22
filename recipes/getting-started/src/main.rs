//! A first synchronous connection to CUBRID with `cubrid-client`.
//!
//! Reads the connection string from `CUBRID_DSN`, creates one table that only
//! this run uses, writes and reads rows, commits and rolls back while a second
//! connection observes the result, and drops the table again.

use std::process::ExitCode;

use cubrid_client::{Client, Dsn};
use cubrid_protocol::value::Value;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> ExitCode {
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

    // A name no other run uses, so parallel runs never touch each other's table.
    let table = format!("cookbook_getting_started_{}", std::process::id());

    let mut client = match Client::connect_with_dsn(&dsn) {
        Ok(client) => client,
        Err(err) => {
            // Errors from cubrid-client describe the failure, not the connection string.
            eprintln!("connect failed: {err}");
            return ExitCode::FAILURE;
        }
    };

    let outcome = run(&mut client, &dsn, &table);

    // Clean up even when the recipe failed half-way.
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

fn run(client: &mut Client, dsn: &Dsn, table: &str) -> Result<()> {
    println!("server version: {}", client.ping()?);
    println!("autocommit: {}", client.auto_commit());

    // With autocommit on, every statement is committed as soon as it succeeds.
    client.execute(
        &format!("CREATE TABLE {table} (id INT PRIMARY KEY, name VARCHAR(50))"),
        &[],
    )?;
    println!("created table");

    // `?` placeholders take `Value`s. At this driver revision they are
    // substituted into the SQL text on the client, with quotes escaped.
    let insert = format!("INSERT INTO {table} (id, name) VALUES (?, ?)");
    let inserted = client.execute(&insert, &[Value::Int(1), Value::from("Ada")])?
        + client.execute(&insert, &[Value::Int(2), Value::Null])?;
    println!("inserted {inserted} rows");

    print_rows(client, table)?;

    // A second connection shows what other sessions can see.
    let mut observer = Client::connect_with_dsn(dsn)?;

    // Turn autocommit off to group statements into one transaction.
    client.set_auto_commit(false);

    client.execute(&insert, &[Value::Int(3), Value::from("Grace")])?;
    client.commit()?;
    println!(
        "committed id 3; other session sees {} rows",
        count(&mut observer, table)?
    );

    client.execute(&insert, &[Value::Int(4), Value::from("Linus")])?;
    println!(
        "inserted id 4 without commit; this session sees {} rows, other session sees {} rows",
        count(client, table)?,
        count(&mut observer, table)?
    );
    client.rollback()?;
    println!(
        "rolled back id 4; this session sees {} rows, other session sees {} rows",
        count(client, table)?,
        count(&mut observer, table)?
    );

    observer.close()?;
    client.set_auto_commit(true);
    Ok(())
}

fn print_rows(client: &mut Client, table: &str) -> Result<()> {
    let rows = client.query(&format!("SELECT id, name FROM {table} ORDER BY id"), &[])?;
    println!("columns: {}", rows.column_names().join(", "));
    for row in &rows {
        // Each row is a Vec<Value> in column order. Handle NULL explicitly.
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
    Ok(())
}

fn count(client: &mut Client, table: &str) -> Result<i64> {
    let rows = client.query(&format!("SELECT COUNT(*) FROM {table}"), &[])?;
    match rows.rows.first().and_then(|row| row.first()) {
        Some(Value::Long(n)) => Ok(*n),
        Some(Value::Int(n)) => Ok(i64::from(*n)),
        other => Err(format!("COUNT(*) returned {other:?}").into()),
    }
}
