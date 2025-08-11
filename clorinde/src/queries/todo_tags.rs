// This file was generated with `clorinde`. Do not modify.

#[derive(Clone, Copy, Debug)]
pub struct AddTagToTodoParams {
    pub todo_id: i32,
    pub tag_id: i32,
    pub user_id: uuid::Uuid,
}
#[derive(Clone, Copy, Debug)]
pub struct RemoveTagFromTodoParams {
    pub todo_id: i32,
    pub tag_id: i32,
    pub user_id: uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct GetTagsByTodo {
    pub id: i32,
    pub name: String,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
    pub todo_id: i32,
}
pub struct GetTagsByTodoBorrowed<'a> {
    pub id: i32,
    pub name: &'a str,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
    pub todo_id: i32,
}
impl<'a> From<GetTagsByTodoBorrowed<'a>> for GetTagsByTodo {
    fn from(
        GetTagsByTodoBorrowed {
            id,
            name,
            created_at,
            updated_at,
            todo_id,
        }: GetTagsByTodoBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            created_at,
            updated_at,
            todo_id,
        }
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct GetTagsByTodoQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<GetTagsByTodoBorrowed, tokio_postgres::Error>,
    mapper: fn(GetTagsByTodoBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> GetTagsByTodoQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(GetTagsByTodoBorrowed) -> R,
    ) -> GetTagsByTodoQuery<'c, 'a, 's, C, R, N> {
        GetTagsByTodoQuery {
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
pub struct AddTagToTodoStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn add_tag_to_todo() -> AddTagToTodoStmt {
    AddTagToTodoStmt(
        "INSERT INTO todo_tags (todo_id, tag_id) SELECT $1, $2 WHERE EXISTS ( SELECT 1 FROM todos WHERE id = $1 AND user_id = $3 ) AND EXISTS ( SELECT 1 FROM tags WHERE id = $2 AND user_id = $3 ) ON CONFLICT (todo_id, tag_id) DO NOTHING",
        None,
    )
}
impl AddTagToTodoStmt {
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
        todo_id: &'a i32,
        tag_id: &'a i32,
        user_id: &'a uuid::Uuid,
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[todo_id, tag_id, user_id]).await
    }
}
impl<'a, C: GenericClient + Send + Sync>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        AddTagToTodoParams,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for AddTagToTodoStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a AddTagToTodoParams,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(client, &params.todo_id, &params.tag_id, &params.user_id))
    }
}
pub struct RemoveTagFromTodoStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn remove_tag_from_todo() -> RemoveTagFromTodoStmt {
    RemoveTagFromTodoStmt(
        "DELETE FROM todo_tags WHERE todo_id = $1 AND tag_id = $2 AND EXISTS ( SELECT 1 FROM todos WHERE id = $1 AND user_id = $3 ) AND EXISTS ( SELECT 1 FROM tags WHERE id = $2 AND user_id = $3 )",
        None,
    )
}
impl RemoveTagFromTodoStmt {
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
        todo_id: &'a i32,
        tag_id: &'a i32,
        user_id: &'a uuid::Uuid,
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[todo_id, tag_id, user_id]).await
    }
}
impl<'a, C: GenericClient + Send + Sync>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        RemoveTagFromTodoParams,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for RemoveTagFromTodoStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a RemoveTagFromTodoParams,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(client, &params.todo_id, &params.tag_id, &params.user_id))
    }
}
pub struct GetTagsByTodoStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn get_tags_by_todo() -> GetTagsByTodoStmt {
    GetTagsByTodoStmt(
        "SELECT tags.id, tags.name, tags.created_at, tags.updated_at, todo_tags.todo_id FROM tags INNER JOIN todo_tags ON tags.id = todo_tags.tag_id INNER JOIN todos ON todo_tags.todo_id = todos.id WHERE todos.user_id = $1 ORDER BY tags.name ASC",
        None,
    )
}
impl GetTagsByTodoStmt {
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
    ) -> GetTagsByTodoQuery<'c, 'a, 's, C, GetTagsByTodo, 1> {
        GetTagsByTodoQuery {
            client,
            params: [user_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<GetTagsByTodoBorrowed, tokio_postgres::Error> {
                    Ok(GetTagsByTodoBorrowed {
                        id: row.try_get(0)?,
                        name: row.try_get(1)?,
                        created_at: row.try_get(2)?,
                        updated_at: row.try_get(3)?,
                        todo_id: row.try_get(4)?,
                    })
                },
            mapper: |it| GetTagsByTodo::from(it),
        }
    }
}
