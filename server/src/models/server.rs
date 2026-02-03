use uuid::Uuid;
use serde::{Serialize, Deserialize};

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
