mod config;
mod db;
mod error;
mod handlers;
mod models;
mod routes;
mod services;
mod state;

use std::net::SocketAddr;

use crate::config::Config;
use crate::state::AppState;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let config = Config::from_env().map_err(|e| e)?;

    let pool = db::connect_pool_checked(&config)
        .await
        .map_err(|msg| std::io::Error::new(std::io::ErrorKind::ConnectionRefused, msg))?;
    sqlx::migrate!("./migrations").run(&pool).await.map_err(|e| {
        std::io::Error::new(
            std::io::ErrorKind::Other,
            format!(
                "Database migrations failed. Verify DATABASE_URL points to a writable database. Details: {e}"
            ),
        )
    })?;

    let http = reqwest::Client::builder()
        .use_rustls_tls()
        .build()?;

    let state = AppState {
        pool,
        http,
        config: config.clone(),
    };

    let app = routes::router(state);

    let addr: SocketAddr = format!("{}:{}", config.host, config.port).parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("listening on http://{}", addr);

    axum::serve(listener, app).await?;

    Ok(())
}
