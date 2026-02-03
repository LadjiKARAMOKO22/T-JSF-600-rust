use uuid::Uuid;
use serde::{Serialize, Deserialize};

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
