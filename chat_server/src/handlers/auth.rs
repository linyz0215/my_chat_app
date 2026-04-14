use axum::{
    Json,
    extract::State,
    http::{HeaderMap, HeaderValue, StatusCode, header::SET_COOKIE},
    response::IntoResponse,
};

use crate::{AppState, error::AppError, models::{SigninRequest, SigninResponse, SignupRequest, SignupResponse}};

pub async fn signup_handler(
    State(state): State<AppState>,
    Json(payload): Json<SignupRequest>,
) -> Result<impl IntoResponse, AppError> {
    let user = payload.create_user(state.clone()).await?;
    let jwt_token = state.pk.sign(user)?;
    let mut headers = HeaderMap::new();
    headers.insert(SET_COOKIE, token_cookie(&jwt_token));
    Ok((StatusCode::CREATED, headers, Json(SignupResponse { token: jwt_token })))
}

pub async fn signin_handler(
    State(state): State<AppState>,
    Json(payload): Json<SigninRequest>,
) -> Result<impl IntoResponse, AppError> {
    let user = payload.verify_user(state.clone()).await?;
    let jwt_token = state.pk.sign(user)?;
    let mut headers = HeaderMap::new();
    headers.insert(SET_COOKIE, token_cookie(&jwt_token));
    Ok((StatusCode::OK, headers, Json(SigninResponse { token: jwt_token })))
}

fn token_cookie(token: &str) -> HeaderValue {
    let cookie = format!("token={token}; HttpOnly; Path=/; SameSite=Lax");
    HeaderValue::from_str(&cookie).expect("JWT token should be a valid cookie value")
}
