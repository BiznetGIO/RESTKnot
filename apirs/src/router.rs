use axum::Router;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_redoc::{Redoc, Servable};
use utoipa_swagger_ui::SwaggerUi;

use crate::{config, handlers};

pub async fn create(config: config::Config) -> Result<Router, crate::Error> {
    #[derive(OpenApi)]
    #[openapi(
        tags(
            (name = "API", description = "RESTKnot API")
        ),
    )]
    struct ApiDoc;

    let (router, api) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .merge(handlers::router())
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
