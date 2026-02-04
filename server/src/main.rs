use axum::{
    routing::get,
    Router,
};

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;
use sqlx::PgPool;

// ladji(websocket)
use tokio::sync::broadcast;
use mongodb::Collection;

use crate::models::{Server, Channel, Message};
use crate::db::mongo::init_mongo;
use crate::websocket::ws_handler;

// Modules
mod models;
mod handlers;
mod utils;
mod auth;
mod db;
mod middleware;
mod websocket;

 HEAD
use models::{Server, Channel, ServerMember};

 origin/feature/websocket

// === STATE ===

pub type SharedServers = Arc<Mutex<HashMap<Uuid, Server>>>;
pub type SharedChannels = Arc<Mutex<HashMap<Uuid, Channel>>>;
pub type SharedMembers = Arc<Mutex<Vec<ServerMember>>>;

#[derive(Clone)]
pub struct AppState {
    // Stockage en mémoire (temporaire - API fonctionne)
    pub servers: SharedServers,
    pub channels: SharedChannels,
 HEAD
    pub members: SharedMembers,
    // Base de données PostgreSQL (prêt pour Zakary)
    pub db: PgPool,

    pub bus: broadcast::Sender<String>,
    pub messages: Collection<Message>,
 origin/feature/websocket
}

// === MAIN ===

#[tokio::main]
async fn main() {
 HEAD
    // Charger les variables d'environnement depuis .env
    dotenvy::dotenv().ok();

    // Connexion à PostgreSQL
    println!("🔄 Connecting to PostgreSQL...");
    let pool = db::create_pool().await.expect("Failed to connect to database");
    
    // Tester la connexion
    db::test_connection(&pool).await.expect("Database connection test failed");

    
    // MongoDB (ladji)
    let messages_collection = init_mongo().await;

    // WebSocket bus
    let (bus, _) = broadcast::channel::<String>(100);
    
 origin/feature/websocket

    let state = AppState {
        servers: Arc::new(Mutex::new(HashMap::new())),
        channels: Arc::new(Mutex::new(HashMap::new())),
 HEAD
        members: Arc::new(Mutex::new(Vec::new())),
        db: pool,
        bus,
        messages: messages_collection,
origin/feature/websocket
    };

    
    let app = Router::new()
        // Health
        .route("/health", get(handlers::health))
        
        // Servers (Ladji)
        .route("/servers", get(handlers::list_servers).post(handlers::create_server))
        .route("/servers/{id}", get(handlers::get_server)
            .put(handlers::update_server)
            .delete(handlers::delete_server))
        
        // Channels (Ladji)
        .route("/servers/{server_id}/channels", get(handlers::list_channels).post(handlers::create_channel))
 HEAD
        .route("/channels/{id}", get(handlers::get_channel).put(handlers::update_channel).delete(handlers::delete_channel))
        
        // Members (Lucas) - NOUVEAU
        .route("/servers/{server_id}/join", post(handlers::join_server))
        .route("/servers/{server_id}/leave", delete(handlers::leave_server))
        .route("/servers/{server_id}/members", get(handlers::list_members))
        .route("/channels/{id}", get(handlers::get_channel)
            .put(handlers::update_channel)
            .delete(handlers::delete_channel))

        .route( "/messages/{message_id}",
        axum::routing::delete(handlers::delete_message_http),
        )
    
            
        // Messages (Mongo)
            .route("/channels/{channel_id}/messages",
    get(handlers::list_messages)
            .post(handlers::create_message_http),
            )
origin/feature/websocket
        
    
        // WebSocket .route("/ws", get(websocket::handler))(Ladji)
        .route("/ws", get(ws_handler))

        // State global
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
