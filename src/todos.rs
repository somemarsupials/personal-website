use askama::Template;
use axum::extract::{Form, Path};
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Redirect};
use axum::routing::{delete, get, post, put};
use axum::{Extension, Router, middleware};
use clorinde::deadpool_postgres::Pool;
use clorinde::queries::{tags, todo_tags, todos};
use serde::Deserialize;
use tower_sessions::Session;
use webauthn_rs::prelude::Uuid;

use crate::authentication::protect_route;

// Helper function to get user_id from session
async fn get_user_id_from_session(session: &Session) -> Result<Uuid, StatusCode> {
    session
        .get::<Uuid>("authenticated_user_id")
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::UNAUTHORIZED)
}

#[derive(Template)]
#[template(path = "todos.html")]
struct TodosTemplate {
    todos: Vec<(todos::GetAllTodos, Vec<todo_tags::GetTagsByTodo>)>,
}

#[derive(Template)]
#[template(path = "create_todo.html")]
struct CreateTodoTemplate;

#[derive(Template)]
#[template(path = "todo_detail.html")]
struct TodoDetailTemplate {
    todo: todos::GetTodoById,
    tags: Vec<todo_tags::GetTagsByTodo>,
    all_tags: Vec<tags::GetAllTags>,
}

#[derive(Deserialize)]
struct CreateTodoForm {
    name: String,
}

#[derive(Deserialize)]
struct AddTagForm {
    tag_name: String,
}

