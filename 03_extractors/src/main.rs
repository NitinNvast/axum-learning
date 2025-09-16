use axum::{
    Router,
    extract::{Json, Path, Query},
    routing::{get, post},
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Search {
    q: String,
}

async fn query(Query(params): Query<Search>) -> String {
    format!("Searching for: {}", params.q)
}

async fn path(Path(id): Path<u32>) -> String {
    format!("Item id: {id}")
}

#[derive(Deserialize)]
struct Input {
    name: String,
}

async fn json(Json(input): Json<Input>) -> String {
    format!("Hello {}", input.name)
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/query", get(query))
        .route("/path/{id}", get(path))
        .route("/json", post(json));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("http://127.0.0.1:3000");

    axum::serve(listener, app).await.unwrap();
}
