pub mod health;
pub mod meta;

use std::sync::Arc;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::router::AppState;

pub fn router(state: Arc<AppState>) -> OpenApiRouter {
    OpenApiRouter::new()
        // health
        .routes(routes!(health::ping))
        // meta
        .routes(routes!(meta::version))
        .routes(routes!(meta::config))
        .with_state(state)
}
