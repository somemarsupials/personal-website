use clorinde::deadpool_postgres::Pool;
use clorinde::queries::users;
use std::collections::HashMap;
use webauthn_rs::prelude::*;

use super::user::User;

#[async_trait::async_trait]
pub trait UserStore {
    async fn save(&mut self, user: User) -> Result<(), String>;
    async fn load_by_id(&self, id: &Uuid) -> Result<Option<User>, String>;
    async fn load_by_username(&self, username: &str) -> Result<Option<User>, String>;
}

#[derive(Clone)]
pub struct InMemoryUserStore {
    users: HashMap<String, User>,
}

impl InMemoryUserStore {
    pub fn new() -> Self {
        Self {
            users: HashMap::new(),
        }
    }
}

#[async_trait::async_trait]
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

impl PostgresUserStore {
    pub fn new(pool: Pool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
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
