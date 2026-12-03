use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Deserialize, Serialize, ToSchema, sqlx::FromRow)]
pub struct Ttl {
    pub id: i64,
    /// Time to live, in seconds.
    pub ttl: Option<String>,
}

/// Form body for creating or editing a TTL.
#[derive(Deserialize, ToSchema)]
pub struct TtlInput {
    /// Time to live, in seconds.
    pub ttl: String,
}
