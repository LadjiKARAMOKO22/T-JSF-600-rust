//! RTC Server - Point d'entrée
//! Responsable: Lucas (routes) + Équipe

use axum::{
    routing::{get, post, delete, put},
    Router,
};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;
use sqlx::PgPool;

// Modules
mod models;
mod handlers;
mod utils;
mod auth;
mod db;
mod middleware;
mod websocket;

use models::{Server, Channel, ServerMember};

// === STATE ===

pub type SharedServers = Arc<Mutex<HashMap<Uuid, Server>>>;
pub type SharedChannels = Arc<Mutex<HashMap<Uuid, Channel>>>;
pub type SharedMembers = Arc<Mutex<Vec<ServerMember>>>;

#[derive(Clone)]
pub struct AppState {
    // Stockage en mémoire (temporaire - API fonctionne)
    pub servers: SharedServers,
    pub channels: SharedChannels,
    pub members: SharedMembers,
    // Base de données PostgreSQL (prêt pour Zakary)
    pub db: PgPool,
}

// === MAIN ===

#[tokio::main]
async fn main() {
    // Charger les variables d'environnement depuis .env
    dotenvy::dotenv().ok();

    // Connexion à PostgreSQL
    println!("🔄 Connecting to PostgreSQL...");
    let pool = db::create_pool().await.expect("Failed to connect to database");
    
    // Tester la connexion
    db::test_connection(&pool).await.expect("Database connection test failed");

    let state = AppState {
        servers: Arc::new(Mutex::new(HashMap::new())),
        channels: Arc::new(Mutex::new(HashMap::new())),
        members: Arc::new(Mutex::new(Vec::new())),
        db: pool,
    };

    let app = Router::new()
        // Health
        .route("/health", get(handlers::health))
        
        // Servers (Lucas)
        .route("/servers", get(handlers::list_servers).post(handlers::create_server))
        .route("/servers/{id}", get(handlers::get_server).put(handlers::update_server).delete(handlers::delete_server))
        
        // Channels (Lucas)
        .route("/servers/{server_id}/channels", get(handlers::list_channels).post(handlers::create_channel))
        .route("/channels/{id}", get(handlers::get_channel).put(handlers::update_channel).delete(handlers::delete_channel))
        
        // Members (Lucas) - NOUVEAU
        .route("/servers/{server_id}/join", post(handlers::join_server))
        .route("/servers/{server_id}/leave", delete(handlers::leave_server))
        .route("/servers/{server_id}/members", get(handlers::list_members))
        
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    println!("");
    println!("🚀 Server running on http://localhost:3000");
    println!("✅ PostgreSQL connected - ready for Zakary!");
    println!("");
    println!("📡 Endpoints disponibles:");
    println!("   GET    /health");
    println!("");
    println!("   GET/POST /servers");
    println!("   GET/PUT/DELETE /servers/:id");
    println!("");
    println!("   GET/POST /servers/:server_id/channels");
    println!("   GET/PUT/DELETE /channels/:id");
    println!("");
    println!("   POST   /servers/:server_id/join");
    println!("   DELETE /servers/:server_id/leave");
    println!("   GET    /servers/:server_id/members");
    
    axum::serve(listener, app).await.unwrap();
}