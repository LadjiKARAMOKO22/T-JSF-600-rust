//! MongoDB connection - Messages storage
//! Responsable: Ladji

use mongodb::{bson::doc, Client, Collection};
use std::env;

use crate::models::Message;

pub async fn init_mongo() -> Collection<Message> {
    let uri = env::var("MONGODB_URI")
        .unwrap_or_else(|_| "mongodb://localhost:27017".to_string());
    let db_name = env::var("MONGODB_DATABASE")
        .unwrap_or_else(|_| "rtc".to_string());

    let client = Client::with_uri_str(&uri)
        .await
        .expect("❌ MongoDB connection failed");

    let db = client.database(&db_name);
    let collection = db.collection::<Message>("messages");

    println!("✅ Connected to MongoDB ({db_name})!");
    collection
}

/// CREATE message
pub async fn create_message(
    collection: &Collection<Message>,
    channel_id: String,
    user_id: String,
    username: String,
    content: String,
) -> Option<Message> {
    let msg = Message {
        id: Some(mongodb::bson::oid::ObjectId::new()),
        channel_id,
        user_id,
        username,
        content,
        created_at: mongodb::bson::DateTime::now(),
        deleted: false,
    };

    match collection.insert_one(&msg, None).await {
        Ok(_) => Some(msg),
        Err(e) => {
            eprintln!("❌ MongoDB insert error: {e}");
            None
        }
    }
}

/// READ - historique des messages d'un channel
pub async fn get_messages_by_channel(
    collection: &Collection<Message>,
    channel_id: &str,
) -> Vec<Message> {
    use futures::TryStreamExt;

    let filter = doc! { "channel_id": channel_id, "deleted": false };

    match collection.find(filter, None).await {
        Ok(cursor) => cursor.try_collect().await.unwrap_or_default(),
        Err(e) => {
            eprintln!("❌ MongoDB find error: {e}");
            Vec::new()
        }
    }
}

/// SOFT DELETE un message
pub async fn delete_message(
    collection: &Collection<Message>,
    message_id: &str,
) -> bool {
    let object_id = match mongodb::bson::oid::ObjectId::parse_str(message_id) {
        Ok(id) => id,
        Err(_) => return false,
    };

    match collection
        .update_one(
            doc! { "_id": object_id },
            doc! { "$set": { "deleted": true } },
            None,
        )
        .await
    {
        Ok(result) => result.modified_count > 0,
        Err(e) => {
            eprintln!("❌ MongoDB delete error: {e}");
            false
        }
    }
}

/// Récupère un message par ID (pour vérifier le propriétaire)
pub async fn get_message_by_id(
    collection: &Collection<Message>,
    message_id: &str,
) -> Option<Message> {
    let object_id = mongodb::bson::oid::ObjectId::parse_str(message_id).ok()?;
    collection
        .find_one(doc! { "_id": object_id, "deleted": false }, None)
        .await
        .ok()?
}
