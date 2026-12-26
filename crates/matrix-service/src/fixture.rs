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
