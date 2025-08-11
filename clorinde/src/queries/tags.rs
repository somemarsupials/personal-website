// This file was generated with `clorinde`. Do not modify.

#[derive(Debug)]
pub struct CreateTagParams<T1: crate::StringSql> {
    pub name: T1,
    pub user_id: uuid::Uuid,
}
#[derive(Debug)]
pub struct GetOrCreateTagParams<T1: crate::StringSql> {
    pub name: T1,
    pub user_id: uuid::Uuid,
}
#[derive(Clone, Copy, Debug)]
pub struct GetTagByIdParams {
    pub id: i32,
    pub user_id: uuid::Uuid,
}
#[derive(Clone, Copy, Debug)]
pub struct DeleteTagParams {
    pub id: i32,
    pub user_id: uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct GetAllTags {
    pub id: i32,
    pub name: String,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
pub struct GetAllTagsBorrowed<'a> {
    pub id: i32,
    pub name: &'a str,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
impl<'a> From<GetAllTagsBorrowed<'a>> for GetAllTags {
    fn from(
        GetAllTagsBorrowed {
            id,
            name,
            created_at,
            updated_at,
        }: GetAllTagsBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            created_at,
            updated_at,
        }
    }
}
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct CreateTag {
    pub id: i32,
    pub name: String,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
pub struct CreateTagBorrowed<'a> {
    pub id: i32,
    pub name: &'a str,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
impl<'a> From<CreateTagBorrowed<'a>> for CreateTag {
    fn from(
        CreateTagBorrowed {
            id,
            name,
            created_at,
            updated_at,
        }: CreateTagBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            created_at,
            updated_at,
        }
    }
}
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct GetOrCreateTag {
    pub id: i32,
    pub name: String,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
pub struct GetOrCreateTagBorrowed<'a> {
    pub id: i32,
    pub name: &'a str,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
impl<'a> From<GetOrCreateTagBorrowed<'a>> for GetOrCreateTag {
    fn from(
        GetOrCreateTagBorrowed {
            id,
            name,
            created_at,
            updated_at,
        }: GetOrCreateTagBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            created_at,
            updated_at,
        }
    }
}
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct GetTagById {
    pub id: i32,
    pub name: String,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
pub struct GetTagByIdBorrowed<'a> {
    pub id: i32,
    pub name: &'a str,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
impl<'a> From<GetTagByIdBorrowed<'a>> for GetTagById {
    fn from(
        GetTagByIdBorrowed {
            id,
            name,
            created_at,
            updated_at,
        }: GetTagByIdBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            created_at,
            updated_at,
        }
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct GetAllTagsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<GetAllTagsBorrowed, tokio_postgres::Error>,
    mapper: fn(GetAllTagsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> GetAllTagsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(GetAllTagsBorrowed) -> R,
    ) -> GetAllTagsQuery<'c, 'a, 's, C, R, N> {
        GetAllTagsQuery {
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
pub struct CreateTagQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<CreateTagBorrowed, tokio_postgres::Error>,
    mapper: fn(CreateTagBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> CreateTagQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(CreateTagBorrowed) -> R) -> CreateTagQuery<'c, 'a, 's, C, R, N> {
        CreateTagQuery {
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
pub struct GetOrCreateTagQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<GetOrCreateTagBorrowed, tokio_postgres::Error>,
    mapper: fn(GetOrCreateTagBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> GetOrCreateTagQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(GetOrCreateTagBorrowed) -> R,
    ) -> GetOrCreateTagQuery<'c, 'a, 's, C, R, N> {
        GetOrCreateTagQuery {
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
pub struct GetTagByIdQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<GetTagByIdBorrowed, tokio_postgres::Error>,
    mapper: fn(GetTagByIdBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> GetTagByIdQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(GetTagByIdBorrowed) -> R,
    ) -> GetTagByIdQuery<'c, 'a, 's, C, R, N> {
        GetTagByIdQuery {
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
pub struct GetAllTagsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn get_all_tags() -> GetAllTagsStmt {
    GetAllTagsStmt(
        "SELECT id, name, created_at, updated_at FROM tags WHERE user_id = $1 ORDER BY name ASC",
        None,
    )
}
impl GetAllTagsStmt {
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
    ) -> GetAllTagsQuery<'c, 'a, 's, C, GetAllTags, 1> {
        GetAllTagsQuery {
            client,
            params: [user_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<GetAllTagsBorrowed, tokio_postgres::Error> {
                    Ok(GetAllTagsBorrowed {
                        id: row.try_get(0)?,
                        name: row.try_get(1)?,
                        created_at: row.try_get(2)?,
                        updated_at: row.try_get(3)?,
                    })
                },
            mapper: |it| GetAllTags::from(it),
        }
    }
}
pub struct CreateTagStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn create_tag() -> CreateTagStmt {
    CreateTagStmt(
        "INSERT INTO tags (name, user_id) VALUES ($1, $2) ON CONFLICT (name, user_id) DO UPDATE SET name = EXCLUDED.name RETURNING id, name, created_at, updated_at",
        None,
    )
}
impl CreateTagStmt {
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
        name: &'a T1,
        user_id: &'a uuid::Uuid,
    ) -> CreateTagQuery<'c, 'a, 's, C, CreateTag, 2> {
        CreateTagQuery {
            client,
            params: [name, user_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<CreateTagBorrowed, tokio_postgres::Error> {
                    Ok(CreateTagBorrowed {
                        id: row.try_get(0)?,
                        name: row.try_get(1)?,
                        created_at: row.try_get(2)?,
                        updated_at: row.try_get(3)?,
                    })
                },
            mapper: |it| CreateTag::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient, T1: crate::StringSql>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        CreateTagParams<T1>,
        CreateTagQuery<'c, 'a, 's, C, CreateTag, 2>,
        C,
    > for CreateTagStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a CreateTagParams<T1>,
    ) -> CreateTagQuery<'c, 'a, 's, C, CreateTag, 2> {
        self.bind(client, &params.name, &params.user_id)
    }
}
pub struct GetOrCreateTagStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn get_or_create_tag() -> GetOrCreateTagStmt {
    GetOrCreateTagStmt(
        "WITH inserted AS ( INSERT INTO tags (name, user_id) VALUES ($1, $2) ON CONFLICT (name, user_id) DO NOTHING RETURNING id, name, created_at, updated_at ) SELECT id, name, created_at, updated_at FROM inserted UNION ALL SELECT id, name, created_at, updated_at FROM tags WHERE name = $1 AND user_id = $2 AND NOT EXISTS (SELECT 1 FROM inserted)",
        None,
    )
}
impl GetOrCreateTagStmt {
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
        name: &'a T1,
        user_id: &'a uuid::Uuid,
    ) -> GetOrCreateTagQuery<'c, 'a, 's, C, GetOrCreateTag, 2> {
        GetOrCreateTagQuery {
            client,
            params: [name, user_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<GetOrCreateTagBorrowed, tokio_postgres::Error> {
                Ok(GetOrCreateTagBorrowed {
                    id: row.try_get(0)?,
                    name: row.try_get(1)?,
                    created_at: row.try_get(2)?,
                    updated_at: row.try_get(3)?,
                })
            },
            mapper: |it| GetOrCreateTag::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient, T1: crate::StringSql>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        GetOrCreateTagParams<T1>,
        GetOrCreateTagQuery<'c, 'a, 's, C, GetOrCreateTag, 2>,
        C,
    > for GetOrCreateTagStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a GetOrCreateTagParams<T1>,
    ) -> GetOrCreateTagQuery<'c, 'a, 's, C, GetOrCreateTag, 2> {
        self.bind(client, &params.name, &params.user_id)
    }
}
pub struct GetTagByIdStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn get_tag_by_id() -> GetTagByIdStmt {
    GetTagByIdStmt(
        "SELECT id, name, created_at, updated_at FROM tags WHERE id = $1 AND user_id = $2",
        None,
    )
}
impl GetTagByIdStmt {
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
        id: &'a i32,
        user_id: &'a uuid::Uuid,
    ) -> GetTagByIdQuery<'c, 'a, 's, C, GetTagById, 2> {
        GetTagByIdQuery {
            client,
            params: [id, user_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<GetTagByIdBorrowed, tokio_postgres::Error> {
                    Ok(GetTagByIdBorrowed {
                        id: row.try_get(0)?,
                        name: row.try_get(1)?,
                        created_at: row.try_get(2)?,
                        updated_at: row.try_get(3)?,
                    })
                },
            mapper: |it| GetTagById::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        GetTagByIdParams,
        GetTagByIdQuery<'c, 'a, 's, C, GetTagById, 2>,
        C,
    > for GetTagByIdStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a GetTagByIdParams,
    ) -> GetTagByIdQuery<'c, 'a, 's, C, GetTagById, 2> {
        self.bind(client, &params.id, &params.user_id)
    }
}
pub struct DeleteTagStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn delete_tag() -> DeleteTagStmt {
    DeleteTagStmt("DELETE FROM tags WHERE id = $1 AND user_id = $2", None)
}
impl DeleteTagStmt {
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
        id: &'a i32,
        user_id: &'a uuid::Uuid,
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[id, user_id]).await
    }
}
impl<'a, C: GenericClient + Send + Sync>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        DeleteTagParams,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for DeleteTagStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a DeleteTagParams,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(client, &params.id, &params.user_id))
    }
}
