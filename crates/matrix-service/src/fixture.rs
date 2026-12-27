use futures_util::StreamExt;
use matrix_sdk::{Client, authentication::matrix::MatrixSession};
use serde_json::json;
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::path_regex};

pub async fn logged_in() -> (MockServer, Client) {
    let server = MockServer::start().await;
    Mock::given(path_regex(".*/versions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"versions":["v1.11"]})))
        .mount(&server)
        .await;
    let client = Client::builder()
        .homeserver_url(server.uri())
        .build()
        .await
        .unwrap();
    let session:MatrixSession=serde_json::from_value(json!({"user_id":"@me:example.org","device_id":"TEST","access_token":uuid::Uuid::new_v4().to_string()})).unwrap();
    client.restore_session(session).await.unwrap();
    (server, client)
}

#[tokio::test]
async fn restore_and_revoke() {
    let (server, client) = logged_in().await;
    assert_eq!(client.user_id().unwrap().as_str(), "@me:example.org");
    Mock::given(path_regex(".*/logout"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({})))
        .expect(1)
        .mount(&server)
        .await;
    client.matrix_auth().logout().await.unwrap();
}

#[tokio::test]
async fn sqlite_restores_room_and_device_without_another_sync() {
    let server = MockServer::start().await;
    Mock::given(path_regex(".*/versions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"versions":["v1.11"]})))
        .mount(&server)
        .await;
    Mock::given(path_regex(".*/sync")).respond_with(ResponseTemplate::new(200).set_body_json(json!({
        "next_batch":"cache-test","rooms":{"join":{"!persist:example.org":{
            "state":{"events":[
                {"type":"m.room.name","sender":"@me:example.org","state_key":"","event_id":"$name","origin_server_ts":1,"content":{"name":"Cached room"}},
                {"type":"m.room.member","sender":"@me:example.org","state_key":"@me:example.org","event_id":"$member","origin_server_ts":2,"content":{"membership":"join"}}
            ]},
            "timeline":{"events":[{"type":"m.room.message","event_id":"$cached","sender":"@other:example.org","origin_server_ts":3,"content":{"msgtype":"m.text","body":"cached text"}}]}
        }}}
    }))).up_to_n_times(1).expect(1).mount(&server).await;
    let dir = tempfile::tempdir().unwrap();
    let key = uuid::Uuid::new_v4().to_string();
    let session:MatrixSession=serde_json::from_value(json!({"user_id":"@me:example.org","device_id":"LOCAL","access_token":uuid::Uuid::new_v4().to_string()})).unwrap();
    let build = || {
        Client::builder()
            .homeserver_url(server.uri())
            .sqlite_store(dir.path(), Some(&key))
    };
    let first = build().build().await.unwrap();
    first.restore_session(session.clone()).await.unwrap();
    let (state, _) = crate::sync::poll(first.clone(), crate::sync::Connection::Starting).await;
    assert_eq!(state, crate::sync::Connection::Online);
    first.send_queue().set_enabled(false).await;
    Mock::given(path_regex(".*/state/m.room.encryption.*"))
        .respond_with(
            ResponseTemplate::new(404)
                .set_body_json(json!({"errcode":"M_NOT_FOUND","error":"unset"})),
        )
        .mount(&server)
        .await;
    let timeline = crate::chat::open(first.joined_rooms().remove(0))
        .await
        .unwrap();
    crate::chat::send(timeline.clone(), "offline".into())
        .await
        .unwrap();
    drop(timeline);
    drop(first);
    let second = build().build().await.unwrap();
    second.send_queue().set_enabled(false).await;
    second.restore_session(session).await.unwrap();
    assert_eq!(second.device_id().unwrap().as_str(), "LOCAL");
    let cached = crate::sync::rooms(&second).await;
    assert_eq!(cached[0].name, "Cached room");
    let timeline = crate::chat::open(cached[0].room.clone()).await.unwrap();
    let mut changes = Box::pin(crate::chat::watch(timeline).await);
    let initial = changes.next().await.unwrap();
    assert!(initial.iter().any(|line| line.body == "cached text"));
    assert!(
        initial
            .iter()
            .any(|line| line.own && line.delivery == crate::chat::Delivery::Queued)
    );

    Mock::given(path_regex(".*/sync"))
        .and(wiremock::matchers::query_param("since", "cache-test"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"next_batch":"current"})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(path_regex(".*/send/m.room.message/.*"))
        .and(wiremock::matchers::body_partial_json(
            json!({"body":"offline"}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"event_id":"$out"})))
        .expect(1)
        .mount(&server)
        .await;
    let (state, _) = crate::sync::poll(second.clone(), crate::sync::Connection::Starting).await;
    assert_eq!(state, crate::sync::Connection::Online);
    tokio::time::timeout(std::time::Duration::from_secs(10), async {
        while let Some(items) = changes.next().await {
            if items
                .iter()
                .any(|l| l.own && l.delivery == crate::chat::Delivery::Sent)
            {
                return;
            }
        }
        panic!("timeline closed before replay");
    })
    .await
    .unwrap();
}

async fn sync_response(
    server: &MockServer,
    batch: &str,
    state: serde_json::Value,
    events: serde_json::Value,
) {
    Mock::given(path_regex(".*/sync"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "next_batch":batch,
            "rooms":{"join":{"!live:example.org":{
                "state":{"events":state},
                "timeline":{"events":events}
            }}}
        })))
        .up_to_n_times(1)
        .expect(1)
        .mount(server)
        .await;
}

#[tokio::test]
async fn live_changes_deduplicate_and_apply_relations() {
    use crate::{
        chat,
        sync::{Connection, poll},
    };
    let (server, client) = logged_in().await;
    let message = json!({
        "event_id":"$first","sender":"@other:example.org","type":"m.room.message",
        "origin_server_ts":10,"content":{"msgtype":"m.text","body":"before"}
    });
    sync_response(&server, "one", json!([]), json!([message])).await;
    let (_, mut rooms) = poll(client.clone(), Connection::Starting).await;
    let t = chat::open(rooms.remove(0).room).await.unwrap();
    let mut stream = Box::pin(chat::watch(t).await);
    assert_eq!(stream.next().await.unwrap()[0].body, "before");
    sync_response(&server,"two",json!([]),json!([
        message,
        {"event_id":"$edit","sender":"@other:example.org","type":"m.room.message","origin_server_ts":11,
         "content":{"msgtype":"m.text","body":"* after","m.new_content":{"msgtype":"m.text","body":"after"},
                    "m.relates_to":{"rel_type":"m.replace","event_id":"$first"}}},
        {"event_id":"$reaction","sender":"@me:example.org","type":"m.reaction","origin_server_ts":12,
         "content":{"m.relates_to":{"rel_type":"m.annotation","event_id":"$first","key":"yes"}}},
        {"event_id":"$reply","sender":"@other:example.org","type":"m.room.message","origin_server_ts":13,
         "content":{"msgtype":"m.text","body":"reply","m.relates_to":{"m.in_reply_to":{"event_id":"$first"}}}}
    ])).await;
    assert_eq!(poll(client, Connection::Online).await.0, Connection::Online);
    tokio::time::timeout(std::time::Duration::from_secs(5), async {
        while let Some(lines) = stream.next().await {
            if lines.iter().any(|line| line.body == "reply") {
                assert_eq!(lines.len(), 2);
                assert!(lines[0].edited);
                assert_eq!(lines[0].body, "after");
                assert_eq!(
                    lines[0].reactions,
                    [chat::Reaction {
                        key: "yes".into(),
                        count: 1,
                        own: true
                    }]
                );
                assert_eq!(lines[1].reply.as_deref(), Some("$first"));
                return;
            }
        }
        panic!("stream closed before incremental sync")
    })
    .await
    .unwrap();
}

async fn encrypted_room() -> (MockServer, Client, std::sync::Arc<crate::chat::Timeline>) {
    use crate::{
        chat,
        sync::{Connection, poll},
    };
    let (server, client) = logged_in().await;
    sync_response(
        &server,
        "initial",
        json!([{
            "event_id":"$encryption","sender":"@me:example.org","type":"m.room.encryption",
            "origin_server_ts":1,"state_key":"","content":{"algorithm":"m.megolm.v1.aes-sha2"}
        }]),
        json!([]),
    )
    .await;
    Mock::given(path_regex(".*/members"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"chunk":[]})))
        .mount(&server)
        .await;
    Mock::given(path_regex(".*/keys/query"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"device_keys":{}})))
        .mount(&server)
        .await;
    Mock::given(path_regex(".*/send/m.room.message/.*"))
        .respond_with(ResponseTemplate::new(400))
        .expect(0)
        .mount(&server)
        .await;
    Mock::given(path_regex(".*/send/m.room.encrypted/.*"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"event_id":"$secret"})))
        .expect(1)
        .mount(&server)
        .await;
    let (_, mut rooms) = poll(client.clone(), Connection::Starting).await;
    let room = rooms.remove(0).room;
    assert!(room.encryption_state().is_encrypted());
    let t = chat::open(room).await.unwrap();
    (server, client, t)
}

