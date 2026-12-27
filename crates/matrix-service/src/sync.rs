use futures_util::{StreamExt, stream};
use matrix_sdk::{
    Client, Room, RoomState,
    config::SyncSettings,
    ruma::{api::error::ErrorKind, events::space::child::SpaceChildEventContent},
};
use std::{collections::BTreeSet, time::Duration};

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

async fn channel(room: Room) -> Channel {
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
    Channel {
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
    }
}

async fn project(rooms: Vec<Room>) -> Vec<Channel> {
    // Resolve a few cached room profiles at a time. This also bounds
    // outstanding reads of Space children from the SDK state store.
    stream::iter(rooms).map(channel).buffered(8).collect().await
}

pub async fn rooms(client: &Client) -> Vec<Channel> {
    let rooms = client
        .joined_rooms()
        .into_iter()
        .chain(client.invited_rooms())
        .collect();
    let mut list = project(rooms).await;
    list.sort_by_cached_key(|room| room.name.to_lowercase());
    list
}

/// A full room list after login, reconnect or global account changes.
/// Normal long polls only replace touched entries, preserving the rest.
#[derive(Clone)]
pub enum RoomUpdates {
    All(Vec<Channel>),
    Delta {
        changed: Vec<Channel>,
        removed: Vec<String>,
    },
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
async fn advance(
    client: &Client,
    state: Connection,
) -> Result<matrix_sdk::sync::SyncResponse, Connection> {
    if state == Connection::Expired {
        return Err(state);
    }
    tokio::time::sleep(state.delay()).await;
    match client
        .sync_once(SyncSettings::default().timeout(Duration::from_secs(25)))
        .await
    {
        Ok(response) => {
            // Resume persisted requests only after sync refreshes room membership
            // and encryption state. Permanently failed events still need Retry.
            if state != Connection::Online {
                client.send_queue().set_enabled(true).await;
            }
            Ok(response)
        }
        Err(e)
            if matches!(
                e.client_api_error_kind(),
                Some(ErrorKind::UnknownToken(_) | ErrorKind::MissingToken)
            ) =>
        {
            Err(Connection::Expired)
        }
        Err(_) => Err(state.failed()),
    }
}

/// Return a complete snapshot for one-shot consumers.
pub async fn poll(client: Client, state: Connection) -> (Connection, Vec<Channel>) {
    match advance(&client, state).await {
        Ok(_) => (Connection::Online, rooms(&client).await),
        Err(state) => (state, Vec::new()),
    }
}

/// Keep long polling on the worker during idle syncs. The UI only needs
/// to wake for changed rooms or a connection transition.
pub async fn changes(client: Client, state: Connection) -> (Connection, RoomUpdates) {
    loop {
        let response = match advance(&client, state).await {
            Ok(response) => response,
            Err(next) => {
                return (
                    next,
                    RoomUpdates::Delta {
                        changed: Vec::new(),
                        removed: Vec::new(),
                    },
                );
            }
        };
        if state != Connection::Online || !response.account_data.is_empty() {
            return (Connection::Online, RoomUpdates::All(rooms(&client).await));
        }
        let ids: BTreeSet<_> = response
            .rooms
            .iter_all_room_ids()
            .chain(response.notifications.keys())
            .collect();
        if ids.is_empty() {
            continue;
        }
        let mut changed = Vec::new();
        let mut removed = Vec::new();
        for id in ids {
            if let Some(room) = client.get_room(id)
                && matches!(room.state(), RoomState::Joined | RoomState::Invited)
            {
                changed.push(room);
            } else {
                removed.push(id.to_string());
            }
        }
        return (
            Connection::Online,
            RoomUpdates::Delta {
                changed: project(changed).await,
                removed,
            },
        );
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

    #[tokio::test]
    async fn incremental_sync_skips_idle_batches_and_reports_only_changes() {
        let (server, client) = crate::fixture::logged_in().await;
        for batch in [
            json!({"next_batch":"idle","rooms":{}}),
            json!({"next_batch":"changed","rooms":{
                "join":{"!new:example.org":{"state":{"events":[
                    {"type":"m.room.name","sender":"@me:example.org","state_key":"","event_id":"$name","origin_server_ts":1,"content":{"name":"New"}}
                ]}}},
                "leave":{"!gone:example.org":{"timeline":{"events":[]}}}
            }}),
        ] {
            Mock::given(path_regex(".*/sync"))
                .respond_with(ResponseTemplate::new(200).set_body_json(batch))
                .up_to_n_times(1)
                .expect(1)
                .mount(&server)
                .await;
        }
        let (state, updates) =
            tokio::time::timeout(Duration::from_secs(10), changes(client, Connection::Online))
                .await
                .unwrap();
        assert_eq!(state, Connection::Online);
        let RoomUpdates::Delta { changed, removed } = updates else {
            panic!("expected room delta")
        };
        assert_eq!(changed.len(), 1);
        assert_eq!(changed[0].name, "New");
        assert_eq!(removed, ["!gone:example.org"]);
    }
}
