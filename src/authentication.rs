use axum::{
    extract::{Extension, Json, Path},
    http::StatusCode,
    response::{ErrorResponse, IntoResponse, Response},
};
use serde::Serialize;
use std::collections::HashMap;
use std::error::Error;
use std::fmt::Display;
use std::sync::Arc;
use tokio::sync::Mutex;
use tower_sessions::Session;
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
    id: Uuid,
    username: String,
    keys: Vec<Passkey>,
}

pub trait UserStore: Default {
    fn save(&mut self, user: User) -> Result<(), String>;
    fn load_by_id(&self, id: &Uuid) -> Result<Option<User>, String>;
    fn load_by_username(&self, username: &str) -> Result<Option<User>, String>;
}

#[derive(Clone, Default)]
pub struct InMemoryUserStore {
    users: HashMap<String, User>,
}

impl UserStore for InMemoryUserStore {
    fn save(&mut self, user: User) -> Result<(), String> {
        self.users.insert(user.username.clone(), user);
        Ok(())
    }

    fn load_by_id(&self, id: &Uuid) -> Result<Option<User>, String> {
        Ok(self
            .users
            .values()
            .find(|u| u.id == *id)
            .map(|u| u.to_owned()))
    }

    fn load_by_username(&self, username: &str) -> Result<Option<User>, String> {
        Ok(self.users.get(username).map(|u| u.to_owned()))
    }
}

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
        let rp_id = ConfigurationVariable::RelyingPartyId.load();
        // Url containing the effective domain name
        // MUST include the port number!

        let rp_origin = Url::parse(&format!(
            "{}://{}:{}",
            ConfigurationVariable::HttpProtocol.load(),
            ConfigurationVariable::HttpDomain.load(),
            ConfigurationVariable::HttpPort.load()
        ))
        .expect("Invalid URL");

        let builder = WebauthnBuilder::new(&rp_id, &rp_origin).expect("Invalid configuration");

        // Now, with the builder you can define other options.
        // Set a "nice" relying party name. Has no security properties and
        // may be changed in the future.
        let rp_name = ConfigurationVariable::RelyingPartyName.load();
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
    Extension(app_state): Extension<AppState<InMemoryUserStore>>,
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
            .map(|mu| mu.map(|u| u.id).unwrap_or(Uuid::new_v4()))
            .map_err(|_| WebauthnError::Unknown)?
    };

    // Remove any previous registrations that may have occured from the session.
    let _ = session.remove_value("reg_state").await;

    // If the user has any other credentials, we exclude these here so they can't be duplicate registered.
    // It also hints to the browser that only new credentials should be "blinked" for interaction.
    let exclude_credentials = {
        let users_guard = app_state.users.lock().await;

        let user = users_guard
            .load_by_username(&username)
            .map_err(|_| WebauthnError::Unknown)?;

        user.map(|u| u.keys.iter().map(|sk| sk.cred_id().clone()).collect())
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
    Extension(app_state): Extension<AppState<InMemoryUserStore>>,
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

    let (username, user_unique_id, reg_state): (String, Uuid, PasskeyRegistration) =
        match session.get("reg_state").await.unwrap_or(None) {
            Some((username, user_unique_id, reg_state)) => (username, user_unique_id, reg_state),
            None => {
                //error!("Failed to get session");
                return Err(ErrorResponse::from(WebauthnError::CorruptSession));
            }
        };

    let _ = session.remove_value("reg_state").await;

    let res = match app_state
        .webauthn
        .finish_passkey_registration(&reg, &reg_state)
    {
        Ok(sk) => {
            let mut users_guard = app_state.users.lock().await;

            //TODO: This is where we would store the credential in a db, or persist them in some other way.
            let to_write = match users_guard
                .load_by_username(username.as_str())
                .map_err(|_| WebauthnError::Unknown)?
            {
                Some(mut user) => {
                    user.keys.push(sk.clone());
                    user
                }
                None => User {
                    id: user_unique_id,
                    username: username.to_string(),
                    keys: vec![sk.clone()],
                },
            };

            users_guard
                .save(to_write)
                .map_err(|_| WebauthnError::Unknown)?;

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
    Extension(app_state): Extension<AppState<InMemoryUserStore>>,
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
        .map_err(|_| WebauthnError::Unknown)?
        .ok_or(WebauthnError::UserNotFound)?;

    let user_unique_id = user.id;
    let allow_credentials = user.keys.clone();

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
    Extension(app_state): Extension<AppState<InMemoryUserStore>>,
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
                .map_err(|_| WebauthnError::Unknown)?
                .map(|mut u| {
                    let keys = &mut u.keys;
                    keys.iter_mut().for_each(|sk| {
                        // This will update the credential if it's the matching
                        // one. Otherwise it's ignored. That is why it is safe to
                        // iterate this over the full list.
                        sk.update_credential(&auth_result);
                    })
                })
                .ok_or(WebauthnError::UserHasNoCredentials)?;
            StatusCode::OK
        }
        Err(_) => {
            //info!("challenge_register -> {:?}", e);
            StatusCode::BAD_REQUEST
        }
    };
    //info!("Authentication Successful!");
    Ok(res)
}
