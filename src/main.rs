use std::env;

use crate::authentication::{
    AppState, InMemoryUserStore, finish_authentication, finish_register, start_authentication,
    start_register,
};
use axum::Extension;
use axum::routing::{get_service, post};
use axum::{Router, routing::get};
use tower_http::services::{ServeDir, ServeFile};
use tower_http::trace::{self, TraceLayer};
use tower_sessions::cookie::SameSite;
use tower_sessions::cookie::time::Duration;
use tower_sessions::{Expiry, MemoryStore, SessionManagerLayer};
use tracing::Level;

mod authentication;

pub enum ConfigurationVariable {
    Environment,
    HttpDomain,
    HttpPort,
    HttpProtocol,
    RelyingPartyId,
    RelyingPartyName,
    SessionKey,
}

#[derive(PartialEq, Debug)]
enum Environment {
    Development,
    Production,
}

impl TryInto<Environment> for String {
    type Error = String;

    fn try_into(self) -> Result<Environment, Self::Error> {
        match self.to_lowercase().as_str() {
            "development" => Ok(Environment::Development),
            "production" => Ok(Environment::Production),
            _ => Err(format!("Invalid environment name: {}", self)),
        }
    }
}

impl Into<String> for &ConfigurationVariable {
    fn into(self) -> String {
        String::from(match self {
            ConfigurationVariable::Environment => "TBW_ENVIRONMENT",
            ConfigurationVariable::HttpDomain => "TBW_HTTP_DOMAIN",
            ConfigurationVariable::HttpPort => "TBW_HTTP_PORT",
            ConfigurationVariable::HttpProtocol => "TBW_HTTP_PROTOCOL",
            ConfigurationVariable::RelyingPartyId => "TBW_RELYING_PARTY_ID",
            ConfigurationVariable::RelyingPartyName => "TBW_RELYING_PARTY_NAME",
            ConfigurationVariable::SessionKey => "TBW_SESSION_KEY",
        })
    }
}

impl ConfigurationVariable {
    fn load(&self) -> String {
        let env_var: String = self.into();
        env::var(&env_var).expect(&format!("{} must be set", env_var))
    }
}

const SESSION_COOKIE_NAME: &str = "id";

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();

    let environment: Environment = ConfigurationVariable::Environment
        .load()
        .try_into()
        .unwrap();

    tracing_subscriber::fmt()
        .with_target(false)
        .compact()
        .init();

    // TODO sign cookies
    // let key = Key::generate();
    // add `.with_signed(key)` below

    // TODO replace with persistent store
    let session_store = MemoryStore::default();
    let app_state = AppState::new(InMemoryUserStore::default());

    let app = Router::new()
        // TODO make this dynamic
        .nest_service("/static", get_service(ServeDir::new("./src/static")))
        .route("/", get(|| async { "Hello, World!" }))
        .route("/register_start/{username}", post(start_register))
        .route("/register_finish", post(finish_register))
        .route("/login_start/{username}", post(start_authentication))
        .route("/login_finish", post(finish_authentication))
        .route(
            "/login",
            get_service(ServeFile::new("./src/static/login.html")),
        )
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
