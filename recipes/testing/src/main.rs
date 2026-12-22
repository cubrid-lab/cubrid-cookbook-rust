//! Runs the task store once against CUBRID_DSN, so the live check covers the
//! same code the tests do. The tests themselves are the point of this recipe.

use std::process::ExitCode;

use cookbook_testing::TaskStore;
use cubrid_client::{Client, Dsn};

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
            eprintln!("connect failed: {err}");
            return ExitCode::FAILURE;
        }
    };
    let table = format!("cookbook_testing_main_{}", std::process::id());

    let outcome = (|| -> Result<(), Box<dyn std::error::Error>> {
        println!("server version: {}", client.ping()?);
        let mut store = TaskStore::new(&mut client, table.clone());
        store.create_table()?;
        let id = store.add("  write   the recipe ")?;
        println!("added task {id}");
        match store.add("   ") {
            Ok(id) => println!("unexpectedly added task {id}"),
            Err(err) => println!("rejected: {err}"),
        }
        println!("titles: {:?}", store.titles()?);
        Ok(())
    })();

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
