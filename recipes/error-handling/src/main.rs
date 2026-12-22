//! Error handling with `cubrid-client`: every error class produced by a live
//! scenario, a classifier that matches on the driver's variants, and a retry
//! rule that never replays a write whose outcome is unknown.

use std::io::ErrorKind;
use std::process::ExitCode;
use std::time::Duration;

use cubrid_client::{Client, Dsn, Error};
use cubrid_protocol::value::Value;
use cubrid_protocol::ProtocolError;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// What the caller can do about an error.
enum Class {
    /// The server rejected the statement or the login. Retrying the same thing fails the same way.
    Server(i32),
    /// The driver refused the request before sending it (bad parameters, bad DSN).
    Rejected,
    /// The network or a deadline failed. The session is gone; the last request's outcome is unknown.
    Transport(ErrorKind),
    /// The client is closed (for example retired after a timeout). Connect again.
    Closed,
    /// Anything else, such as an unsupported data type in a result.
    Other,
}

impl std::fmt::Display for Class {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Class::Server(code) => write!(f, "server error {code}"),
            Class::Rejected => write!(f, "rejected by the driver"),
            Class::Transport(kind) => write!(f, "transport ({kind:?})"),
            Class::Closed => write!(f, "client closed"),
            Class::Other => write!(f, "other"),
        }
    }
}

fn classify(err: &Error) -> Class {
    match err {
        // Statement errors arrive as Protocol(ServerError); a broker rejection as Error::ServerError.
        Error::ServerError { code, .. }
        | Error::Protocol(ProtocolError::ServerError { code, .. }) => Class::Server(*code),
        Error::Protocol(ProtocolError::AuthenticationFailed(_)) => Class::Server(0),
        Error::InvalidDsn(_)
        | Error::Protocol(ProtocolError::InvalidDsn(_))
        | Error::Protocol(ProtocolError::InvalidPacket(_)) => Class::Rejected,
        Error::Io(io) | Error::Protocol(ProtocolError::Io(io)) => Class::Transport(io.kind()),
        Error::Protocol(ProtocolError::UnexpectedEof { .. }) => {
            Class::Transport(ErrorKind::UnexpectedEof)
        }
        Error::ConnectionClosed | Error::Protocol(ProtocolError::ConnectionClosed) => Class::Closed,
        _ => Class::Other,
    }
}

/// A short, safe description: no connection string, no server internals.
fn describe(err: &Error) -> String {
    match err {
        // A DSN error can quote the connection string, password included.
        Error::InvalidDsn(_) | Error::Protocol(ProtocolError::InvalidDsn(_)) => {
            "invalid connection string (message withheld)".to_string()
        }
        Error::ServerError { message, .. }
        | Error::Protocol(ProtocolError::ServerError { message, .. }) => {
            // Keep the first sentence; later text can name indexes, OIDs or host names.
            let first = message.lines().next().unwrap_or_default();
            let sentence = first.split(". ").next().unwrap_or(first).trim();
            format!("{}.", sentence.trim_end_matches('.'))
        }
        other => other.to_string(),
    }
}

fn report(label: &str, err: &Error) {
    println!("{label}: {} - {}", classify(err), describe(err));
}

