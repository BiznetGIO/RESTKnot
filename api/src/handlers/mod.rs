pub mod domain;
pub mod health;
pub mod meta;
pub mod record;
pub mod rtype;
pub mod ttl;
pub mod user;

use std::sync::Arc;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::router::AppState;

pub fn router(state: Arc<AppState>) -> OpenApiRouter {
    OpenApiRouter::new()
        // domain
        .routes(routes!(domain::all))
        .routes(routes!(domain::find))
        .routes(routes!(domain::by_user))
        .routes(routes!(domain::create))
        .routes(routes!(domain::delete))
        // health
        .routes(routes!(health::ping))
        .routes(routes!(health::health))
        .routes(routes!(health::all))
        // meta
        .routes(routes!(meta::version))
        .routes(routes!(meta::config))
        // record
        .routes(routes!(record::all))
        .routes(routes!(record::one))
        .routes(routes!(record::create))
        .routes(routes!(record::update))
        .routes(routes!(record::delete))
        // type
        .routes(routes!(rtype::all))
        .routes(routes!(rtype::one))
        .routes(routes!(rtype::create))
        .routes(routes!(rtype::update))
        .routes(routes!(rtype::delete))
        // ttl
        .routes(routes!(ttl::all))
        .routes(routes!(ttl::one))
        .routes(routes!(ttl::create))
        .routes(routes!(ttl::update))
        .routes(routes!(ttl::delete))
        // user
        .routes(routes!(user::all))
        .routes(routes!(user::find))
        .routes(routes!(user::create))
        .routes(routes!(user::update))
        .routes(routes!(user::delete))
        .with_state(state)
}
