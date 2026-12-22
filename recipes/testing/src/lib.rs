//! A tiny task store, used to show how to test code that talks to CUBRID.
//!
//! [`normalize_title`] is plain logic and is unit-tested without a server.
//! [`TaskStore`] runs SQL and is covered by live tests that are ignored by default.

use cubrid_client::Client;
use cubrid_protocol::value::Value;

/// Errors from the task store.
#[derive(Debug)]
pub enum Error {
    /// The title is empty after trimming.
    EmptyTitle,
    /// The title is longer than [`MAX_TITLE`] characters.
    TitleTooLong(usize),
    /// The database reported an error.
    Db(cubrid_client::Error),
    /// The database returned a value of an unexpected shape.
    Unexpected(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::EmptyTitle => write!(f, "title is empty"),
            Error::TitleTooLong(n) => {
                write!(f, "title has {n} characters, at most {MAX_TITLE} allowed")
            }
            Error::Db(err) => write!(f, "database error: {err}"),
            Error::Unexpected(what) => write!(f, "unexpected result: {what}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<cubrid_client::Error> for Error {
    fn from(err: cubrid_client::Error) -> Self {
        Error::Db(err)
    }
}

/// Longest title accepted, matching the column definition.
pub const MAX_TITLE: usize = 100;

/// Trim and collapse whitespace, and check the length. No database involved.
pub fn normalize_title(title: &str) -> Result<String, Error> {
    let normalized = title.split_whitespace().collect::<Vec<_>>().join(" ");
    let len = normalized.chars().count();
    if len == 0 {
        Err(Error::EmptyTitle)
    } else if len > MAX_TITLE {
        Err(Error::TitleTooLong(len))
    } else {
        Ok(normalized)
    }
}

/// Task rows in one table whose name the caller chooses.
pub struct TaskStore<'a> {
    client: &'a mut Client,
    table: String,
}

impl<'a> TaskStore<'a> {
    /// Use `table`, which the caller owns. Nothing is created yet.
    pub fn new(client: &'a mut Client, table: impl Into<String>) -> Self {
        Self {
            client,
            table: table.into(),
        }
    }

    /// Create the table.
    pub fn create_table(&mut self) -> Result<(), Error> {
        self.client.execute(
            &format!(
                "CREATE TABLE {} (id INT AUTO_INCREMENT PRIMARY KEY, title VARCHAR({MAX_TITLE}) NOT NULL)",
                self.table
            ),
            &[],
        )?;
        Ok(())
    }

    /// Add a task and return its id.
    pub fn add(&mut self, title: &str) -> Result<i64, Error> {
        let title = normalize_title(title)?;
        self.client.execute(
            &format!("INSERT INTO {} (title) VALUES (?)", self.table),
            &[Value::from(title)],
        )?;
        let id = self.client.last_insert_id()?;
        id.parse()
            .map_err(|_| Error::Unexpected(format!("generated id {id:?}")))
    }

    /// All titles in id order.
    pub fn titles(&mut self) -> Result<Vec<String>, Error> {
        let rows = self.client.query(
            &format!("SELECT title FROM {} ORDER BY id", self.table),
            &[],
        )?;
        rows.rows
            .into_iter()
            .map(|row| match row.into_iter().next() {
                Some(Value::String(title)) => Ok(title),
                other => Err(Error::Unexpected(format!("title {other:?}"))),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collapses_whitespace() {
        assert_eq!(
            normalize_title("  write   the\trecipe ").unwrap(),
            "write the recipe"
        );
    }

    #[test]
    fn rejects_empty_and_long_titles() {
        assert!(matches!(normalize_title("   "), Err(Error::EmptyTitle)));
        let long = "x".repeat(MAX_TITLE + 1);
        assert!(matches!(
            normalize_title(&long),
            Err(Error::TitleTooLong(101))
        ));
    }

    #[test]
    fn counts_characters_not_bytes() {
        let korean = "가".repeat(MAX_TITLE);
        assert_eq!(normalize_title(&korean).unwrap().chars().count(), MAX_TITLE);
    }
}
