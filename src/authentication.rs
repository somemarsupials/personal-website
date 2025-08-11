use askama::Template;
use axum::{
    extract::{Extension, Json, Path, Request},
    http::StatusCode,
    middleware::Next,
    response::{ErrorResponse, Html, IntoResponse, Redirect, Response},
};
use clorinde::deadpool_postgres::Pool;
use clorinde::queries::{sessions, users};
use serde::Serialize;
use std::collections::HashMap;
use std::error::Error;
use std::fmt::Display;
use std::sync::Arc;
use time::OffsetDateTime;
use tokio::sync::Mutex;
use tower_sessions::{
    ExpiredDeletion, Session, SessionStore,
    session::{Id, Record},
};
use webauthn_rs::prelude::*;

use crate::ConfigurationVariable;

// error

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

#[derive(Clone, Debug)]
pub struct PostgresSessionStore {
    // TODO does this need to be protected by a mutex?
    pool: Pool,
}

impl PostgresSessionStore {
    pub fn new(pool: Pool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl ExpiredDeletion for PostgresSessionStore {
    async fn delete_expired(&self) -> Result<(), tower_sessions::session_store::Error> {
        let client = self.pool.get().await.map_err(|e| {
            tracing::error!("Failed to get database connection: {}", e);
            tower_sessions::session_store::Error::Backend(e.to_string())
        })?;

        let count = sessions::cleanup_expired_sessions()
            .bind(&client)
            .await
            .map_err(|e| {
                tracing::error!("Failed to cleanup expired sessions: {}", e);
                tower_sessions::session_store::Error::Backend(e.to_string())
            })?;

        tracing::info!("Cleaned up {} expired sessions", count);
        Ok(())
    }
}

#[async_trait::async_trait]
impl SessionStore for PostgresSessionStore {
    async fn create(
        &self,
        session_record: &mut Record,
    ) -> tower_sessions::session_store::Result<()> {
        let client = self.pool.get().await.map_err(|e| {
            tracing::error!("Failed to get database connection: {}", e);
            tower_sessions::session_store::Error::Backend(e.to_string())
        })?;

        // Extract user_id from session data if it exists
        let user_id = session_record
            .data
            .get("authenticated_user_id")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<Uuid>().ok());

        // Serialize session data to bytes
        let data_bytes = serde_json::to_vec(&session_record.data).map_err(|e| {
            tracing::error!("Failed to serialize session data: {}", e);
            tower_sessions::session_store::Error::Encode(e.to_string())
        })?;

        // Convert OffsetDateTime to chrono DateTime
        let expiry_chrono = chrono::DateTime::from_timestamp(
            session_record.expiry_date.unix_timestamp(),
            session_record.expiry_date.nanosecond(),
        )
        .ok_or_else(|| {
            tracing::error!("Failed to convert expiry date");
            tower_sessions::session_store::Error::Backend("Invalid expiry date".to_string())
        })?
        .fixed_offset();

        sessions::create_session()
            .bind(
                &client,
                &session_record.id.to_string(),
                &data_bytes,
                &expiry_chrono,
                &user_id,
            )
            .one()
            .await
            .map_err(|e| {
                tracing::error!("Failed to create session: {}", e);
                tower_sessions::session_store::Error::Backend(e.to_string())
            })?;

        Ok(())
    }

    async fn save(&self, session_record: &Record) -> tower_sessions::session_store::Result<()> {
        let client = self.pool.get().await.map_err(|e| {
            tracing::error!("Failed to get database connection: {}", e);
            tower_sessions::session_store::Error::Backend(e.to_string())
        })?;

        // Extract user_id from session data if it exists
        let user_id = session_record
            .data
            .get("authenticated_user_id")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<Uuid>().ok());

        // Serialize session data to bytes
        let data_bytes = serde_json::to_vec(&session_record.data).map_err(|e| {
            tracing::error!("Failed to serialize session data: {}", e);
            tower_sessions::session_store::Error::Encode(e.to_string())
        })?;

        // Convert OffsetDateTime to chrono DateTime
        let expiry_chrono = chrono::DateTime::from_timestamp(
            session_record.expiry_date.unix_timestamp(),
            session_record.expiry_date.nanosecond(),
        )
        .ok_or_else(|| {
            tracing::error!("Failed to convert expiry date");
            tower_sessions::session_store::Error::Backend("Invalid expiry date".to_string())
        })?
        .fixed_offset();

        sessions::save_session()
            .bind(
                &client,
                &session_record.id.to_string(),
                &data_bytes,
                &expiry_chrono,
                &user_id,
            )
            .one()
            .await
            .map_err(|e| {
                tracing::error!("Failed to save session: {}", e);
                tower_sessions::session_store::Error::Backend(e.to_string())
            })?;

        Ok(())
    }

