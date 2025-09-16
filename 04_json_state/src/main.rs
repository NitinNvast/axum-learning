use axum::{Router, extract::State, response::Json, routing::get};
use serde::Serialize;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
struct AppState {
    counter: Arc<Mutex<i32>>,
}

#[derive(Serialize)]
struct Counter {
    value: i32,
}

async fn get_counter(State(state): State<AppState>) -> Json<Counter> {
    let val = *state.counter.lock().unwrap();
    Json(Counter { value: val })
}

#[tokio::main]
async fn main() {
    let state = AppState {
        counter: Arc::new(Mutex::new(42)),
    };

    let app = Router::new()
        .route("/counter", get(get_counter))
        .with_state(state);

    println!("http://127.0.0.1:3000");

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    axum::serve(listener, app).await.unwrap();
}