#[tokio::test]
async fn encrypted_send_does_not_fall_back_to_plaintext() {
    use crate::chat;
    let (server, _client, t) = encrypted_room().await;
    let mut stream = Box::pin(chat::watch(t.clone()).await);
    let marker = uuid::Uuid::new_v4().to_string();
    chat::send(t.clone(), marker.clone()).await.unwrap();
    tokio::time::timeout(std::time::Duration::from_secs(10), async {
        while let Some(lines) = stream.next().await {
            if let Some(line) = lines.iter().find(|l| l.own) {
                assert_ne!(line.delivery, chat::Delivery::Failed);
                if line.delivery == chat::Delivery::Sent {
                    return;
                }
            }
        }
        panic!("stream closed before encrypted delivery")
    })
    .await
    .unwrap();
    let requests = server.received_requests().await.unwrap();
    let encrypted = requests
        .iter()
        .find(|r| r.url.path().contains("/send/m.room.encrypted/"))
        .unwrap();
    let body: serde_json::Value = encrypted.body_json().unwrap();
    assert_eq!(body["algorithm"], "m.megolm.v1.aes-sha2");
    assert!(body["ciphertext"].as_str().is_some_and(|s| !s.is_empty()));
    assert!(!body.to_string().contains(&marker));
}

#[tokio::test]
async fn encrypted_file_round_trip() {
    attachment_round_trip("test.bin", &uuid::Uuid::new_v4().into_bytes(), false).await;
}