    async fn load(&self, session_id: &Id) -> tower_sessions::session_store::Result<Option<Record>> {
        let client = self.pool.get().await.map_err(|e| {
            tracing::error!("Failed to get database connection: {}", e);
            tower_sessions::session_store::Error::Backend(e.to_string())
        })?;

        let session = sessions::load_session()
            .bind(&client, &session_id.to_string())
            .opt()
            .await
            .map_err(|e| {
                tracing::error!("Failed to load session: {}", e);
                tower_sessions::session_store::Error::Backend(e.to_string())
            })?;

        match session {
            Some(session) => {
                // Deserialize session data from bytes
                let data: std::collections::HashMap<String, serde_json::Value> =
                    serde_json::from_slice(&session.data).map_err(|e| {
                        tracing::error!("Failed to deserialize session data: {}", e);
                        tower_sessions::session_store::Error::Decode(e.to_string())
                    })?;

                // Convert chrono DateTime to OffsetDateTime
                let expiry_time = OffsetDateTime::from_unix_timestamp(
                    session.expiry_date.timestamp(),
                )
                .map_err(|e| {
                    tracing::error!("Failed to convert expiry date: {}", e);
                    tower_sessions::session_store::Error::Backend(e.to_string())
                })?;

                let record = Record {
                    id: session_id.clone(),
                    data,
                    expiry_date: expiry_time,
                };
                Ok(Some(record))
            }
            None => Ok(None),
        }
    }

    async fn delete(&self, session_id: &Id) -> tower_sessions::session_store::Result<()> {
        let client = self.pool.get().await.map_err(|e| {
            tracing::error!("Failed to get database connection: {}", e);
            tower_sessions::session_store::Error::Backend(e.to_string())
        })?;

        sessions::delete_session()
            .bind(&client, &session_id.to_string())
            .await
            .map_err(|e| {
                tracing::error!("Failed to delete session: {}", e);
                tower_sessions::session_store::Error::Backend(e.to_string())
            })?;

        Ok(())
    }
}

// startup

/*
 * Webauthn RS server side app state and setup  code.
 */

// Configure the Webauthn instance by using the WebauthnBuilder. This defines
// the options needed for your site, and has some implications. One of these is that
// you can NOT change your rp_id (relying party id), without invalidating all
// webauthn credentials. Remember, rp_id is derived from your URL origin, meaning
// that it is your effective domain name.

#[derive(Clone)]
pub struct User {
    pub id: Uuid,
    pub username: String,
    pub passkeys: Vec<Passkey>,
}

// TODO de-duplicate these two somehow?
impl TryInto<User> for users::GetUserById {
    // TODO use a proper error type?
    type Error = String;

    fn try_into(self) -> Result<User, Self::Error> {
        Ok(User {
            id: self.id,
            username: self.username,
            passkeys: serde_json::from_value(self.passkeys).map_err(|e| e.to_string())?,
        })
    }
}

impl TryInto<User> for users::GetUserByUsername {
    type Error = String;

    fn try_into(self) -> Result<User, Self::Error> {
        Ok(User {
            id: self.id,
            username: self.username,
            passkeys: serde_json::from_value(self.passkeys).map_err(|e| e.to_string())?,
        })
    }
}

