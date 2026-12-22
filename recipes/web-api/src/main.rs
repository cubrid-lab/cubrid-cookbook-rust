//! A small order API: axum, the async `cubrid-pool`, one transaction per
//! request, defined HTTP errors (conflict, not found, busy, unavailable) and
//! graceful shutdown. `main` starts the server on a local port, sends the
//! documented requests to it, checks the database from a second session and
//! shuts the server down.

use std::net::SocketAddr;
use std::process::ExitCode;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use cubrid_pool::{AsyncPool, PoolConfig};
use cubrid_protocol::value::Value;
use cubrid_protocol::ProtocolError;
use cubrid_tokio::{Client, Dsn};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

// ─── The API ────────────────────────────────────────────────────────────────

#[derive(Clone)]
struct AppState {
    pool: Arc<AsyncPool>,
    orders: String,
    items: String,
}

#[derive(Deserialize)]
struct NewOrder {
    id: i32,
    customer: String,
    items: Vec<NewItem>,
}

#[derive(Deserialize, Serialize)]
struct NewItem {
    sku: String,
    quantity: i32,
}

#[derive(Serialize)]
struct Order {
    id: i32,
    customer: String,
    items: Vec<NewItem>,
}

/// Every error the API returns, and its HTTP mapping.
enum ApiError {
    /// A unique key was violated: the order or one of its items already exists. 409.
    Conflict,
    /// 404.
    NotFound,
    /// The pool has no free connection right now. 503 with Retry-After.
    Busy,
    /// The database cannot be reached. 503.
    Unavailable,
    /// Anything else. 500; details go to the server log, not to the client.
    Internal(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            ApiError::Conflict => (StatusCode::CONFLICT, "order or item already exists"),
            ApiError::NotFound => (StatusCode::NOT_FOUND, "order not found"),
            ApiError::Busy => {
                let body = Json(json!({ "error": "database busy, try again" }));
                return (
                    StatusCode::SERVICE_UNAVAILABLE,
                    [("retry-after", "1")],
                    body,
                )
                    .into_response();
            }
            ApiError::Unavailable => (StatusCode::SERVICE_UNAVAILABLE, "database unavailable"),
            ApiError::Internal(detail) => {
                eprintln!("internal error: {detail}");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal error")
            }
        };
        (status, Json(json!({ "error": message }))).into_response()
    }
}

impl From<cubrid_pool::Error> for ApiError {
    fn from(err: cubrid_pool::Error) -> Self {
        match err {
            cubrid_pool::Error::PoolExhausted { .. } => ApiError::Busy,
            cubrid_pool::Error::AsyncClient(inner) => inner.into(),
            other => ApiError::Internal(other.to_string()),
        }
    }
}

impl From<cubrid_tokio::Error> for ApiError {
    fn from(err: cubrid_tokio::Error) -> Self {
        match err {
            cubrid_tokio::Error::Protocol(ProtocolError::ServerError { code: -670, .. }) => {
                ApiError::Conflict
            }
            cubrid_tokio::Error::Io(_) | cubrid_tokio::Error::ConnectionClosed => {
                ApiError::Unavailable
            }
            other => ApiError::Internal(other.to_string()),
        }
    }
}

/// POST /orders: the order and all its items in one transaction.
async fn create_order(
    State(app): State<AppState>,
    Json(order): Json<NewOrder>,
) -> std::result::Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    let mut conn = app.pool.get().await?;
    conn.set_auto_commit(false);
    let result = async {
        conn.execute(
            &format!("INSERT INTO {} (id, customer) VALUES (?, ?)", app.orders),
            &[Value::Int(order.id), Value::from(order.customer.as_str())],
        )
        .await?;
        for item in &order.items {
            conn.execute(
                &format!(
                    "INSERT INTO {} (order_id, sku, quantity) VALUES (?, ?, ?)",
                    app.items
                ),
                &[
                    Value::Int(order.id),
                    Value::from(item.sku.as_str()),
                    Value::Int(item.quantity),
                ],
            )
            .await?;
        }
        conn.commit().await
    }
    .await;
    if let Err(err) = result {
        // Roll back explicitly. If this request is cancelled before getting
        // here, the pool discards the session and the server rolls back.
        let _ = conn.rollback().await;
        return Err(err.into());
    }
    Ok((StatusCode::CREATED, Json(json!({ "id": order.id }))))
}

