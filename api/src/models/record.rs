use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// A DNS record, with its zone, type, TTL, and RDATA resolved to their values.
#[derive(Clone, Serialize, ToSchema, sqlx::FromRow)]
pub struct Record {
    pub id: i64,
    pub owner: Option<String>,
    pub rdata: Option<String>,
    pub zone: Option<String>,
    #[serde(rename = "type")]
    #[sqlx(rename = "type")]
    #[schema(rename = "type")]
    pub record_type: Option<String>,
    pub ttl: Option<String>,
}

/// Form body for adding or editing a record.
#[derive(Deserialize, ToSchema)]
pub struct RecordInput {
    /// Zone name, e.g. `example.com`.
    pub zone: String,
    /// Record owner, e.g. `www` or `@`. Stored lowercased.
    pub owner: String,
    /// Record type, e.g. `A` or `CNAME`. Case-insensitive.
    pub rtype: String,
    /// Record data, e.g. `192.0.2.1` for an `A` record.
    pub rdata: String,
    /// TTL value, e.g. `3600`. Must be one of the TTLs in `/ttl/list`.
    pub ttl: String,
}
