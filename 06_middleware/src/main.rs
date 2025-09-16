use axum::{
    Router,
    body::Body,
    extract::Request,
    middleware::{self, Next},
    response::Response,
    routing::get,
};
use tracing::{Level, info};
use tracing_subscriber::FmtSubscriber;

async fn root() -> &'static str {
    "Hello - middleware demo."
}

async fn log_middleware(req: Request<Body>, next: Next) -> Response {
    info!("incoming {} {}", req.method(), req.uri().path());
    next.run(req).await
}

#[tokio::main]
async fn main() {
    // inti tracing
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();

    tracing::subscriber::set_global_default(subscriber).unwrap();

    let app = Router::new()
        .route("/", get(root))
        .layer(middleware::from_fn(log_middleware))
        .layer(tower_http::trace::TraceLayer::new_for_http())
        .route("/next", get(|| async { "Next......." }));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("06_middleware -> http://127.0.0.1:3000");

    axum::serve(listener, app).await.unwrap();
}
