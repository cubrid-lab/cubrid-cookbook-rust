//! Synchronous queries with `cubrid-client`: `query` versus `execute`, rows and
//! columns, converting `Value`s with explicit errors, NULL, an empty result and a
//! result larger than one fetch.

use std::process::ExitCode;

use cubrid_client::{Client, Dsn, QueryResult};
use cubrid_protocol::value::Value;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Rows inserted for the large-result step: more than the driver fetches per round trip.
const LARGE_ROWS: i32 = 2500;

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

    let table = format!("cookbook_sync_queries_{}", std::process::id());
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

    // execute: statements whose result is a count, such as DDL and DML.
    client.execute(
        &format!("CREATE TABLE {table} (id INT PRIMARY KEY, name VARCHAR(40) NOT NULL, score INT)"),
        &[],
    )?;
    let insert = format!("INSERT INTO {table} (id, name, score) VALUES (?, ?, ?)");
    let mut inserted = 0;
    for (id, name, score) in [
        (1, "Ada", Some(90)),
        (2, "Grace", None),
        (3, "Linus", Some(75)),
    ] {
        let score = score.map_or(Value::Null, Value::Int);
        inserted += client.execute(&insert, &[Value::Int(id), Value::from(name), score])?;
    }
    println!("execute INSERT: {inserted} rows affected");

    let updated = client.execute(
        &format!("UPDATE {table} SET score = score + 1 WHERE score IS NOT NULL"),
        &[],
    )?;
    println!("execute UPDATE: {updated} rows affected (the NULL score is not updated)");

    // execute on a SELECT gives only the number of matching rows, not the rows.
    let counted = client.execute(&format!("SELECT id FROM {table}"), &[])?;
    println!("execute SELECT: returns {counted}, the row count, and no rows");

    // query: statements that return rows.
    let rows = client.query(
        &format!("SELECT id, name, score FROM {table} ORDER BY id"),
        &[],
    )?;
    print_columns(&rows);
    let id_col = column_index(&rows, "id")?;
    let name_col = column_index(&rows, "name")?;
    let score_col = column_index(&rows, "score")?;
    for row in &rows {
        let id = to_i32(&row[id_col], "id")?;
        let name = to_string(&row[name_col], "name")?;
        // A nullable column becomes Option<T>; NULL is not an error.
        let score = to_opt_i32(&row[score_col], "score")?;
        let score = score.map_or("NULL".to_string(), |s| s.to_string());
        println!("row: id={id} name={name} score={score}");
    }

    // Converting to the wrong type is an error you handle, not a panic.
    match to_i32(&rows.rows[0][name_col], "name") {
        Ok(v) => println!("unexpected conversion: {v}"),
        Err(err) => println!("conversion error: {err}"),
    }
    // A NULL in a column you treat as required is an error too.
    match to_i32(&rows.rows[1][score_col], "score") {
        Ok(v) => println!("unexpected conversion: {v}"),
        Err(err) => println!("conversion error: {err}"),
    }

    // An empty result still has its columns.
    let empty = client.query(
        &format!("SELECT id, name FROM {table} WHERE id < ?"),
        &[Value::Int(0)],
    )?;
    println!(
        "empty result: {} rows, is_empty={}, columns: {}",
        empty.len(),
        empty.is_empty(),
        empty.column_names().join(", ")
    );

    // Aggregates: check the type you get back rather than assuming it.
    let agg = client.query(
        &format!("SELECT COUNT(*), SUM(id), AVG(score) FROM {table}"),
        &[],
    )?;
    let kinds: Vec<&str> = agg.rows[0].iter().map(kind).collect();
    println!(
        "COUNT(*), SUM(id), AVG(score) come back as: {}",
        kinds.join(", ")
    );

    // A large result: query() returns every row, fetching in several round trips.
    client.execute(&format!("DELETE FROM {table}"), &[])?;
    client.set_auto_commit(false);
    for id in 1..=LARGE_ROWS {
        client.execute(
            &insert,
            &[
                Value::Int(id),
                Value::from(format!("row {id}")),
                Value::Null,
            ],
        )?;
    }
    client.commit()?;
    client.set_auto_commit(true);
    let all = client.query(&format!("SELECT id FROM {table} ORDER BY id"), &[])?;
    let mut sum: i64 = 0;
    for row in &all {
        sum += i64::from(to_i32(&row[0], "id")?);
    }
    let expected: i64 = (1..=i64::from(LARGE_ROWS)).sum();
    println!(
        "large result: {} rows, server total {}, sum of ids {} (expected {})",
        all.len(),
        all.total_count,
        sum,
        expected
    );
    if all.len() != LARGE_ROWS as usize || sum != expected {
        return Err("large result is incomplete".into());
    }
    Ok(())
}

fn print_columns(rows: &QueryResult) {
    for col in &rows.columns {
        println!("column: {} {:?}", col.name, col.column_type);
    }
}

fn column_index(rows: &QueryResult, name: &str) -> Result<usize> {
    rows.columns
        .iter()
        .position(|c| c.name.eq_ignore_ascii_case(name))
        .ok_or_else(|| format!("no column named {name}").into())
}

fn to_i32(value: &Value, column: &str) -> Result<i32> {
    match value {
        Value::Int(v) => Ok(*v),
        Value::Short(v) => Ok(i32::from(*v)),
        Value::Null => Err(format!("column {column}: NULL where a value is required").into()),
        other => Err(format!("column {column}: expected an integer, got {}", kind(other)).into()),
    }
}

fn to_opt_i32(value: &Value, column: &str) -> Result<Option<i32>> {
    match value {
        Value::Null => Ok(None),
        other => to_i32(other, column).map(Some),
    }
}

fn to_string(value: &Value, column: &str) -> Result<String> {
    match value {
        Value::String(v) => Ok(v.clone()),
        Value::Null => Err(format!("column {column}: NULL where a value is required").into()),
        other => Err(format!("column {column}: expected a string, got {}", kind(other)).into()),
    }
}

fn kind(value: &Value) -> &'static str {
    match value {
        Value::Null => "Null",
        Value::Bool(_) => "Bool",
        Value::Short(_) => "Short",
        Value::Int(_) => "Int",
        Value::Long(_) => "Long",
        Value::Float(_) => "Float",
        Value::Double(_) => "Double",
        Value::String(_) => "String",
        Value::Bytes(_) => "Bytes",
        _ => "another variant",
    }
}
