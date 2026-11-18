use std::sync::Arc;

use axum::{
    Form,
    extract::{Path, State},
    http::StatusCode,
};

use crate::{
    auth::ApiKey,
    models::{
        response::Data,
        ttl::{Ttl, TtlInput},
    },
    router::AppState,
    services::ttl as service,
};

#[utoipa::path(
    get,
    // Keep the legacy compatibility. HTTP verb shouldn't be here.
    path = "/ttl/list",
    security(("api_key" = [])),
    responses(
        (status = 200, description = "All TTLs", body = Data<Vec<Ttl>>),
        (status = 401, description = "Missing or wrong `X-API-Key`"),
    ),
)]
pub async fn all(
    _: ApiKey,
    State(state): State<Arc<AppState>>,
) -> Result<Data<Vec<Ttl>>, crate::Error> {
    let ttls = service::all(&state.db).await?;
    Ok(Data::list(ttls))
}

#[utoipa::path(
    get,
    path = "/ttl/list/{ttl_id}",
    security(("api_key" = [])),
    params(("ttl_id" = i64, Path, description = "TTL id")),
    responses(
        (status = 200, description = "The TTL", body = Data<Ttl>),
        (status = 401, description = "Missing or wrong `X-API-Key`"),
        (status = 404, description = "TTL not found"),
    ),
)]
pub async fn one(
    _: ApiKey,
    State(state): State<Arc<AppState>>,
    Path(ttl_id): Path<i64>,
) -> Result<Data<Ttl>, crate::Error> {
    let ttl = service::one(&state.db, ttl_id).await?;
    Ok(Data::new(ttl))
}

#[utoipa::path(
    post,
    path = "/ttl/add",
    security(("api_key" = [])),
    request_body(content = TtlInput, content_type = "application/x-www-form-urlencoded"),
    responses(
        (status = 201, description = "TTL created", body = Data<Ttl>),
        (status = 400, description = "Invalid `ttl`"),
        (status = 401, description = "Missing or wrong `X-API-Key`"),
    ),
)]
pub async fn create(
    _: ApiKey,
    State(state): State<Arc<AppState>>,
    Form(input): Form<TtlInput>,
) -> Result<Data<Ttl>, crate::Error> {
    let ttl = service::create(&state.db, &input).await?;
    Ok(Data::created(ttl))
}

#[utoipa::path(
    put,
    path = "/ttl/edit/{ttl_id}",
    security(("api_key" = [])),
    params(("ttl_id" = i64, Path, description = "TTL id")),
    request_body(content = TtlInput, content_type = "application/x-www-form-urlencoded"),
    responses(
        (status = 200, description = "TTL updated", body = Data<Ttl>),
        (status = 400, description = "Invalid `ttl`"),
        (status = 401, description = "Missing or wrong `X-API-Key`"),
        (status = 404, description = "TTL not found"),
    ),
)]
pub async fn update(
    _: ApiKey,
    State(state): State<Arc<AppState>>,
    Path(ttl_id): Path<i64>,
    Form(input): Form<TtlInput>,
) -> Result<Data<Ttl>, crate::Error> {
    let ttl = service::update(&state.db, ttl_id, &input).await?;
    Ok(Data::new(ttl))
}

#[utoipa::path(
    delete,
    path = "/ttl/delete/{ttl_id}",
    security(("api_key" = [])),
    params(("ttl_id" = i64, Path, description = "TTL id")),
    responses(
        (status = 204, description = "TTL deleted"),
        (status = 401, description = "Missing or wrong `X-API-Key`"),
        (status = 404, description = "TTL not found"),
    ),
)]
pub async fn delete(
    _: ApiKey,
    State(state): State<Arc<AppState>>,
    Path(ttl_id): Path<i64>,
) -> Result<StatusCode, crate::Error> {
    service::delete(&state.db, ttl_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
