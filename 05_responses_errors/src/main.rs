use axum::{
    Json, Router,
    extract::Path,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use serde::Serialize;
use thiserror::Error;

#[derive(Error, Debug)]
enum AppError {
    #[error("Not found!")]
    NotFound,

    #[error("Bad input: {0}")]
    BadInput(String),
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, msg) = match &self {
            AppError::NotFound => (StatusCode::NOT_FOUND, self.to_string()),
            AppError::BadInput(_) => (StatusCode::BAD_REQUEST, self.to_string()),
        };
        let body = Json(ErrorBody { error: msg });
        (status, body).into_response()
    }
}

async fn ok() -> Json<&'static str> {
    Json("All good!")
}

async fn fail() -> Result<Json<&'static str>, AppError> {
    Err(AppError::BadInput("missing field!".into()))
}

async fn may_be_user(id: String) -> Result<Json<String>, AppError> {
    if id == "1" {
        Ok(Json(format!("user {}", id)))
    } else {
        Err(AppError::NotFound)
    }
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(|| async { "Hi......." }))
        .route("/ok", get(ok))
        .route("/fail", get(fail))
        .route(
            "/user/{id}",
            get(|Path(id): Path<String>| async move { may_be_user(id).await }),
        );

    println!("05_responses_errors -> http://127.0.0.1:3000");

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    axum::serve(listener, app).await.unwrap();
}
