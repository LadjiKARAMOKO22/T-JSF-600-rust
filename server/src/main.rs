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

// Modules
mod models;
mod handlers;
mod utils;
mod auth;
mod db;
mod middleware;
mod websocket;

use models::{Server, Channel};

// === STATE ===

pub type SharedServers = Arc<Mutex<HashMap<Uuid, Server>>>;
pub type SharedChannels = Arc<Mutex<HashMap<Uuid, Channel>>>;

#[derive(Clone)]
pub struct AppState {
    pub servers: SharedServers,
    pub channels: SharedChannels,
}

// === MAIN ===

#[tokio::main]
async fn main() {
    let state = AppState {
        servers: Arc::new(Mutex::new(HashMap::new())),
        channels: Arc::new(Mutex::new(HashMap::new())),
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
        
        // TODO: Auth routes (Zakary)
        // .route("/auth/signup", post(auth::signup))
        // .route("/auth/login", post(auth::login))
        // .route("/me", get(auth::me))
        
        // TODO: WebSocket (Ladji)
        // .route("/ws", get(websocket::handler))
        
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    println!(" Server running on http://localhost:3000");
    println!("");
    println!(" Endpoints disponibles:");
    println!("   GET    /health");
    println!("");
    println!("   GET    /servers");
    println!("   POST   /servers");
    println!("   GET    /servers/:id");
    println!("   PUT    /servers/:id");
    println!("   DELETE /servers/:id");
    println!("");
    println!("   GET    /servers/:server_id/channels");
    println!("   POST   /servers/:server_id/channels");
    println!("   GET    /channels/:id");
    println!("   PUT    /channels/:id");
    println!("   DELETE /channels/:id");
    
    axum::serve(listener, app).await.unwrap();
}
