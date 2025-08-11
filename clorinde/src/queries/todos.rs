// This file was generated with `clorinde`. Do not modify.

#[derive(Clone, Copy, Debug)]
pub struct GetTodoByIdParams {
    pub id: i32,
    pub user_id: uuid::Uuid,
}
#[derive(Debug)]
pub struct CreateTodoParams<T1: crate::StringSql> {
    pub name: T1,
    pub user_id: uuid::Uuid,
}
#[derive(Clone, Copy, Debug)]
pub struct CompleteTodoParams {
    pub id: i32,
    pub user_id: uuid::Uuid,
}
#[derive(Clone, Copy, Debug)]
pub struct UncompleteTodoParams {
    pub id: i32,
    pub user_id: uuid::Uuid,
}
#[derive(Clone, Copy, Debug)]
pub struct DeleteTodoParams {
    pub id: i32,
    pub user_id: uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct GetAllTodos {
    pub id: i32,
    pub name: String,
    pub completed_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
pub struct GetAllTodosBorrowed<'a> {
    pub id: i32,
    pub name: &'a str,
    pub completed_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
impl<'a> From<GetAllTodosBorrowed<'a>> for GetAllTodos {
    fn from(
        GetAllTodosBorrowed {
            id,
            name,
            completed_at,
            created_at,
            updated_at,
        }: GetAllTodosBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            completed_at,
            created_at,
            updated_at,
        }
    }
}
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct GetTodoById {
    pub id: i32,
    pub name: String,
    pub completed_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
pub struct GetTodoByIdBorrowed<'a> {
    pub id: i32,
    pub name: &'a str,
    pub completed_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
impl<'a> From<GetTodoByIdBorrowed<'a>> for GetTodoById {
    fn from(
        GetTodoByIdBorrowed {
            id,
            name,
            completed_at,
            created_at,
            updated_at,
        }: GetTodoByIdBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            completed_at,
            created_at,
            updated_at,
        }
    }
}
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct CreateTodo {
    pub id: i32,
    pub name: String,
    pub completed_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
pub struct CreateTodoBorrowed<'a> {
    pub id: i32,
    pub name: &'a str,
    pub completed_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
impl<'a> From<CreateTodoBorrowed<'a>> for CreateTodo {
    fn from(
        CreateTodoBorrowed {
            id,
            name,
            completed_at,
            created_at,
            updated_at,
        }: CreateTodoBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            completed_at,
            created_at,
            updated_at,
        }
    }
}
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct CompleteTodo {
    pub id: i32,
    pub name: String,
    pub completed_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
pub struct CompleteTodoBorrowed<'a> {
    pub id: i32,
    pub name: &'a str,
    pub completed_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
impl<'a> From<CompleteTodoBorrowed<'a>> for CompleteTodo {
    fn from(
        CompleteTodoBorrowed {
            id,
            name,
            completed_at,
            created_at,
            updated_at,
        }: CompleteTodoBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            completed_at,
            created_at,
            updated_at,
        }
    }
}
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct UncompleteTodo {
    pub id: i32,
    pub name: String,
    pub completed_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
pub struct UncompleteTodoBorrowed<'a> {
    pub id: i32,
    pub name: &'a str,
    pub completed_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
impl<'a> From<UncompleteTodoBorrowed<'a>> for UncompleteTodo {
    fn from(
        UncompleteTodoBorrowed {
            id,
            name,
            completed_at,
            created_at,
            updated_at,
        }: UncompleteTodoBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            completed_at,
            created_at,
            updated_at,
        }
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct GetAllTodosQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<GetAllTodosBorrowed, tokio_postgres::Error>,
    mapper: fn(GetAllTodosBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> GetAllTodosQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(GetAllTodosBorrowed) -> R,
    ) -> GetAllTodosQuery<'c, 'a, 's, C, R, N> {
        GetAllTodosQuery {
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
pub struct GetTodoByIdQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<GetTodoByIdBorrowed, tokio_postgres::Error>,
    mapper: fn(GetTodoByIdBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> GetTodoByIdQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(GetTodoByIdBorrowed) -> R,
    ) -> GetTodoByIdQuery<'c, 'a, 's, C, R, N> {
        GetTodoByIdQuery {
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
pub struct CreateTodoQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<CreateTodoBorrowed, tokio_postgres::Error>,
    mapper: fn(CreateTodoBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> CreateTodoQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(CreateTodoBorrowed) -> R,
    ) -> CreateTodoQuery<'c, 'a, 's, C, R, N> {
        CreateTodoQuery {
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
pub struct CompleteTodoQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<CompleteTodoBorrowed, tokio_postgres::Error>,
    mapper: fn(CompleteTodoBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> CompleteTodoQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(CompleteTodoBorrowed) -> R,
    ) -> CompleteTodoQuery<'c, 'a, 's, C, R, N> {
        CompleteTodoQuery {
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
pub struct UncompleteTodoQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<UncompleteTodoBorrowed, tokio_postgres::Error>,
    mapper: fn(UncompleteTodoBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> UncompleteTodoQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(UncompleteTodoBorrowed) -> R,
    ) -> UncompleteTodoQuery<'c, 'a, 's, C, R, N> {
        UncompleteTodoQuery {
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
pub struct GetAllTodosStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn get_all_todos() -> GetAllTodosStmt {
    GetAllTodosStmt(
        "SELECT todos.id, todos.name, todos.completed_at, todos.created_at, todos.updated_at FROM todos WHERE todos.user_id = $1 ORDER BY todos.created_at DESC",
        None,
    )
}
impl GetAllTodosStmt {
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
    ) -> GetAllTodosQuery<'c, 'a, 's, C, GetAllTodos, 1> {
        GetAllTodosQuery {
            client,
            params: [user_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<GetAllTodosBorrowed, tokio_postgres::Error> {
                    Ok(GetAllTodosBorrowed {
                        id: row.try_get(0)?,
                        name: row.try_get(1)?,
                        completed_at: row.try_get(2)?,
                        created_at: row.try_get(3)?,
                        updated_at: row.try_get(4)?,
                    })
                },
            mapper: |it| GetAllTodos::from(it),
        }
    }
}
pub struct GetTodoByIdStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn get_todo_by_id() -> GetTodoByIdStmt {
    GetTodoByIdStmt(
        "SELECT t.id, t.name, t.completed_at, t.created_at, t.updated_at FROM todos t WHERE t.id = $1 AND t.user_id = $2",
        None,
    )
}
impl GetTodoByIdStmt {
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
    ) -> GetTodoByIdQuery<'c, 'a, 's, C, GetTodoById, 2> {
        GetTodoByIdQuery {
            client,
            params: [id, user_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<GetTodoByIdBorrowed, tokio_postgres::Error> {
                    Ok(GetTodoByIdBorrowed {
                        id: row.try_get(0)?,
                        name: row.try_get(1)?,
                        completed_at: row.try_get(2)?,
                        created_at: row.try_get(3)?,
                        updated_at: row.try_get(4)?,
                    })
                },
            mapper: |it| GetTodoById::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        GetTodoByIdParams,
        GetTodoByIdQuery<'c, 'a, 's, C, GetTodoById, 2>,
        C,
    > for GetTodoByIdStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a GetTodoByIdParams,
    ) -> GetTodoByIdQuery<'c, 'a, 's, C, GetTodoById, 2> {
        self.bind(client, &params.id, &params.user_id)
    }
}
pub struct CreateTodoStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn create_todo() -> CreateTodoStmt {
    CreateTodoStmt(
        "INSERT INTO todos (name, user_id) VALUES ($1, $2) RETURNING id, name, completed_at, created_at, updated_at",
        None,
    )
}
impl CreateTodoStmt {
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
    ) -> CreateTodoQuery<'c, 'a, 's, C, CreateTodo, 2> {
        CreateTodoQuery {
            client,
            params: [name, user_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<CreateTodoBorrowed, tokio_postgres::Error> {
                    Ok(CreateTodoBorrowed {
                        id: row.try_get(0)?,
                        name: row.try_get(1)?,
                        completed_at: row.try_get(2)?,
                        created_at: row.try_get(3)?,
                        updated_at: row.try_get(4)?,
                    })
                },
            mapper: |it| CreateTodo::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient, T1: crate::StringSql>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        CreateTodoParams<T1>,
        CreateTodoQuery<'c, 'a, 's, C, CreateTodo, 2>,
        C,
    > for CreateTodoStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a CreateTodoParams<T1>,
    ) -> CreateTodoQuery<'c, 'a, 's, C, CreateTodo, 2> {
        self.bind(client, &params.name, &params.user_id)
    }
}
pub struct CompleteTodoStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn complete_todo() -> CompleteTodoStmt {
    CompleteTodoStmt(
        "UPDATE todos SET completed_at = NOW() WHERE id = $1 AND user_id = $2 RETURNING id, name, completed_at, created_at, updated_at",
        None,
    )
}
impl CompleteTodoStmt {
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
    ) -> CompleteTodoQuery<'c, 'a, 's, C, CompleteTodo, 2> {
        CompleteTodoQuery {
            client,
            params: [id, user_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<CompleteTodoBorrowed, tokio_postgres::Error> {
                    Ok(CompleteTodoBorrowed {
                        id: row.try_get(0)?,
                        name: row.try_get(1)?,
                        completed_at: row.try_get(2)?,
                        created_at: row.try_get(3)?,
                        updated_at: row.try_get(4)?,
                    })
                },
            mapper: |it| CompleteTodo::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        CompleteTodoParams,
        CompleteTodoQuery<'c, 'a, 's, C, CompleteTodo, 2>,
        C,
    > for CompleteTodoStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a CompleteTodoParams,
    ) -> CompleteTodoQuery<'c, 'a, 's, C, CompleteTodo, 2> {
        self.bind(client, &params.id, &params.user_id)
    }
}
pub struct UncompleteTodoStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn uncomplete_todo() -> UncompleteTodoStmt {
    UncompleteTodoStmt(
        "UPDATE todos SET completed_at = NULL WHERE id = $1 AND user_id = $2 RETURNING id, name, completed_at, created_at, updated_at",
        None,
    )
}
impl UncompleteTodoStmt {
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
    ) -> UncompleteTodoQuery<'c, 'a, 's, C, UncompleteTodo, 2> {
        UncompleteTodoQuery {
            client,
            params: [id, user_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<UncompleteTodoBorrowed, tokio_postgres::Error> {
                Ok(UncompleteTodoBorrowed {
                    id: row.try_get(0)?,
                    name: row.try_get(1)?,
                    completed_at: row.try_get(2)?,
                    created_at: row.try_get(3)?,
                    updated_at: row.try_get(4)?,
                })
            },
            mapper: |it| UncompleteTodo::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        UncompleteTodoParams,
        UncompleteTodoQuery<'c, 'a, 's, C, UncompleteTodo, 2>,
        C,
    > for UncompleteTodoStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a UncompleteTodoParams,
    ) -> UncompleteTodoQuery<'c, 'a, 's, C, UncompleteTodo, 2> {
        self.bind(client, &params.id, &params.user_id)
    }
}
pub struct DeleteTodoStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn delete_todo() -> DeleteTodoStmt {
    DeleteTodoStmt("DELETE FROM todos WHERE id = $1 AND user_id = $2", None)
}
impl DeleteTodoStmt {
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
        DeleteTodoParams,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for DeleteTodoStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a DeleteTodoParams,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(client, &params.id, &params.user_id))
    }
}
