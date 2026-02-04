mod api;
mod core;
mod utils;
mod error;


use std::net::SocketAddr;
use tower_http::services::ServeDir;

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter("rust_image_converter=debug,tower_http=debug")
        .init();

    tracing::info!("Starting All-in-One Image to WebP Converter");

    // Build application router
    // Serves the frontend from the local "static" directory
    let app = api::routes::app()
        .nest_service("/", ServeDir::new("static"));

    // Run app
    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    tracing::info!("Listening on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

