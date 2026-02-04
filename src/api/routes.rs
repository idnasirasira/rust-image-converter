use axum::{
    routing::{get, post},
    Router,
};
use tower_http::{
    cors::{Any, CorsLayer},

    trace::TraceLayer,
};
use super::handlers;
use tower_governor::{governor::GovernorConfigBuilder, GovernorLayer, key_extractor::SmartIpKeyExtractor};

use std::sync::Arc;
use crate::AppState;

pub fn app(state: Arc<AppState>) -> Router {
    // CORS configuration
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);
        
    // Rate Limit: 60 requests/minute (1 req/sec) with burst of 10
    // This prevents abuse while allowing normal usage
    let governor_conf = Arc::new(
        GovernorConfigBuilder::default()
            .per_second(1)
            .burst_size(10)
            .key_extractor(SmartIpKeyExtractor)
            .finish()
            .unwrap(),
    );

    // Routes
    let api_routes = Router::new()
        .route("/convert/single", post(handlers::convert_single))
        .route("/convert/bulk", post(handlers::convert_bulk))
        // Limit request body size to 50MB for now to prevent OOM
        .layer(axum::extract::DefaultBodyLimit::max(50 * 1024 * 1024))
        // Apply Rate Limiting
        .layer(GovernorLayer { config: governor_conf });

    Router::new()
        .route("/health", get(|| async { "OK" }))
        .nest("/api", api_routes)
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
