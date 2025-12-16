use axum::{
    Router,
    error_handling::HandleErrorLayer,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use std::convert::Infallible;
use std::time::Duration;
use tower::{
    ServiceBuilder,
    buffer::BufferLayer,
    limit::{ConcurrencyLimitLayer, RateLimitLayer},
    load_shed::LoadShedLayer,
    timeout::TimeoutLayer,
};

async fn index() -> &'static str {
    "welcome to pos app"
}
async fn health() -> &'static str {
    "ok"
}

async fn handle_timeout_error(_err: axum::BoxError) -> impl IntoResponse {
    (StatusCode::REQUEST_TIMEOUT, "Request took too long")
}

async fn handle_rate_limit_error(_err: axum::BoxError) -> impl IntoResponse {
    (StatusCode::TOO_MANY_REQUESTS, "Too many requests")
}

async fn handle_load_shed_error(_err: axum::BoxError) -> impl IntoResponse {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        "Service overloaded, try again later",
    )
}

#[tokio::main]
async fn main() {
    let middleware = ServiceBuilder::new()
        // Load shedding: drop requests early if overloaded
        .layer(HandleErrorLayer::new(handle_load_shed_error))
        .layer(LoadShedLayer::new())
        // Concurrency limit (no error handling needed, it waits)
        .layer(ConcurrencyLimitLayer::new(100))
        // Rate limiting: return 429 when exceeded
        .layer(HandleErrorLayer::new(handle_rate_limit_error))
        .layer(BufferLayer::new(1024)) // Makes the stack clonable
        .layer(RateLimitLayer::new(50, Duration::from_secs(1)))
        // Timeout: return 408/504 when request takes too long
        .layer(HandleErrorLayer::new(handle_timeout_error))
        .layer(TimeoutLayer::new(Duration::from_secs(3)));

    let app = Router::new()
        .route("/", get(index))
        .route("/health", get(health))
        .layer(middleware);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    axum::serve(listener, app).await.unwrap();
}