/// GET /orders/{id}
async fn get_order(
    State(app): State<AppState>,
    Path(id): Path<i32>,
) -> std::result::Result<Json<Order>, ApiError> {
    let mut conn = app.pool.get().await?;
    let head = conn
        .query(
            &format!("SELECT customer FROM {} WHERE id = ?", app.orders),
            &[Value::Int(id)],
        )
        .await?;
    let Some(Value::String(customer)) = head
        .rows
        .into_iter()
        .next()
        .and_then(|r| r.into_iter().next())
    else {
        return Err(ApiError::NotFound);
    };
    let rows = conn
        .query(
            &format!(
                "SELECT sku, quantity FROM {} WHERE order_id = ? ORDER BY sku",
                app.items
            ),
            &[Value::Int(id)],
        )
        .await?;
    let mut items = Vec::new();
    for row in rows.rows {
        match (&row[0], &row[1]) {
            (Value::String(sku), Value::Int(quantity)) => items.push(NewItem {
                sku: sku.clone(),
                quantity: *quantity,
            }),
            other => return Err(ApiError::Internal(format!("unexpected row {other:?}"))),
        }
    }
    Ok(Json(Order {
        id,
        customer,
        items,
    }))
}

fn router(state: AppState) -> Router {
    Router::new()
        .route("/orders", post(create_order))
        .route("/orders/{id}", get(get_order))
        .with_state(state)
}

// ─── Running it ─────────────────────────────────────────────────────────────

#[tokio::main]
async fn main() -> ExitCode {
    // Never print the DSN: it contains the password.
    let Ok(dsn_text) = std::env::var("CUBRID_DSN") else {
        eprintln!("set CUBRID_DSN, for example cubrid://user:password@127.0.0.1:33000/database");
        return ExitCode::FAILURE;
    };
    let Ok(dsn) = Dsn::parse(&dsn_text) else {
        eprintln!("CUBRID_DSN is not a valid cubrid:// connection string");
        return ExitCode::FAILURE;
    };
    let mut admin = match Client::connect_with_dsn(&dsn).await {
        Ok(client) => client,
        Err(err) => {
            eprintln!("connect failed: {err}");
            return ExitCode::FAILURE;
        }
    };
    let pid = std::process::id();
    let orders = format!("cookbook_web_api_orders_{pid}");
    let items = format!("cookbook_web_api_items_{pid}");

    let outcome = run(&mut admin, &dsn_text, &orders, &items).await;

    for table in [&items, &orders] {
        if let Err(err) = admin
            .execute(&format!("DROP TABLE IF EXISTS {table}"), &[])
            .await
        {
            eprintln!("cleanup failed, drop {table} by hand: {err}");
        }
    }
    let _ = admin.close().await;

    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("recipe failed: {err}");
            ExitCode::FAILURE
        }
    }
}

