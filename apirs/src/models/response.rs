use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use utoipa::ToSchema;

/// The success envelope, same shape as v0.7 (minus `count`).
///
/// ```json
/// { "code": 200, "data": { ... }, "status": "success", "message": "OK" }
/// ```
#[derive(Serialize, ToSchema)]
pub struct Data<T> {
    /// Mirrors the HTTP status code.
    pub code: u16,
    pub data: T,
    /// Always `success`.
    pub status: String,
    pub message: String,
}

impl<T> Data<T> {
    /// `200 OK`.
    pub fn new(data: T) -> Self {
        Self::with_status(StatusCode::OK, data)
    }

    /// `201 Created`.
    pub fn created(data: T) -> Self {
        Self::with_status(StatusCode::CREATED, data)
    }

    fn with_status(status: StatusCode, data: T) -> Self {
        Self {
            code: status.as_u16(),
            data,
            status: "success".into(),
            message: status.canonical_reason().unwrap_or_default().into(),
        }
    }
}

impl<T: Serialize> IntoResponse for Data<T> {
    fn into_response(self) -> Response {
        let status = StatusCode::from_u16(self.code).unwrap_or(StatusCode::OK);
        (status, Json(self)).into_response()
    }
}
