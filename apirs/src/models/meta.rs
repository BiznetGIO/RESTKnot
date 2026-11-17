use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Deserialize, Serialize, ToSchema)]
pub struct Version {
    /// The git short hash the binary was built from.
    pub build: String,
}