pub trait UserStore {
    async fn save(&mut self, user: User) -> Result<(), String>;
    async fn load_by_id(&self, id: &Uuid) -> Result<Option<User>, String>;
    async fn load_by_username(&self, username: &str) -> Result<Option<User>, String>;
}

#[derive(Clone)]
pub struct InMemoryUserStore {
    users: HashMap<String, User>,
}

impl UserStore for InMemoryUserStore {
    async fn save(&mut self, user: User) -> Result<(), String> {
        self.users.insert(user.username.clone(), user);
        Ok(())
    }

    async fn load_by_id(&self, id: &Uuid) -> Result<Option<User>, String> {
        Ok(self
            .users
            .values()
            .find(|u| u.id == *id)
            .map(|u| u.to_owned()))
    }

    async fn load_by_username(&self, username: &str) -> Result<Option<User>, String> {
        Ok(self.users.get(username).map(|u| u.to_owned()))
    }
}

#[derive(Clone)]
pub struct PostgresUserStore {
    pub pool: Pool,
}

impl UserStore for PostgresUserStore {
    async fn save(&mut self, user: User) -> Result<(), String> {
        let client = self.pool.get().await.unwrap();
        let passkeys = serde_json::to_value(&user.passkeys).unwrap();

        users::create_user()
            .bind(&client, &user.id, &user.username, &passkeys)
            .all()
            .await
            .map_err(|e| e.to_string())
            .map(|_| ())
    }

    async fn load_by_id(&self, id: &Uuid) -> Result<Option<User>, String> {
        let client = self.pool.get().await.unwrap();

        users::get_user_by_id()
            .bind(&client, id)
            .opt()
            .await
            .map_err(|e| e.to_string())
            .and_then(|user| match user {
                Some(user) => Ok(Some(user.try_into()?)),
                None => Ok(None),
            })
    }

    async fn load_by_username(&self, username: &str) -> Result<Option<User>, String> {
        let client = self.pool.get().await.unwrap();

        users::get_user_by_username()
            .bind(&client, &username)
            .opt()
            .await
            .map_err(|e| e.to_string())
            .and_then(|user| match user {
                Some(user) => Ok(Some(user.try_into()?)),
                None => Ok(None),
            })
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
        let rp_id = ConfigurationVariable::RelyingPartyId
            .load()
            .expect("TBW_RELYING_PARTY_ID must be set");
        // Url containing the effective domain name
        // MUST include the port number!

        let rp_origin = Url::parse(&format!(
            "{}://{}:{}",
            ConfigurationVariable::HttpProtocol
                .load()
                .expect("TBW_HTTP_PROTOCOL must be set"),
            ConfigurationVariable::HttpDomain
                .load()
                .expect("TBW_HTTP_DOMAIN must be set"),
            ConfigurationVariable::HttpPort
                .load()
                .expect("TBW_HTTP_PORT must be set")
        ))
        .expect("Invalid URL");

        let builder = WebauthnBuilder::new(&rp_id, &rp_origin).expect("Invalid configuration");

        // Now, with the builder you can define other options.
        // Set a "nice" relying party name. Has no security properties and
        // may be changed in the future.
        let rp_name = ConfigurationVariable::RelyingPartyName
            .load()
            .expect("TBW_RELYING_PARTY_NAME must be set");

        let builder = builder.rp_name(&rp_name);

        // Consume the builder and create our webauthn instance.
        let webauthn = Arc::new(builder.build().expect("Invalid configuration"));

        let users = Arc::new(Mutex::new(users));
        AppState { webauthn, users }
    }
}

/*
 * Webauthn RS auth handlers.
 * These files use webauthn to process the data received from each route, and are closely tied to axum
 */

