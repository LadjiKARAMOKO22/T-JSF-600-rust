use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Extension,
    },
    response::IntoResponse,
};
use futures::{SinkExt, StreamExt};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use uuid::Uuid;

/// Type partagé pour stocker les connexions WebSocket actives
pub type WsConnections = Arc<Mutex<HashMap<Uuid, WebSocket>>>;

/// Handler appelé lors de la connexion à /ws
pub async fn ws_handler(
    ws: WebSocketUpgrade,
    Extension(connections): Extension<WsConnections>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, connections))
}

/// Gestion de la connexion WebSocket
async fn handle_socket(mut socket: WebSocket, _connections: WsConnections) {
    
    // Pour l’instant, user_id est simulé
    // L’authentification est déjà gérée ailleurs
     let _user_id = Uuid::new_v4();


    // Boucle de réception (on ne traite encore aucun message)
    while let Some(Ok(_msg)) = socket.next().await {
        // Rien à faire pour l’instant
    }

   // Déconnexion automatique quand la boucle se termine
}
