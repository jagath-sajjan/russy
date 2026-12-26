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
            "state":{"events":[{"type":"m.room.name","sender":"@me:example.org","state_key":"","event_id":"$name","origin_server_ts":1,"content":{"name":"Cached room"}}]}
        }}}
    }))).expect(1).mount(&server).await;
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
    drop(first);
    let second = build().build().await.unwrap();
    second.restore_session(session).await.unwrap();
    assert_eq!(second.device_id().unwrap().as_str(), "LOCAL");
    let cached = crate::sync::rooms(&second).await;
    assert_eq!(cached[0].name, "Cached room");
}
