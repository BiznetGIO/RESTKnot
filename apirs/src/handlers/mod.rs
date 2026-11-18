pub mod health;
pub mod meta;
pub mod ttl;

use std::sync::Arc;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::router::AppState;

pub fn router(state: Arc<AppState>) -> OpenApiRouter {
    OpenApiRouter::new()
        // health
        .routes(routes!(health::ping))
        .routes(routes!(health::health))
        // meta
        .routes(routes!(meta::version))
        .routes(routes!(meta::config))
        // ttl
        .routes(routes!(ttl::all))
        .routes(routes!(ttl::one))
        .routes(routes!(ttl::create))
        .routes(routes!(ttl::update))
        .routes(routes!(ttl::delete))
        .with_state(state)
}
