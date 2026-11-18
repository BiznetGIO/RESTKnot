use std::sync::Arc;

use axum::{Json, extract::State};

use crate::{
    auth::ApiKey,
    models::{
        meta::{Config, Meta},
        response::Data,
    },
    router::AppState,
    services::meta as service,
};

#[utoipa::path(
    get,
    path = "/meta/version",
    responses(
        (status = 200, description = "Build version", body = Data<Meta>),
    ),
)]
pub async fn version() -> Result<Json<Data<Meta>>, crate::Error> {
    let response = service::version().await?;
    Ok(Json(Data::new(response)))
}

#[utoipa::path(
    get,
    path = "/meta/config",
    security(("api_key" = [])),
    responses(
        (status = 200, description = "Knot servers and Kafka brokers", body = Data<Config>),
        (status = 401, description = "Missing or wrong `X-API-Key`"),
    ),
)]
pub async fn config(
    _: ApiKey,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Data<Config>>, crate::Error> {
    Ok(Json(Data::new(state.cluster.clone())))
}
