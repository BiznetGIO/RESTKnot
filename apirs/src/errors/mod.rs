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
}

#[derive(Debug, Serialize, Deserialize)]
struct ErrorResponse {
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
        };

        let err_response = ErrorResponse {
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
