use axum::{
    Router,
    routing::{get, get_service},
};
use tower_http::services::ServeDir;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        // TODO make this dynamic
        .nest_service("/static", get_service(ServeDir::new("./src/static")));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
