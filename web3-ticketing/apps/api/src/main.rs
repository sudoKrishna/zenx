// src/main.rs
use axum::{Router, routing::{get, post}};
use std::sync::Arc;
use tokio::net::TcpListener;

mod routes;
mod services;
mod models;
mod middleware;

pub struct AppState {
    pub db: sqlx::PgPool,
    pub redis: redis::Client,
    pub circuit_breaker: Arc<CircuitBreaker>,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::init();

    let db = sqlx::PgPool::connect("postgresql://admin:secret@localhost/ticketing")
        .await.unwrap();

    let redis = redis::Client::open("redis://127.0.0.1:6379").unwrap();

    let state = Arc::new(AppState {
        db,
        redis,
        circuit_breaker: Arc::new(CircuitBreaker::new()),
    });

    let app = Router::new()
        .route("/events", get(routes::events::list_events))
        .route("/tickets/join-queue", post(routes::queue::join_waiting_room))
        .route("/tickets/claim", post(routes::queue::claim_ticket))
        .route("/ws/queue-status", get(routes::ws::queue_websocket))
        .with_state(state);

    let listener = TcpListener::bind("0.0.0.0:8080").await.unwrap();
    println!("🚀 Server running on :8080");
    axum::serve(listener, app).await.unwrap();
}