// 2. The first step a client (user) will carry out is requesting a credential to be
// registered. We need to provide a challenge for this. The work flow will be:
//
//          ┌───────────────┐     ┌───────────────┐      ┌───────────────┐
//          │ Authenticator │     │    Browser    │      │     Site      │
//          └───────────────┘     └───────────────┘      └───────────────┘
//                  │                     │                      │
//                  │                     │     1. Start Reg     │
//                  │                     │─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─▶│
//                  │                     │                      │
//                  │                     │     2. Challenge     │
//                  │                     │◀ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ┤
//                  │                     │                      │
//                  │  3. Select Token    │                      │
//             ─ ─ ─│◀ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─│                      │
//  4. Verify │     │                     │                      │
//                  │  4. Yield PubKey    │                      │
//            └ ─ ─▶│─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─▶                      │
//                  │                     │                      │
//                  │                     │  5. Send Reg Opts    │
//                  │                     │─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─▶│─ ─ ─
//                  │                     │                      │     │ 5. Verify
//                  │                     │                      │         PubKey
//                  │                     │                      │◀─ ─ ┘
//                  │                     │                      │─ ─ ─
//                  │                     │                      │     │ 6. Persist
//                  │                     │                      │       Credential
//                  │                     │                      │◀─ ─ ┘
//                  │                     │                      │
//                  │                     │                      │
//
// In this step, we are responding to the start reg(istration) request, and providing
// the challenge to the browser.

pub async fn start_register(
    Extension(app_state): Extension<AppState<PostgresUserStore>>,
    session: Session,
    Path(username): Path<String>,
) -> Result<impl IntoResponse, WebauthnError> {
    //info!("Start register");
    // We get the username from the URL, but you could get this via form submission or
    // some other process. In some parts of Webauthn, you could also use this as a "display name"
    // instead of a username. Generally you should consider that the user *can* and *will* change
    // their username at any time.

    // Since a user's username could change at anytime, we need to bind to a unique id.
    // We use uuid's for this purpose, and you should generate these randomly. If the
    // username does exist and is found, we can match back to our unique id. This is
    // important in authentication, where presented credentials may *only* provide
    // the unique id, and not the username!

    let user_unique_id = {
        app_state
            .users
            .lock()
            .await
            .load_by_username(&username)
            .await
            .map(|mu| mu.map(|u| u.id).unwrap_or(Uuid::new_v4()))
            .map_err(|e| {
                tracing::error!("Failed to load user: {}", e);
                WebauthnError::Unknown
            })?
    };

    // Remove any previous registrations that may have occured from the session.
    let _ = session.remove_value("reg_state").await;

    // If the user has any other credentials, we exclude these here so they can't be duplicate registered.
    // It also hints to the browser that only new credentials should be "blinked" for interaction.
    let exclude_credentials = {
        let users_guard = app_state.users.lock().await;

        let user = users_guard.load_by_username(&username).await.map_err(|e| {
            tracing::error!("Failed to load user: {}", e);
            WebauthnError::Unknown
        })?;

        user.map(|u| u.passkeys.iter().map(|sk| sk.cred_id().clone()).collect())
    };

    let res = match app_state.webauthn.start_passkey_registration(
        user_unique_id,
        &username,
        &username,
        exclude_credentials,
    ) {
        Ok((ccr, reg_state)) => {
            // Note that due to the session store in use being a server side memory store, this is
            // safe to store the reg_state into the session since it is not client controlled and
            // not open to replay attacks. If this was a cookie store, this would be UNSAFE.
            session
                .insert("reg_state", (username, user_unique_id, reg_state))
                .await
                .expect("Failed to insert");
            //info!("Registration Successful!");
            Json(ccr)
        }
        Err(_) => {
            //info!("challenge_register -> {:?}", e);
            return Err(WebauthnError::Unknown);
        }
    };
    Ok(res)
}

// 3. The browser has completed it's steps and the user has created a public key
// on their device. Now we have the registration options sent to us, and we need
// to verify these and persist them.

