use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use utoipa::ToSchema;

/// The success envelope.
///
/// ```json
/// { "code": 200, "count": 1, "data": { ... }, "status": "success", "message": "OK" }
/// ```
#[derive(Serialize, ToSchema)]
pub struct Data<T> {
    /// Mirrors the HTTP status code.
    pub code: u16,
    /// Number of items in `data`: its length for a list, `1` for a single object.
    pub count: usize,
    pub data: T,
    /// Always `success`.
    pub status: String,
    pub message: String,
}

impl<T> Data<T> {
    /// `200 OK` with a single object.
    pub fn new(data: T) -> Self {
        Self::with_status(StatusCode::OK, 1, data)
    }

    /// `201 Created` with a single object.
    pub fn created(data: T) -> Self {
        Self::with_status(StatusCode::CREATED, 1, data)
    }

    fn with_status(status: StatusCode, count: usize, data: T) -> Self {
        Self {
            code: status.as_u16(),
            count,
            data,
            status: "success".into(),
            message: status.canonical_reason().unwrap_or_default().into(),
        }
    }
}

impl<T> Data<Vec<T>> {
    /// `200 OK` with a list.
    pub fn list(data: Vec<T>) -> Self {
        Self::with_status(StatusCode::OK, data.len(), data)
    }
}

impl<T: Serialize> IntoResponse for Data<T> {
    fn into_response(self) -> Response {
        let status = StatusCode::from_u16(self.code).unwrap_or(StatusCode::OK);
        (status, Json(self)).into_response()
    }
}
