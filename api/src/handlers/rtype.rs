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
        rtype::{RecordType, RecordTypeInput},
    },
    router::AppState,
    services::rtype as service,
};

#[utoipa::path(
    get,
    path = "/type/list",
    security(("api_key" = [])),
    responses(
        (status = 200, description = "All record types", body = Data<Vec<RecordType>>),
        (status = 401, description = "Missing or wrong `X-API-Key`"),
    ),
)]
pub async fn all(
    _: ApiKey,
    State(state): State<Arc<AppState>>,
) -> Result<Data<Vec<RecordType>>, crate::Error> {
    let types = service::all(&state.db).await?;
    Ok(Data::list(types))
}

#[utoipa::path(
    get,
    path = "/type/list/{type_id}",
    security(("api_key" = [])),
    params(("type_id" = i64, Path, description = "Record type id")),
    responses(
        (status = 200, description = "The record type", body = Data<RecordType>),
        (status = 401, description = "Missing or wrong `X-API-Key`"),
        (status = 404, description = "Record type not found"),
    ),
)]
pub async fn one(
    _: ApiKey,
    State(state): State<Arc<AppState>>,
    Path(type_id): Path<i64>,
) -> Result<Data<RecordType>, crate::Error> {
    let record_type = service::one(&state.db, type_id).await?;
    Ok(Data::new(record_type))
}

#[utoipa::path(
    post,
    path = "/type/add",
    security(("api_key" = [])),
    request_body(content = RecordTypeInput, content_type = "application/x-www-form-urlencoded"),
    responses(
        (status = 201, description = "Record type created", body = Data<RecordType>),
        (status = 400, description = "Invalid `type`"),
        (status = 401, description = "Missing or wrong `X-API-Key`"),
    ),
)]
pub async fn create(
    _: ApiKey,
    State(state): State<Arc<AppState>>,
    Form(input): Form<RecordTypeInput>,
) -> Result<Data<RecordType>, crate::Error> {
    let record_type = service::create(&state.db, &input).await?;
    Ok(Data::created(record_type))
}

#[utoipa::path(
    put,
    path = "/type/edit/{type_id}",
    security(("api_key" = [])),
    params(("type_id" = i64, Path, description = "Record type id")),
    request_body(content = RecordTypeInput, content_type = "application/x-www-form-urlencoded"),
    responses(
        (status = 200, description = "Record type updated", body = Data<RecordType>),
        (status = 400, description = "Invalid `type`"),
        (status = 401, description = "Missing or wrong `X-API-Key`"),
        (status = 404, description = "Record type not found"),
    ),
)]
pub async fn update(
    _: ApiKey,
    State(state): State<Arc<AppState>>,
    Path(type_id): Path<i64>,
    Form(input): Form<RecordTypeInput>,
) -> Result<Data<RecordType>, crate::Error> {
    let record_type = service::update(&state.db, type_id, &input).await?;
    Ok(Data::new(record_type))
}

#[utoipa::path(
    delete,
    path = "/type/delete/{type_id}",
    security(("api_key" = [])),
    params(("type_id" = i64, Path, description = "Record type id")),
    responses(
        (status = 204, description = "Record type deleted"),
        (status = 401, description = "Missing or wrong `X-API-Key`"),
        (status = 404, description = "Record type not found"),
    ),
)]
pub async fn delete(
    _: ApiKey,
    State(state): State<Arc<AppState>>,
    Path(type_id): Path<i64>,
) -> Result<StatusCode, crate::Error> {
    service::delete(&state.db, type_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
