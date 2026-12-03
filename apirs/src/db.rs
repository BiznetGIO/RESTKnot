use sqlx::postgres::{PgPool, PgPoolOptions};

use crate::config;

pub type Db = PgPool;

pub async fn connect(config: &config::Config) -> Result<Db, crate::Error> {
    let pool = PgPoolOptions::new()
        .connect_with(config.database_url.clone())
        .await?;
    Ok(pool)
}
