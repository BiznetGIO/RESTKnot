use time::format_description::well_known::Rfc3339;
use tracing_subscriber::{
    filter::{self},
    fmt::{layer, time::OffsetTime},
    prelude::*,
    registry,
};

use crate::config::{Config, Env};

pub fn init(config: &Config) -> Result<(), crate::Error> {
    let log_level = if config.env == Env::Production {
        filter::LevelFilter::INFO
    } else {
        filter::LevelFilter::DEBUG
    };

    let env_filter = filter::EnvFilter::builder()
        .with_default_directive(log_level.into())
        .from_env()?
        .add_directive("hyper=warn".parse()?);

    let fmt_layer = layer()
        .with_target(true)
        .with_timer(OffsetTime::new(
            time::UtcOffset::from_hms(config.utc_offset, 0, 0).unwrap_or(time::UtcOffset::UTC),
            Rfc3339,
        ))
        .with_filter(env_filter);

    registry().with(fmt_layer).init();

    Ok(())
}
