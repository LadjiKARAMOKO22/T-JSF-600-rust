//! RTC Server - Point d'entrée
//! Responsable: Lucas (routes) + Équipe
//!
//! Utilise lib.rs pour construire l'application.
//! Ce fichier ne fait que : connecter à la DB, construire l'app, et lancer le serveur.

use dotenvy::dotenv;
use server::{auth::AuthConfig, build_app, db, AppState};

#[tokio::main]
async fn main() {
    dotenv().ok();

    // --- Database ---
    println!("🔄 Connecting to PostgreSQL...");
    let pool = db::create_pool()
        .await
        .expect("Failed to connect to database");

    db::test_connection(&pool)
        .await
        .expect("Database connection test failed");

    db::assert_schema(&pool)
        .await
        .expect("Schema mismatch: run migrations first!");

    // --- State ---
    let state = AppState {
        db: pool,
        auth_cfg: AuthConfig::from_env(),
    };

    // --- Build app (routes définies dans lib.rs) ---
    let app = build_app(state);

    // --- Start ---
    let port = std::env::var("SERVER_PORT").unwrap_or_else(|_| "8080".to_string());
    let addr = format!("0.0.0.0:{}", port);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();

    println!("\n🚀 Server running on http://localhost:{}", port);
    println!("\n📋 Routes publiques :");
    println!("   GET    /health");
    println!("   POST   /auth/register");
    println!("   POST   /auth/login");
    println!("\n🔒 Routes protégées (JWT requis) :");
    println!("   GET    /me");
    println!();
    println!("   GET    /servers              (mes serveurs)");
    println!("   POST   /servers              (créer → owner)");
    println!("   GET    /servers/:id");
    println!("   PUT    /servers/:id          (owner)");
    println!("   DELETE /servers/:id          (owner)");
    println!();
    println!("   POST   /servers/:id/join     (avec invite_code)");
    println!("   DELETE /servers/:id/leave    (owner interdit)");
    println!("   GET    /servers/:id/members");
    println!();
    println!("   POST   /servers/:sid/channels (admin+)");
    println!("   GET    /servers/:sid/channels");
    println!("   GET    /channels/:id");
    println!("   PUT    /channels/:id         (admin+)");
    println!("   DELETE /channels/:id         (admin+)");
    println!();
    println!("   POST   /servers/:id/invitations (admin+)");

    axum::serve(listener, app).await.unwrap();
}
