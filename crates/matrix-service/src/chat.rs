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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reaction {
    pub key: String,
    pub count: usize,
    pub own: bool,
}

#[derive(Clone)]
pub struct Line {
    pub id: ItemId,
    pub sender: String,
    pub name: String,
    pub avatar: Option<String>,
    pub unread_start: bool,
    pub can_reply: bool,
    pub removed: bool,
    pub locked: bool,
    pub body: String,
    pub own: bool,
    pub time: u64,
    pub delivery: Delivery,
    pub receipts: usize,
    pub warning: Option<crate::crypto::Warning>,
    pub decrypted: bool,
    pub session_id: Option<String>,
    pub edited: bool,
    pub editable: bool,
    pub reply: Option<String>,
    pub reactions: Vec<Reaction>,
    pub media: Option<crate::media::Attachment>,
}

fn line(item: &EventTimelineItem, me: &matrix_sdk::ruma::UserId) -> Option<Line> {
    let content = item.content();
    let body = if let Some(msg) = content.as_message() {
        msg.body().to_owned()
    } else if content.is_unable_to_decrypt() {
        "This device cannot decrypt this message yet.".into()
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
    let profile = match item.sender_profile() {
        matrix_sdk_ui::timeline::TimelineDetails::Ready(profile) => Some(profile),
        _ => None,
    };
    Some(Line {
        name: profile
            .and_then(|p| p.display_name.as_deref())
            .filter(|name| !name.trim().is_empty())
            .unwrap_or_else(|| item.sender().localpart())
            .to_owned(),
        avatar: profile
            .and_then(|p| p.avatar_url.as_ref())
            .map(ToString::to_string),
        unread_start: false,
        can_reply: item.can_be_replied_to(),
        removed: content.is_redacted(),
        locked: content.is_unable_to_decrypt(),
        id: item.identifier(),
        warning: crate::crypto::warning(item),
        decrypted: item.encryption_info().is_some() && !content.is_unable_to_decrypt(),
        session_id: match content.as_unable_to_decrypt() {
            Some(matrix_sdk_ui::timeline::EncryptedMessage::MegolmV1AesSha2 {
                session_id, ..
            }) => Some(session_id.clone()),
            _ => None,
        },
        media: content
            .as_message()
            .and_then(|m| crate::media::attachment(m.msgtype())),
        edited: content.as_message().is_some_and(|m| m.is_edited()),
        editable: item.is_editable(),
        reply: content.in_reply_to().map(|d| d.event_id.to_string()),
        reactions: item
            .reactions()
            .iter()
            .map(|(key, users)| Reaction {
                key: key.clone(),
                count: users.len(),
                own: users.contains_key(me),
            })
            .collect(),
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
    // Apply the SDK's ordered vector diffs to its initial snapshot. Drain
    // already-ready batches together, without waiting for another event.
    let (mut items, changes) = timeline.subscribe().await;
    futures_util::stream::once(async { Vec::new() })
        .chain(changes.ready_chunks(16))
        .map(move |batches| {
            let me = timeline.room().own_user_id();
            for change in batches.into_iter().flatten() {
                change.apply(&mut items);
            }
            let mut lines = Vec::with_capacity(items.len().min(500));
            for item in items.iter().rev() {
                if let Some(message) = item.as_event().and_then(|item| line(item, me)) {
                    lines.push(message);
                    if lines.len() == 500 {
                        break;
                    }
                } else if matches!(
                    item.as_virtual(),
                    Some(matrix_sdk_ui::timeline::VirtualTimelineItem::ReadMarker)
                ) && let Some(next) = lines.last_mut()
                {
                    next.unread_start = true;
                }
            }
            lines.reverse();
            lines
        })
}

pub async fn send(timeline: Arc<Timeline>, body: String) -> Outcome<()> {
    if body.trim().is_empty() {
        return Err("Write a message first.");
    }
    crate::crypto::check(timeline.room()).await?;
    timeline
        .send(AnyMessageLikeEventContent::RoomMessage(
            RoomMessageEventContent::text_plain(body),
        ))
        .await
        .map(|_| ())
        .map_err(|_| "Could not queue message.")
}

pub async fn retry(timeline: Arc<Timeline>, id: ItemId) -> Outcome<()> {
    crate::crypto::check(timeline.room()).await?;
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

use matrix_sdk::{
    room::edit::EditedContent,
    ruma::{
        api::client::receipt::create_receipt::v3::ReceiptType,
        events::room::message::RoomMessageEventContentWithoutRelation as Text,
    },
};

#[derive(Clone)]
pub enum Action {
    Reply(ItemId, String),
    Edit(ItemId, String),
    Redact(ItemId),
    React(ItemId, String),
    Read,
}

pub async fn act(t: Arc<Timeline>, action: Action) -> Outcome<()> {
    if !matches!(action, Action::Read) {
        crate::crypto::check(t.room()).await?;
    }
    match action {
        Action::Reply(ItemId::EventId(id), body) => t
            .send_reply(Text::text_plain(body), id)
            .await
            .map(|_| ())
            .map_err(|_| "Reply failed."),
        Action::Reply(..) => Err("Wait for the original message to send."),
        Action::Edit(id, body) => t
            .edit(&id, EditedContent::RoomMessage(Text::text_plain(body)))
            .await
            .map_err(|_| "Could not edit message."),
        Action::Redact(id) => t
            .redact(&id, None)
            .await
            .map_err(|_| "Could not remove message."),
        Action::React(id, key) => t
            .toggle_reaction(&id, &key)
            .await
            .map(|_| ())
            .map_err(|_| "Could not change reaction."),
        Action::Read => t
            .mark_as_read(ReceiptType::Read)
            .await
            .map(|_| ())
            .map_err(|_| "Could not send receipt."),
    }
}

pub fn typing(room: Room) -> impl Stream<Item = String> {
    let (guard, rx) = room.subscribe_to_typing_notifications();
    futures_util::stream::unfold((guard, rx), |(guard, mut rx)| async move {
        loop {
            match rx.recv().await {
                Ok(users) => {
                    let names = users
                        .iter()
                        .take(3)
                        .map(|u| u.localpart())
                        .collect::<Vec<_>>()
                        .join(", ");
                    return Some((names, (guard, rx)));
                }
                Err(tokio::sync::broadcast::error::RecvError::Closed) => return None,
                Err(_) => continue,
            }
        }
    })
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
        assert!(first[0].reactions.is_empty());
        assert!(!first[0].editable);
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
