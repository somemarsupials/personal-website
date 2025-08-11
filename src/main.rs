use crate::authentication::{AppState, PostgresSessionStore, PostgresUserStore};
use crate::config::{ConfigurationVariable, Environment};
use axum::Extension;
use axum::Router;
use axum::routing::get_service;
use clorinde::deadpool_postgres::{Config, CreatePoolError, Pool, Runtime};
use clorinde::tokio_postgres::NoTls;
use tower_http::services::ServeDir;
use tower_http::trace::{self, TraceLayer};
use tower_sessions::cookie::SameSite;
use tower_sessions::cookie::time::Duration;
use tower_sessions::{Expiry, SessionManagerLayer};
use tracing::Level;

mod authentication;
mod config;
mod todos;

pub const SESSION_COOKIE_NAME: &str = "id";

async fn create_pool() -> Result<Pool, CreatePoolError> {
    let mut cfg = Config::new();
    cfg.host = ConfigurationVariable::DbHost.load();
    cfg.port = ConfigurationVariable::DbPort.load().map(|port| {
        port.parse()
            .expect("TBW_DB_PORT must be a valid port number")
    });
    cfg.user = ConfigurationVariable::DbUser.load();
    cfg.dbname = ConfigurationVariable::DbName.load();
    cfg.password = ConfigurationVariable::DbPassword.load();
    cfg.create_pool(Some(Runtime::Tokio1), NoTls)
}

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();
    let pool = create_pool().await.unwrap();

    let environment: Environment = ConfigurationVariable::Environment
        .load()
        .expect("TBW_ENVIRONMENT must be set")
        .try_into()
        .unwrap();

    tracing_subscriber::fmt()
        .with_target(false)
        .compact()
        .init();

    // TODO sign cookies
    // let key = Key::generate();
    // add `.with_signed(key)` below

    // Use PostgresSessionStore for persistent sessions
    let session_store = PostgresSessionStore::new(pool.clone());
    let app_state = AppState::new(PostgresUserStore { pool: pool.clone() });

    let app = Router::new()
        // TODO make this dynamic
        .nest_service("/static", get_service(ServeDir::new("./src/static")))
        .merge(authentication::router())
        .merge(todos::router())
        .layer(Extension(pool))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(trace::DefaultMakeSpan::new().level(Level::INFO))
                .on_response(trace::DefaultOnResponse::new().level(Level::INFO)),
        )
        .layer(Extension(app_state))
        .layer(
            SessionManagerLayer::new(session_store)
                .with_expiry(Expiry::OnInactivity(Duration::seconds(360)))
                .with_name(SESSION_COOKIE_NAME)
                .with_same_site(SameSite::Strict)
                .with_secure(environment == Environment::Production),
        );

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