async fn run(admin: &mut Client, dsn: &str, orders: &str, items: &str) -> Result<()> {
    println!("server version: {}", admin.ping().await?);
    // Explicit schema.
    admin
        .execute(
            &format!("CREATE TABLE {orders} (id INT PRIMARY KEY, customer VARCHAR(50) NOT NULL)"),
            &[],
        )
        .await?;
    admin
        .execute(
            &format!(
                "CREATE TABLE {items} (order_id INT NOT NULL, sku VARCHAR(20) NOT NULL, \
                 quantity INT NOT NULL, PRIMARY KEY (order_id, sku))"
            ),
            &[],
        )
        .await?;

    let pool = Arc::new(AsyncPool::new(PoolConfig::new(dsn).max_size(2).min_idle(1)).await?);
    let state = AppState {
        pool: Arc::clone(&pool),
        orders: orders.to_string(),
        items: items.to_string(),
    };
    let (addr, stop, server) = serve(router(state)).await?;

    request(addr, "POST", "/orders", r#"{"id":1,"customer":"Ada","items":[{"sku":"book","quantity":2},{"sku":"pen","quantity":5}]}"#).await?;
    request(addr, "GET", "/orders/1", "").await?;
    request(addr, "GET", "/orders/2", "").await?;
    // The same order id again: conflict.
    request(
        addr,
        "POST",
        "/orders",
        r#"{"id":1,"customer":"Ada","items":[]}"#,
    )
    .await?;
    // A new order whose second item repeats the first: the whole request rolls back.
    request(addr, "POST", "/orders", r#"{"id":2,"customer":"Grace","items":[{"sku":"lamp","quantity":1},{"sku":"lamp","quantity":3}]}"#).await?;
    println!(
        "second session: orders {:?}, items for order 2: {}",
        ids(admin, orders).await?,
        count_items(admin, items, 2).await?
    );
    // A body that does not match the schema: axum rejects it before the handler runs.
    request(addr, "POST", "/orders", r#"{"id":"three"}"#).await?;

    // Pool exhaustion: hold both connections, then ask for an order.
    let held = (pool.get().await?, pool.get().await?);
    request(addr, "GET", "/orders/1", "").await?;
    drop(held);
    request(addr, "GET", "/orders/1", "").await?;

    // Database unavailable: the same API with a pool pointing at a port nothing listens on.
    let mut down = Dsn::parse(dsn).map_err(|_| "invalid DSN")?;
    down.port = 1;
    // PoolConfig takes a DSN string, so percent-encode the credentials.
    let enc = |s: &str| -> String {
        s.bytes()
            .map(|b| {
                if b.is_ascii_alphanumeric() {
                    (b as char).to_string()
                } else {
                    format!("%{b:02X}")
                }
            })
            .collect()
    };
    let down_dsn = format!(
        "cubrid://{}:{}@{}:{}/{}",
        enc(&down.user),
        enc(&down.password),
        down.host,
        down.port,
        down.database
    );
    let down_pool =
        Arc::new(AsyncPool::new(PoolConfig::new(&down_dsn).max_size(1).min_idle(0)).await?);
    let down_state = AppState {
        pool: down_pool,
        orders: orders.to_string(),
        items: items.to_string(),
    };
    let (down_addr, down_stop, down_server) = serve(router(down_state)).await?;
    request(down_addr, "GET", "/orders/1", "").await?;
    let _ = down_stop.send(());
    down_server.await??;

    // Graceful shutdown: stop accepting, finish in-flight requests, then close the pool.
    let _ = stop.send(());
    server.await??;
    pool.close().await;
    println!("server shut down gracefully; pool closed");
    Ok(())
}

type Server = tokio::task::JoinHandle<std::io::Result<()>>;

/// Serve on an ephemeral local port until the returned sender fires.
async fn serve(app: Router) -> Result<(SocketAddr, tokio::sync::oneshot::Sender<()>, Server)> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
    let server = tokio::spawn(async move {
        axum::serve(listener, app)
            .with_graceful_shutdown(async {
                let _ = stopped.await;
            })
            .await
    });
    Ok((addr, stop, server))
}

/// A minimal HTTP/1.1 client, so the recipe needs no HTTP client crate. Prints
/// the request and the response the way the README documents them.
async fn request(addr: SocketAddr, method: &str, path: &str, body: &str) -> Result<()> {
    let mut stream = TcpStream::connect(addr).await?;
    let req = format!(
        "{method} {path} HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(req.as_bytes()).await?;
    let mut raw = String::new();
    stream.read_to_string(&mut raw).await?;
    let (head, payload) = raw.split_once("\r\n\r\n").unwrap_or((raw.as_str(), ""));
    let status = head
        .lines()
        .next()
        .unwrap_or_default()
        .trim_start_matches("HTTP/1.1 ");
    let retry = head
        .lines()
        .find(|l| l.to_ascii_lowercase().starts_with("retry-after:"))
        .map(|l| format!(" ({})", l.to_ascii_lowercase()))
        .unwrap_or_default();
    let shown = if body.is_empty() {
        String::new()
    } else {
        format!(" {body}")
    };
    println!(
        "{method} {path}{shown}\n  -> {status}{retry} {}",
        payload.trim()
    );
    Ok(())
}

async fn ids(client: &mut Client, table: &str) -> Result<Vec<i32>> {
    let rows = client
        .query(&format!("SELECT id FROM {table} ORDER BY id"), &[])
        .await?;
    Ok(rows
        .rows
        .iter()
        .filter_map(|r| match r.first() {
            Some(Value::Int(id)) => Some(*id),
            _ => None,
        })
        .collect())
}

async fn count_items(client: &mut Client, table: &str, order: i32) -> Result<i64> {
    let rows = client
        .query(
            &format!("SELECT COUNT(*) FROM {table} WHERE order_id = ?"),
            &[Value::Int(order)],
        )
        .await?;
    match rows.rows.first().and_then(|r| r.first()) {
        Some(Value::Long(n)) => Ok(*n),
        other => Err(format!("COUNT(*) returned {other:?}").into()),
    }
}
