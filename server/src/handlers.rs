//! HTTP Handlers - CRUD operations
//! Responsable: Lucas

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;
use crate::db::messages::get_messages_by_channel;
use crate::models::message::Message;
use crate::models::message::CreateMessagePayload;
use crate::db::messages::create_message;
use mongodb::bson::oid::ObjectId;
use crate::db::messages::delete_message;
use crate::models::*;
use crate::AppState;

// === HEALTH ===

pub async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({"status": "ok"}))
}

// === SERVERS ===

pub async fn create_server(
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

pub async fn list_servers(State(state): State<AppState>) -> Json<Vec<Server>> {
    let servers = state.servers.lock().await;
    let server_list: Vec<Server> = servers.values().cloned().collect();
    Json(server_list)
}

pub async fn get_server(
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

pub async fn update_server(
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

pub async fn delete_server(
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

// === CHANNELS (à implémenter) ===

pub async fn create_channel(
    State(state): State<AppState>,
    Path(server_id): Path<Uuid>,
    Json(payload): Json<CreateChannelPayload>,
) -> (StatusCode, Json<Channel>) {
    let channel = Channel {
        id: Uuid::new_v4(),
        server_id,
        name: payload.name,
    };

    let mut channels = state.channels.lock().await;
    channels.insert(channel.id, channel.clone());

    (StatusCode::CREATED, Json(channel))
}

pub async fn list_channels(
    State(state): State<AppState>,
    Path(server_id): Path<Uuid>,
) -> Json<Vec<Channel>> {
    let channels = state.channels.lock().await;
    let channel_list: Vec<Channel> = channels
        .values()
        .filter(|c| c.server_id == server_id)
        .cloned()
        .collect();
    Json(channel_list)
}

pub async fn get_channel(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Channel>, StatusCode> {
    let channels = state.channels.lock().await;
    channels
        .get(&id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

pub async fn update_channel(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateChannelPayload>,
) -> Result<Json<Channel>, StatusCode> {
    let mut channels = state.channels.lock().await;
    
    if let Some(channel) = channels.get_mut(&id) {
        if let Some(name) = payload.name {
            channel.name = name;
        }
        Ok(Json(channel.clone()))
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

pub async fn delete_channel(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> StatusCode {
    let mut channels = state.channels.lock().await;
    if channels.remove(&id).is_some() {
        StatusCode::NO_CONTENT
    } else {
        StatusCode::NOT_FOUND
    }
}
 HEAD
// === MEMBERS (Lucas) ===

#[derive(serde::Deserialize)]
pub struct JoinServerPayload {
    pub user_id: Uuid,
}

pub async fn join_server(
    State(state): State<AppState>,
    Path(server_id): Path<Uuid>,
    Json(payload): Json<JoinServerPayload>,
) -> Result<(StatusCode, Json<ServerMember>), StatusCode> {
    // Vérifier que le serveur existe
    let servers = state.servers.lock().await;
    if !servers.contains_key(&server_id) {
        return Err(StatusCode::NOT_FOUND);
    }
    drop(servers); // Libérer le lock

    let mut members = state.members.lock().await;
    
    // Vérifier si déjà membre
    let already_member = members.iter().any(|m| m.user_id == payload.user_id && m.server_id == server_id);
    if already_member {
        return Err(StatusCode::CONFLICT); // 409 - déjà membre
    }

    let member = ServerMember {
        user_id: payload.user_id,
        server_id,
        role: "member".to_string(),
    };

    members.push(member.clone());

    Ok((StatusCode::CREATED, Json(member)))
}

pub async fn leave_server(
    State(state): State<AppState>,
    Path(server_id): Path<Uuid>,
    Json(payload): Json<JoinServerPayload>,
) -> StatusCode {
    let mut members = state.members.lock().await;
    
    let initial_len = members.len();
    members.retain(|m| !(m.user_id == payload.user_id && m.server_id == server_id));
    
    if members.len() < initial_len {
        StatusCode::NO_CONTENT // 204 - supprimé avec succès
    } else {
        StatusCode::NOT_FOUND // 404 - pas trouvé
    }
}

pub async fn list_members(
    State(state): State<AppState>,
    Path(server_id): Path<Uuid>,
) -> Result<Json<Vec<ServerMember>>, StatusCode> {
    // Vérifier que le serveur existe
    let servers = state.servers.lock().await;
    if !servers.contains_key(&server_id) {
        return Err(StatusCode::NOT_FOUND);
    }
    drop(servers);

    let members = state.members.lock().await;
    let server_members: Vec<ServerMember> = members
        .iter()
        .filter(|m| m.server_id == server_id)
        .cloned()
        .collect();
    
    Ok(Json(server_members))
}


// === MESSAGES ===

pub async fn list_messages(
    State(state): State<AppState>,
    Path(channel_id): Path<String>,
) -> Json<Vec<Message>> {
    let messages = get_messages_by_channel(
        &state.messages,
        channel_id,
    ).await;

    Json(messages)
}

pub async fn create_message_http(
    State(state): State<AppState>,
    Path(channel_id): Path<String>,
    Json(payload): Json<CreateMessagePayload>,
) -> StatusCode {
    create_message(
        &state.messages,
        channel_id,
        payload.user_id,
        payload.content,
    )
    .await;

    StatusCode::CREATED
}

pub async fn delete_message_http(
    State(state): State<AppState>,
    Path(message_id): Path<String>,
) -> StatusCode {
    let object_id = match ObjectId::parse_str(&message_id) {
        Ok(id) => id,
        Err(_) => return StatusCode::BAD_REQUEST,
    };

    delete_message(&state.messages, object_id).await;

    StatusCode::NO_CONTENT
}
origin/feature/websocket
