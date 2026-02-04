mod api;
mod core;
mod utils;
mod error;


use std::net::SocketAddr;
use tower_http::services::ServeDir;

use std::sync::Arc;
use tokio::sync::Semaphore;

pub struct AppState {
    // Semaphore to limit concurrent heavy image processing tasks
    // This prevents CPU starvation and OOM
    pub semaphore: Arc<Semaphore>,
}

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter("rust_image_converter=debug,tower_http=debug")
        .init();

    tracing::info!("Starting All-in-One Image to WebP Converter");

    // Limit concurrency to available logical CPUs
    let cpu_count = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    let state = Arc::new(AppState {
        semaphore: Arc::new(Semaphore::new(cpu_count)),
    });
    tracing::info!("Concurrency limit set to: {} tasks", cpu_count);

    // Build application router
    // Serves the frontend from the local "static" directory
    let app = api::routes::app(state)
        .nest_service("/", ServeDir::new("static"));

    // Run app
    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    tracing::info!("Listening on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

