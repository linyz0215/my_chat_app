mod user;
mod chat;
mod message;
mod file;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use sqlx::FromRow;
pub use user::*;
pub use chat::*;
pub use message::*;

#[derive(Serialize, Deserialize, FromRow, Clone)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub email: String,
    #[serde(default)]
    #[serde(skip)]
    pub password_hash: String,
    pub created_at: DateTime<Utc>
}
#[derive(Serialize, Deserialize, sqlx::Type, Debug, Clone)]
#[sqlx(type_name = "chat_type", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum ChatType {
    Single,
    Group,
    PrivateChannel,
    PublicChannel
}


#[derive(Serialize, Deserialize, FromRow, Debug, Clone)]
pub struct Chat {
    pub id: i64,
    pub chatname: String,
    pub r#type: ChatType,
    pub members: Vec<i64>,
    pub created_at: DateTime<Utc>
}


#[derive(Serialize, Deserialize, FromRow, Debug)]
pub struct Message {
    pub id: i64,
    pub chat_id: i64,
    pub sender_id: i64,
    pub content: String,
    pub files: Vec<String>,
    pub timestamp: DateTime<Utc>
}

pub struct ChatFile {
    pub chat_id: i64,
    pub filename: String,
    pub hash: String,
    pub user_id: i64,
}
