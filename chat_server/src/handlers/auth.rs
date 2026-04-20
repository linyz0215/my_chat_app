use axum::{
    Extension, Json,
    extract::{Path, State},
    http::{HeaderMap, HeaderValue, StatusCode, header::SET_COOKIE},
    response::IntoResponse,
};
use serde_json::json;

use crate::{
    AppState, User,
    error::AppError,
    models::{SigninRequest, SigninResponse, SignupRequest, SignupResponse},
};

pub async fn signup_handler(
    State(state): State<AppState>,
    Json(payload): Json<SignupRequest>,
) -> Result<impl IntoResponse, AppError> {
    let user = payload.create_user(state.clone()).await?;
    let jwt_token = state.pk.sign(user.clone())?;
    state.upsert_presence(user.id).await?;
    let mut headers = HeaderMap::new();
    headers.insert(SET_COOKIE, token_cookie(&jwt_token));
    Ok((
        StatusCode::CREATED,
        headers,
        Json(SignupResponse { token: jwt_token }),
    ))
}

pub async fn signin_handler(
    State(state): State<AppState>,
    Json(payload): Json<SigninRequest>,
) -> Result<impl IntoResponse, AppError> {
    let user = payload.verify_user(state.clone()).await?;
    let jwt_token = state.pk.sign(user.clone())?;
    state.upsert_presence(user.id).await?;
    let mut headers = HeaderMap::new();
    headers.insert(SET_COOKIE, token_cookie(&jwt_token));
    Ok((
        StatusCode::OK,
        headers,
        Json(SigninResponse { token: jwt_token }),
    ))
}

pub async fn signout_handler(
    Extension(user): Extension<User>,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    state.delete_presence(user.id).await?;//删除在线状态
    Ok((StatusCode::OK, Json(json!("Signout successfully"))))
}

fn token_cookie(token: &str) -> HeaderValue {
    let cookie = format!("token={token}; HttpOnly; Path=/; SameSite=Lax");
    HeaderValue::from_str(&cookie).expect("JWT token should be a valid cookie value")
}

pub async fn heartbeat_handler(
    Extension(user): Extension<User>,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    state.upsert_presence(user.id).await?;
    Ok((StatusCode::OK, Json(json!("Heartbeat received"))))
}

pub async fn list_online_users_handler(
    State(state): State<AppState>,
    Path(chat_id): Path<i64>,
) -> Result<impl IntoResponse, AppError> {
    let user = state.list_online_users_in_chat(chat_id).await?; 
    Ok((StatusCode::OK, Json(user)))
}