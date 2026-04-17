use std::{convert::Infallible, time::Duration};

use axum::{Extension, extract::State, response::{Sse, sse::Event}};
use chat_server::User;
use futures::Stream;
use tokio_stream::wrappers::BroadcastStream;
use tracing::info;
use tokio_stream::StreamExt;
use crate::{AppEvent, AppState};



pub async fn sse_handler(
    Extension(user): Extension<User>,
    State(state): State<AppState>,
) ->  Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let user_id = user.id;
    let users = &state.usermap;
    let rx = if let Some(tx) = users.get(&user_id) {
        let rx = tx.subscribe();
        rx
    }
    else {
        let (tx, rx) = tokio::sync::broadcast::channel(100);
        users.insert(user_id, tx);
        rx
    };
    info!("User {} connected to SSE", user_id);
    let stream = BroadcastStream::new(rx)
        .filter_map(|res| res.ok()).map(|v| {
            let name = match v.as_ref() {
                AppEvent::NewChat(_) => "NewChat",
                AppEvent::AddtoChat(_) => "AddToChat",
                AppEvent::RemoveFromChat(_) => "RemoveFromChat",
                AppEvent::NewMessage(_) => "NewMessage",
                AppEvent::PresenceChanged(_) => "PresenceChanged",
            };
            let data = serde_json::to_string(&v).unwrap();
            Ok(Event::default().event(name).data(data))
        });
        Sse::new(stream).keep_alive(
        axum::response::sse::KeepAlive::new()
            .interval(Duration::from_secs(1))
            .text("keep-alive-text"),
        )
}
