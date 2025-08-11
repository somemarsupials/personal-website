// This file was generated with `clorinde`. Do not modify.

#[derive(Debug)]
pub struct CreateSessionParams<T1: crate::StringSql, T2: crate::BytesSql> {
    pub id: T1,
    pub data: T2,
    pub expiry_date: chrono::DateTime<chrono::FixedOffset>,
    pub user_id: Option<uuid::Uuid>,
}
#[derive(Debug)]
pub struct SaveSessionParams<T1: crate::StringSql, T2: crate::BytesSql> {
    pub id: T1,
    pub data: T2,
    pub expiry_date: chrono::DateTime<chrono::FixedOffset>,
    pub user_id: Option<uuid::Uuid>,
}
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct CreateSession {
    pub id: String,
    pub data: Vec<u8>,
    pub expiry_date: chrono::DateTime<chrono::FixedOffset>,
    pub user_id: Option<uuid::Uuid>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
pub struct CreateSessionBorrowed<'a> {
    pub id: &'a str,
    pub data: &'a [u8],
    pub expiry_date: chrono::DateTime<chrono::FixedOffset>,
    pub user_id: Option<uuid::Uuid>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
impl<'a> From<CreateSessionBorrowed<'a>> for CreateSession {
    fn from(
        CreateSessionBorrowed {
            id,
            data,
            expiry_date,
            user_id,
            created_at,
            updated_at,
        }: CreateSessionBorrowed<'a>,
    ) -> Self {
        Self {
            id: id.into(),
            data: data.into(),
            expiry_date,
            user_id,
            created_at,
            updated_at,
        }
    }
}
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct LoadSession {
    pub id: String,
    pub data: Vec<u8>,
    pub expiry_date: chrono::DateTime<chrono::FixedOffset>,
    pub user_id: Option<uuid::Uuid>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
pub struct LoadSessionBorrowed<'a> {
    pub id: &'a str,
    pub data: &'a [u8],
    pub expiry_date: chrono::DateTime<chrono::FixedOffset>,
    pub user_id: Option<uuid::Uuid>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
impl<'a> From<LoadSessionBorrowed<'a>> for LoadSession {
    fn from(
        LoadSessionBorrowed {
            id,
            data,
            expiry_date,
            user_id,
            created_at,
            updated_at,
        }: LoadSessionBorrowed<'a>,
    ) -> Self {
        Self {
            id: id.into(),
            data: data.into(),
            expiry_date,
            user_id,
            created_at,
            updated_at,
        }
    }
}
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct SaveSession {
    pub id: String,
    pub data: Vec<u8>,
    pub expiry_date: chrono::DateTime<chrono::FixedOffset>,
    pub user_id: Option<uuid::Uuid>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
pub struct SaveSessionBorrowed<'a> {
    pub id: &'a str,
    pub data: &'a [u8],
    pub expiry_date: chrono::DateTime<chrono::FixedOffset>,
    pub user_id: Option<uuid::Uuid>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
impl<'a> From<SaveSessionBorrowed<'a>> for SaveSession {
    fn from(
        SaveSessionBorrowed {
            id,
            data,
            expiry_date,
            user_id,
            created_at,
            updated_at,
        }: SaveSessionBorrowed<'a>,
    ) -> Self {
        Self {
            id: id.into(),
            data: data.into(),
            expiry_date,
            user_id,
            created_at,
            updated_at,
        }
    }
}
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct GetSessionsByUser {
    pub id: String,
    pub data: Vec<u8>,
    pub expiry_date: chrono::DateTime<chrono::FixedOffset>,
    pub user_id: Option<uuid::Uuid>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
pub struct GetSessionsByUserBorrowed<'a> {
    pub id: &'a str,
    pub data: &'a [u8],
    pub expiry_date: chrono::DateTime<chrono::FixedOffset>,
    pub user_id: Option<uuid::Uuid>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
impl<'a> From<GetSessionsByUserBorrowed<'a>> for GetSessionsByUser {
    fn from(
        GetSessionsByUserBorrowed {
            id,
            data,
            expiry_date,
            user_id,
            created_at,
            updated_at,
        }: GetSessionsByUserBorrowed<'a>,
    ) -> Self {
        Self {
            id: id.into(),
            data: data.into(),
            expiry_date,
            user_id,
            created_at,
            updated_at,
        }
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct CreateSessionQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<CreateSessionBorrowed, tokio_postgres::Error>,
    mapper: fn(CreateSessionBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> CreateSessionQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(CreateSessionBorrowed) -> R,
    ) -> CreateSessionQuery<'c, 'a, 's, C, R, N> {
        CreateSessionQuery {
            client: self.client,
            params: self.params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row =
            crate::client::async_::one(self.client, self.query, &self.params, self.cached).await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row =
            crate::client::async_::opt(self.client, self.query, &self.params, self.cached).await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            crate::slice_iter(&self.params),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct LoadSessionQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<LoadSessionBorrowed, tokio_postgres::Error>,
    mapper: fn(LoadSessionBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> LoadSessionQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(LoadSessionBorrowed) -> R,
    ) -> LoadSessionQuery<'c, 'a, 's, C, R, N> {
        LoadSessionQuery {
            client: self.client,
            params: self.params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row =
            crate::client::async_::one(self.client, self.query, &self.params, self.cached).await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row =
            crate::client::async_::opt(self.client, self.query, &self.params, self.cached).await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            crate::slice_iter(&self.params),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct SaveSessionQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<SaveSessionBorrowed, tokio_postgres::Error>,
    mapper: fn(SaveSessionBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> SaveSessionQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(SaveSessionBorrowed) -> R,
    ) -> SaveSessionQuery<'c, 'a, 's, C, R, N> {
        SaveSessionQuery {
            client: self.client,
            params: self.params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row =
            crate::client::async_::one(self.client, self.query, &self.params, self.cached).await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row =
            crate::client::async_::opt(self.client, self.query, &self.params, self.cached).await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            crate::slice_iter(&self.params),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct GetSessionsByUserQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<GetSessionsByUserBorrowed, tokio_postgres::Error>,
    mapper: fn(GetSessionsByUserBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> GetSessionsByUserQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(GetSessionsByUserBorrowed) -> R,
    ) -> GetSessionsByUserQuery<'c, 'a, 's, C, R, N> {
        GetSessionsByUserQuery {
            client: self.client,
            params: self.params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row =
            crate::client::async_::one(self.client, self.query, &self.params, self.cached).await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row =
            crate::client::async_::opt(self.client, self.query, &self.params, self.cached).await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            crate::slice_iter(&self.params),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct CreateSessionStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn create_session() -> CreateSessionStmt {
    CreateSessionStmt(
        "INSERT INTO sessions (id, data, expiry_date, user_id) VALUES ($1, $2, $3, $4) RETURNING id, data, expiry_date, user_id, created_at, updated_at",
        None,
    )
}
impl CreateSessionStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient, T1: crate::StringSql, T2: crate::BytesSql>(
        &'s self,
        client: &'c C,
        id: &'a T1,
        data: &'a T2,
        expiry_date: &'a chrono::DateTime<chrono::FixedOffset>,
        user_id: &'a Option<uuid::Uuid>,
    ) -> CreateSessionQuery<'c, 'a, 's, C, CreateSession, 4> {
        CreateSessionQuery {
            client,
            params: [id, data, expiry_date, user_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<CreateSessionBorrowed, tokio_postgres::Error> {
                    Ok(CreateSessionBorrowed {
                        id: row.try_get(0)?,
                        data: row.try_get(1)?,
                        expiry_date: row.try_get(2)?,
                        user_id: row.try_get(3)?,
                        created_at: row.try_get(4)?,
                        updated_at: row.try_get(5)?,
                    })
                },
            mapper: |it| CreateSession::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient, T1: crate::StringSql, T2: crate::BytesSql>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        CreateSessionParams<T1, T2>,
        CreateSessionQuery<'c, 'a, 's, C, CreateSession, 4>,
        C,
    > for CreateSessionStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a CreateSessionParams<T1, T2>,
    ) -> CreateSessionQuery<'c, 'a, 's, C, CreateSession, 4> {
        self.bind(
            client,
            &params.id,
            &params.data,
            &params.expiry_date,
            &params.user_id,
        )
    }
}
pub struct LoadSessionStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn load_session() -> LoadSessionStmt {
    LoadSessionStmt(
        "SELECT id, data, expiry_date, user_id, created_at, updated_at FROM sessions WHERE id = $1 AND expiry_date > NOW()",
        None,
    )
}
impl LoadSessionStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient, T1: crate::StringSql>(
        &'s self,
        client: &'c C,
        id: &'a T1,
    ) -> LoadSessionQuery<'c, 'a, 's, C, LoadSession, 1> {
        LoadSessionQuery {
            client,
            params: [id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<LoadSessionBorrowed, tokio_postgres::Error> {
                    Ok(LoadSessionBorrowed {
                        id: row.try_get(0)?,
                        data: row.try_get(1)?,
                        expiry_date: row.try_get(2)?,
                        user_id: row.try_get(3)?,
                        created_at: row.try_get(4)?,
                        updated_at: row.try_get(5)?,
                    })
                },
            mapper: |it| LoadSession::from(it),
        }
    }
}
pub struct SaveSessionStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn save_session() -> SaveSessionStmt {
    SaveSessionStmt(
        "INSERT INTO sessions (id, data, expiry_date, user_id) VALUES ($1, $2, $3, $4) ON CONFLICT (id) DO UPDATE SET data = EXCLUDED.data, expiry_date = EXCLUDED.expiry_date, user_id = EXCLUDED.user_id, updated_at = NOW() RETURNING id, data, expiry_date, user_id, created_at, updated_at",
        None,
    )
}
impl SaveSessionStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient, T1: crate::StringSql, T2: crate::BytesSql>(
        &'s self,
        client: &'c C,
        id: &'a T1,
        data: &'a T2,
        expiry_date: &'a chrono::DateTime<chrono::FixedOffset>,
        user_id: &'a Option<uuid::Uuid>,
    ) -> SaveSessionQuery<'c, 'a, 's, C, SaveSession, 4> {
        SaveSessionQuery {
            client,
            params: [id, data, expiry_date, user_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<SaveSessionBorrowed, tokio_postgres::Error> {
                    Ok(SaveSessionBorrowed {
                        id: row.try_get(0)?,
                        data: row.try_get(1)?,
                        expiry_date: row.try_get(2)?,
                        user_id: row.try_get(3)?,
                        created_at: row.try_get(4)?,
                        updated_at: row.try_get(5)?,
                    })
                },
            mapper: |it| SaveSession::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient, T1: crate::StringSql, T2: crate::BytesSql>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        SaveSessionParams<T1, T2>,
        SaveSessionQuery<'c, 'a, 's, C, SaveSession, 4>,
        C,
    > for SaveSessionStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a SaveSessionParams<T1, T2>,
    ) -> SaveSessionQuery<'c, 'a, 's, C, SaveSession, 4> {
        self.bind(
            client,
            &params.id,
            &params.data,
            &params.expiry_date,
            &params.user_id,
        )
    }
}
pub struct DeleteSessionStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn delete_session() -> DeleteSessionStmt {
    DeleteSessionStmt("DELETE FROM sessions WHERE id = $1", None)
}
impl DeleteSessionStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub async fn bind<'c, 'a, 's, C: GenericClient, T1: crate::StringSql>(
        &'s self,
        client: &'c C,
        id: &'a T1,
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[id]).await
    }
}
pub struct CleanupExpiredSessionsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn cleanup_expired_sessions() -> CleanupExpiredSessionsStmt {
    CleanupExpiredSessionsStmt("DELETE FROM sessions WHERE expiry_date <= NOW()", None)
}
impl CleanupExpiredSessionsStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub async fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[]).await
    }
}
pub struct GetSessionsByUserStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn get_sessions_by_user() -> GetSessionsByUserStmt {
    GetSessionsByUserStmt(
        "SELECT id, data, expiry_date, user_id, created_at, updated_at FROM sessions WHERE user_id = $1 AND expiry_date > NOW() ORDER BY created_at DESC",
        None,
    )
}
impl GetSessionsByUserStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
        user_id: &'a uuid::Uuid,
    ) -> GetSessionsByUserQuery<'c, 'a, 's, C, GetSessionsByUser, 1> {
        GetSessionsByUserQuery {
            client,
            params: [user_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<GetSessionsByUserBorrowed, tokio_postgres::Error> {
                Ok(GetSessionsByUserBorrowed {
                    id: row.try_get(0)?,
                    data: row.try_get(1)?,
                    expiry_date: row.try_get(2)?,
                    user_id: row.try_get(3)?,
                    created_at: row.try_get(4)?,
                    updated_at: row.try_get(5)?,
                })
            },
            mapper: |it| GetSessionsByUser::from(it),
        }
    }
}
