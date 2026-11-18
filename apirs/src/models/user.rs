use serde::{Deserialize, Serialize};
use time::PrimitiveDateTime;
use utoipa::{IntoParams, ToSchema};

time::serde::format_description!(
    iso_datetime,
    PrimitiveDateTime,
    "[year]-[month]-[day]T[hour]:[minute]:[second]"
);

#[derive(Serialize, ToSchema, sqlx::FromRow)]
pub struct User {
    pub id: i64,
    pub email: String,
    /// When the user signed up, in UTC.
    #[serde(with = "iso_datetime::option")]
    #[schema(value_type = Option<String>, format = DateTime, example = "2026-11-18T08:30:00")]
    pub created_at: Option<PrimitiveDateTime>,
}

/// Form body for signing up or editing a user.
#[derive(Deserialize, ToSchema)]
pub struct UserInput {
    pub email: String,
}

/// Look a user up by `id` or `email`. At least one is required.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct UserQuery {
    /// User id.
    pub id: Option<i64>,
    /// User email. Takes precedence over `id`, same as v0.7.
    pub email: Option<String>,
}