async fn list_todos(
    Extension(pool): Extension<Pool>,
    session: Session,
) -> Result<impl IntoResponse, StatusCode> {
    let user_id = get_user_id_from_session(&session).await?;
    let client = pool.get().await.unwrap();

    let todos = todos::get_all_todos()
        .bind(&client, &user_id)
        .all()
        .await
        .map_err(|e| {
            tracing::error!("Error getting all todos: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    let tags = todo_tags::get_tags_by_todo()
        .bind(&client, &user_id)
        .all()
        .await
        .map_err(|e| {
            tracing::error!("Error getting tags by todo: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    // TODO computationally this sucks
    let template = TodosTemplate {
        todos: todos
            .into_iter()
            .map(|todo| {
                (
                    todo.clone(),
                    tags.iter()
                        .filter(|tag| tag.todo_id == todo.id)
                        .cloned()
                        .collect(),
                )
            })
            .collect(),
    };

    match template.render() {
        Ok(html) => Ok(Html(html)),
        Err(e) => {
            tracing::error!("Error rendering template: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

async fn show_create_todo() -> Result<impl IntoResponse, StatusCode> {
    let template = CreateTodoTemplate;
    match template.render() {
        Ok(html) => Ok(Html(html)),
        Err(e) => {
            tracing::error!("Error rendering create todo template: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

async fn create_todo(
    Extension(pool): Extension<Pool>,
    session: Session,
    Form(form): Form<CreateTodoForm>,
) -> Result<impl IntoResponse, StatusCode> {
    let user_id = get_user_id_from_session(&session).await?;
    let client = pool.get().await.unwrap();

    let result = clorinde::queries::todos::create_todo()
        .bind(&client, &form.name, &user_id)
        .one()
        .await;

    match result {
        Ok(_todo) => {
            tracing::info!("Created todo: {}", form.name);
            Ok(Redirect::to("/todos"))
        }
        Err(e) => {
            tracing::error!("Error creating todo: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

async fn complete_todo(
    Extension(pool): Extension<Pool>,
    session: Session,
    Path(id): Path<i32>,
) -> Result<impl IntoResponse, StatusCode> {
    let user_id = get_user_id_from_session(&session).await?;
    let client = pool.get().await.unwrap();
    let result = todos::complete_todo().bind(&client, &id, &user_id).one().await;

    match result {
        Ok(_todo) => {
            tracing::info!("Completed todo with id: {}", id);
            Ok(Redirect::to("/todos"))
        }
        Err(e) => {
            tracing::error!("Error completing todo: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

async fn uncomplete_todo(
    Extension(pool): Extension<Pool>,
    session: Session,
    Path(id): Path<i32>,
) -> Result<impl IntoResponse, StatusCode> {
    let user_id = get_user_id_from_session(&session).await?;
    let client = pool.get().await.unwrap();
    let result = todos::uncomplete_todo().bind(&client, &id, &user_id).one().await;

    match result {
        Ok(_todo) => {
            tracing::info!("Uncompleted todo with id: {}", id);
            Ok(Redirect::to("/todos"))
        }
        Err(e) => {
            tracing::error!("Error uncompleting todo: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

async fn show_todo(
    Extension(pool): Extension<Pool>,
    session: Session,
    Path(id): Path<i32>,
) -> Result<impl IntoResponse, StatusCode> {
    let user_id = get_user_id_from_session(&session).await?;
    let client = pool.get().await.unwrap();

    let todo = todos::get_todo_by_id()
        .bind(&client, &id, &user_id)
        .one()
        .await
        .map_err(|e| {
            tracing::error!("Error getting todo by id: {}", e);
            StatusCode::NOT_FOUND
        })?;

    let all_todo_tags = todo_tags::get_tags_by_todo()
        .bind(&client, &user_id)
        .all()
        .await
        .map_err(|e| {
            tracing::error!("Error getting tags by todo: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    let tags: Vec<todo_tags::GetTagsByTodo> = all_todo_tags
        .into_iter()
        .filter(|tag| tag.todo_id == todo.id)
        .collect();

    let all_tags = tags::get_all_tags()
        .bind(&client, &user_id)
        .all()
        .await
        .map_err(|e| {
            tracing::error!("Error getting all tags: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    let template = TodoDetailTemplate {
        todo,
        tags,
        all_tags,
    };

    match template.render() {
        Ok(html) => Ok(Html(html)),
        Err(e) => {
            tracing::error!("Error rendering todo detail template: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

async fn delete_todo(
    Extension(pool): Extension<Pool>,
    session: Session,
    Path(id): Path<i32>,
) -> Result<impl IntoResponse, StatusCode> {
    let user_id = get_user_id_from_session(&session).await?;
    let client = pool.get().await.unwrap();

    let result = todos::delete_todo().bind(&client, &id, &user_id).await;

    match result {
        Ok(_todo) => {
            tracing::info!("Deleted todo with id: {}", id);
            Ok(Redirect::to("/todos"))
        }
        Err(e) => {
            tracing::error!("Error deleting todo: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

async fn add_tag(
    Extension(pool): Extension<Pool>,
    session: Session,
    Path(id): Path<i32>,
    Form(form): Form<AddTagForm>,
) -> Result<impl IntoResponse, StatusCode> {
    let user_id = get_user_id_from_session(&session).await?;
    let client = pool.get().await.unwrap();

    let tag = tags::get_or_create_tag()
        .bind(&client, &form.tag_name, &user_id)
        .one()
        .await
        .map_err(|e| {
            tracing::error!("Error getting tag by name: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    let tag_result = todo_tags::add_tag_to_todo()
        .bind(&client, &id, &tag.id, &user_id)
        .await;

    match tag_result {
        Ok(_) => {
            tracing::info!("Added tag '{}' to todo with id: {}", form.tag_name, id);
            Ok(Redirect::to(&format!("/todos/{id}")))
        }
        Err(e) => {
            tracing::error!("Error adding tag to todo: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

async fn remove_tag(
    Extension(pool): Extension<Pool>,
    session: Session,
    Path((todo_id, tag_id)): Path<(i32, i32)>,
) -> Result<impl IntoResponse, StatusCode> {
    let user_id = get_user_id_from_session(&session).await?;
    let client = pool.get().await.unwrap();

    let result = todo_tags::remove_tag_from_todo()
        .bind(&client, &todo_id, &tag_id, &user_id)
        .await;

    match result {
        Ok(rows_affected) => {
            if rows_affected > 0 {
                tracing::info!(
                    "Removed tag with id {} from todo with id: {}",
                    tag_id,
                    todo_id
                );
            } else {
                tracing::warn!(
                    "No tag removed - tag {} was not associated with todo {}",
                    tag_id,
                    todo_id
                );
            }
            Ok(Redirect::to(&format!("/todos/{todo_id}")))
        }
        Err(e) => {
            tracing::error!("Error removing tag from todo: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub fn router() -> Router {
    Router::new()
        .route("/todos", get(list_todos))
        .route("/todos", post(create_todo))
        .route("/todos/new", get(show_create_todo))
        .route("/todos/{id}", get(show_todo))
        .route("/todos/{id}", delete(delete_todo))
        .route("/todos/{id}/complete", put(complete_todo))
        .route("/todos/{id}/uncomplete", put(uncomplete_todo))
        .route("/todos/{id}/tags", post(add_tag))
        .route("/todos/{todo_id}/tags/{tag_id}", delete(remove_tag))
        .layer(middleware::from_fn(protect_route))
}
