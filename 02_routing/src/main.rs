use axum::{
    Router,
    extract::Path,
    routing::{get, post},
};

async fn root() -> &'static str {
    "Root route"
}

async fn greet(Path(name): Path<String>) -> String {
    format!("Hello, {name}!")
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(root))
        .route("/hello/{name}", get(greet))
        .route("/submit", post(|| async { "Form submitted" }));

    println!("http://127.0.0.1:3000");

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    axum::serve(listener, app).await.unwrap();
}
