use std::path::PathBuf;

use clap::ValueEnum;
use sqlx::postgres::PgSslMode;

/// Application configuration loaded from command-line flags or environment
/// variables. Environment variables take precedence and are the recommended
/// way to configure the service in production.
/// See `.env.example` for details.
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

    /// The database host (CockroachDB or PostgreSQL).
    #[clap(long, env)]
    pub db_host: String,

    /// The database port. Use `26257` for CockroachDB.
    #[clap(long, env)]
    pub db_port: u16,

    /// The database name.
    #[clap(long, env)]
    pub db_name: String,

    /// The database user. Use `root` for CockroachDB.
    #[clap(long, env)]
    pub db_user: String,

    /// The database password.
    #[clap(long, env, hide_env_values = true)]
    pub db_password: Option<String>,

    /// The database SSL mode, e.g. `disable`, `prefer`, `require`.
    #[clap(long, env, default_value = "prefer")]
    pub db_ssl: PgSslMode,

    /// The Kafka topic the agents consume Knot commands from.
    #[clap(long, env = "RESTKNOT_KAFKA_TOPIC")]
    pub kafka_topic: String,

    /// The YAML file listing the Knot servers and Kafka brokers.
    /// See `config.example.yml`.
    #[clap(long, env = "RESTKNOT_CONFIG_FILE", default_value = "config.yml")]
    pub config_file: PathBuf,

    /// The SOA RDATA of new zones, without the serial:
    /// `<mname> <rname> <refresh> <retry> <expire> <minimum>`.
    ///
    /// Example: `one.dns.id. hostmaster.dns.id. 3600 1800 604800 86400`
    #[clap(long, env = "DEFAULT_SOA_RDATA")]
    pub default_soa_rdata: String,

    /// The name servers of new zones, separated by spaces.
    ///
    /// Example: `one.dns.id. two.dns.id.`
    #[clap(long, env = "DEFAULT_NS")]
    pub default_ns: String,
}

impl Config {
    /// [`Self::utc_offset`] as a [`time::UtcOffset`], falling back to UTC if out of range.
    pub fn offset(&self) -> time::UtcOffset {
        time::UtcOffset::from_hms(self.utc_offset, 0, 0).unwrap_or(time::UtcOffset::UTC)
    }
}

#[derive(Copy, Clone, PartialEq, ValueEnum)]
pub enum Env {
    Dev,
    Staging,
    Production,
}
