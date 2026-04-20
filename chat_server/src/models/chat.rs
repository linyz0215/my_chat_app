use chrono::{DateTime, Utc};
use futures::future::{ try_join_all};
use serde::{Deserialize, Serialize};

use crate::{
    AppState,
    error::AppError,
    models::{Chat, ChatType, User},
};

#[derive(Deserialize)]
pub struct CreateChatRequest {
    pub chatname: String,
    pub r#type: ChatType,
}


#[derive(Serialize)]
pub struct ListChatResponse {
    pub id: i64,
    pub chatname: String,
    pub r#type: ChatType,
    pub members: Vec<i64>,
    pub created_at: DateTime<Utc>,
    pub unread_count: i64,
}

impl AppState {
    pub async fn fetch_chat_by_id(&self, chat_id: i64) -> Result<Option<Chat>, AppError> {
        let chat = sqlx::query_as::<_, Chat>(
            r#"
            SELECT * FROM Chat WHERE id = $1
            "#,
        )
        .bind(chat_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(chat)
    }

    pub async fn join_chat(
        &self,
        chat: Option<Chat>,
        chat_id: i64,
        user_id: i64,
    ) -> Result<Chat, AppError> {
        match chat {
            Some(chat) => {
                let mut members = chat.members.clone();
                if members.contains(&user_id) {
                    return Err(AppError::ChatError(format!(
                        "User already in chat with id {}",
                        user_id
                    )));
                }
                members.push(user_id);
                let updated_chat = sqlx::query_as::<_, Chat>(
                    r#"
                    UPDATE Chat SET members = $1 WHERE id = $2 RETURNING *
                    "#,
                )
                .bind(members)
                .bind(chat.id)
                .fetch_one(&self.pool)
                .await?;
                self.mark_chat_read(chat_id, user_id).await?;
                return Ok(updated_chat);
            }
            None => {
                return Err(AppError::ChatError(format!(
                    "Chat with id {} does not exist",
                    chat_id
                )));
            }
        }
        
    }

    pub async fn exit_chat(&self, user: User, chat_id: i64) -> Result<(), AppError> {
        let chat = sqlx::query_as::<_, Chat>(
            r#"
                UPDATE Chat SET members = array_remove(members, $1) WHERE id = $2 RETURNING *
                "#,
        )
        .bind(user.id)
        .bind(chat_id)
        .fetch_one(&self.pool)
        .await?;
        if chat.members.is_empty() {
            sqlx::query(
                r#"
                    DELETE FROM Chat WHERE id = $1
                    "#,
            )
            .bind(chat_id)
            .execute(&self.pool)
            .await?;
        }
        self.delete_chat_read_state(chat_id, user.id).await?;
        Ok(())
    }

    pub async fn list_chat(&self, user_id: i64) -> Result<Vec<ListChatResponse>, AppError> {
        let chats = sqlx::query_as::<_, Chat>(
            r#"
            SELECT * FROM Chat WHERE $1 = ANY(members)
            "#,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;
        let res = try_join_all(chats.into_iter().map(|chat| async move{
            let unread_count = self.calculate_unread_count(chat.id, user_id).await?;
            Ok::<ListChatResponse, AppError>(ListChatResponse {
                id: chat.id,
                chatname: chat.chatname,
                r#type: chat.r#type,
                members: chat.members,
                created_at: chat.created_at,
                unread_count: unread_count,
            })
        })).await?;
        Ok(res)
    }

    pub async fn is_chat_member(&self, chat_id: i64, user: User) -> Result<bool, AppError> {
        let is_member = sqlx::query_scalar::<_, i32>(
            r#"
            SELECT 1 FROM Chat WHERE id = $1 AND $2 = ANY(members)
            "#,
        )
        .bind(chat_id)
        .bind(user.id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(is_member.is_some())
    }

    /*
    CREATE TABLE IF NOT EXISTS ChatReadState (
    user_id BIGINT NOT NULL REFERENCES Users(id) ON DELETE CASCADE,
    chat_id BIGINT NOT NULL REFERENCES Chat(id) ON DELETE CASCADE,
    last_read_message_id BIGINT,
    PRIMARY KEY (user_id, chat_id)
);
    */
    pub async fn mark_chat_read(&self, chat_id: i64, user_id: i64) -> Result<(), AppError> {
        let max_message_id = sqlx::query_scalar::<_, Option<i64>>(
            r#"
            SELECT MAX(id) FROM Messages WHERE chat_id = $1
            "#
        )        .bind(chat_id)
        .fetch_one(&self.pool)
        .await?;    
        let last_read_message_id = max_message_id.unwrap_or(0);
        sqlx::query(
            r#"
            INSERT INTO ChatReadState (user_id, chat_id, last_read_message_id) 
            VALUES ($1, $2, $3)
            ON CONFLICT (user_id, chat_id) DO UPDATE SET last_read_message_id = EXCLUDED.last_read_message_id
            "#
        )
        .bind(user_id)
        .bind(chat_id)
        .bind(last_read_message_id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn calculate_unread_count(&self, chat_id: i64, user_id: i64) -> Result<i64, AppError> {
        let unread_count = sqlx::query_scalar::<_, i64>(
            r#"
            SELECT COUNT(*) FROM Messages m
            WHERE m.chat_id = $1 AND m.sender_id <> $2 AND m.id > COALESCE(
            (SELECT last_read_message_id FROM ChatReadState WHERE chat_id = $1 AND user_id = $2),0)
            "#
        )        
        .bind(chat_id)
        .bind(user_id)
        .fetch_one(&self.pool)
        .await?;    
        Ok(unread_count)
    }

    pub async fn delete_chat_read_state(&self, chat_id: i64, user_id: i64) -> Result<(), AppError> {
    sqlx::query(
        r#"
        DELETE FROM ChatReadState
        WHERE user_id = $1 AND chat_id = $2
        "#,
    )
    .bind(user_id)
    .bind(chat_id)
    .execute(&self.pool)
    .await?;

    Ok(())
}
}
