//! HTTP Handlers - CRUD operations (PostgreSQL)
//! Responsable: Lucas
//!
//! Toutes les opérations sont persistées en PostgreSQL.
//! Les permissions sont vérifiées selon le rôle du membre :
//!   - Owner  : tout (CRUD server, channels, invitations, rôles)
//!   - Admin  : CRUD channels, créer invitations, supprimer messages
//!   - Member : voir, envoyer messages, quitter

use axum::{
    extract::{Extension, Path, State},
    http::StatusCode,
    Json,
};
use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

use crate::models::*;
use crate::utils::generate_invite_code;
use crate::AppState;

// ============================================================
//  HELPERS
// ============================================================

/// Type alias pour les erreurs API
type ApiError = (StatusCode, Json<serde_json::Value>);

/// Crée une réponse d'erreur JSON
fn err(status: StatusCode, msg: &str) -> ApiError {
    (status, Json(serde_json::json!({"error": msg})))
}

/// Récupère le rôle d'un utilisateur dans un serveur (None = pas membre)
async fn get_role(pool: &PgPool, user_id: Uuid, server_id: Uuid) -> Option<String> {
    sqlx::query_scalar::<_, String>(
        "SELECT role FROM server_members WHERE user_id = $1 AND server_id = $2",
    )
    .bind(user_id)
    .bind(server_id)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
}

/// Vérifie si le rôle est admin ou owner
fn is_admin_or_owner(role: &str) -> bool {
    role == "admin" || role == "owner"
}

// ============================================================
//  HEALTH
// ============================================================

pub async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "timestamp": Utc::now().to_rfc3339()
    }))
}

// ============================================================
//  SERVERS  (persisté en PostgreSQL)
// ============================================================

/// POST /servers — Créer un serveur
/// L'utilisateur connecté devient automatiquement Owner.
/// Un channel #general est créé automatiquement.
pub async fn create_server(
    State(state): State<AppState>,
    Extension(user_id): Extension<Uuid>,
    Json(payload): Json<CreateServerPayload>,
) -> Result<(StatusCode, Json<Server>), ApiError> {
    let invite_code = generate_invite_code();

    // 1. INSERT server
    let server: Server = sqlx::query_as(
        "INSERT INTO servers (name, description, owner_id, invite_code) \
         VALUES ($1, $2, $3, $4) RETURNING *",
    )
    .bind(&payload.name)
    .bind(payload.description.as_deref().unwrap_or(""))
    .bind(user_id)
    .bind(&invite_code)
    .fetch_one(&state.db)
    .await
    .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()))?;

    // 2. Ajouter le créateur comme owner
    sqlx::query("INSERT INTO server_members (user_id, server_id, role) VALUES ($1, $2, 'owner')")
        .bind(user_id)
        .bind(server.id)
        .execute(&state.db)
        .await
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()))?;

    // 3. Créer le channel #general
    sqlx::query("INSERT INTO channels (server_id, name) VALUES ($1, 'general')")
        .bind(server.id)
        .execute(&state.db)
        .await
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()))?;

    Ok((StatusCode::CREATED, Json(server)))
}

/// GET /servers — Lister les serveurs de l'utilisateur connecté
pub async fn list_servers(
    State(state): State<AppState>,
    Extension(user_id): Extension<Uuid>,
) -> Result<Json<Vec<Server>>, ApiError> {
    let servers: Vec<Server> = sqlx::query_as(
        "SELECT s.* FROM servers s \
         JOIN server_members sm ON s.id = sm.server_id \
         WHERE sm.user_id = $1 \
         ORDER BY s.created_at",
    )
    .bind(user_id)
    .fetch_all(&state.db)
    .await
    .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()))?;

    Ok(Json(servers))
}

/// GET /servers/:id
pub async fn get_server(
    State(state): State<AppState>,
    Extension(user_id): Extension<Uuid>,
    Path(id): Path<Uuid>,
) -> Result<Json<Server>, ApiError> {
    // Vérifier que l'utilisateur est membre
    let role = get_role(&state.db, user_id, id).await;
    if role.is_none() {
        return Err(err(StatusCode::FORBIDDEN, "Not a member of this server"));
    }

    let server: Server = sqlx::query_as("SELECT * FROM servers WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()))?
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "Server not found"))?;

    Ok(Json(server))
}

/// PUT /servers/:id — Modifier (Owner uniquement)
pub async fn update_server(
    State(state): State<AppState>,
    Extension(user_id): Extension<Uuid>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateServerPayload>,
) -> Result<Json<Server>, ApiError> {
    let role = get_role(&state.db, user_id, id)
        .await
        .ok_or_else(|| err(StatusCode::FORBIDDEN, "Not a member"))?;

    if role != "owner" {
        return Err(err(
            StatusCode::FORBIDDEN,
            "Only the owner can update the server",
        ));
    }

    let server: Server = sqlx::query_as(
        "UPDATE servers SET \
         name = COALESCE($1, name), \
         description = COALESCE($2, description) \
         WHERE id = $3 RETURNING *",
    )
    .bind(&payload.name)
    .bind(&payload.description)
    .bind(id)
    .fetch_one(&state.db)
    .await
    .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()))?;

    Ok(Json(server))
}

