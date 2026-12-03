use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub struct Health {
    /// Always `running`.
    pub status: String,
}

#[derive(Serialize, ToSchema)]
pub struct HealthAll {
    /// Always `running`.
    pub status: String,
    /// Kafka: `connected` or `not connected`.
    pub broker_status: String,
}
