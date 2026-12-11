use std::path::Path;

use crate::{
    Error,
    models::meta::{Config, Meta},
};

pub async fn version() -> Result<Meta, Error> {
    let meta = Meta {
        version: env!("CARGO_PKG_VERSION").to_string(),
        build_hash: option_env!("BUILD_HASH")
            .unwrap_or("__UNKNOWN__")
            .to_string(),
        build_date: option_env!("BUILD_DATE")
            .unwrap_or("__UNKNOWN__")
            .to_string(),
    };
    Ok(meta)
}

/// Read and parse the cluster config file. Called once at startup.
pub fn load_config(path: &Path) -> Result<Config, Error> {
    let content = std::fs::read_to_string(path).map_err(|err| {
        Error::Internal(format!(
            "can't read config file `{}`: {err}",
            path.display()
        ))
    })?;
    let config = serde_yaml_ng::from_str(&content).map_err(|err| {
        Error::Internal(format!("invalid config file `{}`: {err}", path.display()))
    })?;
    tracing::info!("Loaded config file `{}`", path.display());
    Ok(config)
}
