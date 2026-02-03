// connexion Mongo effectue par ladji

use mongodb::{Client, Collection};
use crate::models::Message;

pub async fn init_mongo() -> Collection<Message> {
    let client = Client::with_uri_str("mongodb://localhost:27017")
        .await
        .expect("MongoDB connection failed");

    let db = client.database("rtc");
    db.collection::<Message>("messages")
}

