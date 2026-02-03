use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::IntoResponse,
};

use futures::{SinkExt, StreamExt};
use tokio::sync::broadcast;
use serde_json::{Value, json};

use crate::AppState;
use crate::db::messages::create_message;

pub type MessageBus = broadcast::Sender<String>;

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> impl IntoResponse {
    let rx = state.bus.subscribe();
    let bus = state.bus.clone();
    let state_clone = state.clone();

    ws.on_upgrade(move |socket| {
        handle_socket(socket, rx, bus, state_clone)
    })
}

async fn handle_socket(
    socket: WebSocket,
    mut rx: broadcast::Receiver<String>,
    bus: MessageBus,
    state: AppState,
) {
    let (mut sender, mut receiver) = socket.split();

    let user_id = "ladji";

    // USER ONLINE
    let _ = bus.send(json!({
        "type": "user_online",
        "data": { "user_id": user_id }
    }).to_string());

    let send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            if sender.send(Message::Text(msg.into())).await.is_err() {
                break;
            }
        }
    });

    while let Some(Ok(msg)) = receiver.next().await {
        if let Message::Text(text) = msg {
            if let Ok(json_msg) = serde_json::from_str::<Value>(&text) {
                match json_msg["type"].as_str() {
                    Some("new_message") => {
                        let data = &json_msg["data"];

                        let channel_id = data["channel_id"].as_str().unwrap().to_string();
                        let user_id = data["user_id"].as_str().unwrap().to_string();
                        let content = data["content"].as_str().unwrap().to_string();

                        create_message(
                            &state.messages,
                            channel_id,
                            user_id,
                            content,
                        ).await;

                        let _ = bus.send(text.to_string());


                    }

                    Some("user_typing") => {
                       let _ = bus.send(text.to_string());


                    }

                    _ => {}
                }
            }
        }
    }

    send_task.abort();

    // USER OFFLINE
    let _ = bus.send(json!({
        "type": "user_offline",
        "data": { "user_id": user_id }
    }).to_string());
}
