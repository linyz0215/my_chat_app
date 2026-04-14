use serde::Deserialize;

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
        Ok(())
    }

    pub async fn list_chat(&self, user_id: i64) -> Result<Vec<Chat>, AppError> {
        let chats = sqlx::query_as::<_, Chat>(
            r#"
            SELECT * FROM Chat WHERE $1 = ANY(members)
            "#,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(chats)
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
}