fn main() -> ExitCode {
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
            eprintln!("connect failed: {} - {}", classify(&err), describe(&err));
            return ExitCode::FAILURE;
        }
    };

    let table = format!("cookbook_error_handling_{}", std::process::id());
    let outcome = run(&mut client, &dsn, &table);

    client.set_auto_commit(true);
    if let Err(err) = client.execute(&format!("DROP TABLE IF EXISTS {table}"), &[]) {
        eprintln!("cleanup failed, drop {table} by hand: {}", describe(&err));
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
        &format!("CREATE TABLE {table} (id INT PRIMARY KEY, name VARCHAR(5) NOT NULL)"),
        &[],
    )?;
    let insert = format!("INSERT INTO {table} (id, name) VALUES (?, ?)");
    client.execute(&insert, &[Value::Int(1), Value::from("a")])?;

    // Connection errors.
    if let Err(err) = Client::connect("cubrid://user:secret@127.0.0.1:notaport/db") {
        report("malformed connection string", &err);
    }
    let mut refused = dsn.clone();
    refused.port = 1;
    if let Err(err) = Client::connect_with_dsn(&refused) {
        report("nothing listening on the port", &err);
    }
    let mut wrong_password = dsn.clone();
    wrong_password.password = "not-the-password".to_string();
    if let Err(err) = Client::connect_with_dsn(&wrong_password) {
        report("wrong password", &err);
    }
    let mut no_db = dsn.clone();
    no_db.database = "cookbook_no_such_db".to_string();
    if let Err(err) = Client::connect_with_dsn(&no_db) {
        // The message names the server's host, so print only the class.
        println!("unknown database: {}", classify(&err));
    }

    // Statement errors from the server.
    for (label, result) in [
        (
            "duplicate key",
            client.execute(&insert, &[Value::Int(1), Value::from("b")]),
        ),
        (
            "NULL in a NOT NULL column",
            client.execute(&insert, &[Value::Int(2), Value::Null]),
        ),
        (
            "syntax error",
            client.execute(&format!("INSERT INTO {table} VALUES"), &[]),
        ),
        (
            "unknown table",
            client.execute("SELECT * FROM cookbook_error_handling_no_such_table", &[]),
        ),
    ] {
        if let Err(err) = result {
            report(label, &err);
        }
    }

    // Refused by the driver before anything is sent.
    if let Err(err) = client.execute(&insert, &[Value::Int(3)]) {
        report("wrong parameter count", &err);
    }

    // A server error leaves the session usable.
    println!(
        "after those errors the session still works: {}",
        client.ping().is_ok()
    );

    // A write whose outcome is unknown. A 1 s deadline cuts the request short while
    // the server is still working on it; the session is retired.
    let mut short = dsn.clone();
    short.timeout = Duration::from_secs(1);
    let mut writer = Client::connect_with_dsn(&short)?;
    let slow_insert = format!(
        "INSERT INTO {table} (id, name) SELECT 100, 'slow' FROM {table} WHERE id = 1 AND SLEEP(2) = 0"
    );
    match writer.execute(&slow_insert, &[]) {
        Ok(n) => println!("unexpected: slow insert finished, {n} row"),
        Err(err) => report("slow insert past the deadline", &err),
    }
    if let Err(err) = writer.ping() {
        report("same client afterwards", &err);
    }

    // Do not replay it. Find out what happened, on a new connection, once the server is done.
    std::thread::sleep(Duration::from_secs(3));
    let rows = client.query(
        &format!("SELECT COUNT(*) FROM {table} WHERE id = ?"),
        &[Value::Int(100)],
    )?;
    println!(
        "checked afterwards: the timed-out insert committed {:?} row",
        rows.rows[0][0]
    );

    // Reads are safe to retry on a new connection.
    let mut reader = Client::connect_with_dsn(&short)?;
    let count = read_with_one_retry(&mut reader, dsn, table)?;
    println!("read retried on a fresh connection: {count} rows");
    Ok(())
}

/// Retry a read once, on a new connection, when the session was lost. Never do this for a write.
fn read_with_one_retry(client: &mut Client, dsn: &Dsn, table: &str) -> Result<i64> {
    let sql = format!("SELECT COUNT(*) FROM {table} WHERE SLEEP(?) = 0");
    // The first attempt sleeps past the 1 s deadline; the retry does not sleep.
    let first = client.query(&sql, &[Value::Int(2)]);
    let rows = match first {
        Ok(rows) => rows,
        Err(err) if matches!(classify(&err), Class::Transport(_) | Class::Closed) => {
            report("read lost its session", &err);
            let mut fresh = Client::connect_with_dsn(dsn)?;
            fresh.query(&sql, &[Value::Int(0)])?
        }
        Err(err) => return Err(err.into()),
    };
    match rows.rows.first().and_then(|r| r.first()) {
        Some(Value::Long(n)) => Ok(*n),
        other => Err(format!("COUNT(*) returned {other:?}").into()),
    }
}
