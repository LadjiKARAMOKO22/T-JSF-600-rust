use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post, delete, put},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;

// === MODELS ===

#[derive(Clone, Serialize, Deserialize)]
struct Server {
    id: Uuid,
    name: String,
    description: String,
}

#[derive(Deserialize)]
struct CreateServerPayload {
    name: String,
    description: String,
}

#[derive(Deserialize)]
struct UpdateServerPayload {
    name: Option<String>,
    description: Option<String>,
}

// === STATE ===

type SharedServers = Arc<Mutex<HashMap<Uuid, Server>>>;

#[derive(Clone)]
struct AppState {
    servers: SharedServers,
}

// === HANDLERS ===

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({"status": "ok"}))
}

async fn create_server(
    State(state): State<AppState>,
    Json(payload): Json<CreateServerPayload>,
) -> (StatusCode, Json<Server>) {
    let server = Server {
        id: Uuid::new_v4(),
        name: payload.name,
        description: payload.description,
    };

    let mut servers = state.servers.lock().await;
    servers.insert(server.id, server.clone());

    (StatusCode::CREATED, Json(server))
}

async fn list_servers(State(state): State<AppState>) -> Json<Vec<Server>> {
    let servers = state.servers.lock().await;
    let server_list: Vec<Server> = servers.values().cloned().collect();
    Json(server_list)
}

async fn get_server(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Server>, StatusCode> {
    let servers = state.servers.lock().await;
    servers
        .get(&id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

async fn update_server(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateServerPayload>,
) -> Result<Json<Server>, StatusCode> {
    let mut servers = state.servers.lock().await;
    
    if let Some(server) = servers.get_mut(&id) {
        if let Some(name) = payload.name {
            server.name = name;
        }
        if let Some(description) = payload.description {
            server.description = description;
        }
        Ok(Json(server.clone()))
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

async fn delete_server(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> StatusCode {
    let mut servers = state.servers.lock().await;
    if servers.remove(&id).is_some() {
        StatusCode::NO_CONTENT
    } else {
        StatusCode::NOT_FOUND
    }
}

// === MAIN ===

#[tokio::main]
async fn main() {
    let state = AppState {
        servers: Arc::new(Mutex::new(HashMap::new())),
    };

    let app = Router::new()
        .route("/health", get(health))
        .route("/servers", get(list_servers).post(create_server))
        .route("/servers/{id}", get(get_server).put(update_server).delete(delete_server))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    println!("Server running on http://localhost:3000");
    println!("Endpoints:");
    println!("  GET    /health");
    println!("  GET    /servers");
    println!("  POST   /servers");
    println!("  GET    /servers/:id");
    println!("  PUT    /servers/:id");
    println!("  DELETE /servers/:id");
    
    axum::serve(listener, app).await.unwrap();
}
