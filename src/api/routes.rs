use axum::{
    routing::{get, post},
    Router,
};
use tower_http::{
    cors::{Any, CorsLayer},

    trace::TraceLayer,
};
use super::handlers;

use std::sync::Arc;
use crate::AppState;

pub fn app(state: Arc<AppState>) -> Router {
    // CORS configuration
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);
        
    // Routes
    let api_routes = Router::new()
        .route("/convert/single", post(handlers::convert_single))
        .route("/convert/bulk", post(handlers::convert_bulk))
        // Limit request body size to 50MB for now to prevent OOM
        .layer(axum::extract::DefaultBodyLimit::max(50 * 1024 * 1024));

    Router::new()
        .route("/health", get(|| async { "OK" }))
        .nest("/api", api_routes)
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
