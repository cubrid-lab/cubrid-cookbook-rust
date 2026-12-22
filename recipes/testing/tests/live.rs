//! Live tests: they need a disposable CUBRID database and are ignored by default.
//!
//! cargo test                          # unit tests only; live tests reported as ignored
//! cargo test -- --ignored             # live tests only; fails if CUBRID_DSN is not set
//! cargo test -- --include-ignored     # both

use std::sync::atomic::{AtomicU32, Ordering};

use cookbook_testing::{Error, TaskStore};
use cubrid_client::{Client, Dsn};

/// Connect to the database in CUBRID_DSN. A live test that runs without it
/// fails: a live test that silently does nothing would look like a pass.
fn connect() -> Client {
    let dsn = std::env::var("CUBRID_DSN")
        .expect("CUBRID_DSN is not set; live tests must not pass without a database");
    // Never print the DSN: it contains the password.
    let dsn = Dsn::parse(&dsn)
        .unwrap_or_else(|_| panic!("CUBRID_DSN is not a valid cubrid:// connection string"));
    Client::connect_with_dsn(&dsn).expect("connect to CUBRID_DSN")
}

/// A table name no other test, thread or process uses: test name, process id
/// and a per-process counter.
fn unique_table(test: &str) -> String {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    format!("cookbook_testing_{test}_{}_{n}", std::process::id())
}

/// Drops its table when it goes out of scope, also when the test panics.
struct TableGuard {
    client: Client,
    table: String,
}

impl Drop for TableGuard {
    fn drop(&mut self) {
        let _ = self
            .client
            .execute(&format!("DROP TABLE IF EXISTS {}", self.table), &[]);
    }
}

fn guarded_table(test: &str) -> TableGuard {
    TableGuard {
        client: connect(),
        table: unique_table(test),
    }
}

#[test]
#[ignore = "needs a disposable CUBRID database in CUBRID_DSN"]
fn adds_and_lists_tasks() {
    let guard = guarded_table("adds");
    let mut client = connect();
    let mut store = TaskStore::new(&mut client, guard.table.clone());
    store.create_table().unwrap();

    let first = store.add("  write   the recipe ").unwrap();
    let second = store.add("it's tested").unwrap();
    assert_eq!(second, first + 1);
    assert_eq!(store.titles().unwrap(), ["write the recipe", "it's tested"]);
}

#[test]
#[ignore = "needs a disposable CUBRID database in CUBRID_DSN"]
fn rejects_an_empty_title_without_writing() {
    let guard = guarded_table("empty");
    let mut client = connect();
    let mut store = TaskStore::new(&mut client, guard.table.clone());
    store.create_table().unwrap();

    assert!(matches!(store.add("   "), Err(Error::EmptyTitle)));
    assert!(store.titles().unwrap().is_empty());
}

#[test]
#[ignore = "needs a disposable CUBRID database in CUBRID_DSN"]
fn parallel_tests_do_not_share_tables() {
    // Many threads, each with its own table: the names never collide.
    let handles: Vec<_> = (0..8)
        .map(|i| {
            std::thread::spawn(move || {
                let guard = guarded_table("parallel");
                let mut client = connect();
                let mut store = TaskStore::new(&mut client, guard.table.clone());
                store.create_table().unwrap();
                store.add(&format!("task from thread {i}")).unwrap();
                store.titles().unwrap()
            })
        })
        .collect();
    for (i, handle) in handles.into_iter().enumerate() {
        assert_eq!(handle.join().unwrap(), [format!("task from thread {i}")]);
    }
}
