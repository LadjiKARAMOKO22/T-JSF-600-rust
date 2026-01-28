//! Database connections - PostgreSQL + MongoDB
//! Responsable: Zakary (setup initial par Lucas)

use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use std::env;

/// Crée une connexion pool à PostgreSQL
pub async fn create_pool() -> Result<PgPool, sqlx::Error> {
    let database_url = env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set in .env file");

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await?;

    println!("Connected to PostgreSQL!");
    
    Ok(pool)
}

/// Test la connexion à la base de données
pub async fn test_connection(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT 1")
        .execute(pool)
        .await?;
    
    println!("Database connection test passed!");
    Ok(())
}