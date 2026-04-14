use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
};
use axum_extra::extract::Multipart;
use tokio::fs;
use tracing::warn;

use crate::{
    AppState,
    error::AppError,
    models::{ChatFile, CreateMessage, ListMessageQuery, User},
};

pub async fn send_message_handler(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Path(chat_id): Path<i64>,
    Json(payload): Json<CreateMessage>,
) -> Result<impl IntoResponse, AppError> {
    let msg = state.create_message(user, chat_id, payload).await?;
    Ok((StatusCode::CREATED, Json(msg)))
}

pub async fn upload_handler(
    Extension(user): Extension<User>,
    State(state): State<AppState>,
    Path(chat_id): Path<i64>,
    mut multipart: Multipart,
) -> Result<impl IntoResponse, AppError> {
    let base_dir = state.inner.config.server.base_dir.clone();
    let mut files = Vec::<String>::new();
    while let Some(field) = multipart.next_field().await.unwrap() {
        let filename = field.file_name().map(|name| name.to_string());
        let (Some(filename), Ok(data)) = (filename, field.bytes().await) else {
            warn!("Failed to read multipart field ");
            continue;
        };
        let file = ChatFile::new(chat_id, filename.clone(), &data, user.id);
        let path = file.get_path(&base_dir);
        if path.exists() {
            warn!("File {} already exists: {:?}", filename, path);
        } else {
            fs::create_dir_all(path.parent().expect("file path should exists")).await?;
            fs::write(&path, data).await?;
        }
        files.push(file.hash_to_path());
    }
    Ok(Json(files))
}

pub async fn file_handler(
    Extension(_user): Extension<User>,
    State(state): State<AppState>,
    Path((_chat_id, path)): Path<(i64, String)>,
) -> Result<impl IntoResponse, AppError> {
    let base_dir = state.inner.config.server.base_dir.clone();
    let path = base_dir.join(path);
    if !path.exists() {
        return Err(AppError::NotFound(format!("File not found: {:?}", path)));
    }
    let mime = mime_guess::from_path(&path).first_or_octet_stream();
    let body = fs::read(&path).await?;
    let mut header = HeaderMap::new();
    header.insert("content-type", mime.to_string().parse().unwrap());
    Ok((header, body))
}

pub async fn list_message_handler(
    State(state): State<AppState>,
    Path(chat_id): Path<i64>,
    Query(query): Query<ListMessageQuery>,
) -> Result<impl IntoResponse, AppError> {
    let messages = state.list_message(chat_id, query).await?;
    Ok(Json(messages))
}
