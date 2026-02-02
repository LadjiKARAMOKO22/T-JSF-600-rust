//! Database connections - PostgreSQL
//! Responsable: Zakary

use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use std::env;

/// Crée un pool de connexions PostgreSQL à partir de DATABASE_URL
pub async fn create_pool() -> Result<PgPool, sqlx::Error> {
    let database_url = env::var("DATABASE_URL").expect("❌ DATABASE_URL must be set in .env");

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await?;

    Ok(pool)
}

/// Vérifie que la connexion fonctionne (SELECT 1)
pub async fn test_connection(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT 1").execute(pool).await?;
    println!("✅ PostgreSQL connection OK");
    Ok(())
}

/// Vérifie que la table `users` existe dans le schéma public
pub async fn assert_schema(pool: &PgPool) -> Result<(), sqlx::Error> {
    let row: Option<(i32,)> = sqlx::query_as(
        "SELECT 1 FROM information_schema.tables \
         WHERE table_schema = 'public' AND table_name = 'users'",
    )
    .fetch_optional(pool)
    .await?;

    if row.is_none() {
        return Err(sqlx::Error::Configuration(
            "Table 'public.users' not found – run: psql -d rtc_discord -f migrations/001_users.sql"
                .into(),
        ));
    }

    println!("✅ Schema OK (public.users found)");
    Ok(())
}
