use std::convert::Infallible;

use async_stream::stream;
use axum::{
    Router,
    body::Body,
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::{IntoResponse, Response},
    routing::get,
};
use futures::{SinkExt, StreamExt};
use tokio::time::{Duration, interval};

async fn ws_handler(ws: WebSocketUpgrade) -> Response {
    ws.on_upgrade(handle_socket)
}

async fn handle_socket(mut socket: WebSocket) {
    while let Some(Ok(msg)) = socket.next().await {
        if let Message::Text(t) = msg {
            let _ = socket
                .send(Message::Text(format!("echo: {}", t).into())) // ✅ .into()
                .await;
        }
    }
}

async fn sse_handler() -> impl IntoResponse {
    let stream = stream! {
        let mut interval = interval(Duration::from_secs(1));
        let mut counter = 0;
        loop {
            interval.tick().await;
            counter += 1;
            yield Ok::<_, Infallible>(format!("data: tick {}\n\n", counter));
        }
    };

    let body = Body::from_stream(stream);
    (
        [(axum::http::header::CONTENT_TYPE, "text/event-stream")],
        body,
    )
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/ws", get(ws_handler))
        .route("/sse", get(sse_handler));

    println!("08_websocket_sse -> ws://127.0.0.1:3000/ws or /sse");
    axum::serve(
        tokio::net::TcpListener::bind("127.0.0.1:3000")
            .await
            .unwrap(),
        app,
    )
    .await
    .unwrap();
}
