//! Models - Structs de données
//! Responsable: Lucas
//!
//! Chaque struct avec `sqlx::FromRow` correspond exactement
//! aux colonnes de la table PostgreSQL associée.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ============================================================
//  USER
// ============================================================

/// Table: users
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct User {
    pub id: Uuid,
    pub username: String,
    pub email: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub created_at: DateTime<Utc>,
}

/// Vue publique (sans password_hash) – renvoyée au client
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPublic {
    pub id: Uuid,
    pub username: String,
    pub email: String,
}

impl From<User> for UserPublic {
    fn from(u: User) -> Self {
        Self {
            id: u.id,
            username: u.username,
            email: u.email,
        }
    }
}

// -- Auth payloads --

#[derive(Debug, Deserialize)]
pub struct RegisterPayload {
    pub username: String,
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginPayload {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub user: UserPublic,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String, // user_id
    pub exp: usize,
    pub iat: usize,
}

// ============================================================
//  SERVER
// ============================================================

/// Table: servers
#[derive(Clone, Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Server {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub owner_id: Uuid,
    pub invite_code: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct CreateServerPayload {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdateServerPayload {
    pub name: Option<String>,
    pub description: Option<String>,
}

// ============================================================
//  CHANNEL
// ============================================================

/// Table: channels
#[derive(Clone, Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Channel {
    pub id: Uuid,
    pub server_id: Uuid,
    pub name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct CreateChannelPayload {
    pub name: String,
}

#[derive(Deserialize)]
pub struct UpdateChannelPayload {
    pub name: Option<String>,
}

// ============================================================
//  SERVER MEMBER
// ============================================================

/// Table: server_members
#[derive(Clone, Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct ServerMember {
    pub id: Uuid,
    pub user_id: Uuid,
    pub server_id: Uuid,
    pub role: String, // "owner" | "admin" | "member"
    pub joined_at: DateTime<Utc>,
}

// ============================================================
//  INVITATION
// ============================================================

/// Table: invitations
#[derive(Clone, Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Invitation {
    pub id: Uuid,
    pub server_id: Uuid,
    pub code: String,
    pub created_by: Uuid,
    pub expires_at: Option<DateTime<Utc>>,
    pub max_uses: Option<i32>,
    pub uses: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct CreateInvitationPayload {
    /// Nombre max d'utilisations (null = illimité)
    pub max_uses: Option<i32>,
    /// Durée de validité en heures (null = permanent)
    pub expires_in_hours: Option<i64>,
}

#[derive(Deserialize)]
pub struct JoinServerPayload {
    pub invite_code: String,
}
