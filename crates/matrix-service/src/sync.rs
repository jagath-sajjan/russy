use matrix_sdk::{
    Client, Room, RoomState,
    config::SyncSettings,
    ruma::{api::error::ErrorKind, events::space::child::SpaceChildEventContent},
};
use std::time::Duration;

#[derive(Clone)]
pub struct Channel {
    pub room: Room,
    pub id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub direct: bool,
    pub space: bool,
    pub invited: bool,
    pub children: Vec<String>,
    pub unread: u64,
    pub mentions: u64,
    pub members: u64,
}

pub async fn rooms(client: &Client) -> Vec<Channel> {
    let mut result = Vec::new();
    for room in client
        .joined_rooms()
        .into_iter()
        .chain(client.invited_rooms())
    {
        let id = room.room_id().to_string();
        let name = room
            .display_name()
            .await
            .map(|n| n.to_string())
            .unwrap_or_else(|_| "Unnamed room".into());
        let mut children = Vec::new();
        if room.is_space()
            && let Ok(events) = room
                .get_state_events_static::<SpaceChildEventContent>()
                .await
        {
            for raw in events {
                if let Ok(matrix_sdk::deserialized_responses::SyncOrStrippedState::Sync(event)) =
                    raw.deserialize()
                    && event
                        .as_original()
                        .is_some_and(|e| !e.content.via.is_empty())
                {
                    children.push(event.state_key().to_string());
                }
            }
        }
        result.push(Channel {
            id,
            name,
            avatar: room.avatar_url().map(|u| u.to_string()),
            direct: room.is_direct().await.unwrap_or(false),
            space: room.is_space(),
            invited: room.state() == RoomState::Invited,
            children,
            unread: room.num_unread_messages(),
            mentions: room.num_unread_mentions(),
            members: room.joined_members_count(),
            room,
        });
    }
    result.sort_by_cached_key(|r| r.name.to_lowercase());
    result
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Connection {
    #[default]
    Starting,
    Online,
    Retry(u32),
    Expired,
}

impl Connection {
    pub fn delay(self) -> Duration {
        match self {
            Self::Retry(n) => Duration::from_secs(1 << n.min(6)),
            // sync_once doesn't apply the SDK's sync-loop throttle.
            Self::Online => Duration::from_millis(250),
            _ => Duration::ZERO,
        }
    }

    fn failed(self) -> Self {
        Self::Retry(if let Self::Retry(n) = self {
            n.saturating_add(1).min(6)
        } else {
            1
        })
    }
}

/// Schedule exactly one poll at a time. The SDK keeps the sync token in its store.
pub async fn poll(client: Client, state: Connection) -> (Connection, Vec<Channel>) {
    if state == Connection::Expired {
        return (state, Vec::new());
    }
    tokio::time::sleep(state.delay()).await;
    match client
        .sync_once(SyncSettings::default().timeout(Duration::from_secs(25)))
        .await
    {
        Ok(_) => {
            // Resume persisted requests only after sync refreshes room membership
            // and encryption state. Permanently failed events still need Retry.
            if state != Connection::Online {
                client.send_queue().set_enabled(true).await;
            }
            (Connection::Online, rooms(&client).await)
        }
        Err(e)
            if matches!(
                e.client_api_error_kind(),
                Some(ErrorKind::UnknownToken(_) | ErrorKind::MissingToken)
            ) =>
        {
            (Connection::Expired, Vec::new())
        }
        Err(_) => (state.failed(), Vec::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::{Mock, ResponseTemplate, matchers::path_regex};

    #[test]
    fn capped_backoff() {
        assert_eq!(Connection::Starting.delay(), Duration::ZERO);
        assert!(Connection::Online.delay() >= Duration::from_millis(250));
        let mut state = Connection::Online;
        for secs in [2, 4, 8, 16, 32, 64, 64, 64] {
            state = state.failed();
            assert_eq!(state.delay().as_secs(), secs);
        }
    }

    #[tokio::test]
    async fn invalid_token_stops_polling() {
        let (server, client) = crate::fixture::logged_in().await;
        Mock::given(path_regex(".*/sync"))
            .respond_with(
                ResponseTemplate::new(401)
                    .set_body_json(json!({"errcode":"M_UNKNOWN_TOKEN","error":"expired"})),
            )
            .expect(1)
            .mount(&server)
            .await;
        let (state, _) = poll(client.clone(), Connection::Starting).await;
        assert_eq!(state, Connection::Expired);
        assert_eq!(poll(client, state).await.0, state);
    }

    #[tokio::test]
    async fn joined_and_invited() {
        let (server, client) = crate::fixture::logged_in().await;
        Mock::given(path_regex(".*/sync")).respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "next_batch":"a","rooms":{
                "join":{"!room:example.org":{"state":{"events":[{"event_id":"$name","sender":"@me:example.org","type":"m.room.name","content":{"name":"Studio"},"state_key":"","origin_server_ts":1}]}}},
                "invite":{"!other:example.org":{"invite_state":{"events":[{"sender":"@a:example.org","type":"m.room.member","state_key":"@me:example.org","content":{"membership":"invite"}}]}}}
            }
        }))).mount(&server).await;
        let (state, list) = poll(client, Connection::Starting).await;
        assert_eq!(state, Connection::Online);
        assert_eq!(list.len(), 2);
        assert!(list.iter().any(|c| c.name == "Studio" && !c.invited));
        assert!(list.iter().any(|c| c.invited));
    }
}
