use std::sync::Arc;

use axum::Router;
use utoipa::{
    Modify, OpenApi,
    openapi::security::{ApiKey, ApiKeyValue, SecurityScheme},
};
use utoipa_axum::router::OpenApiRouter;
use utoipa_redoc::{Redoc, Servable};
use utoipa_swagger_ui::SwaggerUi;

use crate::{config, db::Db, handlers, models::meta::Config as ClusterConfig, services};

pub struct AppState {
    pub api_key: String,
    pub cluster: ClusterConfig,
    pub db: Db,
}

/// Lets Swagger UI send the `X-API-Key` header.
struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "api_key",
            SecurityScheme::ApiKey(ApiKey::Header(ApiKeyValue::new("X-API-Key"))),
        );
    }
}

pub async fn create(db: Db, config: config::Config) -> Result<Router, crate::Error> {
    let cluster = services::meta::load_config(&config.config_file)?;
    let state = Arc::new(AppState {
        api_key: config.api_key.clone(),
        cluster,
        db,
    });

    #[derive(OpenApi)]
    #[openapi(
        modifiers(&SecurityAddon),
        tags(
            (name = "API", description = "RESTKnot API")
        ),
    )]
    struct ApiDoc;

    let (router, api) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .merge(handlers::router(state))
        .split_for_parts();

    let router = if let config::Env::Production = config.env {
        router
    } else {
        router
            .merge(SwaggerUi::new("/swagger").url("/api-docs/openapi.json", api.clone()))
            .merge(Redoc::with_url("/redoc", api.clone()))
    };

    Ok(router)
}
