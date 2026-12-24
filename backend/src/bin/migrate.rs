use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("MIGRATION_DATABASE_URL")
        .map_err(|_| anyhow::anyhow!("MIGRATION_DATABASE_URL must be set"))?;
    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&database_url)
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;
    sqlx::query(
        "GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO crucible_app",
    )
    .execute(&pool)
    .await?;
    sqlx::query("REVOKE ALL ON TABLE _sqlx_migrations FROM crucible_app")
        .execute(&pool)
        .await?;
    sqlx::query("GRANT USAGE, SELECT, UPDATE ON ALL SEQUENCES IN SCHEMA public TO crucible_app")
        .execute(&pool)
        .await?;

    pool.close().await;
    Ok(())
}
