use std::path::PathBuf;

use clap::ValueEnum;

/// Application configuration loaded from command-line flags or environment
/// variables. Environment variables take precedence and are the recommended
/// way to configure the service in production.
/// See `.env.sample` in the repository root for details.
#[derive(clap::Parser)]
pub struct Config {
    /// The deployment environment the application is running in.
    ///
    /// Common values include:
    /// - `"dev"` for local development
    /// - `"staging"` for staging/testing
    /// - `"production"` for production deployments
    #[clap(long, env)]
    pub env: Env,

    /// The base URL used to construct absolute links or public-facing endpoints.
    #[clap(long, env)]
    pub base_url: String,

    /// The port the HTTP server should listen on.
    ///
    /// Examples:
    /// - `3000` for local development
    /// - `80` or `443` behind a load balancer
    #[clap(long, env)]
    pub port: u16,

    /// The local timezone offset from UTC, in hours.
    ///
    /// Examples:
    /// - `7` for Indonesia (UTC+7)
    #[clap(long, env)]
    pub utc_offset: i8,

    /// The key clients must send in the `X-API-Key` header.
    #[clap(long, env = "RESTKNOT_API_KEY", hide_env_values = true)]
    pub api_key: String,

    /// The YAML file listing the Knot servers and Kafka brokers.
    /// See `config.example.yml`.
    #[clap(long, env = "RESTKNOT_CONFIG_FILE", default_value = "config.yml")]
    pub config_file: PathBuf,
}

#[derive(Copy, Clone, PartialEq, ValueEnum)]
pub enum Env {
    Dev,
    Staging,
    Production,
}
