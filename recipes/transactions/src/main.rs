//! Transactions with `cubrid-client`, each step observed from a second session:
//! commit, rollback, closing or dropping a connection with an open transaction,
//! a guard that rolls back on early return and on panic, and the isolation level.

use std::ops::{Deref, DerefMut};
use std::panic::{self, AssertUnwindSafe};
use std::process::ExitCode;

use cubrid_client::{Client, Dsn};
use cubrid_protocol::value::Value;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// A transaction that rolls back when it is dropped without `commit`: on an
/// early return with `?`, on an error path, or while a panic unwinds.
struct Tx<'a> {
    client: &'a mut Client,
    finished: bool,
}

impl<'a> Tx<'a> {
    fn begin(client: &'a mut Client) -> Self {
        client.set_auto_commit(false);
        Tx {
            client,
            finished: false,
        }
    }

    fn commit(mut self) -> Result<()> {
        self.client.commit()?;
        self.finished = true;
        Ok(())
    }
}

impl Drop for Tx<'_> {
    fn drop(&mut self) {
        if !self.finished {
            // Best effort: if the connection is gone, the server rolls back anyway.
            let _ = self.client.rollback();
        }
        self.client.set_auto_commit(true);
    }
}

impl Deref for Tx<'_> {
    type Target = Client;
    fn deref(&self) -> &Client {
        self.client
    }
}

impl DerefMut for Tx<'_> {
    fn deref_mut(&mut self) -> &mut Client {
        self.client
    }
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

    let table = format!("cookbook_transactions_{}", std::process::id());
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

fn run(a: &mut Client, dsn: &Dsn, table: &str) -> Result<()> {
    println!("server version: {}", a.ping()?);
    a.execute(&format!("CREATE TABLE {table} (id INT PRIMARY KEY)"), &[])?;
    let insert = format!("INSERT INTO {table} (id) VALUES (?)");

    // Session B only observes.
    let mut b = Client::connect_with_dsn(dsn)?;

    // Commit and rollback.
    a.set_auto_commit(false);
    a.execute(&insert, &[Value::Int(1)])?;
    println!(
        "A inserted 1, not committed: A sees {}, B sees {}",
        count(a, table)?,
        count(&mut b, table)?
    );
    a.commit()?;
    println!("A committed: B sees {}", count(&mut b, table)?);
    a.execute(&insert, &[Value::Int(2)])?;
    println!("A inserted 2, in transaction: {}", a.in_transaction());
    a.rollback()?;
    println!(
        "A rolled back: A sees {}, B sees {}",
        count(a, table)?,
        count(&mut b, table)?
    );
    a.set_auto_commit(true);

    // Closing, or dropping, a connection with an open transaction rolls it back.
    let mut c = Client::connect_with_dsn(dsn)?;
    c.set_auto_commit(false);
    c.execute(&insert, &[Value::Int(3)])?;
    c.close()?;
    println!(
        "C inserted 3 and closed without commit: B sees {}",
        count(&mut b, table)?
    );
    {
        let mut d = Client::connect_with_dsn(dsn)?;
        d.set_auto_commit(false);
        d.execute(&insert, &[Value::Int(4)])?;
    } // dropped here
    println!(
        "D inserted 4 and was dropped without commit: B sees {}",
        count(&mut b, table)?
    );

    // A guard that commits only when told to.
    add_two(a, &insert, 5, 6)?;
    println!("guard committed 5 and 6: B sees {}", count(&mut b, table)?);

    // Early return with `?`: the second insert fails (duplicate key), the guard rolls back the first.
    match add_two(a, &insert, 7, 1) {
        Ok(()) => println!("unexpected: duplicate key accepted"),
        Err(err) => println!("guard returned early: {}", first_line(&err.to_string())),
    }
    println!(
        "after early return: B sees {}, A in transaction: {}",
        count(&mut b, table)?,
        a.in_transaction()
    );

    // Panic while the guard is alive: unwinding drops it, which rolls back.
    let previous_hook = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    let panicked = panic::catch_unwind(AssertUnwindSafe(|| {
        let mut tx = Tx::begin(a);
        tx.execute(&insert, &[Value::Int(8)]).expect("insert 8");
        panic!("something went wrong after inserting 8");
    }))
    .is_err();
    panic::set_hook(previous_hook);
    println!(
        "panicked: {panicked}; B sees {}, A in transaction: {}",
        count(&mut b, table)?,
        a.in_transaction()
    );

    // Isolation level. The server default is READ COMMITTED; set it explicitly
    // so the result does not depend on server configuration.
    a.execute("SET TRANSACTION ISOLATION LEVEL READ COMMITTED", &[])?;
    a.set_auto_commit(false);
    let before = count(a, table)?;
    b.execute(&insert, &[Value::Int(9)])?; // B is in autocommit mode
    let after = count(a, table)?;
    a.commit()?;
    println!("READ COMMITTED: A counted {before}, B committed 9, A counted {after} in the same transaction");

    a.execute("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ", &[])?;
    let before = count(a, table)?;
    b.execute(&insert, &[Value::Int(10)])?;
    let after = count(a, table)?;
    a.commit()?;
    let next = count(a, table)?;
    a.commit()?;
    a.set_auto_commit(true);
    println!("REPEATABLE READ: A counted {before}, B committed 10, A counted {after}; after commit A counts {next}");

    b.close()?;
    Ok(())
}

/// Insert two rows in one transaction. Any error returns early, and the guard rolls back.
fn add_two(client: &mut Client, insert: &str, first: i32, second: i32) -> Result<()> {
    let mut tx = Tx::begin(client);
    tx.execute(insert, &[Value::Int(first)])?;
    tx.execute(insert, &[Value::Int(second)])?;
    tx.commit()
}

fn count(client: &mut Client, table: &str) -> Result<i64> {
    let rows = client.query(&format!("SELECT COUNT(*) FROM {table}"), &[])?;
    match rows.rows.first().and_then(|row| row.first()) {
        Some(Value::Long(n)) => Ok(*n),
        other => Err(format!("COUNT(*) returned {other:?}").into()),
    }
}

/// The first line of an error, without the server's internal index details.
fn first_line(message: &str) -> String {
    message
        .lines()
        .next()
        .unwrap_or_default()
        .split(" INDEX ")
        .next()
        .unwrap_or_default()
        .to_string()
}
