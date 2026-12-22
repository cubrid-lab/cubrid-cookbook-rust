//! Data types with `cubrid-client`: which CUBRID column types round-trip a
//! `Value` unchanged, and how the driver represents the ones that do not.
//!
//! Every case is run live. A case that fails is reported, not hidden, and the
//! recipe still exits successfully: the output is the evidence table.

use std::process::ExitCode;

use cubrid_client::{Client, Dsn};
use cubrid_protocol::value::Value;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// How a case writes its value.
enum Write {
    /// Through a `?` parameter, then compare what comes back with this value.
    Param(Value),
    /// As SQL text, to see how the driver represents the stored value. The
    /// second field is the `Value` that would represent it faithfully, or
    /// `None` when `Value` has no variant for it.
    Literal(&'static str, Option<Value>),
}

struct Case {
    column_type: &'static str,
    write: Write,
}

fn cases() -> Vec<Case> {
    use Write::{Literal, Param};
    let s = |text: &str| Some(Value::from(text));
    let c = |column_type, write| Case { column_type, write };
    vec![
        c("SMALLINT", Param(Value::Short(-32768))),
        c("INTEGER", Param(Value::Int(2_147_483_647))),
        c("BIGINT", Param(Value::Long(-9_223_372_036_854_775_808))),
        c("FLOAT", Param(Value::Float(1.5))),
        c("DOUBLE", Param(Value::Double(0.1))),
        c("VARCHAR(20)", Param(Value::from("plain ASCII"))),
        c("VARCHAR(20)", Param(Value::from("it's 'quoted'"))),
        c("VARCHAR(20)", Param(Value::from("한글 äöü"))),
        c("STRING", Param(Value::from(""))),
        c("CHAR(5)", Param(Value::from("ab"))),
        c(
            "BIT VARYING(64)",
            Param(Value::Bytes(vec![0x00, 0xff, 0x10])),
        ),
        c("BIT VARYING(64)", Param(Value::Bytes(vec![]))),
        c(
            "DATE",
            Param(Value::Date {
                year: 2026,
                month: 12,
                day: 22,
            }),
        ),
        c(
            "TIME",
            Param(Value::Time {
                hour: 23,
                minute: 59,
                second: 58,
            }),
        ),
        c(
            "TIMESTAMP",
            Param(Value::Timestamp {
                year: 2026,
                month: 12,
                day: 22,
                hour: 9,
                minute: 30,
                second: 0,
            }),
        ),
        c(
            "DATETIME",
            Param(Value::Datetime {
                year: 2026,
                month: 12,
                day: 22,
                hour: 9,
                minute: 30,
                second: 0,
                ms: 123,
            }),
        ),
        c(
            "NUMERIC(20,4)",
            Literal("12345678901234.5678", s("12345678901234.5678")),
        ),
        c("MONETARY", Literal("12.34", Some(Value::Double(12.34)))),
        c("ENUM('red', 'green')", Literal("'green'", s("green"))),
        c("SET(INTEGER)", Literal("{3, 1, 2}", None)),
        c("MULTISET(INTEGER)", Literal("{1, 1, 2}", None)),
        c("LIST(VARCHAR(10))", Literal("{'b', 'a'}", None)),
        c("JSON", Literal(r#"'{"a": [1, 2]}'"#, s(r#"{"a":[1,2]}"#))),
        c(
            "TIMESTAMPTZ",
            Literal("TIMESTAMPTZ'2026-12-22 09:30:00 +09:00'", None),
        ),
        c(
            "DATETIMELTZ",
            Literal("DATETIMELTZ'2026-12-22 09:30:00.123'", None),
        ),
        c("NCHAR VARYING(10)", Literal("N'abc'", s("abc"))),
        c(
            "BLOB",
            Literal("BIT_TO_BLOB(X'cafe')", Some(Value::Bytes(vec![0xca, 0xfe]))),
        ),
        c("CLOB", Literal("CHAR_TO_CLOB('long text')", s("long text"))),
    ]
}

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

    let table = format!("cookbook_data_types_{}", std::process::id());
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
    client.execute(&format!("CREATE TABLE {table} (id INT PRIMARY KEY)"), &[])?;

    for (i, case) in cases().iter().enumerate() {
        let column = format!("c{i}");
        let outcome = run_case(client, table, i as i32, &column, case);
        println!("{:<22} {outcome}", case.column_type);
    }
    Ok(())
}

fn run_case(client: &mut Client, table: &str, id: i32, column: &str, case: &Case) -> String {
    if let Err(err) = client.execute(
        &format!(
            "ALTER TABLE {table} ADD COLUMN {column} {}",
            case.column_type
        ),
        &[],
    ) {
        return format!(
            "unsupported  cannot create column: {}",
            short(&err.to_string())
        );
    }
    let insert = match &case.write {
        Write::Param(v) => client.execute(
            &format!("INSERT INTO {table} (id, {column}) VALUES (?, ?)"),
            &[Value::Int(id), v.clone()],
        ),
        Write::Literal(sql, _) => client.execute(
            &format!("INSERT INTO {table} (id, {column}) VALUES (?, {sql})"),
            &[Value::Int(id)],
        ),
    };
    if let Err(err) = insert {
        return format!("unsupported  insert failed: {}", short(&err.to_string()));
    }
    let got = match client.query(
        &format!("SELECT {column} FROM {table} WHERE id = ?"),
        &[Value::Int(id)],
    ) {
        Ok(rows) => match rows
            .rows
            .into_iter()
            .next()
            .and_then(|r| r.into_iter().next())
        {
            Some(v) => v,
            None => return "unsupported  read failed: no row".to_string(),
        },
        Err(err) => return format!("unsupported  read failed: {}", short(&err.to_string())),
    };
    match &case.write {
        Write::Param(sent) if *sent == got => format!("verified     {}", show(&got)),
        Write::Param(sent) => format!("differs      sent {} got {}", show(sent), show(&got)),
        Write::Literal(_, Some(want)) if *want == got => format!("represented  {}", show(&got)),
        Write::Literal(_, Some(want)) => {
            format!("wrong value  expected {} got {}", show(want), show(&got))
        }
        Write::Literal(_, None) => format!("no variant   got {}", show(&got)),
    }
}

/// Debug output, except long byte strings, whose length depends on the server
/// (a LOB locator contains a file path).
fn show(value: &Value) -> String {
    match value {
        Value::Bytes(b) if b.len() > 16 => "Bytes(<more than 16 bytes>)".to_string(),
        other => format!("{other:?}"),
    }
}

/// Server messages can be long; keep the first line, capped.
fn short(message: &str) -> String {
    let line = message.lines().next().unwrap_or_default();
    line.chars().take(90).collect()
}
