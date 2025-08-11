use clorinde::queries::users;
use serde::Serialize;
use webauthn_rs::prelude::*;

#[derive(Clone, Debug, Serialize)]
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
