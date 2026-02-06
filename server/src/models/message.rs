use mongodb::bson::{oid::ObjectId, DateTime};
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub channel_id: String,
    pub user_id: String,
    pub content: String,
    pub created_at: DateTime,
    pub deleted: bool,
}

#[derive(Debug, Deserialize)]
pub struct CreateMessagePayload {
    pub user_id: String,
    pub content: String,
}
