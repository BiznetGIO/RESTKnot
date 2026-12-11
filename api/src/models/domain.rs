use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::models::record::Record;

/// A domain (zone) with its owner and records.
#[derive(Serialize, ToSchema)]
pub struct Domain {
    pub zone_id: i64,
    pub zone: String,
    pub user: DomainUser,
    pub records: Vec<DomainRecord>,
}

/// The user owning a domain.
#[derive(Serialize, ToSchema)]
pub struct DomainUser {
    pub id: i64,
    pub email: String,
}

/// A record of a domain. Same as [`Record`], without the zone.
#[derive(Serialize, ToSchema)]
pub struct DomainRecord {
    pub id: i64,
    pub owner: Option<String>,
    pub rdata: Option<String>,
    #[serde(rename = "type")]
    #[schema(rename = "type")]
    pub record_type: Option<String>,
    pub ttl: Option<String>,
}

impl From<Record> for DomainRecord {
    fn from(record: Record) -> Self {
        Self {
            id: record.id,
            owner: record.owner,
            rdata: record.rdata,
            record_type: record.record_type,
            ttl: record.ttl,
        }
    }
}

/// A zone joined with its owner.
#[derive(sqlx::FromRow)]
pub struct Zone {
    pub id: i64,
    pub zone: String,
    pub user_id: i64,
    pub email: String,
}

/// A newly added domain.
#[derive(Serialize, ToSchema)]
pub struct DomainCreated {
    pub id: i64,
    pub zone: String,
}

/// Form body for adding a domain.
#[derive(Deserialize, ToSchema)]
pub struct DomainInput {
    /// Zone name, e.g. `example.com`.
    pub zone: String,
    /// The owning user's id.
    pub user_id: i64,
}

/// Form body for deleting a domain.
#[derive(Deserialize, ToSchema)]
pub struct DomainDeleteInput {
    /// Zone name, e.g. `example.com`.
    pub zone: String,
}

/// Look a domain up by `id` or `name`. At least one is required.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct DomainQuery {
    /// Zone id.
    pub id: Option<i64>,
    /// Zone name. Takes precedence over `id`, same as v0.7.
    pub name: Option<String>,
}
