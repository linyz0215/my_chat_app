use serde::Deserialize;

use crate::{
    AppState,
    error::AppError,
    models::{Message, User},
};

#[derive(Deserialize)]
pub struct CreateMessage {
    content: String,
    files: Vec<String>,
}

#[derive(Deserialize)]
pub struct ListMessageQuery {
    pub last_id: Option<i64>,
    pub limit: i64,
}

impl AppState {
    pub async fn create_message(
        &self,
        user: User,
        chat_id: i64,
        payload: CreateMessage,
    ) -> Result<Message, AppError> {
        let base_dir = self.inner.config.server.base_dir.clone();
        if payload.content.trim().is_empty() && payload.files.is_empty() {
            return Err(AppError::CreateMessageError(format!(
                "content cannot be empty"
            )));
        }
        for file in &payload.files {
            let path = base_dir.join(file);
            let mut parts = file.split('/');
            let file_chat_id = parts
                .next()
                .and_then(|part| part.parse::<i64>().ok())
                .ok_or_else(|| {
                    AppError::CreateMessageError(format!("invalid file path: {}", file))
                })?;
            let file_user_id = parts
                .next()
                .and_then(|part| part.parse::<i64>().ok())
                .ok_or_else(|| {
                    AppError::CreateMessageError(format!("invalid file path: {}", file))
                })?;
            if file_chat_id != chat_id {
                return Err(AppError::CreateMessageError(format!(
                    "file does not belong to chat: {:?}",
                    path
                )));
            }
            if file_user_id != user.id {
                return Err(AppError::CreateMessageError(format!(
                    "file does not belong to user: {:?}",
                    path
                )));
            }
            if !path.exists() {
                return Err(AppError::CreateMessageError(format!(
                    "file not found: {:?}",
                    path
                )));
            }
        }
        let message = sqlx::query_as::<_, Message>(
            r#"INSERT INTO messages (chat_id, sender_id, content, files) VALUES ($1, $2, $3, $4) RETURNING *"#
        )
        .bind(chat_id as i64)
        .bind(user.id as i64)
        .bind(payload.content)
        .bind(payload.files)
        .fetch_one(&self.pool)
        .await?;
        self.mark_chat_read(chat_id, user.id).await?;
        Ok(message)
    }

    pub async fn list_message(
        &self,
        chat_id: i64,
        query: ListMessageQuery,
    ) -> Result<Vec<Message>, AppError> {
        let last_id = query.last_id.unwrap_or(i64::MAX);
        let messages = sqlx::query_as::<_, Message>(
            r#"SELECT * FROM messages WHERE chat_id = $1 AND id <= $2 ORDER BY id DESC LIMIT $3"#
        )
        .bind(chat_id)
        .bind(last_id)
        .bind(query.limit)
        .fetch_all(&self.pool).await?;  
        Ok(messages)
    }
}
