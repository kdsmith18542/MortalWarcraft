use std::collections::HashMap;
use std::error::Error;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use axum::extract::{DefaultBodyLimit, Path as AxumPath, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use rand::RngCore;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;
use tower_http::cors::{AllowOrigin, CorsLayer};

const MAX_SAVE_BYTES: usize = 1_000_000;
const STARTING_BALANCE: i64 = 500;

struct AppState {
    db: Mutex<Connection>,
    creates: Mutex<HashMap<String, (Instant, u32)>>,
}

#[derive(Serialize)]
struct ErrBody {
    error: String,
}

type ApiError = (StatusCode, Json<ErrBody>);
type ApiResult<T> = Result<T, ApiError>;

fn err(status: StatusCode, message: impl Into<String>) -> ApiError {
    (
        status,
        Json(ErrBody {
            error: message.into(),
        }),
    )
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

fn token_hash(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

fn bearer(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(header::AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

fn authorize(state: &AppState, headers: &HeaderMap, id: &str) -> ApiResult<()> {
    let token =
        bearer(headers).ok_or_else(|| err(StatusCode::UNAUTHORIZED, "missing bearer token"))?;
    let db = state
        .db
        .lock()
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database lock"))?;
    let stored: Option<String> = db
        .query_row(
            "SELECT token_hash FROM profiles WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )
        .optional()
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    let Some(stored) = stored else {
        return Err(err(StatusCode::NOT_FOUND, "profile not found"));
    };
    let got = token_hash(token);
    if got.as_bytes().ct_eq(stored.as_bytes()).into() {
        Ok(())
    } else {
        Err(err(StatusCode::UNAUTHORIZED, "invalid token"))
    }
}

#[derive(Serialize)]
struct NewProfile {
    id: String,
    token: String,
}

async fn create_profile(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> ApiResult<Json<NewProfile>> {
    let ip = headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(',').next())
        .unwrap_or("local")
        .trim()
        .to_string();
    {
        let mut creates = state
            .creates
            .lock()
            .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "rate limit lock"))?;
        let now = Instant::now();
        creates.retain(|_, (at, _)| now.duration_since(*at) < Duration::from_secs(3600));
        let bucket = creates.entry(ip).or_insert((now, 0));
        if now.duration_since(bucket.0) >= Duration::from_secs(3600) {
            *bucket = (now, 0);
        }
        if bucket.1 >= 10 {
            return Err(err(
                StatusCode::TOO_MANY_REQUESTS,
                "profile creation limit reached",
            ));
        }
        bucket.1 += 1;
    }
    let mut id_bytes = [0u8; 9];
    rand::thread_rng().fill_bytes(&mut id_bytes);
    let id = hex::encode(id_bytes);
    let mut token_bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut token_bytes);
    let token = hex::encode(token_bytes);
    let when = now();
    let mut db = state
        .db
        .lock()
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database lock"))?;
    let tx = db
        .transaction()
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    tx.execute(
        "INSERT INTO profiles (id, token_hash, created, updated) VALUES (?1, ?2, ?3, ?3)",
        params![id, token_hash(&token), when],
    )
    .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    tx.execute(
        "INSERT INTO wallets (profile_id, balance, updated) VALUES (?1, ?2, ?3)",
        params![id, STARTING_BALANCE, when],
    )
    .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    tx.commit()
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    Ok(Json(NewProfile { id, token }))
}

#[derive(Serialize)]
struct ProfileInfo {
    id: String,
    created: i64,
    updated: i64,
    has_save: bool,
}

async fn profile(
    State(state): State<Arc<AppState>>,
    AxumPath(id): AxumPath<String>,
    headers: HeaderMap,
) -> ApiResult<Json<ProfileInfo>> {
    authorize(&state, &headers, &id)?;
    let db = state
        .db
        .lock()
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database lock"))?;
    let (created, updated): (i64, i64) = db
        .query_row(
            "SELECT created, updated FROM profiles WHERE id = ?1",
            params![id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "profile not found"))?;
    let has_save: bool = db
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM saves WHERE profile_id = ?1)",
            params![id],
            |row| row.get(0),
        )
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    Ok(Json(ProfileInfo {
        id,
        created,
        updated,
        has_save,
    }))
}

#[derive(Serialize)]
struct SaveOut {
    version: u32,
    updated: i64,
    save: serde_json::Value,
}

async fn get_save(
    State(state): State<Arc<AppState>>,
    AxumPath(id): AxumPath<String>,
    headers: HeaderMap,
) -> ApiResult<Json<SaveOut>> {
    authorize(&state, &headers, &id)?;
    let db = state
        .db
        .lock()
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database lock"))?;
    let row: Option<(u32, i64, String)> = db
        .query_row(
            "SELECT version, updated, save FROM saves WHERE profile_id = ?1",
            params![id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    let Some((version, updated, save)) = row else {
        return Err(err(StatusCode::NOT_FOUND, "no save"));
    };
    let save: serde_json::Value = serde_json::from_str(&save)
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "stored save is invalid"))?;
    Ok(Json(SaveOut {
        version,
        updated,
        save,
    }))
}

#[derive(Deserialize)]
struct SaveIn {
    save: serde_json::Value,
}

#[derive(Serialize)]
struct SaveAck {
    version: u32,
    updated: i64,
}

async fn put_save(
    State(state): State<Arc<AppState>>,
    AxumPath(id): AxumPath<String>,
    headers: HeaderMap,
    Json(body): Json<SaveIn>,
) -> ApiResult<Json<SaveAck>> {
    authorize(&state, &headers, &id)?;
    let text = serde_json::to_string(&body.save)
        .map_err(|_| err(StatusCode::BAD_REQUEST, "save is not serializable"))?;
    if text.len() > MAX_SAVE_BYTES {
        return Err(err(StatusCode::PAYLOAD_TOO_LARGE, "save is too large"));
    }
    let when = now();
    let db = state
        .db
        .lock()
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database lock"))?;
    db.execute(
        "INSERT INTO saves (profile_id, version, updated, save) VALUES (?1, 1, ?2, ?3)
         ON CONFLICT(profile_id) DO UPDATE SET
           version = saves.version + 1,
           updated = excluded.updated,
           save = excluded.save",
        params![id, when, text],
    )
    .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    db.execute(
        "UPDATE profiles SET updated = ?2 WHERE id = ?1",
        params![id, when],
    )
    .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    let version: u32 = db
        .query_row(
            "SELECT version FROM saves WHERE profile_id = ?1",
            params![id],
            |row| row.get(0),
        )
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    Ok(Json(SaveAck {
        version,
        updated: when,
    }))
}

#[derive(Serialize)]
struct ShopItem {
    sku: String,
    name: String,
    description: String,
    price: i64,
    kind: String,
}

#[derive(Serialize)]
struct CatalogOut {
    currency: &'static str,
    items: Vec<ShopItem>,
}

async fn shop(State(state): State<Arc<AppState>>) -> ApiResult<Json<CatalogOut>> {
    let db = state
        .db
        .lock()
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database lock"))?;
    let mut stmt = db
        .prepare("SELECT sku, name, description, price, kind FROM catalog ORDER BY price, sku")
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    let items = stmt
        .query_map([], |row| {
            Ok(ShopItem {
                sku: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                price: row.get(3)?,
                kind: row.get(4)?,
            })
        })
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    Ok(Json(CatalogOut {
        currency: "Mortal",
        items,
    }))
}

fn ensure_wallet(db: &Connection, id: &str) -> rusqlite::Result<i64> {
    db.execute(
        "INSERT OR IGNORE INTO wallets (profile_id, balance, updated) VALUES (?1, ?2, ?3)",
        params![id, STARTING_BALANCE, now()],
    )?;
    db.query_row(
        "SELECT balance FROM wallets WHERE profile_id = ?1",
        params![id],
        |row| row.get(0),
    )
}

#[derive(Serialize)]
struct WalletOut {
    currency: &'static str,
    balance: i64,
    owned: Vec<String>,
}

async fn wallet(
    State(state): State<Arc<AppState>>,
    AxumPath(id): AxumPath<String>,
    headers: HeaderMap,
) -> ApiResult<Json<WalletOut>> {
    authorize(&state, &headers, &id)?;
    let db = state
        .db
        .lock()
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database lock"))?;
    let balance = ensure_wallet(&db, &id)
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    let mut stmt = db
        .prepare("SELECT sku FROM inventory WHERE profile_id = ?1 ORDER BY acquired, sku")
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    let owned = stmt
        .query_map(params![id], |row| row.get(0))
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?
        .collect::<rusqlite::Result<Vec<String>>>()
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    Ok(Json(WalletOut {
        currency: "Mortal",
        balance,
        owned,
    }))
}

#[derive(Deserialize)]
struct BuyIn {
    sku: String,
}

#[derive(Serialize)]
struct BuyAck {
    currency: &'static str,
    balance: i64,
    sku: String,
    name: String,
    price: i64,
}

async fn buy(
    State(state): State<Arc<AppState>>,
    AxumPath(id): AxumPath<String>,
    headers: HeaderMap,
    Json(body): Json<BuyIn>,
) -> ApiResult<Json<BuyAck>> {
    authorize(&state, &headers, &id)?;
    if body.sku.trim().is_empty() {
        return Err(err(StatusCode::BAD_REQUEST, "missing sku"));
    }
    let mut db = state
        .db
        .lock()
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database lock"))?;
    let tx = db
        .transaction()
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    let item: Option<(String, i64)> = tx
        .query_row(
            "SELECT name, price FROM catalog WHERE sku = ?1",
            params![body.sku],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    let Some((name, price)) = item else {
        return Err(err(StatusCode::NOT_FOUND, "unknown item"));
    };
    let owned: bool = tx
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM inventory WHERE profile_id = ?1 AND sku = ?2)",
            params![id, body.sku],
            |row| row.get(0),
        )
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    if owned {
        return Err(err(StatusCode::CONFLICT, "already owned"));
    }
    let balance = ensure_wallet(&tx, &id)
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    if balance < price {
        return Err(err(StatusCode::PAYMENT_REQUIRED, "not enough Mortal"));
    }
    let when = now();
    tx.execute(
        "UPDATE wallets SET balance = balance - ?2, updated = ?3 WHERE profile_id = ?1",
        params![id, price, when],
    )
    .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    tx.execute(
        "INSERT INTO purchases (profile_id, sku, price, created) VALUES (?1, ?2, ?3, ?4)",
        params![id, body.sku, price, when],
    )
    .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    tx.execute(
        "INSERT INTO inventory (profile_id, sku, acquired) VALUES (?1, ?2, ?3)",
        params![id, body.sku, when],
    )
    .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    tx.execute(
        "UPDATE profiles SET updated = ?2 WHERE id = ?1",
        params![id, when],
    )
    .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    tx.commit()
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    Ok(Json(BuyAck {
        currency: "Mortal",
        balance: balance - price,
        sku: body.sku,
        name,
        price,
    }))
}

