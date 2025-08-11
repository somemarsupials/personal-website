use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use std::error::Error;
use std::fmt::Display;
use std::sync::Arc;
use tokio::sync::Mutex;
use webauthn_rs::prelude::*;

use super::user_store::UserStore;
use crate::ConfigurationVariable;

#[derive(Debug)]
pub enum WebauthnError {
    Unknown,
    CorruptSession,
    UserNotFound,
    UserHasNoCredentials,
    InvalidSessionState(String),
}

impl From<&WebauthnError> for String {
    fn from(error: &WebauthnError) -> Self {
        String::from(match error {
            WebauthnError::CorruptSession => "Corrupt Session",
            WebauthnError::UserNotFound => "User Not Found",
            WebauthnError::Unknown => "Unknown Error",
            WebauthnError::UserHasNoCredentials => "User Has No Credentials",
            WebauthnError::InvalidSessionState(_) => "Deserialising Session failed",
        })
    }
}

impl From<WebauthnError> for String {
    fn from(error: WebauthnError) -> Self {
        (&error).into()
    }
}

impl Display for WebauthnError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message: String = self.into();
        write!(f, "WebauthnError: {message}")
    }
}

impl Error for WebauthnError {}

#[derive(Serialize)]
struct ErrorMessage {
    message: String,
}

impl IntoResponse for WebauthnError {
    fn into_response(self) -> Response {
        (
            // TODO consider more appropriate status codes
            StatusCode::BAD_REQUEST,
            // TODO consider making these more generic
            Json(ErrorMessage {
                message: self.into(),
            }),
        )
            .into_response()
    }
}

// TODO perhaps this should take a dyn UserStore?
#[derive(Clone)]
pub struct AppState<U: UserStore> {
    // Webauthn has no mutable inner state, so Arc and read only is sufficent.
    // Alternately, you could use a reference here provided you can work out
    // lifetimes.
    pub webauthn: Arc<Webauthn>,
    // This needs mutability, so does require a mutex.
    pub users: Arc<Mutex<U>>,
}

impl<U: UserStore> AppState<U> {
    pub fn new(users: U) -> Self {
        // Effective domain name.
        let rp_id = ConfigurationVariable::RelyingPartyId.load().unwrap();
        // Url containing the effective domain name
        // MUST include the port number!

        let rp_origin = Url::parse(&format!(
            "{}://{}:{}",
            ConfigurationVariable::HttpProtocol.load().unwrap(),
            ConfigurationVariable::HttpDomain.load().unwrap(),
            ConfigurationVariable::HttpPort.load().unwrap(),
        ))
        .expect("Invalid URL");

        let builder = WebauthnBuilder::new(&rp_id, &rp_origin).expect("Invalid configuration");

        // Now, with the builder you can define other options.
        // Set a "nice" relying party name. Has no security properties and
        // may be changed in the future.
        let rp_name = ConfigurationVariable::RelyingPartyName.load().unwrap();
        let builder = builder.rp_name(&rp_name);

        // Consume the builder and create our webauthn instance.
        let webauthn = Arc::new(builder.build().expect("Invalid configuration"));

        let users = Arc::new(Mutex::new(users));
        AppState { webauthn, users }
    }
}
