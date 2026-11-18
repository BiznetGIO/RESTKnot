use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Deserialize, Serialize, ToSchema)]
pub struct Meta {
    /// The crate version.
    pub version: String,
    /// The git short hash the binary was built from.
    pub build_hash: String,
    /// The date the binary was built.
    pub build_date: String,
}

/// The cluster layout from the config file.
#[derive(Clone, Deserialize, Serialize, ToSchema)]
pub struct Config {
    pub knot_servers: KnotServers,
    /// Kafka brokers, as `host:port`.
    pub brokers: Vec<String>,
}

/// Knot servers. The values follow the `knotc` command, not `knot.conf`.
#[derive(Clone, Deserialize, Serialize, ToSchema)]
pub struct KnotServers {
    pub master: Master,
    pub slave: Slave,
}

#[derive(Clone, Deserialize, Serialize, ToSchema)]
pub struct Master {
    pub notify: Vec<String>,
    pub acl: Vec<String>,
}

#[derive(Clone, Deserialize, Serialize, ToSchema)]
pub struct Slave {
    pub master: Vec<String>,
    pub acl: Vec<String>,
}
