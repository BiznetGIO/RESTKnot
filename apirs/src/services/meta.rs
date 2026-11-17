use crate::{
    Error,
    models::meta::{self as model, Version},
};

pub async fn version() -> Result<Version, Error> {
    let version = model::Version {
        build: option_env!("BUILD_HASH")
            .unwrap_or("__UNKNOWN__")
            .to_string(),
    };
    Ok(version)
}
