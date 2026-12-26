use crate::config;
use anyhow::{Context, Result, ensure};
use matrix_sdk::{Client, ClientBuilder, config::RequestConfig};
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct Server {
    pub url: String,
    pub versions: Vec<String>,
    pub features: Vec<String>,
}

pub(crate) fn builder() -> Result<ClientBuilder> {
    let http = reqwest::Client::builder()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(10))
        .user_agent(concat!("Russy/", env!("CARGO_PKG_VERSION")))
        .build()?;
    Ok(Client::builder().http_client(http).request_config(
        RequestConfig::new()
            .timeout(Duration::from_secs(30))
            .retry_limit(2),
    ))
}

pub async fn connect(input: &str) -> Result<Server> {
    let input = input.trim();
    config::validate(input)?;
    let base = builder()?;
    let base = if input.starts_with("https://") {
        base.homeserver_url(input)
    } else {
        base.server_name_or_homeserver_url(input)
    };
    let server = tokio::time::timeout(Duration::from_secs(20), probe(base))
        .await
        .context("Discovery timed out.")??;
    config::explicit(&server.url)?;
    Ok(server)
}

async fn probe(base: ClientBuilder) -> Result<Server> {
    let client = base
        .build()
        .await
        .context("Discovery failed. Try an explicit HTTPS URL.")?;
    let supported = client
        .supported_versions()
        .await
        .context("Could not read Matrix versions.")?;
    ensure!(
        !supported.versions.is_empty(),
        "No compatible Matrix version."
    );
    Ok(Server {
        url: client.homeserver().to_string(),
        versions: supported
            .versions
            .iter()
            .map(|v| format!("{v:?}"))
            .collect(),
        features: supported.features.iter().map(ToString::to_string).collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::path};
    #[tokio::test]
    async fn discovery_and_versions() {
        let mock = MockServer::start().await;
        Mock::given(path("/.well-known/matrix/client"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({"m.homeserver":{"base_url":mock.uri()}})),
            )
            .expect(1)
            .mount(&mock)
            .await;
        Mock::given(path("/_matrix/client/versions"))
            .respond_with(ResponseTemplate::new(200).set_body_json(
                json!({"versions":["v1.12"],"unstable_features":{"org.example.test":true}}),
            ))
            .mount(&mock)
            .await;
        let server = probe(
            Client::builder().insecure_server_name_no_tls(
                matrix_sdk::ruma::ServerName::parse(mock.address().to_string())
                    .unwrap()
                    .as_ref(),
            ),
        )
        .await
        .unwrap();
        assert_eq!(server.features, ["org.example.test"]);
        assert_eq!(server.versions.len(), 1);
    }

    #[tokio::test]
    async fn rejects_non_matrix_endpoint() {
        let mock = MockServer::start().await;
        assert!(
            probe(Client::builder().homeserver_url(mock.uri()))
                .await
                .is_err()
        );
    }

    #[tokio::test]
    #[ignore = "requires public network"]
    async fn public_discovery() {
        let server = connect("matrix.org").await.unwrap();
        println!("{server:?}");
    }
}
