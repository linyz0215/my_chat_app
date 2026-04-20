use axum::{
    Extension, Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use serde_json::json;

use crate::{
    AppState,
    error::AppError,
    models::{Chat, CreateChatRequest, User},
};

pub async fn create_chat_handler(
    Extension(user): Extension<User>,
    State(state): State<AppState>,
    Json(payload): Json<CreateChatRequest>,
) -> Result<impl IntoResponse, AppError> {
    let chat = sqlx::query_as::<_, Chat>(
        r#" INSERT INTO Chat (chatname, type, members) VALUES ($1, $2, $3) RETURNING * "#,
    )
    .bind(payload.chatname)
    .bind(payload.r#type)
    .bind(vec![user.id])
    .fetch_one(&state.pool)
    .await?;
    state.mark_chat_read(chat.id, user.id).await?;
    Ok((StatusCode::OK, Json(chat)))
}

pub async fn join_chat_handler(
    Extension(user): Extension<User>,
    State(state): State<AppState>,
    Path(chat_id): Path<i64>,
) -> Result<impl IntoResponse, AppError> {
    let chat = state.fetch_chat_by_id(chat_id).await?;
    let _chat= state.join_chat(chat, chat_id, user.id).await?;
    Ok((StatusCode::OK, Json(json!({"message": "Joined chat successfully"}))))
}

pub async fn exit_chat_handler(
    Extension(user): Extension<User>,
    State(state): State<AppState>,
    Path(chat_id): Path<i64>,
) -> Result<impl IntoResponse, AppError> {
    state.exit_chat(user, chat_id).await?;
    Ok((StatusCode::OK, Json(json!({"message": "Exited chat successfully"}))))
}

pub async fn get_chat_handler(
    State(state): State<AppState>,
    Path(chat_id): Path<i64>,
) -> Result<impl IntoResponse, AppError> {
    let chat = state.fetch_chat_by_id(chat_id).await?;
    match chat {
        Some(chat) => Ok((StatusCode::OK, Json(chat))),
        None => Err(AppError::ChatError(format!("Chat with id {} does not exist", chat_id))),
    }
}

pub async fn list_chat_members_handler(
    State(state): State<AppState>,
    Path(chat_id): Path<i64>,
) -> Result<impl IntoResponse, AppError> {
    let chat = state
        .fetch_chat_by_id(chat_id)
        .await?
        .ok_or_else(|| AppError::ChatError(format!("Chat with id {} does not exist", chat_id)))?;
    let users = state.fetch_users_by_ids(&chat.members).await?;
    Ok((StatusCode::OK, Json(users)))
}

pub async fn list_chat_handler(
    Extension(user): Extension<User>,
    State(state): State<AppState>
) -> Result<impl IntoResponse, AppError> {
    let chats = state.list_chat(user.id).await?;
    Ok((StatusCode::OK, Json(chats)))
}

pub async fn mark_chat_read_handler(
    Extension(user): Extension<User>,
    State(state): State<AppState>,
    Path(chat_id): Path<i64>,
) -> Result<impl IntoResponse, AppError> {
    state.mark_chat_read(chat_id, user.id).await?;
    Ok((StatusCode::OK, Json(json!({"message": "Chat marked as read"}))))
}
