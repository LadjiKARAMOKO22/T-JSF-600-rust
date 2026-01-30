//! RTC Server - Point d'entrée

use crate::auth::AuthConfig;
use axum::middleware as axum_mw;
use axum::{routing::{get, post, delete, put}, Router};
use dotenvy::dotenv;
use std::{collections::HashMap, sync::Arc};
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

pub type SharedServers = Arc<Mutex<HashMap<Uuid, Server>>>;
pub type SharedChannels = Arc<Mutex<HashMap<Uuid, Channel>>>;
pub type SharedMembers = Arc<Mutex<Vec<ServerMember>>>;

#[derive(Clone)]
pub struct AppState {
    pub servers: SharedServers,
    pub channels: SharedChannels,
    pub members: SharedMembers,
    pub db: PgPool,
    pub auth_cfg: AuthConfig,
}

#[tokio::main]
async fn main() {
    dotenv().ok();

    println!("🔄 Connecting to PostgreSQL...");
    let pool = db::create_pool().await.expect("Failed to connect to database");

    db::test_connection(&pool).await.expect("Database connection test failed");

    // IMPORTANT: si la DB n'a pas public.users -> on crash ici avec un message clair
    db::assert_schema(&pool).await.expect("Schema mismatch: public.users not found");

    let state = AppState {
        servers: Arc::new(Mutex::new(HashMap::new())),
        channels: Arc::new(Mutex::new(HashMap::new())),
        members: Arc::new(Mutex::new(Vec::new())),
        db: pool,
        auth_cfg: AuthConfig::from_env(),
    };

    let app = Router::new()
        .route("/health", get(handlers::health))

        // Servers
        .route("/servers", get(handlers::list_servers).post(handlers::create_server))
        .route(
            "/servers/{id}",
            get(handlers::get_server)
                .put(handlers::update_server)
                .delete(handlers::delete_server),
        )

        // Channels
        .route(
            "/servers/{server_id}/channels",
            get(handlers::list_channels).post(handlers::create_channel),
        )
        .route(
            "/channels/{id}",
            get(handlers::get_channel)
                .put(handlers::update_channel)
                .delete(handlers::delete_channel),
        )

        // Members
        .route("/servers/{server_id}/join", post(handlers::join_server))
        .route("/servers/{server_id}/leave", delete(handlers::leave_server))
        .route("/servers/{server_id}/members", get(handlers::list_members))

        // Auth
        .route("/auth/register", post(auth::register_handler))
        .route("/auth/login", post(auth::login_handler))
        .route(
            "/me",
            get(auth::me_handler)
                .route_layer(axum_mw::from_fn_with_state(state.clone(), middleware::require_auth)),
        )

        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    println!("\n🚀 Server running on http://localhost:3000\n");
    axum::serve(listener, app).await.unwrap();
}