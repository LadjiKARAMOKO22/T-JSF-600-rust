use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Extension,
    },
    response::IntoResponse,
};
use futures::{SinkExt, StreamExt};
use tokio::sync::broadcast;
use uuid::Uuid;

/// Bus de diffusion des messages temps réel
pub type MessageBus = broadcast::Sender<String>;

/// Handler appelé lors de la connexion à /ws
pub async fn ws_handler(
    ws: WebSocketUpgrade,
    Extension(bus): Extension<MessageBus>,
) -> impl IntoResponse {
   let rx = bus.subscribe();
    ws.on_upgrade(move |socket| handle_socket(socket, rx))
}

/// Gestion de la connexion WebSocket
async fn handle_socket(
    socket: WebSocket,
    mut rx: broadcast::Receiver<String>,
) {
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
    while let Some(Ok(_)) = receiver.next().await {}

    send_task.abort();
}
