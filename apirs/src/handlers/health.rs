use serde::Serialize;
use utoipa::ToSchema;

use crate::models::response::Data;

#[derive(Serialize, ToSchema)]
pub struct Health {
    /// Always `running`.
    pub status: String,
}

#[utoipa::path(
    get,
    path = "/ping",
    responses(
        (status = 200, description = "Service is up."),
    ),
)]
pub async fn ping() -> Result<(), crate::Error> {
    Ok(())
}

#[utoipa::path(
    get,
    path = "/health",
    responses(
        (status = 200, description = "Service is up.", body = Data<Health>),
    ),
)]
pub async fn health() -> Data<Health> {
    Data::new(Health {
        status: "running".into(),
    })
}
