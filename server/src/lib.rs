//! RTC Server - Library
//! Responsable: Lucas (routes) + Équipe
//!
//! Ce fichier expose `build_app()` pour que les tests d'intégration
//! puissent lancer leur propre serveur sans dépendre d'un serveur externe.
//!
//! Architecture :
//!   - Routes publiques : /health, /auth/register, /auth/login
//!   - Routes protégées : tout le reste (JWT obligatoire)
//!   - CORS activé pour le frontend (localhost:3000)

use axum::middleware as axum_mw;
use axum::{
    routing::{delete, get, post},
    Router,
};
use sqlx::PgPool;
use tower_http::cors::{Any, CorsLayer};

// Modules publics (accessibles par les tests et main.rs)
pub mod auth;
pub mod db;
pub mod handlers;
pub mod middleware;
pub mod models;
pub mod utils;
pub mod websocket;

// ============================================================
//  STATE
// ============================================================

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub auth_cfg: auth::AuthConfig,
}

// ============================================================
//  BUILD APP (utilisé par main.rs ET par les tests)
// ============================================================

/// Construit le Router Axum complet avec toutes les routes.
/// Appelé par main() pour le serveur de production,
/// et par les tests pour lancer un serveur de test sur un port aléatoire.
pub fn build_app(state: AppState) -> Router {
    // --- CORS (permet au frontend d'appeler le backend) ---
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // --- Routes publiques (pas de JWT requis) ---
    let public = Router::new()
        .route("/health", get(handlers::health))
        .route("/auth/register", post(auth::register_handler))
        .route("/auth/login", post(auth::login_handler));

    // --- Routes protégées (JWT requis) ---
    let protected = Router::new()
        // User
        .route("/me", get(auth::me_handler))
        // Servers
        .route(
            "/servers",
            get(handlers::list_servers).post(handlers::create_server),
        )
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
        // Invitations
        .route(
            "/servers/{server_id}/invitations",
            post(handlers::create_invitation),
        )
        // Appliquer le middleware auth à TOUTES les routes protégées
        .route_layer(axum_mw::from_fn_with_state(
            state.clone(),
            middleware::require_auth,
        ));

    // --- Assembler l'app ---
    public.merge(protected).layer(cors).with_state(state)
}
