use axum::{
     extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::IntoResponse,
    }; 

use futures::{SinkExt, StreamExt};
use tokio::sync::broadcast;
use axum::extract::State;
use crate::AppState;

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
)
{
    // Séparation du socket en lecture / écriture
    let (mut sender, mut receiver) = socket.split();

    // Tâche d’envoi des new_message vers le client
    let send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            if sender.send(Message::Text(msg.into())).await.is_err() {
                break;
            }
        }
    });

    // Boucle de réception (garde la connexion ouverte)
   use serde_json::Value;

while let Some(Ok(msg)) = receiver.next().await {
    if let Message::Text(text) = msg {

        // On tente de parser le JSON
        if let Ok(json) = serde_json::from_str::<Value>(&text) {

            // Si c’est un event user_typing
            if json["type"] == "user_typing" {

                // Rediffusion aux autres clients
                let _ = bus.send(text.to_string());
            }
        }
    }
}

}
