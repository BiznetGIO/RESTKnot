use std::sync::Arc;

use axum::{
    Form,
    extract::{Path, Query, State},
    http::StatusCode,
};

use crate::{
    auth::ApiKey,
    models::{
        domain::{Domain, DomainCreated, DomainDeleteInput, DomainInput, DomainQuery},
        response::Data,
    },
    router::AppState,
    services::domain as service,
};

#[utoipa::path(
    get,
    // Keep the legacy compatibility. HTTP verb shouldn't be here.
    path = "/domain/list",
    security(("api_key" = [])),
    responses(
        (status = 200, description = "All domains with their records", body = Data<Vec<Domain>>),
        (status = 401, description = "Missing or wrong `X-API-Key`"),
    ),
)]
pub async fn all(
    _: ApiKey,
    State(state): State<Arc<AppState>>,
) -> Result<Data<Vec<Domain>>, crate::Error> {
    let domains = service::all(&state.db).await?;
    Ok(Data::list(domains))
}

#[utoipa::path(
    get,
    // Keep the legacy compatibility: the trailing slash is part of the path.
    path = "/domain/list/zone/",
    security(("api_key" = [])),
    params(DomainQuery),
    responses(
        (status = 200, description = "The domain with its records", body = Data<Domain>),
        (status = 400, description = "Neither `id` nor `name` given"),
        (status = 401, description = "Missing or wrong `X-API-Key`"),
        (status = 404, description = "Zone not found"),
    ),
)]
pub async fn find(
    _: ApiKey,
    State(state): State<Arc<AppState>>,
    Query(query): Query<DomainQuery>,
) -> Result<Data<Domain>, crate::Error> {
    let domain = service::find(&state.db, &query).await?;
    Ok(Data::new(domain))
}

#[utoipa::path(
    get,
    path = "/domain/list/user/{user_id}",
    security(("api_key" = [])),
    params(("user_id" = i64, Path, description = "User id")),
    responses(
        (status = 200, description = "The user's domains with their records", body = Data<Vec<Domain>>),
        (status = 401, description = "Missing or wrong `X-API-Key`"),
    ),
)]
pub async fn by_user(
    _: ApiKey,
    State(state): State<Arc<AppState>>,
    Path(user_id): Path<i64>,
) -> Result<Data<Vec<Domain>>, crate::Error> {
    let domains = service::by_user(&state.db, user_id).await?;
    Ok(Data::list(domains))
}

#[utoipa::path(
    post,
    path = "/domain/add",
    security(("api_key" = [])),
    request_body(content = DomainInput, content_type = "application/x-www-form-urlencoded"),
    responses(
        (status = 201, description = "Domain created with its default SOA, NS, and CNAME records, and sent to the agents", body = Data<DomainCreated>),
        (status = 400, description = "Invalid zone name"),
        (status = 401, description = "Missing or wrong `X-API-Key`"),
        (status = 404, description = "User not found"),
        (status = 409, description = "Zone already exists"),
        (status = 500, description = "Kafka delivery failed; nothing was saved"),
    ),
)]
pub async fn create(
    _: ApiKey,
    State(state): State<Arc<AppState>>,
    Form(input): Form<DomainInput>,
) -> Result<Data<DomainCreated>, crate::Error> {
    let domain = service::create(&state, &input).await?;
    Ok(Data::created(domain))
}

#[utoipa::path(
    delete,
    path = "/domain/delete",
    security(("api_key" = [])),
    request_body(content = DomainDeleteInput, content_type = "application/x-www-form-urlencoded"),
    responses(
        (status = 204, description = "Domain and its records deleted, and unset on the agents"),
        (status = 401, description = "Missing or wrong `X-API-Key`"),
        (status = 404, description = "Zone not found"),
        (status = 500, description = "Kafka delivery failed; nothing was deleted"),
    ),
)]
pub async fn delete(
    _: ApiKey,
    State(state): State<Arc<AppState>>,
    Form(input): Form<DomainDeleteInput>,
) -> Result<StatusCode, crate::Error> {
    service::delete(&state, &input).await?;
    Ok(StatusCode::NO_CONTENT)
}
