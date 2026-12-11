use std::sync::Arc;

use axum::{extract::FromRequestParts, http::request::Parts};

use crate::{Error, router::AppState};

/// Requires a valid `X-API-Key` header.
///
/// Add it as a handler argument to protect that endpoint.
pub struct ApiKey;

impl FromRequestParts<Arc<AppState>> for ApiKey {
    type Rejection = Error;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        let key = parts
            .headers
            .get("x-api-key")
            .and_then(|value| value.to_str().ok());

        match key {
            Some(key) if key == state.api_key => Ok(Self),
            _ => Err(Error::Unauthorized("Access denied".into())),
        }
    }
}
