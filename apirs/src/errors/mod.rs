pub mod app;

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, thiserror::Error)]
pub enum Error {
    #[error("Internal error")]
    Internal(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    InvalidArgument(String),
    #[error("{0}")]
    Unauthorized(String),
    #[error("{0}")]
    Forbidden(String),
    #[error("{0}")]
    Conflict(String),
    #[error("{0}")]
    TooManyRequests(String),
}

/// The error envelope, same shape as v0.7.
///
/// ```json
/// { "code": 404, "status": "error", "message": "TTL `1` not found" }
/// ```
#[derive(Debug, Serialize, Deserialize)]
struct ErrorResponse {
    code: u16,
    status: String,
    message: String,
}

// Tell axum how to convert `AppError` into a response.
impl IntoResponse for Error {
    fn into_response(self) -> Response {
        let status_code = match self {
            Error::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR, // 500
            Error::NotFound(_) => StatusCode::NOT_FOUND,             // 404
            Error::InvalidArgument(_) => StatusCode::BAD_REQUEST,    // 400
            Error::Unauthorized(_) => StatusCode::UNAUTHORIZED,      // 401
            Error::Forbidden(_) => StatusCode::FORBIDDEN,            // 403
            Error::Conflict(_) => StatusCode::CONFLICT,              // 409
            Error::TooManyRequests(_) => StatusCode::TOO_MANY_REQUESTS, // 429
        };

        let err_response = ErrorResponse {
            code: status_code.as_u16(),
            status: "error".into(),
            message: self.to_string(),
        };

        (status_code, Json(err_response)).into_response()
    }
}

impl std::convert::From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Error::Internal(err.to_string())
    }
}

impl std::convert::From<sqlx::Error> for Error {
    fn from(err: sqlx::Error) -> Self {
        tracing::error!("database error: {err}");
        Error::Internal(err.to_string())
    }
}

impl std::convert::From<rdkafka::error::KafkaError> for Error {
    fn from(err: rdkafka::error::KafkaError) -> Self {
        Error::Internal(err.to_string())
    }
}

impl std::convert::From<std::net::AddrParseError> for Error {
    fn from(err: std::net::AddrParseError) -> Self {
        Error::Internal(err.to_string())
    }
}

impl std::convert::From<tracing_subscriber::filter::ParseError> for Error {
    fn from(err: tracing_subscriber::filter::ParseError) -> Self {
        Error::Internal(err.to_string())
    }
}

impl std::convert::From<tracing_subscriber::filter::FromEnvError> for Error {
    fn from(err: tracing_subscriber::filter::FromEnvError) -> Self {
        Error::Internal(err.to_string())
    }
}
