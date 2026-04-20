use std::{collections::HashSet, sync::Arc};

use chat_server::{Chat, Message};
use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use sqlx::postgres::PgListener;
use futures::StreamExt;
use tracing::{info, warn};
use crate::AppState;


#[derive(Serialize)]
pub enum AppEvent {
    NewChat(Chat),
    AddtoChat(Chat),
    RemoveFromChat(Chat),
    NewMessage(Message),
    PresenceChanged(PresenceChanged),
}

pub struct Notification {
    user_ids: HashSet<i64>,
    event: Arc<AppEvent>,
}

#[derive(Deserialize, Debug)]
pub struct ChatMessageCreated {
    message: Message,
    users: Vec<i64>,
}
#[derive(Deserialize, Debug)]
pub struct ChatUpdate {
    op: String,
    old: Option<Chat>,
    new: Option<Chat>,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct PresenceChanged {
    user_id: i64,
    users: Vec<i64>,
    chats: Vec<i64>,
}

pub async fn setup_pg_listener(state: AppState) -> Result<()> {
    let mut listener = PgListener::connect(&state.config.server.db_url).await?;
    listener.listen("chat_events").await?;
    listener.listen("message_events").await?;
    listener.listen("presence_events").await?;
    let mut stream = listener.into_stream();
    tokio::spawn(async move {
        while let Some(Ok(notif)) = stream.next().await {
            info!("Received notification: {:?}", notif);
            let users = &state.usermap;
            let notifications = match Notification::load(&notif.channel(), &notif.payload()) {
                Ok(notifications) => notifications,
                Err(e) => {
                    warn!("Failed to load notification: {:?}", e);
                    continue;
                }
            };
            for notification in notifications {
                for user_id in notification.user_ids {
                    if let Some(sender) = users.get(&user_id) {
                        if let Err(e) = sender.send(notification.event.clone()) {
                            warn!("Failed to send notification to user {}: {}", user_id, e);
                        }
                    }
                }
            }
        }
    });
    Ok(())
}


impl Notification {
    pub fn load(channel: &str, payload: &str) -> Result<Vec<Self>> {
        match channel {
            "chat_events" => {
                let payload: ChatUpdate = serde_json::from_str(payload)?;
                info!("Chat update: {:?}", payload);

                match payload.op.as_str() {
                    "INSERT" => {
                        let chat = payload.new.expect("new should exists");
                        let user_ids = chat.members.iter().copied().collect::<HashSet<i64>>();

                        Ok(vec![Self {
                            user_ids,
                            event: Arc::new(AppEvent::NewChat(chat)),
                        }])
                    }
                    "UPDATE" => {
                        let old = payload.old.expect("old should exists");
                        let new = payload.new.expect("new should exists");

                        let old_members = old.members.iter().copied().collect::<HashSet<i64>>();
                        let new_members = new.members.iter().copied().collect::<HashSet<i64>>();
                        let added = new_members
                            .difference(&old_members)
                            .copied()
                            .collect::<HashSet<i64>>();
                        let removed = old_members
                            .difference(&new_members)
                            .copied()
                            .collect::<HashSet<i64>>();

                        let mut notifications = Vec::new();
                        if !added.is_empty() {
                            notifications.push(Self {
                                user_ids: added,
                                event: Arc::new(AppEvent::AddtoChat(new.clone())),
                            });
                        }
                        if !removed.is_empty() {
                            notifications.push(Self {
                                user_ids: removed,
                                event: Arc::new(AppEvent::RemoveFromChat(old)),
                            });
                        }

                        Ok(notifications)
                    }
                    "DELETE" => {
                        let chat = payload.old.expect("old should exists");
                        let user_ids = chat.members.iter().copied().collect::<HashSet<i64>>();

                        Ok(vec![Self {
                            user_ids,
                            event: Arc::new(AppEvent::RemoveFromChat(chat)),
                        }])
                    }
                    _ => bail!("Unknown chat event operation"),
                }
            }
            "message_events" => {
                let payload: ChatMessageCreated = serde_json::from_str(payload)?;
                let user_ids = payload.users.iter().copied().collect::<HashSet<i64>>();

                Ok(vec![Self {
                    user_ids,   
                    event: Arc::new(AppEvent::NewMessage(payload.message)),
                }])
            }
            "presence_events" => {
                let payload: PresenceChanged = serde_json::from_str(payload)?;
                let user_ids = payload.users.iter().copied().collect::<HashSet<i64>>();

                Ok(vec![Self {
                    user_ids,
                    event: Arc::new(AppEvent::PresenceChanged(payload)),
                }])
            }
            _ => bail!("Unknown notification channel"),
        }
    }
}


// pub fn get_user_ids_from_chat(old: Option<&Chat>, new: Option<&Chat>) -> HashSet<i64> {
//     match (old, new) {
//         (Some(old), Some(new)) => {
//             let old = old.members.iter().map(|member| *member).collect::<HashSet<i64>>();
//             let new = new.members.iter().map(|member| *member).collect::<HashSet<i64>>();
//             if old == new {
//                 return HashSet::new();
//             }
//             else {
//                 return old.union(&new).cloned().collect();
//             }
//         }
//         // insert
//         (None, Some(new)) => {
//             new.members.iter().map(|member| *member).collect::<HashSet<i64>>()
//         }
//         // delete
//         (Some(old), None) => {
//             old.members.iter().map(|member| *member).collect::<HashSet<i64>>()
//         }
//         _ => HashSet::new(),
//     }
// }