/// DELETE /servers/:id — Supprimer (Owner uniquement)
pub async fn delete_server(
    State(state): State<AppState>,
    Extension(user_id): Extension<Uuid>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    let role = get_role(&state.db, user_id, id)
        .await
        .ok_or_else(|| err(StatusCode::FORBIDDEN, "Not a member"))?;

    if role != "owner" {
        return Err(err(
            StatusCode::FORBIDDEN,
            "Only the owner can delete the server",
        ));
    }

    sqlx::query("DELETE FROM servers WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}

// ============================================================
//  CHANNELS  (persisté en PostgreSQL)
// ============================================================

/// POST /servers/:server_id/channels — Créer (Admin+ uniquement)
pub async fn create_channel(
    State(state): State<AppState>,
    Extension(user_id): Extension<Uuid>,
    Path(server_id): Path<Uuid>,
    Json(payload): Json<CreateChannelPayload>,
) -> Result<(StatusCode, Json<Channel>), ApiError> {
    let role = get_role(&state.db, user_id, server_id)
        .await
        .ok_or_else(|| err(StatusCode::FORBIDDEN, "Not a member"))?;

    if !is_admin_or_owner(&role) {
        return Err(err(
            StatusCode::FORBIDDEN,
            "Only admin or owner can create channels",
        ));
    }

    let channel: Channel =
        sqlx::query_as("INSERT INTO channels (server_id, name) VALUES ($1, $2) RETURNING *")
            .bind(server_id)
            .bind(&payload.name)
            .fetch_one(&state.db)
            .await
            .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()))?;

    Ok((StatusCode::CREATED, Json(channel)))
}

/// GET /servers/:server_id/channels — Lister
pub async fn list_channels(
    State(state): State<AppState>,
    Extension(user_id): Extension<Uuid>,
    Path(server_id): Path<Uuid>,
) -> Result<Json<Vec<Channel>>, ApiError> {
    let role = get_role(&state.db, user_id, server_id).await;
    if role.is_none() {
        return Err(err(StatusCode::FORBIDDEN, "Not a member of this server"));
    }

    let channels: Vec<Channel> =
        sqlx::query_as("SELECT * FROM channels WHERE server_id = $1 ORDER BY created_at")
            .bind(server_id)
            .fetch_all(&state.db)
            .await
            .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()))?;

    Ok(Json(channels))
}

/// GET /channels/:id
pub async fn get_channel(
    State(state): State<AppState>,
    Extension(user_id): Extension<Uuid>,
    Path(id): Path<Uuid>,
) -> Result<Json<Channel>, ApiError> {
    let channel: Channel = sqlx::query_as("SELECT * FROM channels WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()))?
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "Channel not found"))?;

    // Vérifier membership sur le serveur parent
    let role = get_role(&state.db, user_id, channel.server_id).await;
    if role.is_none() {
        return Err(err(StatusCode::FORBIDDEN, "Not a member of this server"));
    }

    Ok(Json(channel))
}

/// PUT /channels/:id — Modifier (Admin+ uniquement)
pub async fn update_channel(
    State(state): State<AppState>,
    Extension(user_id): Extension<Uuid>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateChannelPayload>,
) -> Result<Json<Channel>, ApiError> {
    let channel: Channel = sqlx::query_as("SELECT * FROM channels WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()))?
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "Channel not found"))?;

    let role = get_role(&state.db, user_id, channel.server_id)
        .await
        .ok_or_else(|| err(StatusCode::FORBIDDEN, "Not a member"))?;

    if !is_admin_or_owner(&role) {
        return Err(err(
            StatusCode::FORBIDDEN,
            "Only admin or owner can update channels",
        ));
    }

    let updated: Channel =
        sqlx::query_as("UPDATE channels SET name = COALESCE($1, name) WHERE id = $2 RETURNING *")
            .bind(&payload.name)
            .bind(id)
            .fetch_one(&state.db)
            .await
            .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()))?;

    Ok(Json(updated))
}

