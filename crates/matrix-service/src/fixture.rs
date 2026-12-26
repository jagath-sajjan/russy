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
