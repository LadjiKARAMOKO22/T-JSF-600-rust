//! Models - Structs de données
//! Responsable: Lucas

use serde::{Deserialize, Serialize};
use uuid::Uuid;

// === USER (du bootstrap) ===

#[derive(Debug, Clone)]
pub struct User {
    pub id: u32,
    pub username: String,
}

impl User {
    pub fn new(id: u32, username: String) -> Self {
        User { id, username }
    }
}

// === SERVER ===

#[derive(Clone, Serialize, Deserialize)]
pub struct Server {
    pub id: Uuid,
    pub name: String,
    pub description: String,
}

#[derive(Deserialize)]
pub struct CreateServerPayload {
    pub name: String,
    pub description: String,
}

#[derive(Deserialize)]
pub struct UpdateServerPayload {
    pub name: Option<String>,
    pub description: Option<String>,
}

// === CHANNEL (à venir) ===

#[derive(Clone, Serialize, Deserialize)]
pub struct Channel {
    pub id: Uuid,
    pub server_id: Uuid,
    pub name: String,
}

#[derive(Deserialize)]
pub struct CreateChannelPayload {
    pub name: String,
}

#[derive(Deserialize)]
pub struct UpdateChannelPayload {
    pub name: Option<String>,
}

// === SERVER MEMBER (à venir) ===

#[derive(Clone, Serialize, Deserialize)]
pub struct ServerMember {
    pub user_id: Uuid,
    pub server_id: Uuid,
    pub role: String,  // "owner", "admin", "member"
}
