use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};

use crate::config;

pub type Db = PgPool;

pub async fn connect(config: &config::Config) -> Result<Db, crate::Error> {
    let mut options = PgConnectOptions::new()
        .host(&config.db_host)
        .port(config.db_port)
        .database(&config.db_name)
        .username(&config.db_user)
        .ssl_mode(config.db_ssl);
    if let Some(password) = &config.db_password {
        options = options.password(password);
    }
    let pool = PgPoolOptions::new().connect_with(options).await?;
    Ok(pool)
}
