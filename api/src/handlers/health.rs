use std::sync::Arc;

use axum::extract::State;

use crate::{
    models::{
        health::{Health, HealthAll},
        response::Data,
    },
    router::AppState,
    services::health as service,
};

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

/// Service status plus whether Kafka is reachable.
#[utoipa::path(
    get,
    path = "/health_check",
    responses(
        (status = 200, description = "Service is up; `broker_status` tells if Kafka is reachable.", body = Data<HealthAll>),
    ),
)]
pub async fn all(State(state): State<Arc<AppState>>) -> Data<HealthAll> {
    Data::new(service::all(&state.producer).await)
}