/// DELETE /channels/:id — Supprimer (Admin+ uniquement)
pub async fn delete_channel(
    State(state): State<AppState>,
    Extension(user_id): Extension<Uuid>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    let channel: Channel = sqlx::query_as("SELECT * FROM channels WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()))?
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "Channel not found"))?;

    let role = get_role(&state.db, user_id, channel.server_id)
        .await
        .ok_or_else(|| err(StatusCode::FORBIDDEN, "Not a member"))?;

    if !is_admin_or_owner(&role) {
        return Err(err(
            StatusCode::FORBIDDEN,
            "Only admin or owner can delete channels",
        ));
    }

    sqlx::query("DELETE FROM channels WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}

// ============================================================
//  MEMBERS  (persisté en PostgreSQL)
// ============================================================

/// POST /servers/:server_id/join — Rejoindre avec un invite_code
pub async fn join_server(
    State(state): State<AppState>,
    Extension(user_id): Extension<Uuid>,
    Path(server_id): Path<Uuid>,
    Json(payload): Json<JoinServerPayload>,
) -> Result<(StatusCode, Json<ServerMember>), ApiError> {
    // 1. Vérifier que le serveur existe
    let server: Server = sqlx::query_as("SELECT * FROM servers WHERE id = $1")
        .bind(server_id)
        .fetch_optional(&state.db)
        .await
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()))?
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "Server not found"))?;

    // 2. Valider le code d'invitation
    let code_valid = if server.invite_code.as_deref() == Some(&payload.invite_code) {
        // Code permanent du serveur
        true
    } else {
        // Chercher dans la table invitations
        let invitation: Option<Invitation> =
            sqlx::query_as("SELECT * FROM invitations WHERE code = $1 AND server_id = $2")
                .bind(&payload.invite_code)
                .bind(server_id)
                .fetch_optional(&state.db)
                .await
                .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()))?;

        match invitation {
            Some(inv) => {
                // Vérifier expiration
                if let Some(exp) = inv.expires_at {
                    if exp < Utc::now() {
                        return Err(err(StatusCode::GONE, "Invitation expired"));
                    }
                }
                // Vérifier nombre max d'utilisations
                if let Some(max) = inv.max_uses {
                    if inv.uses >= max {
                        return Err(err(StatusCode::GONE, "Invitation max uses reached"));
                    }
                }
                // Incrémenter le compteur
                sqlx::query("UPDATE invitations SET uses = uses + 1 WHERE id = $1")
                    .bind(inv.id)
                    .execute(&state.db)
                    .await
                    .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()))?;
                true
            }
            None => false,
        }
    };

    if !code_valid {
        return Err(err(StatusCode::FORBIDDEN, "Invalid invite code"));
    }

    // 3. Vérifier si déjà membre
    let existing = get_role(&state.db, user_id, server_id).await;
    if existing.is_some() {
        return Err(err(StatusCode::CONFLICT, "Already a member of this server"));
    }

    // 4. Ajouter comme membre
    let member: ServerMember = sqlx::query_as(
        "INSERT INTO server_members (user_id, server_id, role) \
         VALUES ($1, $2, 'member') RETURNING *",
    )
    .bind(user_id)
    .bind(server_id)
    .fetch_one(&state.db)
    .await
    .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()))?;

    Ok((StatusCode::CREATED, Json(member)))
}

/// DELETE /servers/:server_id/leave — Quitter (Owner interdit)
pub async fn leave_server(
    State(state): State<AppState>,
    Extension(user_id): Extension<Uuid>,
    Path(server_id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    let role = get_role(&state.db, user_id, server_id)
        .await
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "Not a member of this server"))?;

    // Un Owner ne peut PAS quitter son serveur
    if role == "owner" {
        return Err(err(
            StatusCode::FORBIDDEN,
            "Owner cannot leave. Transfer ownership or delete the server.",
        ));
    }

    sqlx::query("DELETE FROM server_members WHERE user_id = $1 AND server_id = $2")
        .bind(user_id)
        .bind(server_id)
        .execute(&state.db)
        .await
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}

/// GET /servers/:server_id/members — Lister les membres
pub async fn list_members(
    State(state): State<AppState>,
    Extension(user_id): Extension<Uuid>,
    Path(server_id): Path<Uuid>,
) -> Result<Json<Vec<ServerMember>>, ApiError> {
    let role = get_role(&state.db, user_id, server_id).await;
    if role.is_none() {
        return Err(err(StatusCode::FORBIDDEN, "Not a member of this server"));
    }

    let members: Vec<ServerMember> =
        sqlx::query_as("SELECT * FROM server_members WHERE server_id = $1 ORDER BY joined_at")
            .bind(server_id)
            .fetch_all(&state.db)
            .await
            .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()))?;

    Ok(Json(members))
}

// ============================================================
//  INVITATIONS  (persisté en PostgreSQL)
// ============================================================

/// POST /servers/:server_id/invitations — Créer une invitation (Admin+)
pub async fn create_invitation(
    State(state): State<AppState>,
    Extension(user_id): Extension<Uuid>,
    Path(server_id): Path<Uuid>,
    Json(payload): Json<CreateInvitationPayload>,
) -> Result<(StatusCode, Json<Invitation>), ApiError> {
    let role = get_role(&state.db, user_id, server_id)
        .await
        .ok_or_else(|| err(StatusCode::FORBIDDEN, "Not a member"))?;

    if !is_admin_or_owner(&role) {
        return Err(err(
            StatusCode::FORBIDDEN,
            "Only admin or owner can create invitations",
        ));
    }

    let code = generate_invite_code();
    let expires_at = payload
        .expires_in_hours
        .map(|h| Utc::now() + chrono::Duration::hours(h));

    let invitation: Invitation = sqlx::query_as(
        "INSERT INTO invitations (server_id, code, created_by, expires_at, max_uses) \
         VALUES ($1, $2, $3, $4, $5) RETURNING *",
    )
    .bind(server_id)
    .bind(&code)
    .bind(user_id)
    .bind(expires_at)
    .bind(payload.max_uses)
    .fetch_one(&state.db)
    .await
    .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()))?;

    Ok((StatusCode::CREATED, Json(invitation)))
}
