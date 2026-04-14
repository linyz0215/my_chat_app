use axum::{
    extract::{FromRequestParts, Path, Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
};

use crate::{AppState, models::User};

pub async fn verify_chat(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let (mut parts, body) = req.into_parts();
    let Path(chat_id) = Path::<i64>::from_request_parts(&mut parts, &state)
        .await
        .unwrap();
    let user = parts.extensions.get::<User>().unwrap();
    let chat = state.fetch_chat_by_id(chat_id).await.unwrap();
    match chat {
        Some(_chat) => {
            let is_chat_member = state.is_chat_member(chat_id, user.clone()).await.unwrap();
            if !is_chat_member {
                let msg = format!(
                    "User with id {} is not a member of chat with id {}",
                    user.id, chat_id
                );
                return (StatusCode::NOT_FOUND, msg).into_response();
            }
        }
        None => {
            let msg = format!("Chat with id {} does not exist", chat_id);
            return (StatusCode::NOT_FOUND, msg).into_response();
        }
    }
    let req = Request::from_parts(parts, body);
    next.run(req).await
}
