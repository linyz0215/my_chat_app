use anyhow::Result;
use axum::{Router, middleware::from_fn_with_state, response::{Html, IntoResponse}, routing::get};
use chat_server::{DecodingKey};
use dashmap::DashMap;
use std::{ops::Deref, sync::Arc};
use tokio::sync::broadcast;
mod config;
mod notify;
mod sse;
mod auth;
pub use config::*;
pub use notify::*;
pub use sse::*;

use crate::auth::verify_token;

#[derive(Clone)]
pub struct AppState {
    pub inner: Arc<AppStateInner>,
}

pub struct AppStateInner {
    pub config: AppConfig,
    pub dk: DecodingKey,
    pub usermap: UserMap,
}

pub type UserMap = Arc<DashMap<i64, broadcast::Sender<Arc<AppEvent>>>>;
impl Deref for AppState {
    type Target = AppStateInner;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

pub async fn get_route(config: AppConfig) -> Result<Router> {
    let state = AppState::new(config);
    setup_pg_listener(state.clone()).await?;
    let route = Router::new()
        .route("/events", get(sse_handler))
        .layer(from_fn_with_state(state.clone(), verify_token))
        .route("/", get(index_handler))
        .with_state(state);
    Ok(route)
}

pub async fn index_handler() -> impl IntoResponse {
    Html(include_str!("../index.html"))
}



impl AppState {
    pub fn new(config: AppConfig) -> Self {
        let dk = DecodingKey::load(&config.auth.pk).expect("Failed to load decoding key");
        let usermap = Arc::new(DashMap::new());
        Self {
            inner: Arc::new(AppStateInner {
                config,
                dk,
                usermap,
            }),
        }
    }
}
