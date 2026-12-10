use std::net::{IpAddr, SocketAddr};

use clap::Parser;

use api::{
    config::{Config, Env},
    db, logger, router,
};

#[tokio::main]
async fn main() -> Result<(), api::Error> {
    // config
    dotenvy::dotenv().ok();
    let config = Config::parse();

    // db
    let db = db::connect(&config).await?;

    // address
    let address = &SocketAddr::new(config.base_url.parse::<IpAddr>()?, config.port);
    let listener = tokio::net::TcpListener::bind(address).await?;

    let env = config.env;
    let db_url = &config.database_url;
    // Host, port and name only: never log credentials.
    let db_address = format!(
        "{}:{}/{}",
        db_url.get_host(),
        db_url.get_port(),
        db_url.get_database().unwrap_or_default()
    );
    logger::init(&config)?;
    let app = router::create(db, config).await?;

    tracing::info!("Connected to database `{db_address}`");
    tracing::info!("App started at `{}`", address);
    if env != Env::Production {
        tracing::info!("API docs available at `{address}/swagger` and `{address}/redoc`");
    };
    axum::serve(listener, app).await?;
    Ok(())
}
