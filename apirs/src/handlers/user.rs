use std::sync::Arc;

use axum::{
    Form,
    extract::{Path, Query, State},
    http::StatusCode,
};

use crate::{
    auth::ApiKey,
    models::{
        response::Data,
        user::{User, UserInput, UserQuery},
    },
    router::AppState,
    services::user as service,
};

#[utoipa::path(
    get,
    // Keep the legacy compatibility. HTTP verb shouldn't be here.
    path = "/user/list",
    security(("api_key" = [])),
    responses(
        (status = 200, description = "All users", body = Data<Vec<User>>),
        (status = 401, description = "Missing or wrong `X-API-Key`"),
    ),
)]
pub async fn all(
    _: ApiKey,
    State(state): State<Arc<AppState>>,
) -> Result<Data<Vec<User>>, crate::Error> {
    let users = service::all(&state.db).await?;
    Ok(Data::list(users))
}

#[utoipa::path(
    get,
    // Keep the legacy compatibility: the trailing slash is part of the path.
    path = "/user/list/",
    security(("api_key" = [])),
    params(UserQuery),
    responses(
        (status = 200, description = "The user", body = Data<User>),
        (status = 400, description = "Neither `id` nor `email` given"),
        (status = 401, description = "Missing or wrong `X-API-Key`"),
        (status = 404, description = "User not found"),
    ),
)]
pub async fn find(
    _: ApiKey,
    State(state): State<Arc<AppState>>,
    Query(query): Query<UserQuery>,
) -> Result<Data<User>, crate::Error> {
    let user = service::find(&state.db, &query).await?;
    Ok(Data::new(user))
}

#[utoipa::path(
    post,
    path = "/user/add",
    security(("api_key" = [])),
    request_body(content = UserInput, content_type = "application/x-www-form-urlencoded"),
    responses(
        (status = 201, description = "User created", body = Data<User>),
        (status = 400, description = "Invalid `email`"),
        (status = 409, description = "Email already taken"),
        (status = 401, description = "Missing or wrong `X-API-Key`"),
    ),
)]
pub async fn create(
    _: ApiKey,
    State(state): State<Arc<AppState>>,
    Form(input): Form<UserInput>,
) -> Result<Data<User>, crate::Error> {
    let user = service::create(&state.db, &input).await?;
    Ok(Data::created(user))
}

#[utoipa::path(
    put,
    path = "/user/edit/{user_id}",
    security(("api_key" = [])),
    params(("user_id" = i64, Path, description = "User id")),
    request_body(content = UserInput, content_type = "application/x-www-form-urlencoded"),
    responses(
        (status = 200, description = "User updated", body = Data<User>),
        (status = 400, description = "Invalid `email`"),
        (status = 409, description = "Email already taken"),
        (status = 401, description = "Missing or wrong `X-API-Key`"),
        (status = 404, description = "User not found"),
    ),
)]
pub async fn update(
    _: ApiKey,
    State(state): State<Arc<AppState>>,
    Path(user_id): Path<i64>,
    Form(input): Form<UserInput>,
) -> Result<Data<User>, crate::Error> {
    let user = service::update(&state.db, user_id, &input).await?;
    Ok(Data::new(user))
}

#[utoipa::path(
    delete,
    path = "/user/delete/{user_id}",
    security(("api_key" = [])),
    params(("user_id" = i64, Path, description = "User id")),
    responses(
        (status = 204, description = "User deleted"),
        (status = 401, description = "Missing or wrong `X-API-Key`"),
        (status = 404, description = "User not found"),
    ),
)]
pub async fn delete(
    _: ApiKey,
    State(state): State<Arc<AppState>>,
    Path(user_id): Path<i64>,
) -> Result<StatusCode, crate::Error> {
    service::delete(&state.db, user_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
