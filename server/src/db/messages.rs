use mongodb::{
    bson::{doc, oid::ObjectId, DateTime},
    Collection,
};
use futures::TryStreamExt;

use crate::models::message::Message;

/// CREATE
pub async fn create_message(
    collection: &Collection<Message>,
    channel_id: String,
    user_id: String,
    content: String,
) {
    let msg = Message {
        id: Some(ObjectId::new()),
        channel_id,
        user_id,
        content,
        created_at: DateTime::now(),
        deleted: false,
    };

    collection.insert_one(msg, None).await.unwrap();
}

/// READ (history by channel)
pub async fn get_messages_by_channel(
    collection: &Collection<Message>,
    channel_id: String,
) -> Vec<Message> {
    let mut cursor = collection
        .find(doc! { "channel_id": channel_id, "deleted": false }, None)
        .await
        .unwrap();

    let mut messages = Vec::new();
    while let Some(msg) = cursor.try_next().await.unwrap() {
        messages.push(msg);
    }

    messages
}

/// SOFT DELETE
pub async fn delete_message(
    collection: &Collection<Message>,
    message_id: ObjectId,
) {
    collection
        .update_one(
            doc! { "_id": message_id },
            doc! { "$set": { "deleted": true } },
            None,
        )
        .await
        .unwrap();
}
