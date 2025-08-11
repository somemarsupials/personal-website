use clorinde::deadpool_postgres::Pool;
use clorinde::queries::sessions;
use time::OffsetDateTime;
use tower_sessions::{
    ExpiredDeletion, SessionStore,
    session::{Id, Record},
};
use webauthn_rs::prelude::*;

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
