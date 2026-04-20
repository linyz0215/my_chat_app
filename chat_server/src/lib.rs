mod config;
mod error;
mod handlers;
mod middlewares;
mod models;
mod utils;
use std::{fs, ops::Deref, sync::Arc};

use anyhow::Result;
use axum::{
    Router,
    middleware::from_fn_with_state,
    routing::{get, patch, post},
};
pub use config::AppConfig;
pub use models::{ User, Chat, Message };
pub use utils::{DecodingKey, EncodingKey};
use sqlx::PgPool;

use crate::{
    error::AppError,
    handlers::{
        create_chat_handler, exit_chat_handler, file_handler, get_chat_handler, heartbeat_handler, join_chat_handler, list_chat_handler, list_chat_members_handler, list_message_handler, list_online_users_handler, mark_chat_read_handler, send_message_handler, signin_handler, signout_handler, signup_handler, upload_handler
    },
    middlewares::{verify_chat, verify_token},
};

#[allow(unused)]
#[derive(Clone)]
pub(crate) struct AppState {
    inner: Arc<AppStateInner>,
}

#[allow(unused)]
pub(crate) struct AppStateInner {
    config: AppConfig,
    pool: PgPool,
    pk: EncodingKey,
    sk: DecodingKey,
}

impl AppState {
    pub async fn try_new(config: AppConfig) -> Result<Self, AppError> {
        fs::create_dir_all(config.server.base_dir.clone()).unwrap();
        let pool = PgPool::connect(&config.server.db_url).await?;
        let pk = EncodingKey::load(&config.auth.sk)?;
        let sk = DecodingKey::load(&config.auth.pk)?;
        Ok(Self {
            inner: Arc::new(AppStateInner {
                config,
                pool,
                pk,
                sk,
            }),
        })
    }
}
pub async fn get_router(config: AppConfig) -> Result<Router, AppError> {
    let state = AppState::try_new(config).await?;
    let chat = Router::new()
        .route(
            "/{chat_id}",
            get(get_chat_handler)
                .patch(exit_chat_handler)
                .post(send_message_handler),
        )
        .route("/members/{chat_id}", get(list_chat_members_handler))
        .route("/list_message/{chat_id}", get(list_message_handler))
        .route("/members_presence/{chat_id}", get(list_online_users_handler))
        .route("/mark_read/{chat_id}", patch(mark_chat_read_handler))
        .layer(from_fn_with_state(state.clone(), verify_chat))
        .route("/join_chat/{chat_id}", patch(join_chat_handler))
        .route("/create_chat", post(create_chat_handler))
        .route("/list_chat", get(list_chat_handler))
        .route("/upload/{chat_id}", post(upload_handler))
        .route("/files/{chat_id}/{*path}", get(file_handler));


    let app = Router::new()
        .nest("/chat", chat)
        .route("/presence/heartbeat", post(heartbeat_handler))
        .route("/signout", post(signout_handler))
        .layer(from_fn_with_state(state.clone(), verify_token))
        .route("/signin", post(signin_handler))
        .route("/signup", post(signup_handler))
        .with_state(state);
    Ok(app)
}

impl Deref for AppState {
    type Target = AppStateInner;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}
