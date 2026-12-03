use std::sync::Arc;

use axum::{
    Form,
    extract::{Path, State},
    http::StatusCode,
};

use crate::{
    auth::ApiKey,
    models::{
        record::{Record, RecordInput},
        response::Data,
    },
    router::AppState,
    services::record as service,
};

#[utoipa::path(
    get,
    // Keep the legacy compatibility. HTTP verb shouldn't be here.
    path = "/record/list",
    security(("api_key" = [])),
    responses(
        (status = 200, description = "All records", body = Data<Vec<Record>>),
        (status = 401, description = "Missing or wrong `X-API-Key`"),
    ),
)]
pub async fn all(
    _: ApiKey,
    State(state): State<Arc<AppState>>,
) -> Result<Data<Vec<Record>>, crate::Error> {
    let records = service::all(&state.db).await?;
    Ok(Data::list(records))
}

#[utoipa::path(
    get,
    path = "/record/list/{record_id}",
    security(("api_key" = [])),
    params(("record_id" = i64, Path, description = "Record id")),
    responses(
        (status = 200, description = "The record", body = Data<Record>),
        (status = 401, description = "Missing or wrong `X-API-Key`"),
        (status = 404, description = "Record not found"),
    ),
)]
pub async fn one(
    _: ApiKey,
    State(state): State<Arc<AppState>>,
    Path(record_id): Path<i64>,
) -> Result<Data<Record>, crate::Error> {
    let record = service::one(&state.db, record_id).await?;
    Ok(Data::new(record))
}

#[utoipa::path(
    post,
    path = "/record/add",
    security(("api_key" = [])),
    request_body(content = RecordInput, content_type = "application/x-www-form-urlencoded"),
    responses(
        (status = 201, description = "Record created and sent to the master", body = Data<Record>),
        (status = 400, description = "Invalid owner, RDATA, or unsupported type"),
        (status = 401, description = "Missing or wrong `X-API-Key`"),
        (status = 404, description = "Zone, type, or TTL not found"),
        (status = 409, description = "Record breaks a DNS rule, or the zone has no SOA"),
        (status = 429, description = "Zone reached its change limit for today"),
        (status = 500, description = "Kafka delivery failed; nothing was saved"),
    ),
)]
pub async fn create(
    _: ApiKey,
    State(state): State<Arc<AppState>>,
    Form(input): Form<RecordInput>,
) -> Result<Data<Record>, crate::Error> {
    let record = service::create(&state, &input).await?;
    Ok(Data::created(record))
}

#[utoipa::path(
    put,
    path = "/record/edit/{record_id}",
    security(("api_key" = [])),
    params(("record_id" = i64, Path, description = "Record id")),
    request_body(content = RecordInput, content_type = "application/x-www-form-urlencoded"),
    responses(
        (status = 200, description = "Record updated and sent to the master", body = Data<Record>),
        (status = 400, description = "Invalid owner, RDATA, or unsupported type"),
        (status = 401, description = "Missing or wrong `X-API-Key`"),
        (status = 404, description = "Record, zone, type, or TTL not found"),
        (status = 409, description = "Record breaks a DNS rule, or the zone has no SOA"),
        (status = 429, description = "Zone reached its change limit for today"),
        (status = 500, description = "Kafka delivery failed; nothing was saved"),
    ),
)]
pub async fn update(
    _: ApiKey,
    State(state): State<Arc<AppState>>,
    Path(record_id): Path<i64>,
    Form(input): Form<RecordInput>,
) -> Result<Data<Record>, crate::Error> {
    let record = service::update(&state, record_id, &input).await?;
    Ok(Data::new(record))
}

#[utoipa::path(
    delete,
    path = "/record/delete/{record_id}",
    security(("api_key" = [])),
    params(("record_id" = i64, Path, description = "Record id")),
    responses(
        (status = 204, description = "Record deleted and unset on the master"),
        (status = 401, description = "Missing or wrong `X-API-Key`"),
        (status = 403, description = "SOA records can't be deleted"),
        (status = 404, description = "Record not found"),
        (status = 409, description = "The zone has no SOA"),
        (status = 429, description = "Zone reached its change limit for today"),
        (status = 500, description = "Kafka delivery failed; nothing was deleted"),
    ),
)]
pub async fn delete(
    _: ApiKey,
    State(state): State<Arc<AppState>>,
    Path(record_id): Path<i64>,
) -> Result<StatusCode, crate::Error> {
    service::delete(&state, record_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