#[tokio::test]
async fn encrypted_image_preview_round_trip() {
    // One pixel PNG. Exercise the SDK media path without a UI decoder dependency.
    const PNG: &[u8] = &[
        137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 4,
        0, 0, 0, 181, 28, 12, 2, 0, 0, 0, 11, 73, 68, 65, 84, 120, 218, 99, 100, 248, 15, 0, 1, 5,
        1, 1, 39, 24, 227, 102, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
    ];
    attachment_round_trip("pixel.png", PNG, true).await;
}

#[tokio::test]
async fn encrypted_gif_round_trip() {
    // A two-frame 1x1 animation with alternating black and white pixels.
    let mut data = b"GIF89a\x01\x00\x01\x00\x80\x00\x00\x00\x00\x00\xff\xff\xff".to_vec();
    for pixel in [0x44, 0x4c] {
        data.extend(b"\x21\xf9\x04\x00\x08\x00\x00\x00\x2c\x00\x00\x00\x00\x01\x00\x01\x00\x00");
        data.extend([2, 2, pixel, 1, 0]);
    }
    data.push(0x3b);
    attachment_round_trip("two-frames.gif", &data, true).await;
}

async fn attachment_round_trip(name: &str, bytes: &[u8], image: bool) {
    use crate::media;
    use matrix_sdk::ruma::events::room::message::RoomMessageEventContent;
    let (server, client, t) = encrypted_room().await;
    Mock::given(path_regex(".*/config"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"m.upload.size":5242880})))
        .mount(&server)
        .await;
    Mock::given(path_regex(".*/media/v3/upload$"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({"content_uri":"mxc://example.org/attachment"})),
        )
        .expect(1)
        .mount(&server)
        .await;
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join(name);
    tokio::fs::write(&source, bytes).await.unwrap();
    if media::is_gif(bytes) {
        media::transfer(
            t.clone(),
            media::Upload::Gif {
                filename: name.into(),
                bytes: std::sync::Arc::new(bytes.to_vec()),
            },
            |_| {},
        )
        .await
        .unwrap();
    } else {
        media::upload(t.clone(), source).await.unwrap();
    }

    let requests = server.received_requests().await.unwrap();
    let upload = requests
        .iter()
        .find(|r| r.url.path().ends_with("/media/v3/upload"))
        .unwrap();
    assert!(upload.body != bytes);
    let encrypted = requests
        .iter()
        .find(|r| r.url.path().contains("/send/m.room.encrypted/"))
        .unwrap();
    let event = serde_json::from_value(json!({
        "event_id":"$secret","sender":"@me:example.org","type":"m.room.encrypted",
        "origin_server_ts":4,"content":encrypted.body_json::<serde_json::Value>().unwrap()
    }))
    .unwrap();
    let clear = t.room().decrypt_event(&event, None).await.unwrap();
    let content: RoomMessageEventContent = clear.raw().get_field("content").unwrap().unwrap();
    let file = media::source(&content.msgtype).unwrap();
    assert!(matches!(
        file,
        matrix_sdk::ruma::events::room::MediaSource::Encrypted(_)
    ));
    Mock::given(path_regex(".*/download/example.org/attachment"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(upload.body.clone()))
        .expect(1)
        .mount(&server)
        .await;
    let info = media::attachment(&content.msgtype).unwrap();
    assert_eq!(info.size, Some(bytes.len() as u64));
    assert_eq!(info.filename, name);
    assert_eq!(info.image, image);
    assert_eq!(info.gif, media::is_gif(bytes));
    if info.gif {
        let matrix_sdk::ruma::events::room::message::MessageType::Image(gif) = &content.msgtype
        else {
            panic!("GIF must be an m.image")
        };
        let meta = gif.info.as_ref().unwrap();
        assert_eq!(meta.mimetype.as_deref(), Some("image/gif"));
        assert_eq!(meta.width.map(u64::from), Some(1));
        assert_eq!(meta.height.map(u64::from), Some(1));
    }
    if image {
        // Remove the upload-side copy from this ephemeral client. The first
        // preview must fetch ciphertext. Opening it again should use cache.
        client
            .media()
            .remove_media_content(&matrix_sdk::media::MediaRequestParameters {
                source: info.source.clone(),
                format: matrix_sdk::media::MediaFormat::File,
            })
            .await
            .unwrap();
        let preview = media::preview(client.clone(), info.clone(), false)
            .await
            .unwrap();
        assert_eq!(preview, bytes);
        let original = media::preview(client, info, true).await.unwrap();
        assert_eq!(original, bytes);
        return;
    }
    let saved = dir.path().join("export.bin");
    media::download(t, file, saved.clone()).await.unwrap();
    assert!(tokio::fs::read(saved).await.unwrap() == bytes);
}

