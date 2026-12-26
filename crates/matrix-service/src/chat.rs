use crate::auth::Outcome;
use futures_util::{Stream, StreamExt};
use matrix_sdk::{
    Room, RoomState,
    ruma::events::{AnyMessageLikeEventContent, room::message::RoomMessageEventContent},
};
use matrix_sdk_ui::timeline::{EventSendState, EventTimelineItem, RoomExt, SendTarget};
pub use matrix_sdk_ui::timeline::{Timeline, TimelineEventItemId as ItemId};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    Queued,
    Failed,
    Sent,
}

#[derive(Clone)]
pub struct Line {
    pub id: ItemId,
    pub sender: String,
    pub body: String,
    pub own: bool,
    pub time: u64,
    pub delivery: Delivery,
    pub receipts: usize,
}

fn line(item: &EventTimelineItem) -> Option<Line> {
    let content = item.content();
    let body = if let Some(msg) = content.as_message() {
        msg.body().to_owned()
    } else if content.is_unable_to_decrypt() {
        "Cannot decrypt • room key unavailable".into()
    } else if content.is_redacted() {
        "Message removed".into()
    } else {
        return None;
    };
    let delivery = match item.send_state() {
        Some(EventSendState::NotSentYet { .. }) => Delivery::Queued,
        Some(EventSendState::SendingFailed { .. }) => Delivery::Failed,
        _ => Delivery::Sent,
    };
    Some(Line {
        id: item.identifier(),
        sender: item.sender().to_string(),
        body,
        own: item.is_own(),
        time: item.timestamp().get().into(),
        delivery,
        receipts: item
            .read_receipts()
            .keys()
            .filter(|u| u.as_str() != item.sender().as_str())
            .count(),
    })
}

pub async fn open(room: Room) -> Outcome<Arc<Timeline>> {
    if room.state() != RoomState::Joined || room.is_space() {
        return Err("Choose a joined channel.");
    }
    room.timeline()
        .await
        .map(Arc::new)
        .map_err(|_| "Could not open timeline.")
}

/// Observe SDK updates, including local echoes and decryption retries.
pub async fn watch(timeline: Arc<Timeline>) -> impl Stream<Item = Vec<Line>> + use<> {
    let (_, changes) = timeline.subscribe().await;
    futures_util::stream::once(async {})
        .chain(changes.map(|_| ()))
        .then(move |_| {
            let timeline = timeline.clone();
            async move {
                let mut lines: Vec<_> = timeline
                    .items()
                    .await
                    .iter()
                    .rev()
                    .filter_map(|i| i.as_event().and_then(line))
                    .take(500)
                    .collect();
                lines.reverse();
                lines
            }
        })
}

pub async fn send(timeline: Arc<Timeline>, body: String) -> Outcome<()> {
    if body.trim().is_empty() {
        return Err("Write a message first.");
    }
    timeline
        .send(AnyMessageLikeEventContent::RoomMessage(
            RoomMessageEventContent::text_plain(body),
        ))
        .await
        .map(|_| ())
        .map_err(|_| "Could not queue message.")
}

pub async fn retry(timeline: Arc<Timeline>, id: ItemId) -> Outcome<()> {
    timeline.room().send_queue().set_enabled(true);
    timeline
        .retry_send(&id, SendTarget::Event)
        .await
        .map(|_| ())
        .map_err(|_| "Retry failed.")
}

pub async fn older(timeline: Arc<Timeline>) -> Outcome<bool> {
    timeline
        .paginate_backwards(40)
        .await
        .map_err(|_| "History unavailable. Check connection.")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::{Mock, ResponseTemplate, matchers::path_regex};
    #[tokio::test]
    async fn sync_and_send() {
        let (server, client) = crate::fixture::logged_in().await;
        Mock::given(path_regex(".*/sync")).respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "next_batch":"b","rooms":{"join":{"!room:example.org":{
                "state":{"events":[{"event_id":"$member","type":"m.room.member","sender":"@me:example.org","state_key":"@me:example.org","content":{"membership":"join"},"origin_server_ts":1}]},
                "timeline":{"events":[{"event_id":"$incoming","type":"m.room.message","sender":"@other:example.org","content":{"msgtype":"m.text","body":"incoming"},"origin_server_ts":2}],"prev_batch":"a"}
            }}}
        }))).mount(&server).await;
        Mock::given(path_regex(".*/send/m.room.message/.*"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"event_id":"$sent"})))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(path_regex(".*/state/m.room.encryption.*"))
            .respond_with(
                ResponseTemplate::new(404)
                    .set_body_json(json!({"errcode":"M_NOT_FOUND","error":"unset"})),
            )
            .mount(&server)
            .await;
        let (_, mut rooms) =
            crate::sync::poll(client.clone(), crate::sync::Connection::Starting).await;
        let t = open(rooms.remove(0).room).await.unwrap();
        let mut stream = Box::pin(watch(t.clone()).await);
        let first = stream.next().await.unwrap();
        assert_eq!(first.iter().filter(|i| i.body == "incoming").count(), 1);
        assert!(send(t.clone(), " ".into()).await.is_err());
        send(t.clone(), "outgoing".into()).await.unwrap();
        tokio::time::timeout(std::time::Duration::from_secs(5), async {
            while let Some(items) = stream.next().await {
                if items.iter().any(|i| i.own && i.delivery == Delivery::Sent) {
                    return;
                }
            }
            panic!("stream closed")
        })
        .await
        .unwrap();
    }
}
