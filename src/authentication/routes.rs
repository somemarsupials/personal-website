use askama::Template;
use axum::{
    extract::{Extension, Json, Path, Request},
    http::StatusCode,
    middleware::Next,
    response::{ErrorResponse, Html, IntoResponse, Redirect},
    routing::{get, post},
};
use tower_sessions::Session;
use webauthn_rs::prelude::*;

use super::{
    app_state::{AppState, WebauthnError},
    user::User,
    user_store::{PostgresUserStore, UserStore},
};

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
    axum::Router::new()
        .route("/register_start/{username}", post(start_register))
        .route("/register_finish", post(finish_register))
        .route("/login_start/{username}", post(start_authentication))
        .route("/login_finish", post(finish_authentication))
        .route("/login", get(show_login))
        .route("/logout", post(logout))
}
