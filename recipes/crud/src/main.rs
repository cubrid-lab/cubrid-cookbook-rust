//! CRUD with `cubrid-client`: create a table, insert, select, update and delete,
//! with affected-row counts and the generated id read on the inserting session.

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
    let mut client = match Client::connect_with_dsn(&dsn) {
        Ok(client) => client,
        Err(err) => {
            eprintln!("connect failed: {err}");
            return ExitCode::FAILURE;
        }
    };

    // The only table this recipe touches; cleanup drops exactly this name.
    let table = format!("cookbook_crud_{}", std::process::id());
    let outcome = run(&mut client, &dsn, &table);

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

    // Create
    client.execute(
        &format!(
            "CREATE TABLE {table} (
                id INT AUTO_INCREMENT PRIMARY KEY,
                title VARCHAR(100) NOT NULL,
                done SMALLINT DEFAULT 0 NOT NULL
            )"
        ),
        &[],
    )?;
    println!("create: table ready");

    // Insert one row, then read the generated id on the same session.
    let insert = format!("INSERT INTO {table} (title) VALUES (?)");
    let n = client.execute(&insert, &[Value::from("write the recipe")])?;
    let first_id = client.last_insert_id()?;
    println!("insert: {n} row, generated id {first_id}");

    // An insert on another session does not change this session's last id.
    let mut other = Client::connect_with_dsn(dsn)?;
    other.execute(&insert, &[Value::from("inserted by another session")])?;
    let other_id = other.last_insert_id()?;
    other.close()?;
    println!(
        "other session inserted id {other_id}; this session's last id is still {}",
        client.last_insert_id()?
    );

    let n = client.execute(&insert, &[Value::from("review it")])?;
    println!("insert: {n} row, generated id {}", client.last_insert_id()?);

    // A single INSERT with several rows reports all of them.
    let n = client.execute(
        &format!("INSERT INTO {table} (title) VALUES (?), (?), (?)"),
        &[
            Value::from("ship it"),
            Value::from("it's done"),
            Value::from("tell people"),
        ],
    )?;
    println!(
        "insert: {n} rows in one statement, last id reports {}",
        client.last_insert_id()?
    );

    // Read
    print_rows(client, table, "select")?;

    // Update: the count is the number of rows matched by WHERE.
    let n = client.execute(
        &format!("UPDATE {table} SET done = 1 WHERE id <= ?"),
        &[Value::Int(2)],
    )?;
    println!("update: {n} rows affected");
    let n = client.execute(
        &format!("UPDATE {table} SET done = 1 WHERE id = ?"),
        &[Value::Int(999)],
    )?;
    println!("update of a missing id: {n} rows affected");

    // Delete
    let n = client.execute(
        &format!("DELETE FROM {table} WHERE done = ?"),
        &[Value::Int(1)],
    )?;
    println!("delete: {n} rows affected");

    print_rows(client, table, "after delete")?;
    Ok(())
}

fn print_rows(client: &mut Client, table: &str, label: &str) -> Result<()> {
    let rows = client.query(
        &format!("SELECT id, title, done FROM {table} ORDER BY id"),
        &[],
    )?;
    println!("{label}: {} rows", rows.len());
    for row in &rows {
        let (Value::Int(id), Value::String(title), Value::Short(done)) =
            (&row[0], &row[1], &row[2])
        else {
            return Err(format!("unexpected row {row:?}").into());
        };
        println!("  id={id} done={done} title={title}");
    }
    Ok(())
}
