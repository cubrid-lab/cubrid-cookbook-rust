//! BLOB and CLOB with `cubrid-client`.
//!
//! At the pinned driver revision there is no LOB API: reading a BLOB or CLOB
//! column returns the server's LOB locator, not the data. This recipe shows that
//! live, then shows the route that does work through the public API: write
//! through a `?` parameter and read with the SQL conversion functions
//! `BLOB_TO_BIT` and `CLOB_TO_CHAR`, which return ordinary `Bytes` and `String`.

use std::process::ExitCode;

use cubrid_client::{Client, Dsn};
use cubrid_protocol::value::Value;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const BLOB_BYTES: usize = 200_000;
const CLOB_REPEAT: usize = 20_000;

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
    let mut client = match Client::connect_with_dsn(&dsn) {
        Ok(client) => client,
        Err(err) => {
            eprintln!("connect failed: {err}");
            return ExitCode::FAILURE;
        }
    };

    let table = format!("cookbook_lob_{}", std::process::id());
    let outcome = run(&mut client, &table);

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

fn run(client: &mut Client, table: &str) -> Result<()> {
    println!("server version: {}", client.ping()?);
    client.execute(
        &format!("CREATE TABLE {table} (id INT PRIMARY KEY, doc BLOB, note CLOB)"),
        &[],
    )?;

    let data: Vec<u8> = (0..BLOB_BYTES).map(|i| (i % 251) as u8).collect();
    let text = "가나다 abc ".repeat(CLOB_REPEAT);

    // Writing: a Bytes or String parameter is converted to BLOB or CLOB by the server.
    let n = client.execute(
        &format!("INSERT INTO {table} (id, doc, note) VALUES (?, ?, ?)"),
        &[
            Value::Int(1),
            Value::Bytes(data.clone()),
            Value::from(text.clone()),
        ],
    )?;
    println!(
        "insert: {n} row with a {} byte BLOB and a {} character CLOB",
        data.len(),
        text.chars().count()
    );

    // Reading the columns directly: the driver returns the LOB locator, not the content.
    let rows = client.query(
        &format!("SELECT doc, note FROM {table} WHERE id = ?"),
        &[Value::Int(1)],
    )?;
    let row = rows.rows.first().ok_or("no row")?;
    println!(
        "direct read: BLOB is the content: {}, CLOB is the content: {}",
        row[0] == Value::Bytes(data.clone()),
        row[1] == Value::from(text.clone())
    );
    println!(
        "direct read: BLOB comes back as {}, CLOB comes back as {}",
        kind(&row[0]),
        kind(&row[1])
    );

    // Reading through SQL conversion functions returns the content.
    let rows = client.query(
        &format!("SELECT BLOB_TO_BIT(doc), CLOB_TO_CHAR(note) FROM {table} WHERE id = ?"),
        &[Value::Int(1)],
    )?;
    let row = rows.rows.first().ok_or("no row")?;
    match (&row[0], &row[1]) {
        (Value::Bytes(got_data), Value::String(got_text)) => {
            println!(
                "BLOB_TO_BIT: {} bytes, equal to what was written: {}",
                got_data.len(),
                *got_data == data
            );
            println!(
                "CLOB_TO_CHAR: {} characters, equal to what was written: {}",
                got_text.chars().count(),
                *got_text == text
            );
            if *got_data != data || *got_text != text {
                return Err("converted read did not return the written content".into());
            }
        }
        other => return Err(format!("unexpected values {other:?}").into()),
    }

    // A NULL LOB stays NULL through the conversion.
    client.execute(
        &format!("INSERT INTO {table} (id) VALUES (?)"),
        &[Value::Int(2)],
    )?;
    let rows = client.query(
        &format!("SELECT BLOB_TO_BIT(doc), CLOB_TO_CHAR(note) FROM {table} WHERE id = ?"),
        &[Value::Int(2)],
    )?;
    let row = rows.rows.first().ok_or("no row")?;
    println!("NULL LOB: {} and {}", kind(&row[0]), kind(&row[1]));
    Ok(())
}

fn kind(value: &Value) -> &'static str {
    match value {
        Value::Null => "Null",
        Value::Bytes(_) => "Bytes",
        Value::String(_) => "String",
        _ => "another variant",
    }
}
