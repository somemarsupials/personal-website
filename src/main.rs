use crate::authentication::{
    UserStore, app_state::AppState, routes::protect_route, session_store::PostgresSessionStore,
    user_store::PostgresUserStore,
};
use crate::config::{ConfigurationVariable, Environment};
use askama::Template;
use axum::{
    Extension, Router,
    http::StatusCode,
    middleware,
    response::{Html, IntoResponse},
    routing::{get, get_service},
};
use clorinde::{
    deadpool_postgres::{Config, CreatePoolError, Pool, Runtime},
    tokio_postgres::NoTls,
};
use tower_http::{
    services::ServeDir,
    trace::{self, TraceLayer},
};
use tower_sessions::{
    Expiry, Session, SessionManagerLayer, cookie::SameSite, cookie::time::Duration,
};
use tracing::Level;
use webauthn_rs::prelude::Uuid;

mod authentication;
mod config;
mod todos;

pub const SESSION_COOKIE_NAME: &str = "id";

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate {
    username: String,
}

async fn show_homepage(
    session: Session,
    Extension(app_state): Extension<AppState<PostgresUserStore>>,
) -> Result<impl IntoResponse, StatusCode> {
    // Get the user_id from session
    let user_id = session
        .get::<Uuid>("authenticated_user_id")
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::UNAUTHORIZED)?;

    // Get user information from the database
    let users_guard = app_state.users.lock().await;
    let user = users_guard
        .load_by_id(&user_id)
        .await
        .map_err(|e| {
            tracing::error!("Failed to load user: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .ok_or(StatusCode::NOT_FOUND)?;

    let template = IndexTemplate {
        username: user.username,
    };

    match template.render() {
        Ok(html) => Ok(Html(html)),
        Err(e) => {
            tracing::error!("Error rendering homepage template: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

async fn create_pool() -> Result<Pool, CreatePoolError> {
    let mut cfg = Config::new();
    cfg.host = ConfigurationVariable::DbHost.load().ok();
    cfg.port = ConfigurationVariable::DbPort.load().ok().map(|port| {
        port.parse()
            .expect("TBW_DB_PORT must be a valid port number")
    });
    cfg.user = ConfigurationVariable::DbUser.load().ok();
    cfg.dbname = ConfigurationVariable::DbName.load().ok();
    cfg.password = ConfigurationVariable::DbPassword.load().ok();
    cfg.create_pool(Some(Runtime::Tokio1), NoTls)
}

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();
    let pool = create_pool().await.unwrap();

    let environment: Environment = ConfigurationVariable::Environment
        .load()
        .unwrap()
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
    let app_state = AppState::new(PostgresUserStore::new(pool.clone()));

    let app = Router::new()
        .route(
            "/",
            get(show_homepage).layer(middleware::from_fn(protect_route)),
        )
        // TODO make this dynamic
        .nest_service("/static", get_service(ServeDir::new("./src/static")))
        .merge(authentication::routes::router())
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