#[axum::debug_handler]
pub async fn finish_register(
    Extension(app_state): Extension<AppState<PostgresUserStore>>,
    session: Session,
    Json(reg): Json<RegisterPublicKeyCredential>,
) -> Result<impl IntoResponse, ErrorResponse> {
    //let (username, user_unique_id, reg_state) = match session.get("reg_state").await? {
    //    Some((username, user_unique_id, reg_state)) => (username, user_unique_id, reg_state),
    //    None => {
    //        //error!("Failed to get session");
    //        return Err(WebauthnError::CorruptSession);
    //    }
    //};

    let (username, user_unique_id, reg_state): (String, Uuid, PasskeyRegistration) = session
        .get("reg_state")
        .await
        .unwrap_or(None)
        .ok_or(WebauthnError::CorruptSession)?;

    let _ = session.remove_value("reg_state").await;

    let res = match app_state
        .webauthn
        .finish_passkey_registration(&reg, &reg_state)
    {
        Ok(sk) => {
            let mut users_guard = app_state.users.lock().await;

            let to_write = match users_guard
                .load_by_username(username.as_str())
                .await
                .map_err(|e| {
                    tracing::error!("Failed to load user: {}", e);
                    WebauthnError::Unknown
                })? {
                Some(mut user) => {
                    user.passkeys.push(sk.clone());
                    user
                }
                None => User {
                    id: user_unique_id,
                    username: username.to_string(),
                    passkeys: vec![sk.clone()],
                },
            };

            users_guard.save(to_write).await.map_err(|e| {
                tracing::error!("Failed to save user: {}", e);
                WebauthnError::Unknown
            })?;

            StatusCode::OK
        }
        Err(e) => {
            println!("challenge_register -> {e:?}");
            //error!("challenge_register -> {:?}", e);
            StatusCode::BAD_REQUEST
        }
    };

    Ok(res)
}

// 4. Now that our public key has been registered, we can authenticate a user and verify
// that they are the holder of that security token. The work flow is similar to registration.
//
//          ┌───────────────┐     ┌───────────────┐      ┌───────────────┐
//          │ Authenticator │     │    Browser    │      │     Site      │
//          └───────────────┘     └───────────────┘      └───────────────┘
//                  │                     │                      │
//                  │                     │     1. Start Auth    │
//                  │                     │─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─▶│
//                  │                     │                      │
//                  │                     │     2. Challenge     │
//                  │                     │◀ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ┤
//                  │                     │                      │
//                  │  3. Select Token    │                      │
//             ─ ─ ─│◀ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─│                      │
//  4. Verify │     │                     │                      │
//                  │    4. Yield Sig     │                      │
//            └ ─ ─▶│─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─▶                      │
//                  │                     │    5. Send Auth      │
//                  │                     │        Opts          │
//                  │                     │─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─▶│─ ─ ─
//                  │                     │                      │     │ 5. Verify
//                  │                     │                      │          Sig
//                  │                     │                      │◀─ ─ ┘
//                  │                     │                      │
//                  │                     │                      │
//
// The user indicates the wish to start authentication and we need to provide a challenge.

pub async fn start_authentication(
    Extension(app_state): Extension<AppState<PostgresUserStore>>,
    session: Session,
    Path(username): Path<String>,
) -> Result<impl IntoResponse, WebauthnError> {
    //info!("Start Authentication");
    // We get the username from the URL, but you could get this via form submission or
    // some other process.

    // Remove any previous authentication that may have occured from the session.
    let _ = session.remove_value("auth_state").await;

    // Get the set of keys that the user possesses
    let users_guard = app_state.users.lock().await;

    // Look up their unique id from the username
    let user = users_guard
        .load_by_username(&username)
        .await
        .map_err(|e| {
            tracing::error!("Failed to load user: {}", e);
            WebauthnError::Unknown
        })?
        .ok_or(WebauthnError::UserNotFound)?;

    let user_unique_id = user.id;
    let allow_credentials = user.passkeys.clone();

    let res = match app_state
        .webauthn
        .start_passkey_authentication(&allow_credentials)
    {
        Ok((rcr, auth_state)) => {
            // Drop the mutex to allow the mut borrows below to proceed
            drop(users_guard);

            // Note that due to the session store in use being a server side memory store, this is
            // safe to store the auth_state into the session since it is not client controlled and
            // not open to replay attacks. If this was a cookie store, this would be UNSAFE.
            session
                .insert("auth_state", (user_unique_id, auth_state))
                .await
                .expect("Failed to insert");

            Json(rcr)
        }
        Err(_) => {
            //info!("challenge_authenticate -> {:?}", e);
            return Err(WebauthnError::Unknown);
        }
    };
    Ok(res)
}