#[tokio::test]
async fn own_device_is_never_a_remote_target() {
    let (server, client) = logged_in().await;
    Mock::given(path_regex(".*/devices$")).respond_with(ResponseTemplate::new(200).set_body_json(json!({"devices":[{"device_id":"TEST"},{"device_id":"UNKNOWN","display_name":"Second device"}]}))).mount(&server).await;
    let status = crate::crypto::status(client.clone()).await;
    let devices = status.devices.unwrap();
    assert!(devices[0].current);
    assert!(!devices[1].current);
    assert_eq!(devices[1].verified, None);
    assert!(
        crate::crypto::revoke(client.clone(), "TEST".into())
            .await
            .is_err()
    );
    let (_, rx) = tokio::sync::oneshot::channel();
    assert!(
        crate::verification::verify(
            client,
            "TEST".into(),
            |_| panic!("unexpected comparison"),
            rx
        )
        .await
        .is_err()
    );
}

#[tokio::test]
async fn add_and_remove_a_unicode_reaction() {
    use crate::{
        chat::{self, Action},
        sync::{self, Connection},
    };
    let (server, client) = logged_in().await;
    let key = "👍🏾";
    sync_response(&server,"one",json!([]),json!([
        {"event_id":"$hello","sender":"@other:example.org","type":"m.room.message",
         "origin_server_ts":10,"content":{"msgtype":"m.text","body":"hello"}},
        {"event_id":"$wave","sender":"@me:example.org","type":"m.reaction","origin_server_ts":11,
         "content":{"m.relates_to":{"rel_type":"m.annotation","event_id":"$hello","key":"👋"}}}
    ])).await;
    Mock::given(path_regex(".*/state/m.room.encryption.*"))
        .respond_with(
            ResponseTemplate::new(404)
                .set_body_json(json!({"errcode":"M_NOT_FOUND","error":"unset"})),
        )
        .mount(&server)
        .await;
    let added = Mock::given(path_regex(".*/send/m.reaction/.*"))
        .and(wiremock::matchers::body_partial_json(
            json!({"m.relates_to":{"rel_type":"m.annotation","event_id":"$hello","key":key}}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"event_id":"$added"})))
        .expect(1)
        .mount_as_scoped(&server)
        .await;
    let removed = Mock::given(path_regex(".*/redact/.*wave/.*"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"event_id":"$removed"})))
        .expect(1)
        .mount_as_scoped(&server)
        .await;
    let (_, mut rooms) = sync::poll(client, Connection::Starting).await;
    let t = chat::open(rooms.remove(0).room).await.unwrap();
    let mut updates = Box::pin(chat::watch(t.clone()).await);
    let first = updates.next().await.unwrap().remove(0);
    assert!(first.reactions[0].own);
    chat::act(t.clone(), Action::React(first.id.clone(), "👋".into()))
        .await
        .unwrap();
    chat::act(t.clone(), Action::React(first.id, key.into()))
        .await
        .unwrap();
    tokio::time::timeout(std::time::Duration::from_secs(5), async {
        while let Some(lines) = updates.next().await {
            if lines[0].reactions.len() == 1 && lines[0].reactions[0].key == key {
                assert!(lines[0].reactions[0].own);
                return;
            }
        }
        panic!("timeline closed before reactions updated");
    })
    .await
    .unwrap();
    tokio::time::timeout(std::time::Duration::from_secs(5), async {
        added.wait_until_satisfied().await;
        removed.wait_until_satisfied().await;
    })
    .await
    .unwrap();
}
