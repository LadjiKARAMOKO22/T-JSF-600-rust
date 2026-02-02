use axum::{
     extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::IntoResponse,
    }; 

use futures::{SinkExt, StreamExt};
use tokio::sync::broadcast;
use axum::extract::State;
use crate::AppState;
use serde_json::{Value, json};// Boucle de réception (garde la connexion ouverte)


/// Bus de diffusion des messages temps réel
pub type MessageBus = broadcast::Sender<String>;

/// Handler appelé lors de la connexion à /ws
pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> impl IntoResponse {
   let rx = state.bus.subscribe();
    ws.on_upgrade(move |socket| handle_socket(
        socket, 
        rx,
        state.bus.clone()))

}

/// Gestion de la connexion WebSocket
 async fn handle_socket(
    socket: WebSocket,
    mut rx: broadcast::Receiver<String>,
    bus: MessageBus,
){

    // Séparation du socket en lecture / écriture
    let (mut sender, mut receiver) = socket.split();

    // user_id temporaire (envoyé automatiquement par le serveur)
    let user_id = "ladji";

    // USER ONLINE (envoyé automatiquement par le serveur)
    let user_online = json!({
        "type": "user_online",
        "data": {
            "user_id": user_id
        }
    });

    let _ = bus.send(user_online.to_string());



    // Tâche d’envoi des new_message broadcast vers le client
    let send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            if sender.send(Message::Text(msg.into())).await.is_err() {
                break;
            }
        }
    });

    

while let Some(Ok(msg)) = receiver.next().await {
    if let Message::Text(text) = msg {

        // On tente de passer le JSON
        if let Ok(json) = serde_json::from_str::<Value>(&text) {

            // Si c’est un event user_typing
            if json["type"] == "user_typing" {

                // Rediffusion aux autres clients
                let _ = bus.send(text.to_string());
            }
            
        }
    }
}
    send_task.abort();

    // USER OFFLINE (envoyé automatiquement par le serveur)
    let user_offline = json!({
        "type": "user_offline",
        "data": {
            "user_id": user_id
        }
    });

    let _ = bus.send(user_offline.to_string());

}