// 5. The browser and user have completed their part of the processing. Only in the
// case that the webauthn authenticate call returns Ok, is authentication considered
// a success. If the browser does not complete this call, or *any* error occurs,
// this is an authentication failure.

pub async fn finish_authentication(
    Extension(app_state): Extension<AppState<PostgresUserStore>>,
    session: Session,
    Json(auth): Json<PublicKeyCredential>,
) -> Result<impl IntoResponse, ErrorResponse> {
    let (user_unique_id, auth_state): (Uuid, PasskeyAuthentication) = session
        .get("auth_state")
        .await
        .unwrap_or(None)
        .ok_or(WebauthnError::CorruptSession)?;

    let _ = session.remove_value("auth_state").await;

    let res = match app_state
        .webauthn
        .finish_passkey_authentication(&auth, &auth_state)
    {
        Ok(auth_result) => {
            let users_guard = app_state.users.lock().await;

            // Update the credential counter, if possible.
            users_guard
                .load_by_id(&user_unique_id)
                .await
                .map_err(|e| {
                    tracing::error!("Failed to load user: {}", e);
                    WebauthnError::Unknown
                })?
                .map(|mut u| {
                    let keys = &mut u.passkeys;
                    keys.iter_mut().for_each(|sk| {
                        // This will update the credential if it's the matching
                        // one. Otherwise it's ignored. That is why it is safe to
                        // iterate this over the full list.
                        sk.update_credential(&auth_result);
                    })
                })
                .ok_or(WebauthnError::UserHasNoCredentials)?;

            // Set session variable to track authenticated user
            let _ = session
                .insert("authenticated_user_id", user_unique_id)
                .await;

            Ok(StatusCode::OK)
        }
        Err(e) => {
            tracing::error!("Failed to authenticate user: {:?}", e);
            Err(StatusCode::BAD_REQUEST)
        }
    };
    //info!("Authentication Successful!");
    Ok(res)
}

pub async fn protect_route(
    session: Session,
    request: Request,
    next: Next,
) -> Result<impl IntoResponse, StatusCode> {
    match session.get::<Uuid>("authenticated_user_id").await {
        Ok(Some(_user_id)) => Ok(next.run(request).await),
        _ => {
            let redirect_url = format!(
                "/login?next={}",
                &urlencoding::encode(request.uri().to_string().as_str())
            );

            Ok(Redirect::to(redirect_url.as_str()).into_response())
        }
    }
}

#[derive(Template)]
#[template(path = "login.html")]
pub struct LoginTemplate;

pub async fn show_login() -> Result<impl IntoResponse, StatusCode> {
    let template = LoginTemplate;
    match template.render() {
        Ok(html) => Ok(Html(html)),
        Err(e) => {
            tracing::error!("Error rendering login template: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn logout(session: Session) -> Result<impl IntoResponse, StatusCode> {
    session.delete().await.map_err(|e| {
        tracing::error!("Error deleting session: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    tracing::info!("User logged out successfully");
    Ok(Redirect::to("/login"))
}

pub fn router() -> axum::Router {
    use axum::routing::{get, post};

    axum::Router::new()
        .route("/register_start/{username}", post(start_register))
        .route("/register_finish", post(finish_register))
        .route("/login_start/{username}", post(start_authentication))
        .route("/login_finish", post(finish_authentication))
        .route("/login", get(show_login))
        .route("/logout", post(logout))
}
