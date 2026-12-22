//! Prepared statements with `cubrid-client`: prepare once, run many times with
//! server-side bound parameters (quotes, NULL, binary), close, and what the
//! driver refuses: another session's statement, a wrong parameter count and an
//! empty byte string.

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

    let table = format!("cookbook_prepared_statements_{}", std::process::id());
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
    client.execute(
        &format!(
            "CREATE TABLE {table} (id INT PRIMARY KEY, name VARCHAR(40), payload BIT VARYING(64))"
        ),
        &[],
    )?;

    // Prepare once; the server returns a handle and the parameter count.
    let mut insert = client.prepare(&format!(
        "INSERT INTO {table} (id, name, payload) VALUES (?, ?, ?)"
    ))?;
    println!("prepared INSERT with {} parameters", insert.bind_count());

    // Run it many times. Values are bound on the server, so quotes and a `?`
    // inside a value need no escaping, and NULL is just Value::Null.
    let rows = [
        (1, Value::from("plain"), Value::Bytes(vec![0x01, 0x02])),
        (
            2,
            Value::from("it's 'quoted'"),
            Value::Bytes(vec![0x00, 0xff]),
        ),
        (3, Value::from("a ? is not a placeholder here"), Value::Null),
        (4, Value::Null, Value::Bytes(vec![0x7f])),
    ];
    let mut inserted = 0;
    for (id, name, data) in rows {
        inserted += insert.execute(client, &[Value::Int(id), name, data])?;
    }
    println!("executed it {inserted} times");

    // A reusable SELECT: query_with takes the owning client each time.
    let mut by_id = client.prepare(&format!("SELECT name, payload FROM {table} WHERE id = ?"))?;
    for id in 1..=4 {
        let result = by_id.query_with(client, &[Value::Int(id)])?;
        let row = result.rows.first().ok_or("no row")?;
        println!("id {id}: name={:?} payload={:?}", row[0], row[1]);
    }

    // The parameter count must match.
    match insert.execute(client, &[Value::Int(5)]) {
        Ok(n) => println!("unexpected: wrong parameter count inserted {n}"),
        Err(err) => println!("wrong parameter count refused: {err}"),
    }

    // An empty byte string is refused before it is sent: the server would store NULL.
    match insert.execute(
        client,
        &[Value::Int(5), Value::from("empty"), Value::Bytes(vec![])],
    ) {
        Ok(n) => println!("unexpected: empty bytes inserted {n}"),
        Err(err) => println!("empty byte string refused: {err}"),
    }

    // A statement belongs to the session that prepared it.
    let mut other = Client::connect_with_dsn(dsn)?;
    match by_id.query_with(&mut other, &[Value::Int(1)]) {
        Ok(_) => println!("unexpected: another session ran the statement"),
        Err(err) => println!("another session refused: {err}"),
    }
    other.close()?;

    // Close releases the server handle. Closing again is a no-op; using it fails.
    insert.close(client)?;
    insert.close(client)?;
    println!("closed INSERT twice without error");
    match insert.execute(client, &[Value::Int(6), Value::Null, Value::Null]) {
        Ok(n) => println!("unexpected: closed statement inserted {n}"),
        Err(err) => println!("closed statement refused: {err}"),
    }
    by_id.close(client)?;

    let count = client.query(&format!("SELECT COUNT(*) FROM {table}"), &[])?;
    println!("rows in table: {:?}", count.rows[0][0]);
    Ok(())
}
