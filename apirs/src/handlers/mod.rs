pub mod health;
pub mod meta;

use utoipa_axum::{router::OpenApiRouter, routes};

pub fn router() -> OpenApiRouter {
    OpenApiRouter::new()
        // health
        .routes(routes!(health::ping))
        // meta
        .routes(routes!(meta::version))
}