#[derive(Serialize)]
struct Health {
    status: &'static str,
}

async fn health() -> Json<Health> {
    Json(Health { status: "ok" })
}

fn open_db(path: &str) -> rusqlite::Result<Connection> {
    if let Some(parent) = Path::new(path).parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let db = Connection::open(path)?;
    db.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         PRAGMA foreign_keys = ON;
         CREATE TABLE IF NOT EXISTS profiles (
             id TEXT PRIMARY KEY,
             token_hash TEXT NOT NULL,
             created INTEGER NOT NULL,
             updated INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS saves (
             profile_id TEXT PRIMARY KEY REFERENCES profiles(id) ON DELETE CASCADE,
             version INTEGER NOT NULL,
             updated INTEGER NOT NULL,
             save TEXT NOT NULL
         );
         CREATE TABLE IF NOT EXISTS wallets (
             profile_id TEXT PRIMARY KEY REFERENCES profiles(id) ON DELETE CASCADE,
             balance INTEGER NOT NULL,
             updated INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS catalog (
             sku TEXT PRIMARY KEY,
             name TEXT NOT NULL,
             description TEXT NOT NULL,
             price INTEGER NOT NULL,
             kind TEXT NOT NULL
         );
         CREATE TABLE IF NOT EXISTS purchases (
             id INTEGER PRIMARY KEY AUTOINCREMENT,
             profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
             sku TEXT NOT NULL REFERENCES catalog(sku),
             price INTEGER NOT NULL,
             created INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS inventory (
             profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
             sku TEXT NOT NULL REFERENCES catalog(sku),
             acquired INTEGER NOT NULL,
             PRIMARY KEY (profile_id, sku)
         );
         INSERT OR IGNORE INTO catalog (sku, name, description, price, kind) VALUES
           ('ember-tabard', 'Ember Tabard', 'A tabard stitched with cinders from the first campfire.', 120, 'cosmetic'),
           ('wayfarers-cloak', 'Wayfarer''s Cloak', 'Travel-stained wool that never quite dries.', 180, 'cosmetic'),
           ('campfire-banner', 'Campfire Banner', 'A small banner planted at the edge of every safe camp.', 220, 'cosmetic'),
           ('stonebound-title', 'Stonebound', 'A title for those who keep coming back.', 300, 'title');",
    )?;
    Ok(db)
}

async fn shutdown() {
    #[cfg(unix)]
    {
        let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("SIGTERM");
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {},
            _ = term.recv() => {},
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let mut bind = "127.0.0.1:8092".to_string();
    let mut db_path = "/var/lib/mortalwarcraft/profiles.db".to_string();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--bind" if i + 1 < args.len() => {
                bind = args[i + 1].clone();
                i += 2;
            }
            "--db" if i + 1 < args.len() => {
                db_path = args[i + 1].clone();
                i += 2;
            }
            "--help" | "-h" => {
                println!(
                    "mw-profile [--bind 127.0.0.1:8092] [--db /var/lib/mortalwarcraft/profiles.db]"
                );
                return Ok(());
            }
            other => return Err(format!("unknown argument: {other}").into()),
        }
    }

    let db = open_db(&db_path)?;
    let state = Arc::new(AppState {
        db: Mutex::new(db),
        creates: Mutex::new(HashMap::new()),
    });
    let origins = [
        HeaderValue::from_static("https://mortalwarcraft.cc"),
        HeaderValue::from_static("https://www.mortalwarcraft.cc"),
    ];
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::OPTIONS])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE]);

    let app = Router::new()
        .route("/health", get(health))
        .route("/v1/profile", post(create_profile))
        .route("/v1/profile/{id}", get(profile))
        .route("/v1/profile/{id}/save", get(get_save).put(put_save))
        .route("/v1/profile/{id}/wallet", get(wallet))
        .route("/v1/profile/{id}/shop/buy", post(buy))
        .route("/v1/shop", get(shop))
        .layer(DefaultBodyLimit::max(MAX_SAVE_BYTES + 100_000))
        .layer(cors)
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(&bind).await?;
    println!("mw-profile listening on {bind}, db {db_path}");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown())
        .await?;
    Ok(())
}
