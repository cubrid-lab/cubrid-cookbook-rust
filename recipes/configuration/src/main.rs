//! Configuration with `cubrid-client`: the DSN and its options as the driver
//! accepts them at the pinned revision, building the connection from separate
//! environment variables, and printing configuration without the password.

use std::process::ExitCode;
use std::time::Duration;

use cubrid_client::{Client, Dsn};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// A printable view of a `Dsn` that never shows the password. `Dsn` itself
/// derives `Debug`, which prints the password: do not log it with `{:?}`.
fn redacted(dsn: &Dsn) -> String {
    let password = if dsn.password.is_empty() {
        "(empty)"
    } else {
        "(set)"
    };
    format!(
        "user={} password={} host={} port={} database={} autocommit={} timeout={}s",
        dsn.user,
        password,
        dsn.host,
        dsn.port,
        dsn.database,
        dsn.auto_commit,
        dsn.timeout.as_secs()
    )
}

/// Parse a DSN without ever echoing it: the driver's parse errors quote the input.
fn parse(text: &str) -> std::result::Result<Dsn, &'static str> {
    Dsn::parse(text).map_err(|_| "not a valid cubrid:// connection string")
}

/// Build a `Dsn` from separate variables, so the password never has to be
/// written into a URL (no percent-encoding, nothing to leak in a log line).
fn dsn_from_parts(
    host: &str,
    port: &str,
    database: &str,
    user: &str,
    password: &str,
) -> Result<Dsn> {
    Ok(Dsn {
        host: host.to_string(),
        port: port.parse().map_err(|_| "port must be a number")?,
        database: database.to_string(),
        user: user.to_string(),
        password: password.to_string(),
        ..Dsn::default()
    })
}

fn main() -> ExitCode {
    let Ok(dsn_text) = std::env::var("CUBRID_DSN") else {
        eprintln!("set CUBRID_DSN, for example cubrid://user:password@127.0.0.1:33000/database");
        return ExitCode::FAILURE;
    };
    let dsn = match parse(&dsn_text) {
        Ok(dsn) => dsn,
        Err(why) => {
            eprintln!("CUBRID_DSN is {why}");
            return ExitCode::FAILURE;
        }
    };
    match run(&dsn) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("recipe failed: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run(dsn: &Dsn) -> Result<()> {
    // 1. What the driver parsed from CUBRID_DSN, printed safely.
    println!("from CUBRID_DSN: {}", redacted(dsn));
    let mut client = Client::connect_with_dsn(dsn)?;
    println!("server version: {}", client.ping()?);
    client.close()?;

    // 2. Defaults: host localhost, port 33000, empty user and password, autocommit on, 30 s timeout.
    println!("defaults: {}", redacted(&parse("cubrid:///somedb")?));

    // 3. The two options the driver reads.
    let tuned = parse("cubrid://u:p@db.example:33001/app?autocommit=false&timeout=5")?;
    println!("with options: {}", redacted(&tuned));
    println!(
        "timeout=0 means no deadline: {}",
        parse("cubrid://u@h/app?timeout=0")?.timeout == Duration::ZERO
    );

    // 4. Pitfalls at this revision.
    // Only exactly true, 1 or yes turn autocommit on; anything else turns it off.
    for value in ["true", "1", "yes", "TRUE", "on"] {
        let parsed = parse(&format!("cubrid://u@h/app?autocommit={value}"))?;
        println!("autocommit={value} -> {}", parsed.auto_commit);
    }
    // Unknown options, including typos, are ignored without an error.
    let typo = parse("cubrid://u@h/app?timout=5&ssl=true")?;
    println!(
        "timout=5&ssl=true is ignored: timeout stays {}s",
        typo.timeout.as_secs()
    );
    // A non-numeric timeout is rejected.
    println!(
        "timeout=soon -> {}",
        parse("cubrid://u@h/app?timeout=soon")
            .err()
            .unwrap_or("accepted")
    );

    // 5. Special characters in a password must be percent-encoded in a DSN.
    //    Encoding every character of the real password still connects.
    let encoded: String = dsn.password.bytes().map(|b| format!("%{b:02X}")).collect();
    let via_url = parse(&format!(
        "cubrid://{}:{}@{}:{}/{}",
        dsn.user, encoded, dsn.host, dsn.port, dsn.database
    ))?;
    println!(
        "percent-encoded password decodes to the same value: {}",
        via_url.password == dsn.password
    );
    Client::connect_with_dsn(&via_url)?.close()?;
    println!("connected with the percent-encoded DSN");

    // 6. Separate environment variables instead of one URL. Here they are taken
    //    from CUBRID_DSN's parts so the recipe runs with one variable set.
    let host = std::env::var("CUBRID_HOST").unwrap_or_else(|_| dsn.host.clone());
    let port = std::env::var("CUBRID_PORT").unwrap_or_else(|_| dsn.port.to_string());
    let database = std::env::var("CUBRID_DATABASE").unwrap_or_else(|_| dsn.database.clone());
    let user = std::env::var("CUBRID_USER").unwrap_or_else(|_| dsn.user.clone());
    let password = std::env::var("CUBRID_PASSWORD").unwrap_or_else(|_| dsn.password.clone());
    let from_parts = dsn_from_parts(&host, &port, &database, &user, &password)?;
    println!("from separate variables: {}", redacted(&from_parts));
    Client::connect_with_dsn(&from_parts)?.close()?;
    println!("connected with the Dsn built from parts");

    // 7. There is no TLS option at this revision: connections are plain TCP.
    println!("TLS: not available at this driver revision");
    Ok(())
}
