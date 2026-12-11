use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// A DNS record type, such as `A`, `CNAME`, or `MX`.
#[derive(Deserialize, Serialize, ToSchema, sqlx::FromRow)]
pub struct RecordType {
    pub id: i64,
    #[serde(rename = "type")]
    #[sqlx(rename = "type")]
    #[schema(rename = "type")]
    pub record_type: Option<String>,
}

/// Form body for creating or editing a record type.
#[derive(Deserialize, ToSchema)]
pub struct RecordTypeInput {
    /// DNS record type, such as `A` or `CNAME`.
    #[serde(rename = "type")]
    #[schema(rename = "type")]
    pub record_type: String,
}
