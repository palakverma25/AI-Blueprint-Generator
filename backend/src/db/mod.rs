use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

use crate::config::Config;

pub async fn connect_pool(config: &Config) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await
}

pub async fn connect_pool_checked(config: &Config) -> Result<PgPool, String> {
    let pool = connect_pool(config)
        .await
        .map_err(explain_db_error)?;

    sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&pool)
        .await
        .map_err(explain_db_error)?;

    Ok(pool)
}

fn explain_db_error(err: sqlx::Error) -> String {
    let lower = err.to_string().to_lowercase();

    if lower.contains("password authentication failed")
        || lower.contains("authentication failed")
    {
        return "Database authentication failed. Check DATABASE_URL username/password in backend/.env.".to_string();
    }

    if lower.contains("does not exist") && lower.contains("database") {
        return "Database does not exist. Create it (e.g. database 'blueprint') or update DATABASE_URL.".to_string();
    }

    if lower.contains("connection refused")
        || lower.contains("pooltimedout")
        || lower.contains("timed out")
    {
        return "Cannot connect to PostgreSQL. Ensure the DB server is running and reachable at DATABASE_URL."
            .to_string();
    }

    format!("Database connection failed: {err}")
}
