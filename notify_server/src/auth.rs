use crate::AppState;
use axum::extract::FromRequestParts;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};
use axum_extra::{
    TypedHeader,
    headers::{Authorization, Cookie, authorization::Bearer},
};

pub async fn verify_token(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let (mut parts, body) = req.into_parts();

    let token = if let Ok(TypedHeader(Authorization(bearer))) =
        TypedHeader::<Authorization<Bearer>>::from_request_parts(&mut parts, &state).await
    {
        bearer.token().to_string()
    } else if let Some(token) = token_from_query(parts.uri.query()) {
        token
    } else if let Ok(TypedHeader(cookie)) =
        TypedHeader::<Cookie>::from_request_parts(&mut parts, &state).await
    {
        match cookie.get("token") {
            Some(token) => token.to_string(),
            None => return (StatusCode::UNAUTHORIZED, "Missing token cookie").into_response(),
        }
    } else {
        return (StatusCode::UNAUTHORIZED, "Missing authorization token").into_response();
    };

    let user = match state.dk.verify(&token) {
        Ok(user) => user,
        Err(e) => {
            let msg = format!("Verify token error: {}", e);
            return (StatusCode::UNAUTHORIZED, msg).into_response();
        }
    };

    let mut req = Request::from_parts(parts, body);
    req.extensions_mut().insert(user);
    next.run(req).await
}

fn token_from_query(query: Option<&str>) -> Option<String> {
    query?
        .split('&')
        .find_map(|part| part.strip_prefix("token="))
        .map(ToString::to_string)
}
